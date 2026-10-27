//! 命令层：统一写入口 + 逆命令 + 编辑日志 + 撤销。
//!
//! 约定：
//! - 一条命令 = 一次事务（内部仍是「校验 + 失败回滚」）；
//! - 一个批次里前面的命令成功、后面的失败时，**整批回滚**（用已产生的逆命令）；
//! - 成功后把「命令 + 逆命令 + 写入后文件哈希」追加到 JSONL 编辑日志；
//! - `undo_last` 校验哈希后应用逆命令，并把这次撤销本身也记成一条日志 ⇒ 再撤一次就是重做。

use crate::journal::{file_hash, new_entry_id, now_secs, Journal, JournalEntry};
use crate::lock::ProjectLock;
use crate::{Change, Error, Issue, Project, Result, SetOp, StructOp};
use std::collections::BTreeMap;
use std::path::Path;

/// 一条可撤销的编辑命令。JSON 形如 `{"type":"set", ...SetOp 字段}`。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    Set(SetOp),
    Struct(StructOp),
}

#[derive(Debug, serde::Serialize)]
pub struct CommandReport {
    pub dry_run: bool,
    /// 成功应用的命令数（失败批次会回滚，但仍报告尝试到第几条）
    pub applied: usize,
    pub written: bool,
    pub rolled_back: bool,
    pub changes: Vec<Change>,
    pub issues: Vec<Issue>,
    /// 逆命令（已按撤销顺序排列）
    pub inverse: Vec<Command>,
    pub journal_id: Option<String>,
}

impl Project {
    /// 批量应用命令：整批要么写成，要么回滚。`dry_run` 不写盘、不记日志。
    pub fn apply_commands(&self, commands: &[Command], dry_run: bool) -> Result<CommandReport> {
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        let mut report = self.apply_commands_locked(commands, dry_run)?;
        if !dry_run && report.written && !report.rolled_back {
            let entry = JournalEntry {
                id: new_entry_id(),
                at: now_secs(),
                project: self.root.display().to_string(),
                commands: commands.to_vec(),
                inverse: report.inverse.clone(),
                files: self.hashes_for(&report.changes)?,
            };
            let journal = Journal::for_project(&self.root, self.journal_dir.as_deref())?;
            report.journal_id = Some(journal.append(&entry)?);
        }
        Ok(report)
    }

    /// 撤销最近一次编辑；返回的 `inverse` 就是重做命令。
    pub fn undo_last(&self) -> Result<Option<CommandReport>> {
        let _lock = ProjectLock::acquire(&self.root)?;
        let journal = Journal::for_project(&self.root, self.journal_dir.as_deref())?;
        let Some(entry) = journal.last()? else {
            return Ok(None);
        };
        journal.verify(&entry, &self.root)?;
        let mut report = self.apply_commands_locked(&entry.inverse, false)?;
        if report.written && !report.rolled_back {
            let next = JournalEntry {
                id: new_entry_id(),
                at: now_secs(),
                project: self.root.display().to_string(),
                commands: entry.inverse.clone(),
                inverse: entry.commands.clone(),
                files: self.hashes_for(&report.changes)?,
            };
            report.journal_id = Some(journal.append(&next)?);
        }
        Ok(Some(report))
    }

    /// 编辑日志文件路径（诊断用）。
    pub fn journal_path(&self) -> Result<std::path::PathBuf> {
        Ok(Journal::for_project(&self.root, self.journal_dir.as_deref())?.file)
    }

    /// 调用方必须已持有写锁（或 dry_run）。
    pub(crate) fn apply_commands_locked(
        &self,
        commands: &[Command],
        dry_run: bool,
    ) -> Result<CommandReport> {
        self.apply_commands_inner(commands, dry_run, true)
    }

    fn apply_commands_inner(
        &self,
        commands: &[Command],
        dry_run: bool,
        rollback_on_error: bool,
    ) -> Result<CommandReport> {
        let mut report = CommandReport {
            dry_run,
            applied: 0,
            written: false,
            rolled_back: false,
            changes: Vec::new(),
            issues: Vec::new(),
            inverse: Vec::new(),
            journal_id: None,
        };
        let mut inverses: Vec<Command> = Vec::new();

        for cmd in commands {
            let step = match cmd {
                Command::Set(op) => match self.apply_locked(std::slice::from_ref(op), dry_run) {
                    Ok(r) => Step {
                        changes: r.changes,
                        issues: r.issues,
                        written: r.written,
                        rolled_back: r.rolled_back,
                        inverse: r.inverse.into_iter().map(Command::Set).collect(),
                    },
                    Err(e) => {
                        return self.rollback_after_error(&inverses, e, dry_run, rollback_on_error)
                    }
                },
                Command::Struct(op) => {
                    match self.apply_struct_locked(std::slice::from_ref(op), dry_run) {
                        Ok(r) => Step {
                            changes: r.changes,
                            issues: r.issues,
                            written: r.written,
                            rolled_back: r.rolled_back,
                            inverse: r.inverse.into_iter().map(Command::Struct).collect(),
                        },
                        Err(e) => {
                            return self.rollback_after_error(&inverses, e, dry_run, rollback_on_error)
                        }
                    }
                }
            };

            if step.rolled_back {
                // 这条命令自己引入了新错误：把本批已应用的前几条也回滚，整批保持一致。
                if !dry_run && report.applied > 0 {
                    let mut undo = inverses.clone();
                    undo.reverse();
                    let _ = self.apply_commands_inner(&undo, false, false);
                }
                report.rolled_back = true;
                report.applied += 1;
                report.issues = step.issues;
                report.inverse.clear();
                return Ok(report);
            }

            report.changes.extend(step.changes);
            report.issues = step.issues;
            report.written |= step.written;
            inverses.extend(step.inverse);
            report.applied += 1;
        }

        // 撤销要反着来
        inverses.reverse();
        report.inverse = inverses;
        Ok(report)
    }

    /// 前面的命令已经落盘、后面的命令失败：用已产生的逆命令整批回滚。
    fn rollback_after_error(
        &self,
        inverses: &[Command],
        err: Error,
        dry_run: bool,
        allowed: bool,
    ) -> Result<CommandReport> {
        if !dry_run && allowed && !inverses.is_empty() {
            let mut undo = inverses.to_vec();
            undo.reverse();
            if let Err(rb) = self.apply_commands_inner(&undo, false, false) {
                return Err(Error::Invalid(format!("{err}；回滚已应用的命令也失败：{rb}")));
            }
        }
        Err(err)
    }

    fn hashes_for(&self, changes: &[Change]) -> Result<BTreeMap<String, String>> {
        let mut files = BTreeMap::new();
        for change in changes {
            let path = Path::new(&change.file);
            let rel = path
                .strip_prefix(&self.root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            files.insert(rel, file_hash(path)?);
        }
        Ok(files)
    }
}

struct Step {
    changes: Vec<Change>,
    issues: Vec<Issue>,
    written: bool,
    rolled_back: bool,
    inverse: Vec<Command>,
}

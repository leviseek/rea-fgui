//! 编辑日志（JSONL）：每条记录一次成功写入的命令与它的逆命令。
//!
//! 位置：`REA_JOURNAL_DIR`，否则 `%USERPROFILE%/.rea/journal`，否则系统临时目录。
//! 文件名按工程根路径哈希，一个工程一份；内容不进仓库、不污染 FGUI 工程。
//!
//! 撤销的一致性保证：记录里带「写入后每个文件的 FNV-1a 哈希」，撤销前先校验
//! 当前文件与记录一致；工程被别处改过就拒绝撤销，而不是把别人的改动覆盖掉。

use crate::{Command, Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: String,
    /// 秒级时间戳（epoch），避免引入时间库
    pub at: u64,
    pub project: String,
    /// 本次写入的命令（撤销时作为「重做」的逆）
    pub commands: Vec<Command>,
    /// 撤销命令
    pub inverse: Vec<Command>,
    /// 相对工程根的文件路径 -> 写入后的 FNV-1a 哈希
    pub files: BTreeMap<String, String>,
}

pub(crate) struct Journal {
    pub(crate) file: PathBuf,
}

impl Journal {
    pub(crate) fn for_project(root: &Path, dir: Option<&Path>) -> Result<Journal> {
        let dir = match dir {
            Some(d) => d.to_path_buf(),
            None => default_dir(),
        };
        std::fs::create_dir_all(&dir)?;
        let key = fnv_hex(root.to_string_lossy().to_lowercase().as_bytes());
        Ok(Journal {
            file: dir.join(format!("project-{key}.jsonl")),
        })
    }

    pub(crate) fn append(&self, entry: &JournalEntry) -> Result<String> {
        let line = serde_json::to_string(entry)
            .map_err(|e| Error::Invalid(format!("编辑日志序列化失败：{e}")))?;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)?;
        writeln!(f, "{line}")?;
        Ok(entry.id.clone())
    }

    pub(crate) fn last(&self) -> Result<Option<JournalEntry>> {
        if !self.file.is_file() {
            return Ok(None);
        }
        let text = std::fs::read_to_string(&self.file)?;
        let Some(line) = text.lines().rev().find(|l| !l.trim().is_empty()) else {
            return Ok(None);
        };
        let entry = serde_json::from_str(line)
            .map_err(|e| Error::Invalid(format!("编辑日志损坏（{}）：{e}", self.file.display())))?;
        Ok(Some(entry))
    }

    /// 撤销前校验：目标文件必须仍是「写入后」的样子。
    pub(crate) fn verify(&self, entry: &JournalEntry, root: &Path) -> Result<()> {
        for (rel, want) in &entry.files {
            let path = root.join(rel);
            let got = file_hash(&path)?;
            if &got != want {
                return Err(Error::Invalid(format!(
                    "{} 在这次编辑之后又被改过，撤销已拒绝（避免覆盖别人的改动）",
                    rel
                )));
            }
        }
        Ok(())
    }
}

fn default_dir() -> PathBuf {
    if let Ok(d) = std::env::var("REA_JOURNAL_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".rea").join("journal");
        }
    }
    std::env::temp_dir().join("rea-journal")
}

/// 稳定的 FNV-1a 十六进制摘要：只用于变更检测，不是密码学哈希。
pub(crate) fn fnv_hex(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

pub(crate) fn file_hash(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| Error::Io(format!("读 {} 失败：{e}", path.display())))?;
    Ok(fnv_hex(&bytes))
}

pub(crate) fn new_entry_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}

pub(crate) fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
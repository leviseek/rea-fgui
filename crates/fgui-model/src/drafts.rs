//! Native document overlays. Commands are evaluated in order without writes or journal entries.
use super::*;
use crate::journal::{new_entry_id, now_secs, Journal, JournalEntry};
use std::sync::Arc;
impl Project {
    pub(crate) fn component_text(&self, path: &Path) -> Result<String> {
        if let Some(text) = self.overlays.get(path) {
            return Ok(text.to_string());
        }
        Ok(std::fs::read_to_string(path)?)
    }
    pub fn inherit_drafts(&mut self, source: &Self) {
        self.overlays = source.overlays.clone();
    }
    pub fn copy_draft_from(&mut self, source: &Self, path: &Path) {
        if let Some(text) = source.overlays.get(path) {
            self.overlays.insert(path.to_owned(), text.clone());
        } else {
            self.discard_component_draft(path);
        }
    }
    /// Preserve a single overlay (including absence) for fallible multi-step editor actions.
    pub fn draft_checkpoint(&self, path: &Path) -> impl FnOnce(&mut Self) + use<> {
        let path = path.to_owned();
        let original = self.overlays.get(&path).cloned();
        move |project| match original {
            Some(xml) => {
                project.overlays.insert(path, xml);
            }
            None => project.discard_component_draft(&path),
        }
    }
    pub fn discard_component_draft(&mut self, path: &Path) {
        self.overlays.remove(path);
    }
    pub fn draft_text(&self, path: &Path) -> Option<&str> {
        self.overlays.get(path).map(AsRef::as_ref)
    }
    pub fn component_base(&self, path: &Path, files: &BTreeMap<String, String>) -> Result<String> {
        let text = std::fs::read_to_string(path)?;
        let key = path
            .strip_prefix(&self.root)
            .map_err(|_| Error::Invalid("组件不在工程内".into()))?
            .to_string_lossy()
            .replace('\\', "/");
        if files.get(&key) != Some(&journal::fnv_hex(text.as_bytes())) {
            return Err(Error::Invalid("打开期间文件已变化，请重试".into()));
        }
        Ok(text)
    }
    /// Render a temporary attribute override, restoring the prior draft even if rendering fails.
    pub fn preview_set<T>(&mut self, op: &SetOp, render: impl FnOnce(&Self) -> T) -> Result<T> {
        let mut output = None;
        self.prepare_set(std::slice::from_ref(op), true, Some(&mut output))?;
        let (path, xml) = output.ok_or_else(|| Error::Invalid("缺少临时属性预览".into()))?;
        let restore = self.draft_checkpoint(&path);
        self.overlays.insert(path, Arc::from(xml));
        let result = render(self);
        restore(self);
        Ok(result)
    }
    pub fn stage_component_commands(
        &mut self,
        path: &Path,
        commands: &[Command],
        base: &str,
    ) -> Result<CommandReport> {
        if commands.is_empty() {
            return Err(Error::Invalid("没有编辑命令".into()));
        }
        let previous = self.overlays.get(path).cloned();
        self.overlays
            .entry(path.to_owned())
            .or_insert_with(|| Arc::from(base));
        let result = (|| {
            let baseline = self
                .validate()
                .iter()
                .filter(|i| i.level == "error")
                .count();
            let mut report = CommandReport {
                dry_run: true,
                applied: 0,
                changed_files: 1,
                written: false,
                rolled_back: false,
                changes: vec![],
                issues: vec![],
                inverse: vec![],
                created_ids: vec![],
                files: BTreeMap::new(),
                journal_id: None,
            };
            for command in commands {
                let mut output = None;
                match command {
                    Command::Set(op) => {
                        let step =
                            self.prepare_set(std::slice::from_ref(op), true, Some(&mut output))?;
                        report.changes.extend(step.changes);
                        report
                            .inverse
                            .extend(step.inverse.into_iter().map(Command::Set));
                    }
                    Command::Struct(op) => {
                        let step =
                            self.prepare_struct(std::slice::from_ref(op), true, Some(&mut output))?;
                        report.changes.extend(step.changes);
                        report.created_ids.extend(step.created_ids);
                        report
                            .inverse
                            .extend(step.inverse.into_iter().map(Command::Struct));
                    }
                    Command::ListItem(_) => {
                        return Err(Error::Invalid("请通过组件列表编辑命令修改列表项".into()))
                    }
                }
                let (target, xml) =
                    output.ok_or_else(|| Error::Invalid("没有生成组件草稿".into()))?;
                if target != path {
                    return Err(Error::Invalid("命令目标与文档不一致".into()));
                }
                parse(&xml)?;
                self.overlays.insert(target, Arc::from(xml));
                report.applied += 1;
            }
            report.inverse.reverse();
            report.issues = self.validate();
            if report.issues.iter().filter(|i| i.level == "error").count() > baseline {
                return Err(Error::Invalid("修改会增加工程校验错误".into()));
            }
            let xml = self.draft_text(path).unwrap();
            // A round trip may normalize tag spacing (e.g. ` />`). When the original
            // serializes to this exact XML, keep its bytes and hash for the next edit.
            let clean =
                xml == base || parse(base).is_ok_and(|doc| fgui_xml::write_raw(&doc) == xml);
            let effective = if clean { base } else { xml };
            report.files = BTreeMap::from([(
                path.strip_prefix(&self.root)
                    .map_err(|_| Error::Invalid("组件不在工程内".into()))?
                    .to_string_lossy()
                    .replace('\\', "/"),
                journal::fnv_hex(effective.as_bytes()),
            )]);
            if clean {
                self.overlays.remove(path);
            }
            Ok(report)
        })();
        if result.is_err() {
            if let Some(old) = previous {
                self.overlays.insert(path.to_owned(), old);
            } else {
                self.overlays.remove(path);
            }
        }
        result
    }
    /// Re-resolve every target under one lock; an external edit aborts before the first write.
    pub fn save_drafts(&mut self, docs: &[(&str, &str, &Path, &str)]) -> Result<()> {
        if docs.is_empty() {
            return Ok(());
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let fresh = Project::open_branch(&self.root, self.branch.as_deref())?;
        let mut batch = Vec::new();
        let mut commands = Vec::new();
        let mut inverse = Vec::new();
        let mut files = BTreeMap::new();
        for &(package, id, path, base) in docs {
            let pkg = fresh.package(package)?;
            let (_, target) = fresh.component_path(pkg, id)?;
            let previous = self.package(package)?;
            if let Some(branch) = self.branch.as_deref() {
                let expected = self
                    .root
                    .join(format!("assets_{branch}"))
                    .join(&pkg.info.dir);
                let identity =
                    |p: &crate::Package| p.resource_by_id(id).and_then(|res| res.branch_id.clone());
                if identity(pkg).is_none()
                    || identity(pkg) != identity(previous)
                    || pkg.branch_dir() != Some(expected.as_path())
                    || !expected.symlink_metadata().is_ok_and(|m| m.is_dir())
                    || !expected
                        .parent()
                        .is_some_and(|path| path.symlink_metadata().is_ok_and(|m| m.is_dir()))
                    || !target.canonicalize()?.starts_with(expected.canonicalize()?)
                {
                    return Err(Error::Invalid(
                        "分支副本登记或路径已变化，已保留草稿".into(),
                    ));
                }
            }
            if pkg.info.id != previous.info.id
                || target != path
                || fresh.branch != self.branch
                || !target
                    .canonicalize()?
                    .starts_with(self.root.canonicalize()?)
                || std::fs::symlink_metadata(path)?.file_type().is_symlink()
                || !pkg.resource_by_id(id).is_some_and(|r| {
                    r.kind == "component" && (self.branch.is_none() || r.branch_owned)
                })
            {
                return Err(Error::Invalid(format!(
                    "{} 登记或路径已变化，请重新打开工程",
                    path.display()
                )));
            }
            if std::fs::read(path)? != base.as_bytes() {
                return Err(Error::Invalid(format!(
                    "{} 文件已在外部修改，已保留草稿",
                    path.display()
                )));
            }
            let Some(xml) = self.draft_text(path) else {
                continue;
            };
            let snapshot = |text: &str| -> Result<Command> {
                Ok(Command::Struct(StructOp {
                    package: package.to_owned(),
                    component: id.to_owned(),
                    op: "restore_layout".into(),
                    raw: Some(fgui_xml::write_raw_element(&parse(text)?.root)),
                    ..Default::default()
                }))
            };
            commands.push(snapshot(xml)?);
            inverse.push(snapshot(base)?);
            let rel = path
                .strip_prefix(&self.root)
                .map_err(|_| Error::Invalid("组件不在工程内".into()))?
                .to_string_lossy()
                .replace('\\', "/");
            if files
                .insert(rel, journal::fnv_hex(xml.as_bytes()))
                .is_some()
            {
                return Err(Error::Invalid("重复保存同一文档".into()));
            }
            batch.push((target, base.as_bytes().to_vec(), xml.as_bytes().to_vec()));
        }
        if batch.is_empty() {
            return Ok(());
        }
        let journal = Journal::for_project(&self.root, self.journal_dir.as_deref())?;
        for (path, old, _) in &batch {
            if std::fs::read(path)? != *old {
                return Err(Error::Invalid(format!(
                    "{} 文件已在外部修改",
                    path.display()
                )));
            }
        }
        let writes = atomic::BatchWrite::new(batch);
        writes.commit()?;
        inverse.reverse();
        let entry = JournalEntry {
            id: new_entry_id(),
            at: now_secs(),
            project: self.root.display().to_string(),
            commands,
            inverse,
            files,
        };
        if let Err(err) = journal.append(&entry) {
            writes.rollback()?;
            return Err(err);
        }
        for &(_, _, path, _) in docs {
            self.discard_component_draft(path);
        }
        Ok(())
    }
}

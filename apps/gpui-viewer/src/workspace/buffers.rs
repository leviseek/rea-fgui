use super::*;
impl Workspace {
    pub fn editor(project: Project) -> Self {
        let mut ws = Self::new(project);
        ws.buffered = true;
        ws
    }
    pub fn any_dirty(&self) -> bool {
        self.tabs.iter().any(|doc| doc.dirty)
    }
    pub fn external_change(&self) -> Option<(usize, String)> {
        if !self.buffered {
            return None;
        }
        let d = self.doc()?;
        let disk = match std::fs::read_to_string(&d.path) {
            Ok(s) => s,
            Err(e) => return Some((d.entry, format!("无法读取磁盘版本：{e}"))),
        };
        if disk == d.base {
            return None;
        }
        let local = self.project.draft_text(&d.path).unwrap_or(&d.base);
        let offset = d
            .base
            .chars()
            .zip(disk.chars())
            .take_while(|(a, b)| a == b)
            .count();
        let line = disk.chars().take(offset).filter(|&c| c == '\n').count() + 1;
        let excerpt = |s: &str| {
            s.chars()
                .skip(offset.saturating_sub(40))
                .take(105)
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect::<String>()
        };
        Some((
            d.entry,
            format!(
                "磁盘在第 {line} 行附近发生变化。\n原文：{}\n本地：{}\n磁盘：{}",
                excerpt(&d.base),
                excerpt(local),
                excerpt(&disk)
            ),
        ))
    }
    pub fn check_disk(&self, index: usize) -> Result<(), String> {
        let doc = &self.tabs[index];
        if self.buffered
            && std::fs::read(&doc.path).map_err(|e| format!("{}：{e}", doc.path.display()))?
                != doc.base.as_bytes()
        {
            return Err(format!(
                "{} 文件已在外部修改，请核对磁盘版本",
                doc.path.display()
            ));
        }
        Ok(())
    }
    pub fn flush_tabs(&mut self, indices: &[usize]) -> Result<(), String> {
        if !self.buffered {
            return Ok(());
        }
        let snapshots = indices
            .iter()
            .filter_map(|&i| {
                let d = &self.tabs[i];
                let e = &self.entries[d.entry];
                let pkg = &self.project.packages[e.package];
                self.project
                    .draft_text(&d.path)
                    .map(|text| (i, pkg.info.dir.clone(), e.id.clone(), text.to_owned()))
            })
            .collect::<Vec<_>>();
        let docs = snapshots
            .iter()
            .map(|(i, p, id, _)| {
                let d = &self.tabs[*i];
                (p.as_str(), id.as_str(), d.path.as_path(), d.base.as_str())
            })
            .collect::<Vec<_>>();
        self.project.save_drafts(&docs).map_err(|e| e.to_string())?;
        for (i, _, _, text) in snapshots {
            self.tabs[i].base = text;
            self.tabs[i].dirty = false;
        }
        Ok(())
    }
    /// Rebase only ordinary top-level attribute edits onto a fresh disk snapshot.
    /// Identical changes coalesce. Reject structural edits and divergent fields.
    #[cfg(test)]
    pub fn merge_external(&mut self, prefer: Option<bool>) -> Result<(), String> {
        let mut choices = BTreeMap::new();
        loop {
            match self.merge_fields(&choices)? {
                None => return Ok(()),
                Some((key, msg)) => {
                    let Some(local) = prefer else { return Err(msg) };
                    choices.insert(key, local);
                }
            }
        }
    }
    pub fn merge_fields(
        &mut self,
        choices: &BTreeMap<(String, String, String, String), bool>,
    ) -> Result<Option<((String, String, String, String), String)>, String> {
        let active = self.active;
        let doc = self.doc().ok_or("未打开文档")?;
        let entry = doc.entry;
        let e = &self.entries[entry];
        let pkg = &self.project.packages[e.package];
        let path = doc.path.clone();
        let base = fgui_xml::parse(&doc.base).map_err(|e| e.to_string())?;
        let local = fgui_xml::parse(
            self.project
                .draft_text(&path)
                .ok_or("没有已应用的本地修改")?,
        )
        .map_err(|e| e.to_string())?;
        let mut fresh = Self::editor(self.checked_project()?);
        let i = fresh
            .entries
            .iter()
            .position(|v| v.id == e.id && fresh.project.packages[v.package].info.id == pkg.info.id)
            .ok_or("资源登记已变化")?;
        fresh.open(i)?;
        let disk = fgui_xml::parse(&fresh.doc().unwrap().base).map_err(|e| e.to_string())?;
        let mut check = local.clone();
        let mut ops = vec![];
        let mut seen = HashSet::new();
        fn rows(root: &fgui_xml::Element) -> impl Iterator<Item = &fgui_xml::Element> {
            root.elems()
                .filter(|e| e.name == "displayList")
                .flat_map(|e| e.elems())
        }
        for (before, after) in rows(&base.root).zip(
            check
                .root
                .children_mut()
                .filter(|e| e.name == "displayList")
                .flat_map(|e| e.children_mut()),
        ) {
            if before.attrs == after.attrs {
                continue;
            }
            let id = before
                .attr("id")
                .filter(|v| !v.is_empty())
                .ok_or("匿名元素无法合并")?;
            if after.attr("id") != Some(id)
                || after.name != before.name
                || !seen.insert(id.to_owned())
                || rows(&base.root)
                    .filter(|e| e.attr("id") == Some(id))
                    .count()
                    != 1
            {
                return Err("本地结构有变化，无法合并".into());
            }
            let mut targets = rows(&disk.root).filter(|e| e.attr("id") == Some(id));
            let current = targets.next().ok_or("磁盘对象已移除")?;
            if targets.next().is_some()
                || current.name != before.name
                || matches!(current.attr("locked"), Some("true" | "1"))
            {
                return Err("磁盘目标已锁定或发生变化".into());
            }
            let mut op = SetOp {
                package: pkg.info.dir.clone(),
                component: e.id.clone(),
                element: id.into(),
                attrs: BTreeMap::new(),
                remove: vec![],
            };
            for key in before
                .attrs
                .iter()
                .chain(&after.attrs)
                .map(|a| a.name.as_str())
                .collect::<std::collections::BTreeSet<_>>()
            {
                let original = before.attr(key);
                let value = after.attr(key);
                let other = current.attr(key);
                if original == value || other == value {
                    continue;
                }
                if !editable(key, value.unwrap_or_default()) {
                    return Err(format!("{id}.{key} 暂不支持自动合并"));
                }
                if original != other {
                    let token = (
                        id.to_owned(),
                        key.to_owned(),
                        format!("{value:?}"),
                        format!("{other:?}"),
                    );
                    match choices.get(&token) {
                        Some(true) => {}
                        Some(false) => continue,
                        None => {
                            return Ok(Some((
                                token,
                                format!(
                                    "冲突 {id}.{key}：本地 {} / 磁盘 {}",
                                    value.unwrap_or("省略"),
                                    other.unwrap_or("省略")
                                ),
                            )))
                        }
                    }
                }
                if let Some(v) = value {
                    op.attrs.insert(key.into(), v.into());
                } else {
                    op.remove.push(key.into());
                }
            }
            if !op.attrs.is_empty() || !op.remove.is_empty() {
                ops.push(Command::Set(op));
            }
            after.attrs = before.attrs.clone();
        }
        if check != base {
            return Err("本地包含结构修改，无法自动合并".into());
        }
        if !ops.is_empty() {
            fresh.apply(ops, None)?;
        }
        let mut merged = fresh.tabs.pop().unwrap();
        merged.entry = entry;
        merged.revision = doc.revision + 1;
        merged.edit_revision = doc.edit_revision + 1;
        self.project.copy_draft_from(&fresh.project, &path);
        self.tabs[active] = merged;
        Ok(None)
    }
    pub fn reload_active(&mut self) -> Result<(), String> {
        let active = self.active;
        let doc = self.doc().ok_or("未打开文档")?;
        let entry = doc.entry;
        let path = doc.path.clone();
        let rev = doc.revision;
        let current = self.checked_project()?;
        let mut fresh = Self::editor(current);
        let e = &self.entries[entry];
        let id = &self.project.packages[e.package].info.id;
        let index = fresh
            .entries
            .iter()
            .position(|v| v.id == e.id && fresh.project.packages[v.package].info.id == *id)
            .ok_or("资源登记已变化")?;
        fresh.open(index)?;
        let mut clean = fresh.tabs.pop().unwrap();
        clean.entry = entry;
        clean.revision = rev + 1;
        self.project.discard_component_draft(&path);
        self.tabs[active] = clean;
        Ok(())
    }
}

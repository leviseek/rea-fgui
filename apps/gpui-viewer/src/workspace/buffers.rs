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

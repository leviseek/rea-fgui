use super::*;

pub(super) struct Draft {
    node: usize,
    revision: u64,
    key: String,
    before: String,
    value: String,
}
impl Editor {
    pub(super) fn changed_input(&self, cx: &App) -> bool {
        self.editing
            .as_ref()
            .is_some_and(|(_, old)| old != self.value.read(cx).content.as_ref())
    }
    pub(super) fn dirty_tab(&self, index: usize, cx: &App) -> bool {
        let doc = &self.ws.tabs[index];
        self.drafts.contains_key(&doc.entry)
            || (index == self.ws.active
                && self.changed_input(cx)
                && self
                    .editing
                    .as_ref()
                    .is_some_and(|(key, old)| editable(key, old)))
    }
    fn park_attribute(&mut self, cx: &mut Context<Self>) -> bool {
        if self.changed_input(cx) {
            let (key, before) = self.editing.as_ref().unwrap();
            if !editable(key, before) {
                return self.leave(cx);
            }
            let Some(doc) = self.ws.doc() else {
                return false;
            };
            self.drafts.insert(
                doc.entry,
                Draft {
                    node: doc.node,
                    revision: doc.revision,
                    key: key.clone(),
                    before: before.clone(),
                    value: self.value.read(cx).content.to_string(),
                },
            );
            self.editing = None;
        }
        self.leave(cx)
    }
    pub(super) fn restore_attribute(&mut self, cx: &mut Context<Self>) {
        if let Some(doc) = self.ws.doc() {
            if let Some(draft) = self.drafts.remove(&doc.entry) {
                self.editing = Some((draft.key, draft.before));
                self.value
                    .update(cx, |input, cx| input.set(draft.value, cx));
            }
        }
        cx.notify();
    }
    pub(super) fn open_tab(&mut self, entry: usize, cx: &mut Context<Self>) {
        if self.ws.doc().is_some_and(|d| d.entry == entry) || !self.park_attribute(cx) {
            return;
        }
        if let Err(e) = self.ws.open(entry) {
            self.status = e;
        }
        self.restore_attribute(cx);
    }
    pub(super) fn close_tab(&mut self, cx: &mut Context<Self>) {
        if self.leave(cx) {
            self.ws.close();
            self.restore_attribute(cx);
        }
    }
    pub(super) fn can_close_editor(&mut self, cx: &mut Context<Self>) -> bool {
        if self.changed_input(cx) || !self.drafts.is_empty() {
            self.status = "仍有未保存输入，请保存或取消后再关闭窗口".into();
            cx.notify();
            return false;
        }
        true
    }
    pub(super) fn save_all(&mut self, cx: &mut Context<Self>) {
        if self
            .editing
            .as_ref()
            .is_some_and(|(key, old)| !editable(key, old))
        {
            self.status = "请先完成或取消当前操作，再保存全部属性".into();
            cx.notify();
            return;
        }
        if !self.park_attribute(cx) {
            return;
        }
        let active = self.ws.active;
        let count = self.drafts.len();
        let result = self.commit_drafts();
        self.ws.active = active;
        self.restore_attribute(cx);
        self.status = match result {
            Ok(()) => format!("已保存 {count} 个文档"),
            Err(e) => format!(
                "{e} · 仍有 {} 个文档未保存",
                self.drafts.len() + usize::from(self.changed_input(cx))
            ),
        };
    }
    fn commit_drafts(&mut self) -> Result<(), String> {
        // Validate every target first; commit each with its own undo history.
        // Remove only successful writes so a late I/O failure can be retried.
        for write in [false, true] {
            for i in 0..self.ws.tabs.len() {
                let doc = &self.ws.tabs[i];
                let entry = doc.entry;
                let Some(d) = self.drafts.get(&entry) else {
                    continue;
                };
                let path = &self.ws.entries[entry].path;
                if d.node != doc.node || d.revision != doc.revision {
                    return Err(format!("{path}：草稿对象已变化"));
                }
                let path = path.clone();
                self.ws.active = i;
                if write {
                    self.ws
                        .save(&d.key, &d.value)
                        .map_err(|e| format!("{path}：{e}"))?;
                    self.drafts.remove(&entry);
                } else {
                    self.ws
                        .check_property(&d.key, &d.value)
                        .map_err(|e| format!("{path}：{e}"))?;
                }
            }
        }
        Ok(())
    }
}

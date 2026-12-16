use super::*;
use crate::workspace::AttributeChange;

// Drafts follow a stable entry across tab switches; only validated edits enter the preview.
#[derive(Default, Clone)]
pub(super) struct Draft {
    revision: u64,
    changes: Vec<AttributeChange>,
    input: Option<(String, String, String)>,
}
impl Editor {
    pub(super) fn changed_input(&self, cx: &App) -> bool {
        self.editing
            .as_ref()
            .is_some_and(|(_, old)| old != self.value.read(cx).content.as_ref())
    }
    pub(super) fn dirty_tab(&self, index: usize, cx: &App) -> bool {
        self.drafts.contains_key(&self.ws.tabs[index].entry)
            || (index == self.ws.active
                && self.changed_input(cx)
                && self
                    .editing
                    .as_ref()
                    .is_some_and(|(key, old)| editable(key, old)))
    }
    pub(super) fn staged_value(&self, key: &str) -> Option<&str> {
        self.staged_row_value(self.ws.doc()?.node, key)
    }
    pub(super) fn staged_row_value(&self, row: usize, key: &str) -> Option<&str> {
        let doc = self.ws.doc()?;
        self.drafts
            .get(&doc.entry)?
            .changes
            .iter()
            .find(|c| c.row == row && c.key == key)
            .map(|c| c.value.as_str())
    }
    pub(super) fn staged_summary(&self) -> String {
        self.ws
            .doc()
            .and_then(|doc| self.drafts.get(&doc.entry))
            .map(|draft| {
                draft
                    .changes
                    .iter()
                    .map(|change| format!("{} · {} = {}", change.id, change.key, change.value))
                    .collect::<Vec<_>>()
                    .join("；")
            })
            .unwrap_or_default()
    }
    pub(super) fn staged_count(&self) -> usize {
        self.ws
            .doc()
            .and_then(|d| self.drafts.get(&d.entry))
            .map_or(0, |d| d.changes.len())
    }
    pub(super) fn discard_pending(&mut self, cx: &mut Context<Self>) {
        if let Some(doc) = self.ws.doc() {
            self.drafts.remove(&doc.entry);
            self.ws.tabs[self.ws.active].pending.clear();
            self.preview.key = None;
        }
        self.editing = None;
        self.status = "已放弃当前文档的属性草稿".into();
        cx.notify();
    }
    fn merge_input(&self, draft: &mut Draft) -> Result<(), String> {
        let Some((key, _, value)) = &draft.input else {
            return Ok(());
        };
        let doc = self.ws.doc().ok_or("未打开组件")?;
        if key == "name" && self.ws.renameable_layer().is_none() {
            return Err("请单选可重命名的图层".into());
        }
        draft
            .changes
            .retain(|c| c.key != *key || !doc.selected(c.row));
        draft.changes.extend(self.ws.attribute_changes(key, value)?);
        draft.input = None;
        Ok(())
    }
    pub(super) fn stage_attribute(&mut self, cx: &mut Context<Self>) {
        let Some(doc) = self.ws.doc() else { return };
        let entry = doc.entry;
        let Some((key, old)) = &self.editing else {
            return;
        };
        if !editable(key, old) {
            return;
        }
        let mut draft = self.drafts.get(&entry).cloned().unwrap_or(Draft {
            revision: doc.edit_revision,
            ..Default::default()
        });
        if draft.revision != doc.edit_revision {
            self.status = "文档已变化，请核对草稿".into();
            cx.notify();
            return;
        }
        draft.input = Some((
            key.clone(),
            old.clone(),
            self.value.read(cx).content.to_string(),
        ));
        let ops = self
            .merge_input(&mut draft)
            .and_then(|_| self.ws.validate_changes(&draft.changes))
            .and_then(|_| self.ws.preview_changes(&draft.changes));
        match ops {
            Ok(ops) => self.ws.tabs[self.ws.active].pending = ops,
            Err(e) => {
                self.status = e;
                cx.notify();
                return;
            }
        }
        self.preview.key = None;
        if draft.changes.is_empty() {
            self.drafts.remove(&entry);
        } else {
            self.drafts.insert(entry, draft);
        }
        self.editing = None;
        self.status = format!("已暂存 {} 项，保存后写入工程", self.staged_count());
        cx.notify();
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
            let draft = self.drafts.entry(doc.entry).or_insert_with(|| Draft {
                revision: doc.edit_revision,
                ..Default::default()
            });
            draft.input = Some((
                key.clone(),
                before.clone(),
                self.value.read(cx).content.to_string(),
            ));
            self.editing = None;
        }
        self.leave(cx)
    }
    pub(super) fn restore_attribute(&mut self, cx: &mut Context<Self>) {
        if let Some(doc) = self.ws.doc() {
            let entry = doc.entry;
            if let Some(draft) = self.drafts.get_mut(&entry) {
                if let Some((key, before, value)) = draft.input.take() {
                    self.editing = Some((key, before));
                    self.value.update(cx, |input, cx| input.set(value, cx));
                }
                if draft.changes.is_empty() {
                    self.drafts.remove(&entry);
                }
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
        if self.staged_count() > 0 {
            self.status = "请先保存或放弃草稿".into();
            cx.notify();
            return;
        }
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
        self.save_tabs(true, cx)
    }
    pub(super) fn save_tabs(&mut self, all: bool, cx: &mut Context<Self>) {
        if self
            .editing
            .as_ref()
            .is_some_and(|(key, old)| !editable(key, old))
        {
            self.status = "请先完成或取消当前操作".into();
            cx.notify();
            return;
        }
        if !self.park_attribute(cx) {
            return;
        }
        let active = self.ws.active;
        let mut pending = Vec::new();
        let result = (|| -> Result<usize, String> {
            for i in 0..self.ws.tabs.len() {
                if !all && i != active {
                    continue;
                }
                let doc = &self.ws.tabs[i];
                let entry = doc.entry;
                let Some(mut draft) = self.drafts.get(&entry).cloned() else {
                    continue;
                };
                let path = &self.ws.entries[entry].path;
                if doc.edit_revision != draft.revision {
                    return Err(format!("{path}：文档已变化，请重新核对草稿"));
                }
                self.ws.active = i;
                self.merge_input(&mut draft)
                    .and_then(|_| self.ws.validate_changes(&draft.changes))
                    .map_err(|e| format!("{path}：{e}"))?;
                pending.push((i, entry, draft.changes));
            }
            let count = pending.len();
            for (i, entry, changes) in pending {
                self.ws.active = i;
                if !changes.is_empty() {
                    self.ws
                        .save_changes(&changes)
                        .map_err(|e| format!("{}：{e}", self.ws.entries[entry].path))?;
                }
                self.ws.tabs[i].pending.clear();
                self.drafts.remove(&entry);
            }
            Ok(count)
        })();
        self.ws.active = active;
        self.preview.key = None;
        self.restore_attribute(cx);
        self.status = match result {
            Ok(n) => format!("已保存 {n} 个文档"),
            Err(e) => format!("{e} · 未保存草稿已保留"),
        };
    }
}

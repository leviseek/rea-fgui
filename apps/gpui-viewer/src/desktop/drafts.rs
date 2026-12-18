use super::*;
#[derive(Clone)]
pub(super) enum Prompt {
    CloseTabs(Vec<usize>),
    CloseTab,
    CloseWindow,
    Reload,
}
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
        self.ws.tabs[index].dirty
            || self.drafts.contains_key(&self.ws.tabs[index].entry)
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
        let axis = matches!(key.as_str(), "batchWidth" | "batchHeight");
        let changes = if axis {
            self.ws.batch_axis_changes(key, value, &draft.changes)?
        } else {
            self.ws.attribute_changes(key, value)?
        };
        let attr = if axis { "size" } else { key.as_str() };
        draft
            .changes
            .retain(|c| c.key != attr || !doc.selected(c.row));
        draft.changes.extend(changes);
        draft.input = None;
        Ok(())
    }
    pub(super) fn stage_attribute(&mut self, cx: &mut Context<Self>) {
        if self.ws.doc().is_some_and(|d| d.selection().len() > 1) && !self.changed_input(cx) {
            self.editing = None;
            cx.notify();
            return;
        }
        if self.ws.buffered {
            let Some((key, old)) = &self.editing else {
                return;
            };
            if !editable(key, old) {
                return;
            }
            if key == "name" && self.ws.renameable_layer().is_none() {
                self.status = "请单选可重命名的图层".into();
                cx.notify();
                return;
            }
            let value = self.value.read(cx).content.to_string();
            let result = self.ws.attribute_changes(key, &value).and_then(|changes| {
                if changes.is_empty() {
                    Ok(())
                } else {
                    self.ws.save_changes(&changes)
                }
            });
            match result {
                Ok(()) => {
                    self.editing = None;
                    self.status = "已应用到文档，保存后写入工程".into();
                }
                Err(e) => self.status = e,
            }
            cx.notify();
            return;
        }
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
    pub(super) fn follow_active_resource(&mut self, cx: &mut Context<Self>) {
        if self.follow_document {
            if let Some(entry) = self.ws.doc().map(|doc| doc.entry) {
                self.locate_resource(entry, cx);
            }
        }
    }
    pub(super) fn navigate_component(&mut self, entry: usize, cx: &mut Context<Self>) {
        self.open_and_locate(entry, true, cx);
    }
    pub(super) fn open_tab(&mut self, entry: usize, cx: &mut Context<Self>) {
        self.open_and_locate(entry, self.follow_document, cx);
    }
    fn open_and_locate(&mut self, entry: usize, locate: bool, cx: &mut Context<Self>) {
        if self.ws.doc().is_some_and(|d| d.entry == entry) || !self.park_attribute(cx) {
            return;
        }
        if let Err(e) = self.ws.open(entry) {
            self.status = e;
        } else if locate {
            self.locate_resource(entry, cx);
        }
        self.restore_attribute(cx);
    }
    pub(super) fn unsaved(&self) -> bool {
        self.ws.any_dirty() || !self.drafts.is_empty()
    }
    pub(super) fn revert_document(&mut self, cx: &mut Context<Self>) {
        if self.ws.doc().is_none() {
            self.status = "请先打开要还原的文档".into();
        } else if self.cell.is_some()
            || self
                .editing
                .as_ref()
                .is_some_and(|(key, old)| !editable(key, old))
        {
            self.status = "请先完成或取消当前操作".into();
        } else if self.dirty_tab(self.ws.active, cx) {
            self.merge_key = None;
            self.merge_choices.clear();
            self.status = "未保存的修改和当前文档的撤销记录将被清除".into();
            self.prompt = Some(Prompt::Reload);
        } else {
            self.read_disk_version(cx);
        }
        cx.notify();
    }
    fn read_disk_version(&mut self, cx: &mut Context<Self>) -> bool {
        if let Err(err) = self.ws.reload_active() {
            self.status = err;
            cx.notify();
            return false;
        }
        self.discard_pending(cx);
        self.external = None;
        self.merge_key = None;
        self.merge_choices.clear();
        self.status = "已读取磁盘版本".into();
        true
    }
    pub(super) fn request_close_tabs(&mut self, indices: Vec<usize>, cx: &mut Context<Self>) {
        if indices.is_empty() {
            return;
        }
        if self.cell.is_some() || self.changed_input(cx) {
            self.status = "请先完成或取消当前输入".into();
            cx.notify();
            return;
        }
        if indices.iter().any(|&i| self.dirty_tab(i, cx)) {
            // Keep the confirmed scope independent of later changes to the active tab.
            let entries = indices.iter().map(|&i| self.ws.tabs[i].entry).collect();
            self.prompt = Some(Prompt::CloseTabs(entries));
            cx.notify();
        } else {
            self.finish_close_tabs(&indices, cx);
        }
    }
    fn confirm_close_tabs(&mut self, entries: &[usize], save: bool, cx: &mut Context<Self>) {
        let indices: Vec<_> = self
            .ws
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(i, d)| entries.contains(&d.entry).then_some(i))
            .collect();
        if !indices
            .iter()
            .map(|&i| self.ws.tabs[i].entry)
            .eq(entries.iter().copied())
            || self.changed_input(cx)
            || self.cell.is_some()
        {
            self.status = "文档已变化，请重新确认关闭范围".into();
            cx.notify();
            return;
        }
        if save && !self.save_selected_tabs(&indices, cx) {
            return;
        }
        self.finish_close_tabs(&indices, cx);
    }
    fn finish_close_tabs(&mut self, indices: &[usize], cx: &mut Context<Self>) {
        let active = self.ws.doc().map(|d| d.entry);
        for &i in indices.iter().rev() {
            let entry = self.ws.tabs[i].entry;
            self.drafts.remove(&entry);
            self.ws.discard_tab(i);
        }
        self.ws.active = self
            .ws
            .tabs
            .iter()
            .position(|d| Some(d.entry) == active)
            .unwrap_or(0);
        self.preview.key = None;
        self.external = None;
        self.merge_key = None;
        self.merge_choices.clear();
        self.follow_active_resource(cx);
        self.restore_attribute(cx);
        cx.notify();
    }
    pub(super) fn close_tab(&mut self, cx: &mut Context<Self>) {
        if self.ws.doc().is_some()
            && (self.dirty_tab(self.ws.active, cx)
                || self.changed_input(cx)
                    && self
                        .editing
                        .as_ref()
                        .is_some_and(|(key, old)| editable(key, old)))
        {
            self.prompt = Some(Prompt::CloseTab);
            cx.notify();
            return;
        }
        if self.leave(cx) {
            self.ws.close();
            self.follow_active_resource(cx);
            self.restore_attribute(cx);
        }
    }
    pub(super) fn can_close_editor(&mut self, cx: &mut Context<Self>) -> bool {
        if self.cell.is_some() {
            self.status = "请先按 Enter 应用属性，或按 Esc 取消".into();
            cx.notify();
            return false;
        }
        if self.font_blocks_close(cx) {
            return false;
        }
        if self.changed_input(cx) || self.unsaved() {
            self.status = "仍有未保存输入，请保存或取消后再关闭窗口".into();
            if self.ws.buffered {
                self.prompt = Some(Prompt::CloseWindow);
            }
            cx.notify();
            return false;
        }
        true
    }
    fn merge_disk(&mut self, prefer: Option<bool>, cx: &mut Context<Self>) {
        if self.changed_input(cx)
            || self
                .ws
                .doc()
                .is_some_and(|doc| self.drafts.contains_key(&doc.entry))
        {
            self.status = "请先暂存或取消输入".into();
            cx.notify();
            return;
        }
        if let (Some(key), Some(local)) = (self.merge_key.take(), prefer) {
            self.merge_choices.insert(key, local);
        } else {
            self.merge_choices.clear();
        }
        match self.ws.merge_fields(&self.merge_choices) {
            Ok(None) => {
                self.merge_choices.clear();
                self.prompt = None;
                self.external = None;
                self.preview.key = None;
                self.editing = None;
                self.status = "已合并属性，原历史已重置。请检查后保存".into();
            }
            Ok(Some((key, msg))) => {
                self.merge_key = Some(key);
                self.status = msg;
            }
            Err(err) => {
                self.merge_choices.clear();
                self.status = err;
            }
        }
        cx.notify();
    }
    pub(super) fn confirm_view(&self, prompt: Prompt, cx: &mut Context<Self>) -> Div {
        let whole = matches!(prompt, Prompt::CloseWindow);
        let reload = matches!(prompt, Prompt::Reload);
        let name = self
            .ws
            .doc()
            .map_or("", |d| self.ws.entries[d.entry].path.as_str());
        let batch = match prompt {
            Prompt::CloseTabs(entries) => Some(entries),
            _ => None,
        };
        let save_batch = batch.clone();
        let title = if let Some(entries) = &batch {
            format!("关闭 {} 个文档前，是否保存以下修改？", entries.len())
        } else if whole {
            "关闭窗口前保存所有文档？".to_owned()
        } else if reload {
            format!("放弃本地修改并重新读取 {name}？")
        } else {
            format!("关闭前保存 {name}？")
        };
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(workbench::BASE))
            .text_color(rgb(workbench::INK))
            .child(
                div()
                    .w(px(490.))
                    .bg(rgb(workbench::PANEL))
                    .rounded_md()
                    .p_4()
                    .child(title)
                    .when_some(batch.as_ref(), |d, entries| {
                        d.child(
                            div()
                                .id("close-documents")
                                .max_h(px(220.))
                                .overflow_y_scroll()
                                .my_3()
                                .children(
                                    self.ws
                                        .tabs
                                        .iter()
                                        .enumerate()
                                        .filter(|(i, doc)| {
                                            entries.contains(&doc.entry) && self.dirty_tab(*i, cx)
                                        })
                                        .map(|(_, doc)| {
                                            let item = &self.ws.entries[doc.entry];
                                            let id = item.id.clone();
                                            div()
                                                .debug_selector(move || {
                                                    format!("close-document-{id}")
                                                })
                                                .text_sm()
                                                .child(item.path.clone())
                                        }),
                                ),
                        )
                    })
                    .when(batch.is_none(), |d| {
                        d.child(div().my_3().text_xs().child(self.status.clone()))
                    })
                    .when(
                        reload
                            && self.external.as_ref().is_some_and(|(entry, _)| {
                                self.ws.doc().is_some_and(|d| d.dirty && d.entry == *entry)
                            }),
                        |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .my_2()
                                    .child(button("合并属性").on_click(
                                        cx.listener(|this, _, _, cx| this.merge_disk(None, cx)),
                                    ))
                                    .when(self.merge_key.is_some(), |r| {
                                        r.child(button("本项用本地").on_click(cx.listener(
                                            |this, _, _, cx| this.merge_disk(Some(true), cx),
                                        )))
                                        .child(
                                            button("本项用磁盘").on_click(cx.listener(
                                                |this, _, _, cx| this.merge_disk(Some(false), cx),
                                            )),
                                        )
                                    }),
                            )
                        },
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .when(!reload, |d| {
                                d.child(
                                    primary(if whole {
                                        "全部保存并关闭"
                                    } else {
                                        "保存并关闭"
                                    })
                                    .debug_selector(|| "confirm-save".to_string())
                                    .on_click(cx.listener(
                                        move |this, _, window, cx| {
                                            this.prompt = None;
                                            if let Some(entries) = &save_batch {
                                                this.confirm_close_tabs(entries, true, cx);
                                                return;
                                            }
                                            this.save_tabs(whole, cx);
                                            if whole {
                                                if !this.unsaved()
                                                    && !this.changed_input(cx)
                                                    && this.editing.is_none()
                                                {
                                                    window.remove_window();
                                                }
                                            } else if this.ws.doc().is_some()
                                                && !this.dirty_tab(this.ws.active, cx)
                                                && this.editing.is_none()
                                            {
                                                this.close_tab(cx);
                                            }
                                        },
                                    )),
                                )
                            })
                            .child(
                                button(if whole {
                                    "全部放弃并关闭"
                                } else if reload {
                                    "放弃并重载"
                                } else {
                                    "放弃并关闭"
                                })
                                .debug_selector(|| "confirm-discard".to_string())
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.prompt = None;
                                        if let Some(entries) = &batch {
                                            this.confirm_close_tabs(entries, false, cx);
                                            return;
                                        }
                                        if whole {
                                            window.remove_window();
                                            return;
                                        }
                                        if this.read_disk_version(cx) && !reload {
                                            this.close_tab(cx);
                                        }
                                    },
                                )),
                            )
                            .child(
                                button("取消")
                                    .debug_selector(|| "confirm-cancel".to_string())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.prompt = None;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }
    pub(super) fn save_all(&mut self, cx: &mut Context<Self>) {
        if !self.unsaved() && !self.changed_input(cx) && self.editing.is_none() {
            self.status = self
                .ws
                .check_clean_tabs()
                .map(|_| "所有文档均已保存".to_string())
                .unwrap_or_else(|e| e);
            cx.notify();
            return;
        }
        self.save_tabs(true, cx)
    }
    pub(super) fn save_tabs(&mut self, all: bool, cx: &mut Context<Self>) {
        let indices: Vec<_> = (0..self.ws.tabs.len())
            .filter(|&i| all || i == self.ws.active)
            .collect();
        self.save_selected_tabs(&indices, cx);
    }
    fn save_selected_tabs(&mut self, indices: &[usize], cx: &mut Context<Self>) -> bool {
        if self
            .editing
            .as_ref()
            .is_some_and(|(key, old)| !editable(key, old))
        {
            self.status = "请先完成或取消当前操作".into();
            cx.notify();
            return false;
        }
        if !self.park_attribute(cx) {
            return false;
        }
        let active = self.ws.active;
        let mut pending = Vec::new();
        let result = (|| -> Result<usize, String> {
            for &i in indices {
                let doc = &self.ws.tabs[i];
                let entry = doc.entry;
                if !doc.dirty && !self.drafts.contains_key(&entry) {
                    continue;
                }
                self.ws.check_disk(i)?;
                let mut draft = self.drafts.get(&entry).cloned().unwrap_or(Draft {
                    revision: doc.edit_revision,
                    ..Default::default()
                });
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
            let indices = pending.iter().map(|(i, _, _)| *i).collect::<Vec<_>>();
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
            self.ws.flush_tabs(&indices)?;
            Ok(count)
        })();
        self.ws.active = active;
        self.restore_attribute(cx);
        let saved = result.is_ok();
        self.status = match result {
            Ok(n) => format!("已保存 {n} 个文档"),
            Err(e) => format!("{e} · 未保存草稿已保留"),
        };
        saved
    }
}

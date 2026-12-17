use super::*;
use gpui::{MouseDownEvent, Pixels, Point};

use super::resource_preview::Sample;
struct ImageHint {
    visual: Entity<Sample>,
    watching: bool,
    label: String,
    owner: gpui::WeakEntity<Editor>,
}
#[cfg(test)]
thread_local! {
    static PREVIEW_PAINTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}
#[cfg(test)]
pub(super) fn take_preview_paints() -> Vec<String> {
    PREVIEW_PAINTS.with(|log| log.take())
}
impl Render for ImageHint {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let large = window.modifiers().shift;
        // Tooltips are outside the focused element's dispatch path. Poll only while
        // a card is mounted, without continuously redrawing the underlying editor.
        if !self.watching {
            self.watching = true;
            cx.spawn_in(window, async move |this, cx| {
                let mut was_large = large;
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(40))
                        .await;
                    if this
                        .update_in(cx, |_, window, cx| {
                            let now = window.modifiers().shift;
                            if now != was_large {
                                was_large = now;
                                cx.notify();
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        if self
            .owner
            .upgrade()
            .is_none_or(|v| v.read(cx).popup.is_some())
        {
            return div();
        }
        let preview = div()
            .relative()
            .w_full()
            .h(px(if large { 288. } else { 144. }))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x252525))
            .overflow_hidden()
            .child(self.visual.clone());
        #[cfg(test)]
        let preview = {
            assert!(!self.label.contains("ui://"));
            let name = self.label.rsplit('/').next().unwrap_or_default().to_owned();
            preview.debug_selector(|| format!("preview-{name}")).child(
                gpui::canvas(
                    |_, _, _| (),
                    move |_, _, _, _| {
                        PREVIEW_PAINTS.with(|log| log.borrow_mut().push(name));
                    },
                )
                .absolute()
                .inset_0(),
            )
        };
        div()
            .w(px(if large { 448. } else { 232. }))
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .rounded_sm()
            .shadow_md()
            .bg(rgb(0x303030))
            .border_1()
            .border_color(rgb(0x686868))
            .text_size(px(12.))
            .text_color(rgb(0xf5f5f5))
            .child(preview)
            .child(div().truncate().child(self.label.clone()))
            .child(div().text_color(rgb(0xb6bdc7)).child(if large {
                "松开 Shift 恢复"
            } else {
                "按住 Shift 放大"
            }))
    }
}
pub(super) fn resource_hint(
    view: Stateful<Div>,
    index: usize,
    cx: &mut Context<Editor>,
) -> Stateful<Div> {
    let owner = cx.weak_entity();
    view.tooltip(move |_, cx| {
        let current = owner
            .upgrade()
            .filter(|v| v.read(cx).popup.is_none() && v.read(cx).ws.entries.get(index).is_some());
        if let Some(editor) = current {
            let label = editor.read(cx).ws.entries[index].path.clone();
            let visual = cx.new(|cx| Sample::from_editor(&editor, index, cx));
            cx.new(|_| ImageHint {
                watching: false,
                visual,
                label,
                owner: owner.clone(),
            })
            .into()
        } else {
            cx.new(|_| Hint(String::new())).into()
        }
    })
}
struct Hint(String);
#[cfg(test)]
thread_local! {
    static TEXT_PAINTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
pub(super) fn text_paints() -> usize {
    TEXT_PAINTS.with(|count| count.get())
}
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let label = div().debug_selector(|| self.0.clone());
        #[cfg(test)]
        let label = label.when(self.0 == "文本", |d| {
            d.child(
                gpui::canvas(
                    |_, _, _| (),
                    |_, _, _, _| {
                        TEXT_PAINTS.with(|n| n.set(n.get() + 1));
                    },
                )
                .absolute()
                .inset_0(),
            )
        });
        label
            .bg(rgb(0x303030))
            .border_1()
            .border_color(rgb(0x686868))
            .rounded_sm()
            .shadow_md()
            .px_2()
            .py_1()
            .text_size(px(12.))
            .text_color(rgb(0xf5f5f5))
            .child(self.0.clone())
    }
}
pub(super) fn hint(view: Stateful<Div>, label: String) -> Stateful<Div> {
    view.tooltip(move |_, cx| cx.new(|_| Hint(label.clone())).into())
}
pub(super) fn rail(view: Stateful<Div>, key: &'static str) -> Stateful<Div> {
    let label = match key {
        "n33" => "左对齐",
        "n34" => "左右居中对齐",
        "n35" => "右对齐",
        "n36" => "上对齐",
        "n37" => "上下居中对齐",
        "n38" => "下对齐",
        "n39" => "相同宽度",
        "n40" => "相同高度",
        "n41" => "均匀行距",
        "n96" => "均匀列距",
        "n97" => "表格排列",
        "text" => "文本",
        "graph" => "图形",
        "list" => "列表",
        "loader" => "装载器",
        "group" => "组合",
        "ungroup" => "取消组合",
        "richtext" => "富文本",
        "inputtext" => "输入文本",
        "loader3D" => "3D内容装载器",
        "hand" => "拖动模式（也可使用鼠标中键拖动）",
        "arrow" => "选择模式",
        _ => return view,
    };
    hint(view.debug_selector(|| format!("rail-{key}")), label.into())
}

#[derive(Clone)]
pub(super) enum Target {
    Folder(String),
    Object(usize),
    Overlap(usize, u64, [f32; 2]),
    Empty,
    Resource(usize),
    Tab(usize),
}
#[derive(Clone)]
pub(super) struct Popup {
    grid_targets: Vec<usize>,
    skin_targets: Vec<usize>,
    position: Point<Pixels>,
    target: Target,
}
impl Editor {
    pub(super) fn show_context(
        &mut self,
        target: Target,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        if !self.leave(cx) {
            return;
        }
        let grid_targets = self.grid_targets(&target);
        let skin_targets = self.skin_targets(&target);
        if let Target::Resource(i) = target {
            self.project_tools.selected = Some(i);
            if let Some(split) = &mut self.ws.split_library {
                if split.files.contains(&i) {
                    // These actions target a single file, never a previously marked range.
                    split.select_all(false);
                    split.select_file(i, true, false);
                }
            }
        }
        match target {
            Target::Empty => self.ws.clear_selection(),
            Target::Object(i) if !self.ws.doc().is_some_and(|d| d.selected(i)) => {
                self.ws.select_only(i)
            }
            _ => {}
        }
        self.docks.menu = None;
        self.popup = Some(Popup {
            grid_targets,
            skin_targets,
            position: event.position,
            target,
        });
        window.focus(&self.popup_focus);
        cx.notify();
    }
    pub(super) fn replace_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.replace_query.read(cx).content.trim().to_lowercase();
        let current = self.instance_source();
        let owner = self.ws.doc().map(|d| d.entry);
        let mut list = div()
            .id("replace-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        let mut count = 0;
        for (i, e) in self
            .ws
            .entries
            .iter()
            .enumerate()
            .filter(|(i, e)| e.component && Some(*i) != owner && Some(*i) != current)
        {
            let url = self.ws.resource_url(e);
            if !e.path.to_lowercase().contains(&query) && !url.to_lowercase().contains(&query) {
                continue;
            }
            count += 1;
            list = list.child(
                div()
                    .id(("replace-choice", i))
                    .debug_selector(|| format!("replace-{}", url.trim_start_matches("ui://")))
                    .px_2()
                    .py_1()
                    .cursor_pointer()
                    .hover(|b| b.bg(rgb(0x264562)))
                    .child(e.path.clone())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.status = match this.ws.replace_instance(i) {
                            Ok(()) => format!("已替换为 {}", this.ws.entries[i].path),
                            Err(e) => e,
                        };
                        this.close_replace(window, cx);
                    })),
            );
        }
        if count == 0 {
            list = list.child(div().p_2().child("没有匹配的组件"));
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::rgba(0x00000070))
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_replace(window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .w(px(446.))
                    .max_w_full()
                    .h(px(354.))
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(workbench::PANEL))
                    .text_sm()
                    .text_color(rgb(workbench::INK))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child("替换元件")
                            .child(
                                div()
                                    .id("replace-cancel")
                                    .debug_selector(|| "replace-cancel".to_owned())
                                    .cursor_pointer()
                                    .px_2()
                                    .hover(|b| b.bg(rgb(0x264562)))
                                    .child("取消")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.close_replace(window, cx)
                                    })),
                            ),
                    )
                    .child(div().text_xs().truncate().child(format!(
                            "当前：{} · 点击下方组件替换",
                            current
                                .map(|i| self.ws.entries[i].path.as_str())
                                .unwrap_or("未知组件")
                        )))
                    .child(self.replace_query.clone())
                    .child(list),
            )
    }
    fn close_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.replacing = false;
        window.focus(&self.canvas_focus);
        cx.notify();
    }
    fn choose_context(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(popup) = self.popup.take() else {
            return;
        };
        window.focus(&self.canvas_focus);
        cx.notify();
        if key == "batch-grid" {
            self.begin_grids(popup.grid_targets, window, cx);
            return;
        }
        if key == "batch-skin" {
            self.begin_skin(popup.skin_targets, window, cx);
            return;
        }
        if let Target::Tab(i) = popup.target {
            if i >= self.ws.tabs.len() {
                return;
            }
            if key == "close" {
                let entry = self.ws.tabs[i].entry;
                self.open_tab(entry, cx);
                if self.ws.active == i {
                    self.close_tab(cx);
                }
                return;
            }
            let indices: Vec<_> = (0..self.ws.tabs.len())
                .filter(|&j| match key {
                    "close-right" => j > i,
                    "close-others" => j != i,
                    "close-all" => true,
                    _ => false,
                })
                .collect();
            if indices.iter().any(|&j| self.dirty_tab(j, cx)) {
                self.status = "有未保存的文档，请先保存或单独关闭；未关闭任何文档".into();
                return;
            }
            let keep = self.ws.tabs[i].entry;
            for j in indices.into_iter().rev() {
                self.ws.active = j;
                self.ws.close();
            }
            if let Some(j) = self.ws.tabs.iter().position(|d| d.entry == keep) {
                self.ws.active = j;
            }
            self.follow_active_resource(cx);
            self.restore_attribute(cx);
            return;
        }
        if matches!(key, "new-folder" | "new-component") {
            if self.ws.project.branch.is_some() {
                return;
            }
            let (dir, folder) = match &popup.target {
                Target::Folder(path) => {
                    let (dir, folder) = path.split_once('/').unwrap_or((path, ""));
                    (
                        dir.to_owned(),
                        if folder.is_empty() {
                            "/".into()
                        } else {
                            format!("/{folder}/")
                        },
                    )
                }
                Target::Resource(i) => {
                    let Some(e) = self.ws.entries.get(*i) else {
                        return;
                    };
                    let pkg = &self.ws.project.packages[e.package].info;
                    (pkg.dir.clone(), pkg.resources[e.resource].path.clone())
                }
                _ => return,
            };
            self.zen = false;
            if key == "new-folder" {
                self.edit_attribute("新建目录", &folder, window, cx)
            } else {
                self.edit_attribute("新建组件", "", window, cx)
            }
            self.status = format!("创建位置：{dir}{folder}");
            self.project_tools.create_at = Some((dir, folder));
            return;
        }
        if let Target::Folder(path) = popup.target {
            if key == "target-package" && !path.contains('/') {
                self.status = format!("目标包：{path}");
                self.project_tools.package = Some(path);
            }
            return;
        }
        if let Target::Resource(i) = popup.target {
            if self.ws.entries.get(i).is_none() {
                return;
            }
            self.project_tools.selected = Some(i);
            match key {
                "open" => self.open_tab(i, cx),
                "url" => {
                    let url = self.ws.resource_url(&self.ws.entries[i]);
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(url.clone()));
                    self.status = format!("已复制 {url}");
                }
                "rename" => self.project_action("重命名资源", window, cx),
                "export" => self.project_action("导出标记", window, cx),
                "duplicate" => self.project_action("复制资源", window, cx),
                "move" => self.project_action("移动资源", window, cx),
                "cross" => self.project_action("跨包移动", window, cx),
                "grid" => self.project_action("图片缩放", window, cx),
                _ => return,
            }
            return;
        }
        self.canvas_command(key, window, cx);
    }
    fn canvas_commands(&self) -> Vec<(&'static str, &'static str, &'static str, bool)> {
        let selected = self.ws.doc().is_some_and(|d| !d.selection().is_empty());
        let selection = self.ws.doc().map(|d| d.selection()).unwrap_or_default();
        let count = selection.len();
        let write = self.ws.writable() && self.ws.doc().is_some_and(|doc| doc.pending.is_empty());
        let edit = selected && self.ws.can_edit_structure();
        let copy = selected && self.ws.can_copy_selection();
        let group = self.ws.doc().is_some_and(|doc| doc.group_selected());
        let remove = edit && self.ws.doc().is_some_and(|d| d.can_remove_selection());
        let current = self.ws.doc().filter(|_| count == 1);
        let order = current.map(|d| d.layer_rows("")).unwrap_or_default();
        let position = current.and_then(|d| order.iter().position(|&(_, row)| row == d.node));
        let movable = edit && current.is_some_and(|d| self.ws.layer_movable(d.node));
        let up = movable && position.is_some_and(|i| i + 1 < order.len());
        let down = movable && position.is_some_and(|i| i > 0);
        let lock = self.ws.selection_flag("locked");
        let show = self.ws.selection_flag("visible");
        vec![
            ("center", "在画布中居中", "F", selected),
            ("presets", "样式预设库", "Shift+P", self.ws.doc().is_some()),
            ("scan", "组件配色…", "Shift+C", self.ws.doc().is_some()),
            (
                "brush",
                if self.preview.stage.brush.is_some() {
                    "退出格式刷"
                } else {
                    "格式刷"
                },
                "Shift+B",
                self.preview.stage.brush.is_some()
                    || write && current.and_then(|d| d.pick_style()).is_some(),
            ),
            (
                "rename-batch",
                "批量重命名…",
                "Shift+F2",
                write && count >= 2,
            ),
            (
                "matrix",
                "矩阵排列…",
                "Shift+M",
                write
                    && count >= 2
                    && self
                        .ws
                        .layout_available(&self.preview.stage.hits, crate::workspace::Layout::Grid),
            ),
            (
                "gap",
                "精确间距…",
                "Shift+G",
                write
                    && count >= 2
                    && self.ws.layout_available(
                        &self.preview.stage.hits,
                        crate::workspace::Layout::Gap(0, 0),
                    ),
            ),
            (
                "isolate",
                if self.ws.doc().is_some_and(|d| d.isolated()) {
                    "退出隔离"
                } else {
                    "隔离选区"
                },
                "I",
                selected || self.ws.doc().is_some_and(|d| d.isolated()),
            ),
            (
                "isolate-mode",
                if self.ws.doc().is_some_and(|d| d.isolation_hidden()) {
                    "淡化其他对象"
                } else {
                    "仅显示隔离对象"
                },
                "Shift+I",
                selected || self.ws.doc().is_some_and(|d| d.isolated()),
            ),
            ("cut", "剪切", "Ctrl+X", remove && copy),
            ("copy", "复制", "Ctrl+C", copy),
            ("paste", "粘贴", "Ctrl+V", write && self.ws.has_clipboard()),
            (
                "paste-in-place",
                "原位粘贴",
                "Ctrl+Shift+V",
                write && self.ws.has_clipboard(),
            ),
            ("duplicate", "复制副本", "Ctrl+D", write && copy),
            (
                "array",
                "阵列复制…",
                "Shift+D",
                write && copy && self.ws.doc().is_some_and(|d| d.opened_group().is_none()),
            ),
            ("delete", "删除", "Del", remove),
            ("all", "全选", "Ctrl+A", true),
            ("clear", "取消全选", "", selected && count > 0),
            (
                "lock",
                if lock == Some(false) {
                    "解锁"
                } else {
                    "锁定"
                },
                "",
                lock.is_some(),
            ),
            (
                "hide",
                if show == Some(true) {
                    "显示"
                } else {
                    "隐藏"
                },
                "",
                show.is_some(),
            ),
            ("top", "移至顶层", "", up),
            ("up", "上移一层", "", up),
            ("down", "下移一层", "", down),
            ("bottom", "移至底层", "", down),
            (
                "exchange",
                "交换位置",
                "",
                selected && count == 2 && self.ws.can_exchange_positions(),
            ),
            (
                "replace",
                "替换元件",
                "",
                selected && self.ws.can_replace_instance(),
            ),
            (
                "extract",
                "转换为组件",
                "",
                selected && edit && self.ws.can_extract_component(),
            ),
            (
                "enter",
                "进入组件",
                "",
                current.is_some_and(|d| self.ws.component_entry(d.node).is_ok()),
            ),
            (
                "reveal",
                "在库中显示",
                "",
                selected && count == 1 && self.instance_source().is_some(),
            ),
            ("group", "组合", "Ctrl+G", edit && count > 1),
            ("ungroup", "取消组合", "Ctrl+Shift+G", edit && group),
        ]
    }
    pub(super) fn canvas_command(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self
            .canvas_commands()
            .iter()
            .any(|row| row.0 == key && row.3)
        {
            return;
        }
        cx.notify();
        let result = match key {
            "scan" => {
                self.toggle_scan(window, cx);
                return;
            }
            "presets" => {
                self.toggle_presets(window, cx);
                return;
            }
            "brush" => {
                self.toggle_brush(window, cx);
                return;
            }
            "rename-batch" => {
                self.start_batch_rename(window, cx);
                return;
            }
            "matrix" | "array" => {
                self.start_matrix(key == "array", window, cx);
                return;
            }
            "gap" => {
                self.start_gap(window, cx);
                return;
            }
            "isolate" | "isolate-mode" => {
                self.isolate_selection(key == "isolate-mode", window, cx);
                return;
            }
            "center" => {
                self.center_selection(window, cx);
                return;
            }
            "duplicate" => self.ws.duplicate_selection().map(|_| "已复制副本"),
            "lock" => self.ws.toggle_selection_flag("locked").map(|on| {
                if on {
                    "已锁定"
                } else {
                    "已解锁"
                }
            }),
            "hide" => self.ws.toggle_selection_flag("visible").map(|on| {
                if on {
                    "已显示"
                } else {
                    "已隐藏"
                }
            }),
            "enter" => {
                if let Some(row) = self.ws.doc().map(|d| d.node) {
                    self.enter_component(row, window, cx);
                }
                return;
            }
            "reveal" => {
                if let Some(idx) = self.instance_source() {
                    self.reveal_resource(idx, cx);
                }
                return;
            }
            "replace" => {
                if self.ws.can_replace_instance() {
                    self.replace_query
                        .update(cx, |field, cx| field.set(String::new(), cx));
                    self.replacing = true;
                    window.focus(&self.replace_query.focus_handle(cx));
                }
                return;
            }
            "extract" => {
                self.start_extract(window, cx);
                return;
            }
            "exchange" => self.ws.exchange_positions().map(|_| "已交换位置"),
            "cut" => self.ws.cut_selection().map(|_| "已剪切选区"),
            "clear" => {
                self.ws.clear_selection();
                Ok("已取消全选")
            }
            "top" | "bottom" => self.ws.move_layer(key == "top", true).map(|_| "已调整层级"),
            "copy" => self.ws.copy_selection().map(|_| "已复制选区"),
            "paste" => self.ws.paste().map(|_| "已粘贴"),
            "paste-in-place" => self.ws.paste_in_place().map(|_| "已原位粘贴"),
            "delete" => self.ws.remove_selected().map(|_| "已删除选区"),
            "group" => self.ws.group_selection().map(|_| "已成组"),
            "ungroup" => self.ws.ungroup().map(|_| "已解组"),
            "up" | "down" => self.ws.layer(key == "up").map(|_| "已调整层级"),
            "all" => {
                self.ws.marquee(
                    &self.preview.stage.hits,
                    [f32::MIN; 2],
                    [f32::MAX; 2],
                    false,
                );
                Ok("已全选画布可见对象")
            }
            _ => return,
        };
        self.status = result.map(String::from).unwrap_or_else(|e| e);
    }
    pub(super) fn context_popup(
        &self,
        popup: Popup,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut rows = Vec::new();
        match popup.target {
            Target::Tab(i) => {
                let n = self.ws.tabs.len();
                rows.extend([
                    ("close", "关闭", "", true),
                    ("close-others", "关闭其他文档", "", n > 1),
                    ("close-right", "关闭右侧文档", "", i + 1 < n),
                    ("close-all", "关闭所有文档", "", true),
                ]);
            }
            Target::Folder(_) | Target::Resource(_) => {
                let write = self.ws.project.branch.is_none();
                if !popup.grid_targets.is_empty() {
                    rows.push(("batch-grid", "批量九宫格…", "", write));
                }
                if !popup.skin_targets.is_empty() {
                    rows.push(("batch-skin", "批量换肤…", "", self.ws.buffered));
                }
                if let Target::Resource(i) = popup.target {
                    if self.ws.entries[i].component {
                        rows.push(("open", "打开", "", true));
                    }
                    if self.resource_kind(i) == "image" {
                        rows.push(("grid", "图片缩放...", "", write));
                    }
                    rows.push(("rename", "重命名", "", write));
                }
                rows.extend([
                    ("new-component", "新建组件", "", write),
                    ("new-folder", "新建文件夹", "", write),
                ]);
                match popup.target {
                    Target::Folder(ref path) if !path.contains('/') => {
                        rows.push(("target-package", "设为目标包", "", true))
                    }
                    Target::Resource(_) => rows.extend([
                        ("duplicate", "直接复制...", "", write),
                        ("move", "移动至...", "", write),
                        ("cross", "跨包移动...", "", write),
                        ("url", "复制URL", "", true),
                        ("export", "导出标记...", "", write),
                    ]),
                    _ => {}
                }
            }
            Target::Overlap(..) => {}
            Target::Object(_) | Target::Empty => rows.extend(self.canvas_commands()),
        }
        let size = window.viewport_size();
        let candidates = if let Target::Overlap(entry, rev, local) = popup.target {
            self.ws
                .doc()
                .filter(|d| d.entry == entry && d.revision == rev)
                .map(|d| d.hit_rows(&self.preview.stage.hits, local))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let height = (rows.len() + candidates.len()) as f32 * 26. + 10.;
        let left = f32::from(popup.position.x).min((f32::from(size.width) - 204.).max(0.));
        let top = f32::from(popup.position.y).min((f32::from(size.height) - height).max(0.));
        let mut menu = div()
            .id("pointer-menu")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(204.))
            .max_h(size.height)
            .overflow_y_scroll()
            .occlude()
            .bg(rgb(0x383838))
            .border_1()
            .border_color(rgb(0x232323))
            .shadow_lg()
            .rounded_sm()
            .p(px(4.))
            .track_focus(&self.popup_focus)
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    this.popup = None;
                    w.focus(&this.canvas_focus);
                    cx.notify();
                }
                cx.stop_propagation();
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.popup = None;
                cx.notify();
            }));
        if let Some(doc) = self.ws.doc() {
            for (rank, row) in candidates.into_iter().enumerate() {
                let node = &doc.elements[row];
                let name = if node.name.is_empty() {
                    &node.id
                } else {
                    &node.name
                };
                let label = format!("{} · {}", name, node.kind);
                menu = menu.child(
                    div()
                        .id(("overlap", row))
                        .debug_selector(move || format!("overlap-{row}"))
                        .h(px(26.))
                        .flex_none()
                        .px_2()
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .text_size(px(13.))
                        .text_color(rgb(if doc.selected(row) {
                            0x79e4ff
                        } else {
                            0xeeeeee
                        }))
                        .hover(|d| d.bg(rgb(0x356791)))
                        .child(div().min_w_0().flex_1().truncate().child(label))
                        .child(div().text_xs().child(format!("#{}", rank + 1)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            let Some(Popup {
                                target: Target::Overlap(entry, rev, local),
                                ..
                            }) = this.popup.take()
                            else {
                                return;
                            };
                            if this.ws.doc().is_some_and(|d| {
                                d.entry == entry
                                    && d.revision == rev
                                    && d.hit_rows(&this.preview.stage.hits, local).contains(&row)
                            }) {
                                this.pick_overlap(row, w, cx);
                            } else {
                                w.focus(&this.canvas_focus);
                                cx.notify();
                            }
                        })),
                );
            }
        }
        for (key, name, shortcut, enabled) in rows {
            let item = div()
                .id(key)
                .debug_selector(|| format!("context-{key}"))
                .h(px(26.))
                .px_2()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(13.))
                .text_color(rgb(if enabled { 0xeeeeee } else { 0x929292 }))
                .child(name)
                .child(div().text_size(px(12.)).child(shortcut));
            menu = menu.child(item.when(enabled, |d| {
                d.cursor_pointer().hover(|s| s.bg(rgb(0x356791))).on_click(
                    cx.listener(move |this, _, window, cx| this.choose_context(key, window, cx)),
                )
            }));
        }
        gpui::deferred(menu).with_priority(5)
    }
}

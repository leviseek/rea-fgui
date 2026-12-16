use super::*;
use gpui::{MouseDownEvent, Pixels, Point};

struct ImageHint {
    path: std::path::PathBuf,
    label: String,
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
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui::StyledImage as _;
        let preview = div()
            .relative()
            .w_full()
            .h(px(144.))
            .bg(rgb(0x252525))
            .overflow_hidden()
            .child(
                gpui::img(self.path.clone())
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain)
                    .with_fallback(|| div().text_xs().child("无预览").into_any_element()),
            );
        #[cfg(test)]
        let preview = {
            let name = self
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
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
            .w(px(232.))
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
            .child(self.label.clone())
    }
}
pub(super) fn resource_hint(
    view: Stateful<Div>,
    label: String,
    image: Option<std::path::PathBuf>,
) -> Stateful<Div> {
    // Defer loading until GPUI opens the tooltip; reuse the thumbnail image cache.
    match image {
        Some(path) => view.tooltip(move |_, cx| {
            cx.new(|_| ImageHint {
                path: path.clone(),
                label: label.clone(),
            })
            .into()
        }),
        None => hint(view, label),
    }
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
    Empty,
    Resource(usize),
    Tab(usize),
}
#[derive(Clone)]
pub(super) struct Popup {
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
        let result = match key {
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
                    Target::Folder(path) if !path.contains('/') => {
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
            target => {
                let selected = matches!(target, Target::Object(_));
                let selection = self.ws.doc().map(|d| d.selection()).unwrap_or_default();
                let count = selection.len();
                let total = self
                    .ws
                    .doc()
                    .map_or(0, |d| d.elements.iter().filter(|e| e.depth == 1).count());
                let write =
                    self.ws.writable() && self.ws.doc().is_some_and(|doc| doc.pending.is_empty());
                let edit = selected && self.ws.can_edit_structure();
                let copy = selected && self.ws.can_copy_selection();
                let group = self.ws.doc().is_some_and(|doc| doc.group_selected());
                let remove = edit && self.ws.doc().is_some_and(|d| d.can_remove_selection());
                let up = edit && count == 1 && selection[0] + 1 < total;
                let down = edit && count == 1 && selection[0] > 0;
                rows.extend([
                    ("cut", "剪切", "", remove && copy),
                    ("copy", "复制", "Ctrl+C", copy),
                    ("paste", "粘贴", "Ctrl+V", write && self.ws.has_clipboard()),
                    ("delete", "删除", "Del", remove),
                    ("all", "全选", "Ctrl+A", true),
                    ("clear", "取消全选", "", selected && count > 0),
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
                        "reveal",
                        "在库中显示",
                        "",
                        selected && count == 1 && self.instance_source().is_some(),
                    ),
                    ("group", "组合", "Ctrl+G", edit && count > 1),
                    ("ungroup", "取消组合", "Ctrl+Shift+G", edit && group),
                ]);
            }
        }
        let size = window.viewport_size();
        let height = rows.len() as f32 * 26. + 10.;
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

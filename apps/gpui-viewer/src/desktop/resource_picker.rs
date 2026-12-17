//! Search and preview without changing the library selection or document history.
use super::*;
use resource_preview::Sample;
use workbench::{ACCENT, BASE, INK, MUTED, PANEL, RAISED, SELECTED};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    Icon,
    Template,
    ItemIcon,
    SelectedIcon,
    Loader,
    Skeleton,
    Replace,
}
impl Field {
    fn key(self) -> &'static str {
        match self {
            Self::Icon => "buttonIcon",
            Self::Template => "defaultItem",
            Self::ItemIcon => "itemIcon",
            Self::SelectedIcon => "selectedIcon",
            Self::Loader => "loaderSource",
            Self::Skeleton => "skeletonSource",
            Self::Replace => "replace",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Icon => "按钮图标",
            Self::Template => "默认模板",
            Self::ItemIcon => "条目图标",
            Self::SelectedIcon => "选中图标",
            Self::Loader => "图片来源",
            Self::Skeleton => "骨骼来源",
            Self::Replace => "替换元件",
        }
    }
    fn accepts(self, editor: &Editor, index: usize) -> bool {
        match self {
            Self::Icon | Self::ItemIcon | Self::SelectedIcon | Self::Loader => {
                editor.resource_kind(index) == "image"
            }
            Self::Skeleton => matches!(editor.resource_kind(index), "spine" | "dragonbones"),
            Self::Template | Self::Replace => {
                editor.ws.entries[index].component
                    && !editor.ws.doc().is_some_and(|d| d.entry == index)
            }
        }
    }
}
struct Candidate {
    index: usize,
    url: String,
    search: String,
}
pub(super) struct Picker {
    field: Field,
    target: (usize, String, u64),
    current: String,
    pub(super) query: Entity<TextInput>,
    filter: String,
    choices: Vec<Candidate>,
    rows: Vec<usize>,
    active: usize,
    preview: Option<(usize, Entity<Sample>)>,
    scroll: gpui::UniformListScrollHandle,
    error: String,
}
impl Picker {
    fn filter(&mut self, ws: &Workspace, cx: &mut Context<Editor>) {
        let words = self.filter.split_whitespace().collect::<Vec<_>>();
        self.rows = self
            .choices
            .iter()
            .enumerate()
            .filter(|(_, c)| words.iter().all(|w| c.search.contains(w)))
            .map(|(i, _)| i)
            .collect();
        let row = self
            .rows
            .iter()
            .position(|&i| self.choices[i].url == self.current)
            .unwrap_or(0);
        self.highlight(row, true, ws, cx);
    }
    fn highlight(&mut self, row: usize, scroll: bool, ws: &Workspace, cx: &mut Context<Editor>) {
        self.active = row;
        self.error.clear();
        let index = self.rows.get(row).map(|&i| self.choices[i].index);
        if index != self.preview.as_ref().map(|p| p.0) {
            self.preview = index.map(|i| (i, cx.new(|cx| Sample::from_workspace(ws, i, cx))));
        }
        if scroll && index.is_some() {
            self.scroll
                .scroll_to_item(row, gpui::ScrollStrategy::Center);
        }
        cx.notify();
    }
}
impl Editor {
    pub(super) fn resource_field(
        &self,
        field: Field,
        current: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let key = field.key();
        let caption = if current.is_empty() {
            match field {
                Field::Icon => "跟随源组件",
                Field::Template => "选择组件模板",
                Field::Skeleton => "选择骨骼资源",
                _ => "选择图片",
            }
            .to_owned()
        } else {
            self.ws
                .entries
                .iter()
                .enumerate()
                .find(|(i, e)| field.accepts(self, *i) && self.ws.resource_url(e) == current)
                .map(|(_, e)| e.name.clone())
                .unwrap_or_else(|| format!("未找到 · {current}"))
        };
        let current = current.to_owned();
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(div().w(px(87.)).child(field.label()))
            .child(
                div()
                    .id(key)
                    .debug_selector(move || format!("instance-{key}-0"))
                    .flex_1()
                    .min_w_0()
                    .h(px(23.))
                    .px_1()
                    .flex()
                    .items_center()
                    .bg(rgb(0x414141))
                    .hover(|d| d.bg(rgb(0x37556d)))
                    .cursor_pointer()
                    .child(div().min_w_0().flex_1().truncate().child(caption))
                    .child("…")
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.open_resources(field, current.clone(), w, cx)
                    })),
            )
    }
    pub(super) fn open_resources(
        &mut self,
        field: Field,
        current: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.leave(cx) {
            return;
        }
        self.docks.menu = None;
        self.page_menu = None;
        let Some(doc) = self.ws.doc() else {
            return;
        };
        let target = (doc.entry, doc.elements[doc.node].id.clone(), doc.revision);
        let choices = self
            .ws
            .entries
            .iter()
            .enumerate()
            .filter(|(i, _)| field.accepts(self, *i))
            .map(|(index, e)| {
                let url = self.ws.resource_url(e);
                let search = format!("{} {url}", e.path).to_lowercase();
                Candidate { index, url, search }
            })
            .filter(|c| field != Field::Replace || c.url != current)
            .collect();
        let query = cx.new(|cx| TextInput::new("搜索包名、路径、资源 ID 或 URL，空格分词", cx));
        cx.observe(&query, |s, q, cx| {
            if let Some(p) = s.resource_picker.as_mut().filter(|p| p.query == q) {
                let filter = q.read(cx).content.trim().to_lowercase();
                if p.filter != filter {
                    p.filter = filter;
                    p.filter(&s.ws, cx);
                }
            }
        })
        .detach();
        w.focus(&query.focus_handle(cx));
        let mut picker = Picker {
            field,
            target,
            current,
            choices,
            query,
            filter: String::new(),
            rows: vec![],
            active: 0,
            preview: None,
            scroll: Default::default(),
            error: String::new(),
        };
        picker.filter(&self.ws, cx);
        self.resource_picker = Some(picker);
    }
    fn close_resources(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.resource_picker = None;
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn choose_resource(&mut self, url: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &mut self.resource_picker else {
            return;
        };
        if !self.ws.doc().is_some_and(|d| {
            d.entry == p.target.0
                && d.revision == p.target.2
                && d.elements.get(d.node).is_some_and(|e| e.id == p.target.1)
        }) {
            self.status = "选中对象已改变，请重新选择资源".into();
        } else if url != p.current {
            // Resolve by URL in the workspace; a filtered row is never a resource identity.
            let result = match p.field {
                Field::Icon => self.ws.change_button_override("icon", url),
                Field::Template => self.ws.list_edit("defaultItem", url),
                Field::ItemIcon => self.ws.list_edit("icon", url),
                Field::SelectedIcon => self.ws.list_edit("selectedIcon", url),
                Field::Loader | Field::Skeleton => self.ws.loader_option("url", url),
                Field::Replace => {
                    let mut matches = self
                        .ws
                        .entries
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| e.component && self.ws.resource_url(e) == url);
                    let index = match (matches.next(), matches.next()) {
                        (Some((i, _)), None) => Some(i),
                        _ => None,
                    };
                    self.status = match index {
                        Some(i) => self
                            .ws
                            .replace_instance(i)
                            .map(|_| format!("已替换为 {}", self.ws.entries[i].path))
                            .unwrap_or_else(|e| e),
                        None => "目标组件缺失或不唯一".into(),
                    };
                    Ok(())
                }
            };
            if let Err(e) = result {
                p.error = e;
                cx.notify();
                return;
            }
        }
        self.close_resources(w, cx);
    }
    fn resource_key(&mut self, event: &gpui::KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.resource_picker.as_mut() else {
            return;
        };
        if p.query.read(cx).composing() {
            return;
        }
        match event.keystroke.key.as_str() {
            "escape" => self.close_resources(w, cx),
            "enter" => {
                if let Some(&i) = p.rows.get(p.active) {
                    let url = p.choices[i].url.clone();
                    self.choose_resource(&url, w, cx);
                }
            }
            "up" | "down" => {
                let row = if event.keystroke.key == "up" {
                    p.active.saturating_sub(1)
                } else {
                    (p.active + 1).min(p.rows.len().saturating_sub(1))
                };
                p.highlight(row, true, &self.ws, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}
impl Picker {
    fn row(&self, row: usize, ws: &Workspace, cx: &mut Context<Editor>) -> Stateful<Div> {
        use gpui::StyledImage as _;
        let choice = &self.choices[self.rows[row]];
        let e = &ws.entries[choice.index];
        let url = choice.url.clone();
        let key = self.field.key();
        let number = row + usize::from(self.field == Field::Icon);
        div()
            .id((key, number))
            .debug_selector(|| {
                if self.field == Field::Replace {
                    format!("replace-{}", url.trim_start_matches("ui://"))
                } else {
                    format!("select-{key}-{number}")
                }
            })
            .flex()
            .items_center()
            .gap_2()
            .h(px(48.))
            .px_2()
            .cursor_pointer()
            .border_l_2()
            .border_color(rgb(BASE))
            .when(row == self.active, |d| {
                d.bg(rgb(SELECTED)).border_color(rgb(ACCENT))
            })
            .when(
                matches!(
                    self.field,
                    Field::Icon | Field::ItemIcon | Field::SelectedIcon | Field::Loader
                ),
                |d| {
                    let pkg = &ws.project.packages[e.package];
                    let file = pkg.resource_file(&pkg.info.resources[e.resource]);
                    d.child(
                        gpui::img(file)
                            .size(px(34.))
                            .flex_none()
                            .object_fit(gpui::ObjectFit::Contain),
                    )
                },
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().child(e.name.clone()))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .truncate()
                            .child(e.path.clone()),
                    ),
            )
            .when(url == self.current, |d| {
                d.child(div().text_xs().text_color(rgb(ACCENT)).child("当前"))
            })
            .on_mouse_move(cx.listener(move |s, _, _, cx| {
                if let Some(p) = s
                    .resource_picker
                    .as_mut()
                    .filter(|p| row != p.active && row < p.rows.len())
                {
                    p.highlight(row, false, &s.ws, cx);
                }
            }))
            .on_click(cx.listener(move |s, _, w, cx| s.choose_resource(&url, w, cx)))
    }
    pub(super) fn panel(&self, editor: &Editor, cx: &mut Context<Editor>) -> Div {
        let count = self.rows.len();
        let title = div()
            .flex()
            .items_center()
            .gap_2()
            .child(self.field.label())
            .child(
                div()
                    .flex_1()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child(format!("{count} / {}", self.choices.len())),
            )
            .when(self.field == Field::Icon, |d| {
                d.child(
                    button("跟随源组件")
                        .debug_selector(|| "select-buttonIcon-0".into())
                        .on_click(cx.listener(|s, _, w, cx| s.choose_resource("", w, cx))),
                )
            })
            .when(
                matches!(
                    self.field,
                    Field::ItemIcon | Field::SelectedIcon | Field::Loader | Field::Skeleton
                ) && !self.current.is_empty(),
                |d| {
                    d.child(
                        button("解除绑定")
                            .debug_selector(|| "resource-unbind".into())
                            .on_click(cx.listener(|s, _, w, cx| s.choose_resource("", w, cx))),
                    )
                },
            )
            .when(self.field == Field::Replace, |d| {
                let source = editor
                    .instance_source()
                    .map(|i| editor.ws.entries[i].path.clone())
                    .unwrap_or_else(|| "未知组件".into());
                d.child(
                    div()
                        .max_w(px(350.))
                        .truncate()
                        .text_xs()
                        .child(format!("当前：{source}")),
                )
            })
            .child(
                button("取消")
                    .debug_selector(|| "replace-cancel".into())
                    .on_click(cx.listener(|s, _, w, cx| s.close_resources(w, cx))),
            );
        let search = div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().flex_1().min_w_0().child(self.query.clone()))
            .child(
                button("清空搜索")
                    .debug_selector(|| "resource-clear".into())
                    .on_click(cx.listener(|s, _, w, cx| {
                        if let Some(p) = &s.resource_picker {
                            p.query.update(cx, |q, cx| q.set(String::new(), cx));
                            w.focus(&p.query.focus_handle(cx));
                        }
                    })),
            );
        let mut body = div().flex_1().min_h_0().flex().gap_2();
        if let Some((i, preview)) = &self.preview {
            let entry = &editor.ws.entries[*i];
            let list = uniform_list(
                "resource-results",
                count,
                cx.processor(|s, range: std::ops::Range<usize>, _, cx| {
                    let Some(p) = &s.resource_picker else {
                        return vec![];
                    };
                    range.map(|row| p.row(row, &s.ws, cx)).collect::<Vec<_>>()
                }),
            )
            .track_scroll(self.scroll.clone())
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(rgb(BASE));
            let detail = div()
                .w(gpui::relative(0.4))
                .min_w_0()
                .flex()
                .flex_col()
                .gap_2()
                .bg(rgb(RAISED))
                .p_2()
                .child(
                    div()
                        .debug_selector(|| "resource-preview".into())
                        .flex_1()
                        .min_h_0()
                        .child(preview.clone()),
                )
                .child(div().truncate().child(entry.name.clone()))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child(entry.path.clone()),
                )
                .child(
                    div()
                        .text_xs()
                        .truncate()
                        .child(editor.ws.resource_url(entry)),
                );
            body = body.child(list).child(detail);
        } else {
            body = body
                .debug_selector(|| "resource-empty".into())
                .items_center()
                .justify_center()
                .bg(rgb(BASE))
                .child(if self.choices.is_empty() {
                    "暂无可用资源"
                } else {
                    "没有匹配的资源，请更换关键词或清空搜索"
                });
        }
        let footer = if self.error.is_empty() {
            div()
                .text_xs()
                .text_color(rgb(MUTED))
                .child("悬停或 ↑ ↓ 预览　单击或 Enter 选用　Esc 取消")
        } else {
            div().text_color(rgb(0xffb0a8)).child(self.error.clone())
        };
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::rgba(0x00000070))
            .on_key_down(cx.listener(Editor::resource_key))
            .child(
                div()
                    .w(px(688.))
                    .max_w_full()
                    .h(px(464.))
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(PANEL))
                    .text_sm()
                    .text_color(rgb(INK))
                    .child(title)
                    .child(search)
                    .child(body)
                    .child(footer),
            )
    }
}

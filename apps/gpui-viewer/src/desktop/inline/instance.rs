//! Local component overrides and list templates.
use super::resource_picker::Field;
use super::*;
enum Choice {
    Page(String, Vec<(String, String)>),
    Selection,
}
impl Choice {
    fn key(&self) -> &'static str {
        match self {
            Self::Page(..) => "instancePage",
            Self::Selection => "selectionMode",
        }
    }
}
impl Editor {
    fn choice_row(
        &self,
        choice: Choice,
        index: usize,
        label: String,
        current: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let key = choice.key();
        let open = self.docks.menu == Some(key)
            && (key != "instancePage" || self.page_menu == Some(index));
        let mut options: Vec<(String, String)> = Vec::new();
        match &choice {
            Choice::Page(_, pages) => {
                options.push((String::new(), "跟随源组件".into()));
                for (id, label) in pages {
                    options.push((
                        id.clone(),
                        if label.is_empty() {
                            id.clone()
                        } else {
                            label.clone()
                        },
                    ));
                }
            }
            Choice::Selection => {
                options = [
                    ("single", "单选"),
                    ("multiple", "多选"),
                    ("multipleSingleClick", "点击多选"),
                    ("none", "禁选"),
                ]
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect();
            }
        }
        let caption = options
            .iter()
            .find(|(id, _)| id == current)
            .map(|(_, name)| name.clone())
            .unwrap_or_else(|| "未找到原选项".into());
        let mut button = div()
            .id((key, index))
            .debug_selector(move || format!("instance-{key}-{index}"))
            .relative()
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
            .child("▾")
            .on_click(cx.listener(move |s, _, w, cx| {
                if s.leave(cx) {
                    s.docks.menu = (!open).then_some(key);
                    s.page_menu = (!open).then_some(index);
                    w.focus(&s.canvas_focus);
                    cx.notify();
                }
            }));
        if open {
            let mut list = div()
                .id("instance-choices")
                .absolute()
                .top(px(23.))
                .right_0()
                .w(px(236.))
                .max_h(px(152.))
                .overflow_y_scroll()
                .shadow_md()
                .occlude()
                .bg(rgb(0x35383d))
                .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                    s.docks.menu = None;
                    s.page_menu = None;
                    cx.notify();
                }));
            if options.is_empty() {
                list = list.child("暂无可用资源");
            }
            for (i, (value, name)) in options.into_iter().enumerate() {
                let selected = value == current;
                let controller = if let Choice::Page(n, _) = &choice {
                    Some(n.clone())
                } else {
                    None
                };
                list = list.child(
                    div()
                        .id(("instance-choice", i))
                        .debug_selector(move || format!("select-{key}-{i}"))
                        .h(px(23.))
                        .flex()
                        .items_center()
                        .px_1()
                        .cursor_pointer()
                        .when(selected, |d| d.bg(rgb(0x37556d)))
                        .hover(|d| d.bg(rgb(0x476585)))
                        .child(div().truncate().child(name))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.docks.menu = None;
                            s.page_menu = None;
                            w.focus(&s.canvas_focus);
                            if !selected && s.leave(cx) {
                                let result = if let Some(n) = &controller {
                                    s.ws.set_instance_page(
                                        n,
                                        (!value.is_empty()).then_some(value.as_str()),
                                    )
                                } else {
                                    s.ws.list_edit(key, &value)
                                };
                                s.status = result.err().unwrap_or_default();
                            }
                            cx.notify();
                        })),
                );
            }
            button = button.child(gpui::deferred(list).with_priority(3));
        }
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(div().w(px(87.)).truncate().child(label))
            .child(button)
    }
    pub(in crate::desktop) fn instance_options(&self, cx: &mut Context<Self>) -> Div {
        let mut panel = div().flex().flex_col().gap_1();
        let doc = self.ws.doc().unwrap();
        if !doc.pending.is_empty() {
            return panel.child("请先处理暂存属性");
        }
        if let Some(title) = self.ws.button_override("title") {
            let mut field = div()
                .id("buttonTitle")
                .debug_selector(|| "instance-title".into())
                .flex_1()
                .min_w_0()
                .h(px(23.))
                .flex()
                .items_center()
                .bg(rgb(0x414141));
            if let Some(input) = self.cell_view("buttonTitle", cx) {
                field = field.child(input);
            } else {
                field = field
                    .cursor_text()
                    .px_1()
                    .child(div().truncate().child(if title.is_empty() {
                        "跟随源组件".to_owned()
                    } else {
                        title
                    }))
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|s, _, w, cx| {
                            s.begin_cell("buttonTitle", "buttonTitle", "", w, cx)
                        }),
                    );
            }
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(div().w(px(87.)).child("按钮标题"))
                    .child(field),
            );
        }
        if let Some(icon) = self.ws.button_override("icon") {
            panel = panel.child(self.resource_field(Field::Icon, &icon, cx));
        }
        match self.ws.instance_pages() {
            Ok(defs) => {
                let raw = doc.elements[doc.node]
                    .attrs
                    .get("controller")
                    .map_or("", String::as_str);
                let fields = raw.split(',').collect::<Vec<_>>();
                for (i, (name, pages)) in defs.into_iter().enumerate() {
                    let current = fields
                        .chunks_exact(2)
                        .find(|p| p[0] == name)
                        .map_or("", |p| p[1]);
                    panel = panel.child(self.choice_row(
                        Choice::Page(name.clone(), pages),
                        i,
                        format!("{name} · 初始页"),
                        current,
                        cx,
                    ));
                }
            }
            Err(e) => panel = panel.child(e),
        }
        panel
    }
    pub(in crate::desktop) fn list_options(&self, cx: &mut Context<Self>) -> Div {
        let a = &self.ws.doc().unwrap().list_node().unwrap().attrs;
        let auto = a
            .get("autoItemSize")
            .or_else(|| a.get("autoResizeItem"))
            .is_none_or(|v| !matches!(v.as_str(), "false" | "0"));
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.resource_field(
                Field::Template,
                a.get("defaultItem").map_or("", String::as_str),
                cx,
            ))
            .child(self.choice_row(
                Choice::Selection,
                0,
                "选择模式".into(),
                a.get("selectionMode").map_or("single", String::as_str),
                cx,
            ))
            .child(
                div()
                    .id("auto-item")
                    .debug_selector(|| "list-auto-size".into())
                    .px_1()
                    .py(px(3.))
                    .cursor_pointer()
                    .bg(rgb(if auto { 0x226452 } else { 0x414141 }))
                    .child(if auto {
                        "✓ 自动调整项目尺寸"
                    } else {
                        "□ 自动调整项目尺寸"
                    })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if s.leave(cx) {
                            s.status =
                                s.ws.list_edit("autoItemSize", if auto { "false" } else { "true" })
                                    .err()
                                    .unwrap_or_default();
                            cx.notify();
                        }
                    })),
            )
    }
}

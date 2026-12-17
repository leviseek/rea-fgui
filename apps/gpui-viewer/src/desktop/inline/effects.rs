//! Compact text controls: switches, numeric cells and swatches share document history.
use super::*;
impl Editor {
    fn effect_number(
        &self,
        slot: &'static str,
        key: &'static str,
        default: &'static str,
        label: &'static str,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut row = div().flex().items_center().gap_1().child(label);
        let mut field = div()
            .id(slot)
            .debug_selector(move || format!("prop-{slot}"))
            .flex()
            .items_center()
            .w(px(42.))
            .h(px(20.))
            .bg(rgb(0x414141));
        if let Some(input) = self.cell_view(slot, cx) {
            field = field.child(input);
        } else {
            let raw = self.text_option(key, default);
            let value = raw
                .split(',')
                .nth(usize::from(slot == "shadowY"))
                .unwrap_or("—")
                .to_owned();
            field = field.px_1().child(value).when(enabled, |d| {
                d.cursor_text()
                    .hover(|d| d.bg(rgb(0x37556d)))
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |s, _, w, cx| s.begin_cell(slot, key, default, w, cx)),
                    )
            });
        }
        row = row.child(field);
        row.when(!enabled, |d| d.opacity(0.45))
    }
    fn text_option<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.staged_value(key)
            .or_else(|| {
                let d = self.ws.doc()?;
                d.elements.get(d.node)?.attrs.get(key).map(String::as_str)
            })
            .unwrap_or(default)
    }
    pub(in crate::desktop) fn text_effects(&self, cx: &mut Context<Self>) -> Div {
        let auto = self.text_option("autoSize", "both");
        let single = matches!(self.text_option("singleLine", "false"), "true" | "1");
        let modes = self.image_select(
            div()
                .id("text-fit")
                .relative()
                .flex()
                .items_center()
                .w(px(104.))
                .h(px(22.))
                .px_1()
                .bg(rgb(0x414141)),
            "autoSize",
            auto,
            22,
            cx,
        );
        let mut panel = div()
            .flex()
            .flex_col()
            .gap_1()
            .text_xs()
            .text_color(rgb(0xc7cacc))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child("尺寸")
                    .child(modes)
                    .child(
                        div()
                            .id("singleLine")
                            .debug_selector(|| "prop-singleLine".into())
                            .px_1()
                            .py(px(3.))
                            .bg(rgb(if single { 0x226452 } else { 0x414141 }))
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x37556d)))
                            .child(if single { "单行" } else { "多行" })
                            .on_click(cx.listener(move |s, _, w, cx| {
                                s.set_inline_choice(
                                    "singleLine",
                                    "false",
                                    if single { "false" } else { "true" },
                                    w,
                                    cx,
                                )
                            })),
                    ),
            );
        for (key, label) in [("strokeColor", "描边"), ("shadowColor", "阴影")] {
            let raw = self.text_option(key, "");
            let on = !raw.is_empty();
            let allowed = self.can_inline(key);
            let enabled = allowed && on;
            let button = div()
                .id(key)
                .debug_selector(move || format!("effect-{key}"))
                .flex()
                .items_center()
                .gap_1()
                .w(px(50.))
                .py(px(2.))
                .child(
                    div()
                        .size(px(12.))
                        .border_1()
                        .border_color(rgb(0x929da7))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(on, |d| d.child(div().size(px(7.)).bg(rgb(0x8fbdec)))),
                )
                .child(label)
                .when(!allowed, |d| d.opacity(0.5))
                .when(allowed, |d| {
                    d.cursor_pointer()
                        .hover(|d| d.bg(rgb(0x37556d)))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.set_inline_choice(key, "", if on { "" } else { "#000000" }, w, cx)
                        }))
                });
            let color = pickers::rgba_bytes(raw).unwrap_or([0, 0, 0, 255]);
            let raw = raw.to_string();
            let swatch = div()
                .id(gpui::SharedString::from(format!("swatch-{key}")))
                .debug_selector(move || format!("prop-{key}"))
                .w(px(28.))
                .h(px(17.))
                .border_1()
                .border_color(rgb(0x818995))
                .bg(gpui::rgba(u32::from_be_bytes(color)))
                .when(!enabled, |d| d.opacity(0.4))
                .when(enabled, |d| {
                    d.cursor_pointer()
                        .hover(|d| d.border_color(rgb(0xd4ebff)))
                        .on_click(
                            cx.listener(move |s, _, w, cx| s.inspector_color(key, &raw, w, cx)),
                        )
                });
            let mut row = div()
                .flex()
                .items_center()
                .gap_2()
                .h(px(22.))
                .child(button)
                .child(swatch);
            if key == "strokeColor" {
                row = row.child(self.effect_number(
                    "strokeSize",
                    "strokeSize",
                    "1",
                    "宽度",
                    enabled,
                    cx,
                ));
            } else {
                for (slot, label) in [("shadowX", "X"), ("shadowY", "Y")] {
                    row = row.child(self.effect_number(
                        slot,
                        "shadowOffset",
                        "1,1",
                        label,
                        enabled,
                        cx,
                    ));
                }
            }
            panel = panel.child(row);
        }
        panel
    }
}

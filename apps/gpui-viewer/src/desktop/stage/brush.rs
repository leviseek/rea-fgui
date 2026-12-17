use super::{div, px, rgb, Context, Div, Editor};
use crate::workspace::StyleBrush;
use gpui::{prelude::*, Window};
impl Editor {
    pub(in crate::desktop) fn toggle_brush(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        if stage.brush.take().is_none() {
            stage.brush = self.ws.doc().and_then(|doc| doc.pick_style());
            stage.hand_tool = false;
            stage.end_measure();
        }
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    pub(super) fn brush_apply(
        &mut self,
        target: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let Some(brush) = &self.preview.stage.brush else {
            return;
        };
        self.status = match self.ws.paint_style(brush, target) {
            Ok(0) => "样式已一致".into(),
            Ok(n) => format!("已应用样式到 {n} 个对象"),
            Err(err) => err,
        };
        w.focus(&self.canvas_focus);
        cx.notify();
    }
}
pub(super) fn panel(brush: &StyleBrush, cx: &mut Context<Editor>) -> Div {
    let mut fields = div().flex().items_center().flex_wrap().gap_1();
    for (index, field) in brush.fields.iter().enumerate() {
        let key = field.key;
        if matches!(key, "color" | "lineColor" | "fillColor") {
            fields = fields.child(
                div()
                    .id(("brush-color", index))
                    .cursor_pointer()
                    .px_1()
                    .py_1()
                    .bg(rgb(0x34566b))
                    .child("调色")
                    .debug_selector(move || format!("brush-palette-{key}"))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.open_palette(super::palette::Target::Brush(key), w, cx)
                    })),
            );
        }
        fields = fields.child(
            div()
                .id(key)
                .debug_selector(move || format!("brush-{key}"))
                .cursor_pointer()
                .rounded_sm()
                .px_2()
                .py_1()
                .bg(rgb(if field.enabled { 0x335e84 } else { 0x454545 }))
                .hover(|d| d.bg(rgb(0x456780)))
                .child(format!(
                    "{} {} {}",
                    if field.enabled { "☑" } else { "☐" },
                    field.label,
                    field.value
                ))
                .on_click(cx.listener(move |this, _, w, cx| {
                    if let Some(field) = this
                        .preview
                        .stage
                        .brush
                        .as_mut()
                        .and_then(|b| b.fields.get_mut(index))
                    {
                        field.enabled = !field.enabled;
                        this.status.clear();
                        w.focus(&this.canvas_focus);
                        cx.notify();
                    }
                })),
        );
    }
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .px_2()
        .py_1()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .max_w(px(140.))
                        .truncate()
                        .child(format!("格式刷 · {}", brush.source)),
                )
                .child("点刷对象 · Shift 多选")
                .child(
                    super::button("应用到选区")
                        .debug_selector(|| "brush-apply".to_owned())
                        .on_click(cx.listener(|this, _, w, cx| this.brush_apply(None, w, cx))),
                )
                .child(
                    super::button("预设库")
                        .debug_selector(|| "brush-presets".to_owned())
                        .on_click(cx.listener(|this, _, w, cx| this.toggle_presets(w, cx))),
                )
                .child(
                    super::button("退出 Esc")
                        .on_click(cx.listener(|this, _, w, cx| this.toggle_brush(w, cx))),
                ),
        )
        .child(fields)
}

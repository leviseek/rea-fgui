use super::{div, px, rgb, Context, Div, Editor};
use crate::{input::TextInput, workspace::Layout};
use gpui::{prelude::*, Entity, Focusable, Window};

pub(super) struct GapInput {
    pub field: Entity<TextInput>,
    axis: usize,
    selection: Vec<usize>,
    revision: u64,
}
impl Editor {
    pub(in crate::desktop) fn start_gap(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.open_gap(0, false, w, cx);
    }
    pub(in crate::desktop) fn start_toolbar_gap(
        &mut self,
        axis: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_gap(axis, true, w, cx);
    }
    fn open_gap(&mut self, axis: usize, prefill: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let Some(doc) = self.ws.doc() else {
            return;
        };
        if !doc.pending.is_empty()
            || !self
                .ws
                .layout_available(&self.preview.stage.hits, Layout::Gap(0, 0))
        {
            self.status = "请先处理暂存属性并选择至少两个可移动的对象".into();
            return;
        }
        let field = cx.new(|cx| TextInput::new("间距", cx));
        let value = if prefill {
            self.ws
                .initial_gap(&self.preview.stage.hits, axis)
                .unwrap_or(0)
        } else {
            0
        };
        field.update(cx, |f, cx| f.set(value.to_string(), cx));
        w.focus(&field.focus_handle(cx));
        self.preview.stage.gap_input = Some(GapInput {
            field,
            axis,
            selection: doc.selection(),
            revision: doc.revision,
        });
        self.status = "固定最左或最上方对象 · 负值重叠 · Enter 应用 · Esc 取消".into();
        cx.notify();
    }
    fn finish_gap(&mut self, apply: bool, w: &mut Window, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        let Some(input) = stage.gap_input.as_ref() else {
            return;
        };
        if stage.gesture.is_some() {
            return;
        }
        if apply {
            if !self.ws.doc().is_some_and(|d| {
                d.revision == input.revision
                    && d.selection() == input.selection
                    && d.pending.is_empty()
            }) {
                self.status = "选区或文档已变化，请重新打开精确间距".into();
            } else {
                let gap = input.field.read(cx).content.trim().parse::<i32>();
                let result = gap.map_err(|_| "请输入整数间距".to_string()).and_then(|n| {
                    self.ws
                        .arrange(&stage.hits, Layout::Gap(input.axis, n))
                        .map(|_| n)
                });
                match result {
                    Ok(n) => {
                        self.status = format!("已设置{}间距 {n} px", ["水平", "垂直"][input.axis])
                    }
                    Err(err) => {
                        self.status = err;
                        w.focus(&input.field.focus_handle(cx));
                        cx.notify();
                        return;
                    }
                }
            }
        } else {
            self.status.clear();
        }
        stage.gap_input = None;
        w.focus(&self.canvas_focus);
        cx.notify();
    }
}
pub(super) fn panel(input: &GapInput, cx: &mut Context<Editor>) -> Div {
    let mut bar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a));
    for (id, label, axis) in [("gap-horizontal", "水平", 0), ("gap-vertical", "垂直", 1)] {
        bar = bar.child(
            div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .cursor_pointer()
                .rounded_sm()
                .px_2()
                .py_1()
                .bg(rgb(if input.axis == axis {
                    0x335e84
                } else {
                    0x454545
                }))
                .hover(|d| d.bg(rgb(0x456780)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    if let Some(input) = this.preview.stage.gap_input.as_mut() {
                        input.axis = axis;
                        w.focus(&input.field.focus_handle(cx));
                        cx.notify();
                    }
                })),
        );
    }
    bar.child("间距")
        .child(div().w(px(68.)).child(input.field.clone()))
        .child("px")
        .child(
            super::button("应用间距")
                .on_click(cx.listener(|this, _, w, cx| this.finish_gap(true, w, cx))),
        )
        .child(
            super::button("取消")
                .on_click(cx.listener(|this, _, w, cx| this.finish_gap(false, w, cx))),
        )
        .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "escape") {
                if !e.is_held {
                    this.finish_gap(e.keystroke.key == "enter", w, cx);
                }
                cx.stop_propagation();
            }
        }))
}

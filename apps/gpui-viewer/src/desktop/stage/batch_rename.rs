use super::{div, px, rgb, Context, Div, Editor};
use crate::{input::TextInput, workspace::RenameBatch};
use gpui::{prelude::*, Entity, Focusable, Window};

pub(super) struct RenameInput {
    pub fields: [Entity<TextInput>; 4],
    pub batch: RenameBatch,
    spatial: bool,
}
impl RenameInput {
    fn values<'a>(&'a self, cx: &'a Context<Editor>) -> [&'a str; 4] {
        self.fields.each_ref().map(|f| f.read(cx).content.as_ref())
    }
}
impl Editor {
    pub(in crate::desktop) fn start_batch_rename(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        let batch = match self.ws.begin_rename_batch(&stage.hits) {
            Ok(batch) => batch,
            Err(e) => {
                self.status = e;
                cx.notify();
                return;
            }
        };
        let fields = ["slot_", "", "1", "2"].map(|value| {
            let field = cx.new(|cx| TextInput::new("", cx));
            field.update(cx, |f, cx| f.set(value.to_owned(), cx));
            cx.observe(&field, |_, _, cx| cx.notify()).detach();
            field
        });
        stage.matrix_input = None;
        stage.grid_input = None;
        stage.gap_input = None;
        stage.zoom_input = None;
        w.focus(&fields[0].focus_handle(cx));
        stage.rename_input = Some(RenameInput {
            fields,
            spatial: batch.spatial_available(),
            batch,
        });
        self.status.clear();
        cx.notify();
    }
    pub(super) fn finish_batch_rename(
        &mut self,
        apply: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stage = &mut self.preview.stage;
        let Some(input) = stage.rename_input.as_ref() else {
            return;
        };
        if apply {
            match self
                .ws
                .finish_rename_batch(&input.batch, input.values(cx), input.spatial)
            {
                Ok(n) => self.status = format!("已重命名 {n} 个对象"),
                Err(e) => {
                    self.status = e;
                    cx.notify();
                    return;
                }
            }
        } else {
            self.status.clear();
        }
        stage.rename_input = None;
        w.focus(&self.canvas_focus);
        cx.notify();
    }
}
pub(super) fn panel(input: &RenameInput, cx: &mut Context<Editor>) -> Div {
    let mut bar = div().flex().flex_wrap().items_center().gap_2();
    for ((label, width), field) in [("前缀", 92.), ("后缀", 80.), ("起始", 62.), ("位数", 38.)]
        .into_iter()
        .zip(&input.fields)
    {
        bar = bar.child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(label)
                .child(div().w(px(width)).child(field.clone())),
        );
    }
    let mut actions = div().flex().flex_wrap().items_center().gap_1();
    for (id, label, spatial) in [
        ("rename-space", "从上到下、从左到右", true),
        ("rename-layers", "图层顺序", false),
    ] {
        actions = actions.child(
            div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .cursor_pointer()
                .rounded_sm()
                .px_2()
                .py_1()
                .bg(rgb(if input.spatial == spatial {
                    0x335e84
                } else {
                    0x454545
                }))
                .hover(|d| d.bg(rgb(0x456780)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    if let Some(input) = &mut this.preview.stage.rename_input {
                        input.spatial = spatial;
                        w.focus(&input.fields[0].focus_handle(cx));
                        this.status.clear();
                        cx.notify();
                    }
                })),
        );
    }
    let mut list = div()
        .id("rename-preview")
        .max_h(px(112.))
        .overflow_y_scroll()
        .bg(rgb(0x23292f))
        .px_2();
    let (valid, message) = match input.batch.preview(input.values(cx), input.spatial) {
        Err(err) => (false, err),
        Ok(lines) => {
            let conflicts = lines.iter().filter(|l| l.conflict).count();
            let count = lines.len();
            for line in lines {
                let old = if line.old.is_empty() {
                    "未命名"
                } else {
                    line.old
                };
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_h(px(22.))
                        .text_color(rgb(if line.conflict { 0xffae8c } else { 0xdee8f1 }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(format!("{old}  [{}]", line.id)),
                        )
                        .child("→")
                        .child(div().flex_1().min_w_0().child(line.new))
                        .when(line.conflict, |d| d.child("已占用")),
                );
            }
            if conflicts > 0 {
                (false, format!("{conflicts} 个名称已被占用"))
            } else {
                (true, format!("共 {count} 项 · Enter 应用 / Esc 取消"))
            }
        }
    };
    div()
        .flex()
        .flex_none()
        .flex_col()
        .gap_1()
        .px_2()
        .py_1()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a))
        .child(bar)
        .child(
            actions.child(
                div()
                    .text_color(rgb(if valid { 0xbacbdc } else { 0xffae8c }))
                    .child(message),
            ),
        )
        .child(list)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .when(valid, |d| {
                    d.child(super::button("应用命名").on_click(
                        cx.listener(|this, _, w, cx| this.finish_batch_rename(true, w, cx)),
                    ))
                })
                .child(super::button("取消").on_click(
                    cx.listener(|this, _, w, cx| this.finish_batch_rename(false, w, cx)),
                )),
        )
        .on_key_down(cx.listener(move |this, e: &gpui::KeyDownEvent, w, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "escape") {
                if !e.is_held && (valid || e.keystroke.key == "escape") {
                    this.finish_batch_rename(e.keystroke.key == "enter", w, cx);
                }
                cx.stop_propagation();
            }
        }))
}

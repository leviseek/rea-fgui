use super::{coords, div, point, px, rgb, size, Bounds, Context, Div, Editor, Pixels, Transform};
use crate::workspace::Grid;
use gpui::{prelude::*, Focusable, Window};

// Cull to the viewport before iterating. Decimation only affects rendering, never snapping.
pub(super) fn paint(grid: Grid, t: Transform, b: Bounds<Pixels>, window: &mut Window) {
    if !grid.visible {
        return;
    }
    let mut stride = grid.step as f32 * t.scale;
    while stride < 6. {
        stride *= 2.;
    }
    let start = coords(b.origin);
    let end = [f32::from(b.right()), f32::from(b.bottom())];
    let lo = [0, 1].map(|i| start[i].max(t.origin[i]));
    let hi = [0, 1].map(|i| end[i].min(t.origin[i] + t.size[i]));
    if lo[0] >= hi[0] || lo[1] >= hi[1] {
        return;
    }
    for i in 0..2 {
        let j = 1 - i;
        let first = ((lo[i] - t.origin[i]) / stride).ceil() as i32;
        let last = ((hi[i] - t.origin[i]) / stride).ceil() as i32;
        for n in first..last {
            let p = (t.origin[i] + n as f32 * stride).round();
            let length = hi[j] - lo[j];
            let [x, y, w, h] = if i == 0 {
                [p, lo[j], 1., length]
            } else {
                [lo[j], p, length, 1.]
            };
            let color = if n % 5 == 0 { 0x80bffb86 } else { 0x78a9df50 };
            window.paint_quad(gpui::fill(
                Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
                gpui::rgba(color),
            ));
        }
    }
}
impl Editor {
    pub(in crate::desktop) fn grid_action(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        match key {
            "网格设置" => {
                let input = cx.new(|cx| crate::input::TextInput::new("1–1024", cx));
                input.update(cx, |f, cx| f.set(self.ws.grid.step.to_string(), cx));
                window.focus(&input.focus_handle(cx));
                stage.grid_input = Some(input);
                cx.notify();
                return;
            }
            "显示网格" => self.ws.grid.visible = !self.ws.grid.visible,
            "网格吸附" => self.ws.grid.snap = !self.ws.grid.snap,
            "应用" => {
                let Some(input) = &stage.grid_input else {
                    return;
                };
                match Grid::parse_step(&input.read(cx).content) {
                    Ok(step) => self.ws.grid.step = step,
                    Err(err) => {
                        self.status = err.into();
                        window.focus(&input.focus_handle(cx));
                        cx.notify();
                        return;
                    }
                }
                stage.grid_input = None;
            }
            "取消" => {
                stage.grid_input = None;
                window.focus(&self.canvas_focus);
                cx.notify();
                return;
            }
            _ => return,
        }
        let g = self.ws.grid;
        let state = |on| if on { "开" } else { "关" };
        self.status = format!(
            "网格 {} px · 显示 {} · 吸附 {}",
            g.step,
            state(g.visible),
            state(g.snap)
        );
        if let Err(e) = self.ws.save_grid() {
            self.status = format!("网格设置仅本次有效：{e}");
        }
        if self.preview.stage.grid_input.is_none() {
            window.focus(&self.canvas_focus);
        }
        cx.notify();
    }
}
pub(super) fn control(
    label: &'static str,
    active: bool,
    cx: &mut Context<Editor>,
) -> impl IntoElement {
    div()
        .id(label)
        .debug_selector(move || format!("grid-{label}"))
        .flex_none()
        .cursor_pointer()
        .rounded_sm()
        .px_2()
        .py_1()
        .text_xs()
        .bg(rgb(if active { 0x335e84 } else { 0x454545 }))
        .text_color(rgb(0xf0f0f0))
        .hover(|d| d.bg(rgb(0x456780)))
        .child(label)
        .on_click(cx.listener(move |this, _, w, cx| this.grid_action(label, w, cx)))
}
pub(super) fn panel(
    input: &gpui::Entity<crate::input::TextInput>,
    grid: Grid,
    cx: &mut Context<Editor>,
) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px_1()
        .py_1()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a))
        .child(control("显示网格", grid.visible, cx))
        .child(control("网格吸附", grid.snap, cx))
        .child("间距")
        .child(div().w(px(54.)).child(input.clone()))
        .child("px")
        .child(control("应用", true, cx))
        .child(control("取消", false, cx))
        .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
            let command = match e.keystroke.key.as_str() {
                "escape" => "取消",
                "enter" => "应用",
                _ => return,
            };
            this.grid_action(command, w, cx);
            cx.stop_propagation();
        }))
}

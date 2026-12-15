use super::{button, Editor, Preview};
use crate::workspace::{MoveStart, Workspace};
use gpui::{
    canvas, div, outline, point, prelude::*, px, rgb, size, Bounds, Context, Div, MouseButton,
    Pixels, Point, ScrollStrategy, UniformListScrollHandle,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
struct View {
    zoom: f32,
    pan: [f32; 2],
}
impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.,
            pan: [0.; 2],
        }
    }
}
#[derive(Clone, Copy)]
struct Transform {
    origin: [f32; 2],
    scale: f32,
    size: [f32; 2],
}
impl View {
    fn transform(self, b: Bounds<Pixels>, [w, h]: [f32; 2]) -> Transform {
        let width = f32::from(b.size.width);
        let height = f32::from(b.size.height);
        let scale = (width / w).min(height / h).max(0.0001) * self.zoom;
        Transform {
            size: [w * scale, h * scale],
            origin: [
                f32::from(b.origin.x) + (width - w * scale) / 2. + self.pan[0],
                f32::from(b.origin.y) + (height - h * scale) / 2. + self.pan[1],
            ],
            scale,
        }
    }
    fn zoom_at(&mut self, mouse: [f32; 2], factor: f32, transform: Transform) {
        let old = self.zoom;
        self.zoom = (old * factor).clamp(0.125, 16.);
        // 缩放前后的光标锚点必须落在同一设计坐标。
        for (i, p) in mouse.into_iter().enumerate() {
            self.pan[i] +=
                (p - transform.origin[i] - transform.size[i] / 2.) * (1. - self.zoom / old);
        }
    }
}
impl Transform {
    fn local(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            (x - self.origin[0]) / self.scale,
            (y - self.origin[1]) / self.scale,
        ]
    }
    fn delta(self, [x, y]: [f32; 2], end: [f32; 2]) -> [i32; 2] {
        let dx = end[0] - x;
        let dy = end[1] - y;
        if dx.hypot(dy) < 3. {
            return [0, 0];
        }
        [
            (dx / self.scale).round() as i32,
            (dy / self.scale).round() as i32,
        ]
    }
    fn rect(self, [x, y, w, h]: [f32; 4]) -> Bounds<Pixels> {
        Bounds::new(
            point(
                px(self.origin[0] + x * self.scale),
                px(self.origin[1] + y * self.scale),
            ),
            size(px(w * self.scale), px(h * self.scale)),
        )
    }
}
fn coords(p: Point<Pixels>) -> [f32; 2] {
    [p.x.into(), p.y.into()]
}

enum Gesture {
    Pan {
        start: [f32; 2],
        origin: [f32; 2],
    },
    Move {
        start: [f32; 2],
        target: MoveStart,
        delta: [i32; 2],
    },
}
#[derive(Default)]
pub(super) struct Stage {
    view: View,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    gesture: Option<Gesture>,
    pub(super) hits: fgui_render::HitMap,
    pub(super) image: [f32; 2],
    pub(super) scroll: UniformListScrollHandle,
}
impl Stage {
    fn transform(&self) -> Transform {
        self.view.transform(self.bounds.get(), self.image)
    }
    pub(super) fn cancel(&mut self) -> bool {
        self.gesture.take().is_some()
    }
    fn update(&mut self, button: Option<MouseButton>, pos: [f32; 2]) {
        let transform = self.transform();
        match (&mut self.gesture, button) {
            (Some(Gesture::Pan { start, origin }), Some(MouseButton::Middle)) => {
                self.view.pan = [origin[0] + pos[0] - start[0], origin[1] + pos[1] - start[1]]
            }
            (Some(Gesture::Move { start, delta, .. }), Some(MouseButton::Left)) => {
                *delta = transform.delta(*start, pos)
            }
            _ => self.gesture = None,
        }
    }
}
impl Editor {
    fn start_move(&mut self, pos: [f32; 2], cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        let [x, y] = stage.transform().local(pos);
        let Some(index) = stage.hits.hit_test(x, y) else {
            return;
        };
        let result = self.ws.begin_move(index);
        if let Some(doc) = self.ws.doc() {
            stage
                .scroll
                .scroll_to_item(doc.node, ScrollStrategy::Center);
        }
        match result {
            Ok(target) => {
                stage.gesture = Some(Gesture::Move {
                    start: pos,
                    target,
                    delta: [0, 0],
                });
                self.status = "拖动选框，画布内松开保存，移出后松开取消".into();
            }
            Err(err) => self.status = err,
        }
    }
    fn release(&mut self, pos: [f32; 2], cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        if let Some(Gesture::Move { start, target, .. }) = stage.gesture.take() {
            let delta = stage.transform().delta(start, pos);
            self.status = match self.ws.finish_move(&target, delta) {
                Ok(true) => format!("已保存移动   Δx {}   Δy {}", delta[0], delta[1]),
                Ok(false) => String::new(),
                Err(e) => e,
            };
            cx.notify();
        }
    }
    pub(super) fn cancel_drag(&mut self, cx: &mut Context<Self>) {
        if self.preview.stage.cancel() {
            self.status = "已取消拖动".into();
            cx.notify();
        }
    }
}
impl Preview {
    pub(super) fn surface(&self, ws: &Workspace, cx: &mut Context<Editor>) -> Div {
        let stage = &self.stage;
        let title = div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .bg(rgb(0x202b3a))
            .child(div().flex_1().truncate().child(self.label.clone()))
            .child(format!("{:.0}%", stage.view.zoom * 100.))
            .child(button("适应").on_click(cx.listener(|this, _, _, cx| {
                this.preview.stage.view = View::default();
                this.preview.stage.cancel();
                cx.notify();
            })));
        let pane = div()
            .flex()
            .flex_col()
            .h_1_2()
            .min_h_0()
            .bg(rgb(0x10151d))
            .child(title);
        let Some(frame) = self.frame.clone() else {
            return pane;
        };
        let selected = ws
            .doc()
            .and_then(|doc| {
                doc.elements
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.depth == 1)
                    .position(|(i, _)| i == doc.node)
            })
            .and_then(|i| stage.hits.rect(i));
        let delta = match &stage.gesture {
            Some(Gesture::Move { delta, .. }) => *delta,
            _ => [0, 0],
        };
        let view = stage.view;
        let image = stage.image;
        let bounds = stage.bounds.clone();
        let layer = canvas(
            move |b, _, _| bounds.set(b),
            move |b, _, window, _| {
                let t = view.transform(b, image);
                if let Err(e) = window.paint_image(
                    t.rect([0., 0., image[0], image[1]]),
                    Default::default(),
                    frame,
                    0,
                    false,
                ) {
                    eprintln!("画布绘制失败: {e}");
                    return;
                }
                if let Some([x, y, w, h]) = selected {
                    let rect = t.rect([
                        (x + delta[0]) as f32,
                        (y + delta[1]) as f32,
                        w as f32,
                        h as f32,
                    ]);
                    window.paint_quad(outline(
                        rect,
                        rgb(if delta == [0, 0] { 0x58c9ff } else { 0x65e3bc }),
                        Default::default(),
                    ));
                }
            },
        )
        .size_full();
        let area = div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(layer)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                    this.start_move(coords(e.position), cx)
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, _| {
                    let s = &mut this.preview.stage;
                    s.gesture = Some(Gesture::Pan {
                        start: coords(e.position),
                        origin: s.view.pan,
                    });
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                let s = &mut this.preview.stage;
                if s.gesture.is_some() {
                    s.update(e.pressed_button, coords(e.position));
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    this.release(coords(e.position), cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.cancel_drag(cx)),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|this, _, _, _| {
                    this.preview.stage.cancel();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Middle,
                cx.listener(|this, _, _, cx| this.cancel_drag(cx)),
            )
            .on_scroll_wheel(cx.listener(|this, e: &gpui::ScrollWheelEvent, _, cx| {
                let s = &mut this.preview.stage;
                if s.gesture.is_none() {
                    let amount = f32::from(e.delta.pixel_delta(px(24.)).y);
                    let t = s.transform();
                    s.view
                        .zoom_at(coords(e.position), (amount * 0.006).exp(), t);
                    cx.notify();
                }
                cx.stop_propagation();
            }));
        pane.child(area).child(
            div()
                .px_2()
                .py_1()
                .text_xs()
                .text_color(rgb(0xacbfd4))
                .truncate()
                .child("左键选取或移动   ·   滚轮缩放   ·   中键平移"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fit_zoom_and_pointer_drag_use_same_logical_coordinates() {
        let mut view = View::default();
        let bounds = Bounds::new(point(px(15.), px(30.)), size(px(400.), px(300.)));
        let image = [200., 100.];
        let m = view.transform(bounds, image);
        assert_eq!(m.local([15., 80.]), [0., 0.]);
        let mouse = [115., 130.];
        view.zoom_at(mouse, 2., m);
        let after = view.transform(bounds, image);
        assert_eq!(after.local(mouse), [50., 25.]);
        assert_eq!(after.delta(mouse, [116., 131.]), [0, 0]);
        assert_eq!(after.delta(mouse, [127., 122.]), [3, -2]);
        view.pan[0] += 40.;
        assert_eq!(
            view.transform(bounds, image).local([155., 130.]),
            [50., 25.]
        );
    }
}

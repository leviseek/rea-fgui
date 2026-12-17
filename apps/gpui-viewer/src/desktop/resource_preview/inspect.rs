//! The dock transforms a fitted layer. Geometry is relative to the clipped pane,
//! so a resize never changes which point is under its centre.
use super::*;
pub(in crate::desktop) mod pixels;
use gpui::{point, relative, MouseButton, Pixels, Point};
type Pos = Point<Pixels>;
type Area = Bounds<Pixels>;
#[derive(Clone, Copy, Default, PartialEq)]
enum Backdrop {
    #[default]
    Dark,
    Checks,
    Light,
}
#[derive(Clone, Copy)]
pub(in crate::desktop) struct Inspection {
    native: bool,
    zoom: f32,
    offset: [f32; 2],
    drag: Option<(Pos, [f32; 2])>,
    background: Backdrop,
}
impl Default for Inspection {
    fn default() -> Self {
        Self {
            native: false,
            zoom: 1.,
            offset: [0.; 2],
            drag: None,
            background: Backdrop::Dark,
        }
    }
}
impl Inspection {
    fn reset(&mut self) {
        *self = Self {
            background: self.background,
            ..Self::default()
        };
    }
    fn set_offset(&mut self, delta: [f32; 2]) {
        let limit = (self.zoom - 1.) * 0.5;
        self.offset = delta.map(|x| x.clamp(-limit, limit));
    }
    fn wheel(&mut self, area: Area, at: Pos, y: f32) {
        if self.drag.is_some() || !y.is_finite() || y == 0. {
            return;
        }
        let next = (self.zoom * (y / 120.).clamp(-4., 4.).exp2()).clamp(1., 16.);
        let ratio = next / self.zoom;
        let p = delta(area, at, area.center());
        self.zoom = next;
        self.set_offset(std::array::from_fn(|i| {
            p[i] + ratio * (self.offset[i] - p[i])
        }));
    }
    fn track(&mut self, area: Area, pos: Pos) {
        if let Some((start, offset)) = self.drag {
            let by = delta(area, pos, start);
            if self.native {
                self.offset = [offset[0] + by[0], offset[1] + by[1]];
            } else {
                self.set_offset([offset[0] + by[0], offset[1] + by[1]]);
            }
        }
    }
    fn background(self, area: Area, window: &mut Window) {
        let color = match self.background {
            Backdrop::Dark => 0x252525,
            Backdrop::Light => 0xf2f2f2,
            Backdrop::Checks => 0xb7bcc2,
        };
        window.paint_quad(gpui::fill(area, rgb(color)));
        if self.background != Backdrop::Checks {
            return;
        }
        let step = px(9.);
        let mut y = area.origin.y;
        let mut odd = false;
        while y < area.bottom() {
            let mut x = area.origin.x + if odd { step } else { px(0.) };
            while x < area.right() {
                window.paint_quad(gpui::fill(
                    Bounds::new(
                        point(x, y),
                        size(step.min(area.right() - x), step.min(area.bottom() - y)),
                    ),
                    rgb(0x828991),
                ));
                x += step + step;
            }
            y += step;
            odd = !odd;
        }
    }
    pub(in crate::desktop) fn zoom(self) -> f32 {
        self.zoom
    }
}
fn delta(a: Area, p: Pos, origin: Pos) -> [f32; 2] {
    [
        f32::from(p.x - origin.x) / f32::from(a.size.width).max(1.),
        f32::from(p.y - origin.y) / f32::from(a.size.height).max(1.),
    ]
}

fn events(state: gpui::WeakEntity<Inspection>, area: Area, window: &mut Window) {
    let drag = state.clone();
    window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
        if !phase.capture() {
            return;
        }
        let _ = drag.update(cx, |s, cx| {
            if s.drag.is_some() {
                if e.pressed_button == Some(MouseButton::Left) {
                    s.track(area, e.position);
                } else {
                    s.drag = None;
                }
                cx.notify();
            }
        });
    });
    window.on_mouse_event(move |e: &gpui::MouseUpEvent, phase, _, cx| {
        if !phase.capture() || e.button != MouseButton::Left {
            return;
        }
        let _ = state.update(cx, |s, cx| {
            if s.drag.is_some() {
                s.track(area, e.position);
                s.drag = None;
                cx.notify();
            }
        });
    });
}
fn control(id: &'static str, label: impl Into<gpui::SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .flex_none()
        .h(px(22.))
        .px(px(4.))
        .min_w(px(22.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(11.))
        .rounded_sm()
        .text_color(rgb(0xe3e7ed))
        .bg(rgb(0x40454b))
        .hover(|s| s.bg(rgb(0x52677e)))
        .cursor_pointer()
        .child(label.into())
}
pub(in crate::desktop) fn controls(state: &Entity<Inspection>, cx: &App) -> Div {
    let view = *state.read(cx);
    let bg = state.clone();
    let reset = state.clone();
    let title = match view.background {
        Backdrop::Dark => "深色",
        Backdrop::Light => "浅色",
        Backdrop::Checks => "棋盘",
    };
    let scale = if view.native {
        "原寸".to_string()
    } else if view.zoom == 1. {
        "适配".to_string()
    } else {
        format!("{:.2}×", view.zoom)
    };
    div()
        .flex()
        .items_center()
        .gap(px(3.))
        .pr(px(4.))
        .child(control("dock-fit", scale).on_click(move |_, _, cx| {
            reset.update(cx, |s, cx| {
                s.reset();
                cx.notify();
            })
        }))
        .child(control("dock-bg", title).on_click(move |_, _, cx| {
            bg.update(cx, |s, cx| {
                s.background = match s.background {
                    Backdrop::Dark => Backdrop::Checks,
                    Backdrop::Checks => Backdrop::Light,
                    Backdrop::Light => Backdrop::Dark,
                };
                cx.notify();
            })
        }))
}
pub(in crate::desktop) fn pane(
    state: &Entity<Inspection>,
    content: impl IntoElement,
    cx: &App,
) -> Div {
    let view = *state.read(cx);
    let origin = view.offset.map(|x| relative((1. - view.zoom) * 0.5 + x));
    let weak = state.downgrade();
    let down = state.clone();
    let scroll = state.clone();
    let bounds = std::rc::Rc::new(std::cell::Cell::new(None));
    let painted = bounds.clone();
    let viewport = div()
        .id("dock-viewport")
        .debug_selector(|| "dock-viewport".to_string())
        .size_full()
        .relative()
        .overflow_hidden()
        .when(view.zoom > 1., |d| {
            d.cursor(if view.drag.is_some() {
                gpui::CursorStyle::ClosedHand
            } else {
                gpui::CursorStyle::OpenHand
            })
        })
        .on_scroll_wheel(move |e, _, cx| {
            if let Some(area) = bounds.get() {
                scroll.update(cx, |s, cx| {
                    s.wheel(area, e.position, f32::from(e.delta.pixel_delta(px(24.)).y));
                    cx.notify();
                });
                cx.stop_propagation();
            }
        })
        .on_mouse_down(MouseButton::Left, move |e, _, cx| {
            down.update(cx, |s, cx| {
                if e.click_count >= 2 {
                    s.reset();
                } else if s.zoom > 1. {
                    s.drag = Some((e.position, s.offset));
                }
                cx.notify();
            });
            cx.stop_propagation();
        })
        .child(
            gpui::canvas(
                |_, _, _| (),
                move |a, _, window, _| {
                    painted.set(Some(a));
                    view.background(a, window);
                    if view.drag.is_some() {
                        events(weak, a, window);
                    }
                },
            )
            .size_full(),
        )
        .child(
            div()
                .absolute()
                .debug_selector(|| "dock-layer".to_string())
                .left(origin[0])
                .top(origin[1])
                .w(relative(view.zoom))
                .h(relative(view.zoom))
                .child(content),
        );
    div().flex_1().min_h_0().child(viewport)
}
impl Sample {
    pub(super) fn transport(&self, cx: &mut Context<Self>) -> Div {
        let mut bar = div()
            .flex()
            .flex_none()
            .h(px(26.))
            .items_center()
            .justify_center()
            .gap(px(4.))
            .text_color(rgb(0xd3dbe5));
        let Visual::Movie(clip) = &self.visual else {
            return bar;
        };
        let index = clip.sample(self.elapsed).0;
        let count = clip.frame_count();
        for (id, label, step) in [
            ("dock-prev", "上一帧", -1),
            ("dock-play", if self.paused { "播放" } else { "暂停" }, 0),
            ("dock-next", "下一帧", 1),
        ] {
            bar = bar.child(control(id, label).on_click(cx.listener(move |s, _, _, cx| {
                let Visual::Movie(clip) = &s.visual else {
                    return;
                };
                // Dropping the task cancels the preceding frame's pending wake-up.
                s.timer = None;
                if step == 0 {
                    s.paused = !s.paused;
                } else {
                    s.paused = true;
                    let i = clip.sample(s.elapsed).0;
                    let next = if step < 0 {
                        (i + count - 1) % count
                    } else {
                        (i + 1) % count
                    };
                    s.elapsed = clip.frame_start_ms(next);
                }
                cx.notify();
            })));
        }
        bar.child(
            div()
                .min_w_0()
                .truncate()
                .child(format!("{}/{count}", index + 1)),
        )
    }
}

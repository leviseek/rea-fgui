use super::{hex, parse, Picker};
use crate::desktop::Editor;
use gpui::Focusable;
use gpui::{
    canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba, size,
    Bounds, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    Window,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
pub(super) struct Hsv {
    h: f32,
    s: f32,
    v: f32,
    a: u8,
}
impl Hsv {
    pub fn new(c: [u8; 4]) -> Self {
        Self {
            h: 0.,
            s: 0.,
            v: 1.,
            a: 255,
        }
        .sync(c)
    }
    fn sync(mut self, c: [u8; 4]) -> Self {
        // Avoid re-quantizing the drag position on every rendered frame.
        if self.rgba() == c {
            return self;
        }
        let [r, g, b, _] = c.map(|x| f32::from(x) / 255.);
        self.a = c[3];
        self.v = r.max(g).max(b);
        let span = self.v - r.min(g).min(b);
        if self.v > 0. {
            self.s = span / self.v;
        }
        if span > 0. {
            self.h = (if self.v == r {
                (g - b) / span
            } else if self.v == g {
                2. + (b - r) / span
            } else {
                4. + (r - g) / span
            })
            .rem_euclid(6.)
                / 6.;
        }
        self
    }
    fn rgba(self) -> [u8; 4] {
        let channel = |n: f32| {
            let k = (n + self.h * 6.).rem_euclid(6.);
            (255. * self.v * (1. - self.s * k.min(4. - k).clamp(0., 1.))).round() as u8
        };
        [channel(5.), channel(3.), channel(1.), self.a]
    }
}
#[derive(Clone, Copy)]
pub(super) enum Track {
    Sv,
    Hue,
    Alpha,
}
#[derive(Clone, Copy)]
pub(super) struct Drag {
    track: Track,
    bounds: Bounds<Pixels>,
}
impl Picker {
    fn hsv(&self, cx: &gpui::App) -> Hsv {
        parse(&self.input.read(cx).content).map_or(self.hsv, |c| self.hsv.sync(c))
    }
    fn slide(&mut self, pos: Point<Pixels>, cx: &mut Context<Editor>) {
        let Some(Drag { track, bounds }) = self.drag else {
            return;
        };
        let x = (f32::from(pos.x - bounds.origin.x) / f32::from(bounds.size.width).max(1.))
            .clamp(0., 1.);
        let y = (f32::from(pos.y - bounds.origin.y) / f32::from(bounds.size.height).max(1.))
            .clamp(0., 1.);
        let mut hsv = self.hsv(cx);
        match track {
            Track::Sv => {
                hsv.s = x;
                hsv.v = 1. - y;
            }
            Track::Hue => hsv.h = x,
            Track::Alpha => hsv.a = (255. * x).round() as u8,
        }
        self.hsv = hsv;
        self.message.clear();
        self.sampling = false;
        let value = hex(hsv.rgba());
        if self.input.read(cx).content.as_ref() != value {
            self.input.update(cx, |f, cx| f.set(value, cx));
        }
        cx.notify();
    }
}
fn checker(b: Bounds<Pixels>, w: &mut Window) {
    w.paint_quad(fill(b, rgb(0xbcbcbc)));
    let width = f32::from(b.size.width);
    let height = f32::from(b.size.height);
    for y in 0..(height / 6.).ceil() as usize {
        for x in 0..(width / 6.).ceil() as usize {
            if (x + y) % 2 == 0 {
                let x = x as f32 * 6.;
                let y = y as f32 * 6.;
                w.paint_quad(fill(
                    Bounds::new(
                        b.origin + point(px(x), px(y)),
                        size(px((width - x).min(6.)), px((height - y).min(6.))),
                    ),
                    rgb(0x737373),
                ));
            }
        }
    }
}
fn swatch(color: [u8; 4]) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            checker(bounds, w);
            w.paint_quad(fill(bounds, rgba(u32::from_be_bytes(color))));
        },
    )
    .w(px(44.))
    .h(px(22.))
}
fn track(kind: Track, hsv: Hsv, cx: &mut Context<Editor>) -> impl IntoElement {
    let (id, height) = match kind {
        Track::Sv => ("palette-sv", 104.),
        Track::Hue => ("palette-hue", 20.),
        Track::Alpha => ("palette-alpha", 20.),
    };
    let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let cache = bounds.clone();
    let view = cx.weak_entity();
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .w_full()
        .h(px(height))
        .flex_none()
        .cursor_pointer()
        .child(
            canvas(
                |_, _, _| (),
                move |b, _, w, _| {
                    cache.set(b);
                    if matches!(kind, Track::Sv) {
                        picker_events(view, w);
                    }
                    let hue = |h| {
                        rgba(u32::from_be_bytes(
                            Hsv {
                                h,
                                s: 1.,
                                v: 1.,
                                a: 255,
                            }
                            .rgba(),
                        ))
                    };
                    let ramp = |angle, from, to| {
                        linear_gradient(
                            angle,
                            linear_color_stop(from, 0.),
                            linear_color_stop(to, 1.),
                        )
                    };
                    let (x, y) = match kind {
                        Track::Sv => {
                            w.paint_quad(fill(b, ramp(90., rgb(0xffffff), hue(hsv.h))));
                            w.paint_quad(fill(b, ramp(180., rgba(0), rgb(0))));
                            (hsv.s, 1. - hsv.v)
                        }
                        Track::Hue => {
                            for i in 0..6 {
                                let x = i as f32 / 6.;
                                let next = (i + 1) as f32 / 6.;
                                let start = (b.size.width * x).round();
                                let end = (b.size.width * next).round();
                                let segment = Bounds::new(
                                    b.origin + point(start, px(0.)),
                                    size(end - start, b.size.height),
                                );
                                w.paint_quad(fill(segment, ramp(90., hue(x), hue(next))));
                            }
                            (hsv.h, 0.5)
                        }
                        Track::Alpha => {
                            checker(b, w);
                            let c = u32::from_be_bytes(hsv.rgba()) & 0xffffff00;
                            w.paint_quad(fill(b, ramp(90., rgba(c), rgba(c | 255))));
                            (f32::from(hsv.a) / 255., 0.5)
                        }
                    };
                    let center = b.origin + point(b.size.width * x, b.size.height * y);
                    for (r, color) in [(5., 0x131313), (4., 0xffffff)] {
                        w.paint_quad(
                            gpui::outline(
                                Bounds::new(
                                    center - point(px(r), px(r)),
                                    size(px(2. * r), px(2. * r)),
                                ),
                                rgb(color),
                                gpui::BorderStyle::Solid,
                            )
                            .corner_radii(px(r)),
                        );
                    }
                },
            )
            .size_full(),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                if let Some(p) = &mut this.preview.stage.picker {
                    p.drag = Some(Drag {
                        track: kind,
                        bounds: bounds.get(),
                    });
                    p.slide(e.position, cx);
                    w.focus(&p.input.focus_handle(cx));
                    cx.stop_propagation();
                }
            }),
        )
}
pub(super) fn controls(p: &Picker, cx: &mut Context<Editor>) -> Div {
    let hsv = p.hsv(cx);
    let mut comparison = div().flex().items_center().gap_2().child("原色");
    if let Some(old) = p.original {
        comparison = comparison.child(swatch(old));
    } else {
        comparison = comparison.child("混合");
    }
    comparison = comparison.child("新色").child(swatch(hsv.rgba()));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .py_1()
        .child(div().w(px(192.)).child(track(Track::Sv, hsv, cx)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .w(px(208.))
                .child(comparison)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child("色相")
                        .child(div().flex_1().child(track(Track::Hue, hsv, cx))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child("透明")
                        .child(div().flex_1().child(track(Track::Alpha, hsv, cx))),
                )
                .child(format!(
                    "H {:.0}°   S {:.0}%   V {:.0}%   A {}",
                    hsv.h * 360.,
                    hsv.s * 100.,
                    hsv.v * 100.,
                    hsv.a
                )),
        )
}
fn picker_events(view: gpui::WeakEntity<Editor>, w: &mut Window) {
    let release = view.clone();
    w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
        if phase.capture() {
            let _ = view.update(cx, |this, cx| {
                if let Some(p) = this
                    .preview
                    .stage
                    .picker
                    .as_mut()
                    .filter(|p| p.drag.is_some())
                {
                    if e.pressed_button == Some(MouseButton::Left) {
                        p.slide(e.position, cx);
                    } else {
                        p.drag = None;
                    }
                }
            });
        }
    });
    w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
        if phase.capture() && e.button == MouseButton::Left {
            let _ = release.update(cx, |this, cx| {
                if let Some(p) = this
                    .preview
                    .stage
                    .picker
                    .as_mut()
                    .filter(|p| p.drag.is_some())
                {
                    p.slide(e.position, cx);
                    p.drag = None;
                    cx.stop_propagation();
                }
            });
        }
    });
}
#[test]
fn hsv_roundtrip_preserves_achromatic_hue() {
    for c in [
        [0, 0, 0, 0],
        [255, 0, 0, 128],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [22, 154, 71, 77],
        [255, 255, 255, 255],
    ] {
        assert_eq!(Hsv::new(c).rgba(), c);
    }
    let mut blue = Hsv::new([0, 0, 255, 255]).sync([96, 96, 96, 128]);
    blue.s = 1.;
    assert_eq!(blue.rgba(), [0, 0, 96, 128]);
}

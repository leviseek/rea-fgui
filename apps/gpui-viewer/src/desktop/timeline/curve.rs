//! Overlay controls use the same contain transform as the preview image.
use super::*;
use gpui::{point, size, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point};
type Pos = [f32; 2];
#[derive(Default)]
pub(super) struct Curve {
    pub(super) ends: Option<[Pos; 2]>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    drag: Option<usize>,
}
pub(super) fn pair(s: &str) -> Option<Pos> {
    let (x, y) = s.split_once(',')?;
    let num = |v: &str| v.trim().parse::<f32>().ok().filter(|n| n.abs() <= 65536.);
    Some([num(x)?, num(y)?])
}
#[derive(Clone, Copy)]
struct Transform {
    origin: Pos,
    k: f32,
}
impl Transform {
    fn new(bounds: Bounds<Pixels>, [w, h]: Pos) -> Option<Self> {
        let (vw, vh) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let k = (vw / w).min(vh / h);
        if !k.is_finite() || k <= 0. || w <= 0. || h <= 0. {
            return None;
        }
        Some(Self {
            origin: [
                f32::from(bounds.origin.x) + (vw - w * k) * 0.5,
                f32::from(bounds.origin.y) + (vh - h * k) * 0.5,
            ],
            k,
        })
    }
    fn screen(self, p: Pos) -> Pos {
        [
            self.origin[0] + p[0] * self.k,
            self.origin[1] + p[1] * self.k,
        ]
    }
    fn local(self, p: Pos) -> Pos {
        [0, 1].map(|i| {
            (((p[i] - self.origin[i]) / self.k) * 100.)
                .round()
                .clamp(-6553600., 6553600.)
                / 100.
        })
    }
}
fn curve(pts: [Pos; 4], t: f32) -> Pos {
    let u = 1. - t;
    [0, 1].map(|i| {
        u * u * u * pts[0][i]
            + 3. * u * u * t * pts[1][i]
            + 3. * u * t * t * pts[2][i]
            + t * t * t * pts[3][i]
    })
}
impl form::Form {
    fn points(&self, cx: &App) -> Option<[Pos; 4]> {
        let [a, b] = self.curve.ends?;
        let raw = self.fields.first()?.2.read(cx).content.to_string();
        let (c, d) = raw.split_once(';')?;
        Some([a, pair(c)?, pair(d)?, b])
    }
    pub(super) fn overlay(&self, dimensions: Pos, cx: &mut Context<Editor>) -> Option<Div> {
        let pts = self.points(cx)?;
        let handle = self.curve.bounds.clone();
        let overlay = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                handle.set(bounds);
                let Some(t) = Transform::new(bounds, dimensions) else {
                    return;
                };
                let screen = pts.map(|p| t.screen(p));
                let mut dot = |p: Pos, w: f32, color: u32| {
                    if bounds.contains(&point(px(p[0]), px(p[1]))) {
                        window.paint_quad(
                            gpui::fill(
                                Bounds::new(
                                    point(px(p[0] - w / 2.), px(p[1] - w / 2.)),
                                    size(px(w), px(w)),
                                ),
                                rgb(color),
                            )
                            .corner_radii(px(w / 2.)),
                        );
                    }
                };
                for i in 0..=100 {
                    let u = i as f32 / 100.;
                    dot(curve(screen, u), 2.5, 0x5ee3c0);
                    if i % 5 == 0 {
                        for (a, b) in [(0, 1), (3, 2)] {
                            dot(
                                [0, 1].map(|j| screen[a][j] * (1. - u) + screen[b][j] * u),
                                2.,
                                0xffc568,
                            );
                        }
                    }
                }
                for i in [1, 2] {
                    dot(screen[i], 15., 0x15212c);
                    dot(screen[i], 11., if i == 1 { 0xffbd52 } else { 0x75baff });
                }
            },
        )
        .size_full();
        Some(
            div()
                .absolute()
                .inset_0()
                .overflow_hidden()
                .child(overlay)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                        this.curve_event(dimensions, e.position, true, cx)
                    }),
                )
                .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                    if e.pressed_button == Some(MouseButton::Left) {
                        this.curve_event(dimensions, e.position, false, cx)
                    } else if let Some(f) = &mut this.motion_form {
                        f.curve.drag = None;
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseUpEvent, _, _| {
                        if let Some(f) = &mut this.motion_form {
                            f.curve.drag = None;
                        }
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseUpEvent, _, _| {
                        if let Some(f) = &mut this.motion_form {
                            f.curve.drag = None;
                        }
                    }),
                ),
        )
    }
}
impl Editor {
    #[cfg(test)]
    pub(in crate::desktop) fn probe_curve_drag(&mut self, cx: &mut Context<Self>) {
        let form = self.motion_form.as_ref().unwrap();
        let size = [200., 100.];
        let transform = Transform::new(form.curve.bounds.get(), size).unwrap();
        let start = transform.screen([20., 0.]);
        let end = transform.screen([30., 70.]);
        self.curve_event(size, point(px(start[0]), px(start[1])), true, cx);
        self.curve_event(size, point(px(end[0]), px(end[1])), false, cx);
        let form = self.motion_form.as_mut().unwrap();
        form.curve.drag = None;
        assert_eq!(form.points(cx).unwrap()[1], [30., 70.]);
    }
    fn curve_event(
        &mut self,
        dimensions: Pos,
        pos: Point<Pixels>,
        begin: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = &mut self.motion_form else {
            return;
        };
        let Some(mut pts) = form.points(cx) else {
            return;
        };
        let Some(t) = Transform::new(form.curve.bounds.get(), dimensions) else {
            return;
        };
        let mouse = [f32::from(pos.x), f32::from(pos.y)];
        if begin {
            let dist = |i: usize| {
                let p = t.screen(pts[i]);
                (p[0] - mouse[0]).hypot(p[1] - mouse[1])
            };
            form.curve.drag = [1, 2]
                .into_iter()
                .filter(|i| dist(*i) <= 12.)
                .min_by(|a, b| dist(*a).total_cmp(&dist(*b)));
            return;
        }
        let Some(i) = form.curve.drag else { return };
        pts[i] = t.local(mouse);
        let [_, [a, b], [c, d], _] = pts;
        form.fields[0]
            .2
            .update(cx, |f, cx| f.set(format!("{a},{b};{c},{d}"), cx));
        cx.notify();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curve_letterbox_round_trip() {
        let bounds = Bounds::new(point(px(20.), px(40.)), size(px(600.), px(500.)));
        let t = Transform::new(bounds, [200., 100.]).unwrap();
        assert_eq!(t.screen([0., 0.]), [20., 140.]);
        assert_eq!(t.local([320., 290.]), [100., 50.]);
        assert_eq!(
            curve([[0., 0.], [0., 80.], [80., 80.], [80., 0.]], 0.5),
            [40., 60.]
        );
    }
}

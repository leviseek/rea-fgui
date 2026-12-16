//! Overlay controls use the same contain transform as the preview image.
use super::*;
use gpui::{point, size, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point};
type Pos = [f32; 2];
#[derive(Default)]
pub(super) struct Curve {
    pub(super) ends: Option<[Pos; 2]>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    drag: Option<usize>,
    pub(super) path: Option<fgui_model::motion_path::Segments>,
    pub(super) origin: [f64; 2],
    pub(super) active: usize,
    pub(super) linked: bool,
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
impl Curve {
    pub(super) fn join_value(&self) -> String {
        let Some(p) = self.path.as_ref() else {
            return String::new();
        };
        if self.active + 1 >= p.count() {
            return String::new();
        }
        let v = p.knots()[self.active + 1].point;
        format!("{},{}", v[0] + self.origin[0], v[1] + self.origin[1])
    }
    pub(super) fn select_segment(&mut self, i: usize) -> String {
        let path = self.path.as_ref().unwrap();
        self.active = i;
        self.drag = None;
        let row = &path.knots()[i];
        let end = path.knots()[i + 1].point;
        let absolute = |v: [f64; 2]| [0, 1].map(|j| v[j] + self.origin[j]);
        self.ends = Some([row.point, end].map(|p| absolute(p).map(|v| v as f32)));
        let [x, y] = absolute(row.first);
        let [u, v] = absolute(row.second);
        match row.kind {
            0 | 3 => String::new(),
            1 => format!("{x},{y}"),
            _ => format!("{x},{y};{u},{v}"),
        }
    }
}
impl form::Form {
    pub(super) fn edited_path(
        &self,
        cx: &App,
    ) -> Result<fgui_model::motion_path::Segments, String> {
        let mut path = self.curve.path.clone().ok_or("未选择路径")?;
        let i = self.curve.active;
        let row = &path.knots()[i];
        let raw = self.fields[0].2.read(cx).content.to_string();
        let local = |s: &str, original: [f64; 2]| -> Result<[f64; 2], String> {
            let v = fgui_model::motion_path::point(s)?;
            Ok([0, 1].map(|j| {
                if v[j] == self.curve.origin[j] + original[j] {
                    original[j]
                } else {
                    v[j] - self.curve.origin[j]
                }
            }))
        };
        let (l, r) = match row.kind {
            1 => (local(&raw, row.first)?, row.second),
            2 => {
                let (a, b) = raw.split_once(';').ok_or("三次曲线需要两个控制点")?;
                (local(a, row.first)?, local(b, row.second)?)
            }
            _ if raw.is_empty() => (row.first, row.second),
            _ => return Err("直线和样条无独立控制点".into()),
        };
        if matches!(row.kind, 1 | 2) {
            path.handles(i, l, r, self.curve.linked)?;
        }
        if i + 1 < path.count() {
            let field = self.fields.get(1).ok_or("缺少中间点坐标")?;
            let old = path.knots()[i + 1].point;
            let v = local(field.2.read(cx).content.as_ref(), old)?;
            if v != old {
                path.move_join(i, v)?;
            }
        }
        Ok(path)
    }
    fn sync_join(&mut self, cx: &mut Context<Editor>) {
        let value = self.curve.join_value();
        if let Some((_, _, input)) = self.fields.get(1) {
            input.update(cx, |f, cx| f.set(value, cx));
        }
    }
    fn points(&self, cx: &App) -> Option<[Pos; 4]> {
        let [a, b] = self.curve.ends?;
        let raw = self.fields.first()?.2.read(cx).content.to_string();
        if self.curve.path.is_some() {
            let p = self.edited_path(cx).ok()?;
            let i = self.curve.active;
            let k = &p.knots()[i];
            let screen = |pos: [f64; 2]| [0, 1].map(|j| (pos[j] + self.curve.origin[j]) as f32);
            let end = screen(p.knots()[i + 1].point);
            let left = screen(k.first);
            return Some(match k.kind {
                0 | 3 => [a, a, end, end],
                1 => [a, left, left, end],
                _ => [a, left, screen(k.second), end],
            });
        }
        let (c, d) = raw.split_once(';')?;
        Some([a, pair(c)?, pair(d)?, b])
    }
    pub(super) fn overlay(&self, dimensions: Pos, cx: &mut Context<Editor>) -> Option<Div> {
        let pts = self.points(cx)?;
        let index = self.curve.active;
        let origin = self.curve.origin;
        let path = self.edited_path(cx).ok();
        let kind = path.as_ref().map_or(2, |p| p.knots()[index].kind);
        let join = path.as_ref().is_some_and(|p| index + 1 < p.count());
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
                if let Some(path) = &path {
                    for j in 0..path.count() {
                        if j == index {
                            continue;
                        }
                        let steps = (480 / path.count()).clamp(6, 60);
                        for step in 0..=steps {
                            if let Some(pt) = fgui_model::motion_path::sample_span(
                                path.knots(),
                                j,
                                step as f64 / steps as f64,
                            ) {
                                dot(
                                    t.screen([0, 1].map(|k| (pt[k] + origin[k]) as f32)),
                                    2.,
                                    0x92b6c8,
                                );
                            }
                        }
                    }
                }
                for i in 0..=100 {
                    let u = i as f32 / 100.;
                    let p = match kind {
                        0 => {
                            let Some(pt) = path.as_ref().and_then(|v| {
                                fgui_model::motion_path::sample_span(v.knots(), index, u as f64)
                            }) else {
                                continue;
                            };
                            t.screen([0, 1].map(|j| (pt[j] + origin[j]) as f32))
                        }
                        3 => [0, 1].map(|j| screen[0][j] * (1. - u) + screen[3][j] * u),
                        1 => [0, 1].map(|j| {
                            screen[0][j] * (1. - u).powi(2)
                                + 2. * screen[1][j] * u * (1. - u)
                                + screen[3][j] * u * u
                        }),
                        _ => curve(screen, u),
                    };
                    dot(p, 2.5, 0x5ee3c0);
                    if matches!(kind, 1 | 2) && i % 5 == 0 {
                        for (a, b) in [(0, 1), (3, 2)] {
                            dot(
                                [0, 1].map(|j| screen[a][j] * (1. - u) + screen[b][j] * u),
                                2.,
                                0xffc568,
                            );
                        }
                    }
                }
                if join {
                    dot(screen[3], 15., 0x15212c);
                    dot(screen[3], 11., 0x5ee3c0);
                }
                for i in [1, 2]
                    .into_iter()
                    .filter(|&i| kind == 2 || kind == 1 && i == 1)
                {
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
    pub(in crate::desktop) fn path_action(&mut self, action: &str, cx: &mut Context<Self>) {
        let Some(form) = self.motion_form.as_mut() else {
            return;
        };
        let mut index = form.curve.active;
        let result = (|| -> Result<_, String> {
            let mut path = form.edited_path(cx)?;
            match action {
                "上一段" if index > 0 => index -= 1,
                "下一段" if index + 1 < path.count() => index += 1,
                "插入节点" => path.split(index)?,
                "平滑节点" => path.smooth_join(index)?,
                "尖角节点" => {
                    path.break_join(index)?;
                    form.curve.linked = false;
                }
                "移除中间点" => path.remove_join(index)?,
                "镜像手柄" => form.curve.linked = !form.curve.linked,
                "样条" => path.set_kind(index, 0)?,
                "直线" => path.set_kind(index, 3)?,
                "二次" => path.set_kind(index, 1)?,
                "三次" => path.set_kind(index, 2)?,
                _ => return Err("路径段已变化".into()),
            }
            Ok(path)
        })();
        match result {
            Ok(path) => {
                form.curve.path = Some(path);
                let value = form.curve.select_segment(index);
                form.sync_join(cx);
                form.fields[0].2.update(cx, |f, cx| f.set(value, cx));
                form.last = None;
                form.error = None;
            }
            Err(e) => form.error = Some(e),
        }
        cx.notify();
    }
    #[cfg(test)]
    pub(in crate::desktop) fn probe_spline_join(&mut self, cx: &mut Context<Self>) {
        self.path_action("插入节点", cx);
        self.path_action("样条", cx);
        let f = self.motion_form.as_mut().unwrap();
        f.fields[1].2.update(cx, |v, cx| v.set("bad".into(), cx));
        assert!(f.edited_path(cx).is_err());
        f.fields[1]
            .2
            .update(cx, |v, cx| v.set("60.5,31.25".into(), cx));
        self.path_action("下一段", cx);
        self.path_action("样条", cx);
        self.path_action("上一段", cx);
        let f = self.motion_form.as_ref().unwrap();
        assert_eq!(f.curve.join_value(), "60.5,31.25");
        assert_eq!(f.edited_path(cx).unwrap().knots()[0].kind, 0);
    }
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
            let index = form.curve.active;
            let kind = form
                .curve
                .path
                .as_ref()
                .map_or(2, |p| p.knots()[index].kind);
            form.curve.drag = [1, 2, 3]
                .into_iter()
                .filter(|&i| match i {
                    3 => form
                        .curve
                        .path
                        .as_ref()
                        .is_some_and(|p| index + 1 < p.count()),
                    1 => matches!(kind, 1 | 2),
                    _ => kind == 2,
                })
                .filter(|i| dist(*i) <= 12.)
                .min_by(|a, b| dist(*a).total_cmp(&dist(*b)));
            return;
        }
        let Some(i) = form.curve.drag else { return };
        pts[i] = t.local(mouse);
        let [_, [a, b], [c, d], _] = pts;
        let index = form.curve.active;
        let value = if i == 3 {
            let Ok(mut path) = form.edited_path(cx) else {
                return;
            };
            let local = [0, 1].map(|j| f64::from(pts[3][j]) - form.curve.origin[j]);
            if let Err(e) = path.move_join(index, local) {
                form.error = Some(e);
                cx.notify();
                return;
            }
            form.curve.path = Some(path);
            let v = form.curve.select_segment(index);
            form.sync_join(cx);
            form.curve.drag = Some(3);
            form.last = None;
            v
        } else if form
            .curve
            .path
            .as_ref()
            .is_some_and(|p| p.knots()[index].kind == 1)
        {
            format!("{a},{b}")
        } else {
            format!("{a},{b};{c},{d}")
        };
        form.fields[0].2.update(cx, |f, cx| f.set(value, cx));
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

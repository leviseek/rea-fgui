//! Nine-slice preview gestures and content-aware suggestions. Only centre coordinates are persisted.
use super::*;
use gpui::{point, MouseUpEvent};
pub(super) mod compare;
type Rect = Bounds<Pixels>;
#[derive(Clone, Copy)]
struct Placement {
    area: Rect,
    rect: Rect,
    scale: f32,
}
impl Placement {
    fn fit(area: Rect, [w, h]: [i32; 2]) -> Self {
        let scale = 0.76
            * ((f32::from(area.size.width) - 24.).max(1.) / w as f32)
                .min((f32::from(area.size.height) - 24.).max(1.) / h as f32);
        let span = size(px(w as f32 * scale), px(h as f32 * scale));
        let c = area.center();
        Self {
            area,
            rect: Rect::new(point(c.x - span.width * 0.5, c.y - span.height * 0.5), span),
            scale,
        }
    }
    fn corner(self, k: usize) -> Point<Pixels> {
        point(
            if k & 1 == 0 {
                self.rect.left()
            } else {
                self.rect.right()
            },
            if k & 2 == 0 {
                self.rect.top()
            } else {
                self.rect.bottom()
            },
        )
    }
    fn paint_corners(self, w: &mut Window) {
        for k in 0..4 {
            let pos = self.corner(k);
            for (r, color) in [(6., 0x1b3041), (4., 0x70ddff)] {
                w.paint_quad(gpui::fill(
                    Rect::new(
                        point(pos.x - px(r), pos.y - px(r)),
                        size(px(2. * r), px(2. * r)),
                    ),
                    rgb(color),
                ));
            }
        }
    }
    fn hit(self, pos: Point<Pixels>) -> Option<usize> {
        (0..4)
            .map(|k| {
                let c = self.corner(k);
                (k, f32::from(c.x - pos.x).hypot(f32::from(c.y - pos.y)))
            })
            .filter(|(_, r)| *r <= 11.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }
}
#[derive(Clone, Copy)]
struct Drag {
    start: Placement,
    corner: usize,
    press: Point<Pixels>,
    target: [i32; 2],
}
impl Drag {
    fn update(self, at: Point<Pixels>) -> (Placement, [i32; 2]) {
        let mut view = self.start;
        let anchor = view.corner(self.corner ^ 3);
        let left = self.corner & 1 == 0;
        let top = self.corner & 2 == 0;
        let axis = |i: usize, delta: Pixels, reverse: bool, room: Pixels| {
            let max = (f32::from(room - px(8.)) / view.scale)
                .floor()
                .clamp(1., 65536.) as i32;
            let value = self.target[i] as f32
                + f32::from(delta) / view.scale * if reverse { -1. } else { 1. };
            (value.round() as i32).clamp(1, max)
        };
        let w = axis(
            0,
            at.x - self.press.x,
            left,
            if left {
                anchor.x - view.area.left()
            } else {
                view.area.right() - anchor.x
            },
        );
        let h = axis(
            1,
            at.y - self.press.y,
            top,
            if top {
                anchor.y - view.area.top()
            } else {
                view.area.bottom() - anchor.y
            },
        );
        let span = size(px(w as f32 * view.scale), px(h as f32 * view.scale));
        view.rect = Rect::new(
            point(
                if left {
                    anchor.x - span.width
                } else {
                    anchor.x
                },
                if top {
                    anchor.y - span.height
                } else {
                    anchor.y
                },
            ),
            span,
        );
        (view, [w, h])
    }
}
#[derive(Default)]
pub(super) struct Assist {
    comparison: Option<compare::Comparison>,
    pub(super) input: Option<Entity<TextInput>>,
    pub(super) symmetry: [bool; 2],
    last: Rc<Cell<Option<Placement>>>,
    placed: Option<(Placement, [i32; 2])>,
    drag: Option<Drag>,
    pub(super) analysis: Option<Option<Analysis>>,
}
#[derive(Clone, Copy)]
pub(super) struct Analysis {
    pub(super) margins: [i32; 4],
    pub(super) suggestion: [i32; 4],
}
// Prefer a low-contrast band near the centre of the visible region. Compare premultiplied
// colours so that arbitrary RGB in fully transparent padding cannot move the cut.
pub(super) fn analyze(bytes: &[u8], sz: [i32; 2]) -> Option<Analysis> {
    let [w, h] = sz.map(|n| n as usize);
    if w == 0 || h == 0 || bytes.len() != w.checked_mul(h)?.checked_mul(4)? {
        return None;
    }
    let mut lo = [w, h];
    let mut hi = [0, 0];
    for (y, row) in bytes.chunks_exact(w * 4).enumerate() {
        if let Some(x) = row.chunks_exact(4).position(|p| p[3] > 0) {
            lo[0] = lo[0].min(x);
            lo[1] = lo[1].min(y);
            hi[0] = hi[0].max(row.chunks_exact(4).rposition(|p| p[3] > 0)? + 1);
            hi[1] = y + 1;
        }
    }
    if hi[0] == 0 {
        return None;
    }
    let band = |axis: usize| {
        let len = hi[axis] - lo[axis];
        if len <= 2 {
            return (lo[axis], lo[axis] + 1);
        }
        let other = axis ^ 1;
        let step = ((hi[other] - lo[other]) / 96).max(1);
        let pixel = |u: usize, v: usize| {
            let index = if axis == 0 { v * w + u } else { u * w + v };
            &bytes[index * 4..index * 4 + 4]
        };
        let mut best = (f64::INFINITY, lo[axis] + len / 2);
        for u in lo[axis] + (len / 5).max(1)..hi[axis] - (len / 5).max(1) {
            let mut sum = 0.;
            let mut count = 0.;
            let mut visible = false;
            for v in (lo[other]..hi[other]).step_by(step) {
                let mid = pixel(u, v);
                visible |= mid[3] > 0;
                for side in [pixel(u - 1, v), pixel(u + 1, v)] {
                    sum += mid[3].abs_diff(side[3]) as f64;
                    for c in 0..3 {
                        sum += (mid[c] as f64 * mid[3] as f64 - side[c] as f64 * side[3] as f64)
                            .abs()
                            / 255.;
                    }
                }
                count += 1.;
            }
            let distance = ((u - lo[axis]) as f64 + 0.5) / len as f64 - 0.5;
            let score = sum / count + distance.abs() * 6. + if visible { 0. } else { 4096. };
            if score < best.0 {
                best = (score, u);
            }
        }
        (best.1, best.1 + 1)
    };
    let (x, r) = band(0);
    let (y, b) = band(1);
    Some(Analysis {
        margins: [
            lo[0] as i32,
            lo[1] as i32,
            (w - hi[0]) as i32,
            (h - hi[1]) as i32,
        ],
        suggestion: [x as i32, y as i32, r as i32, b as i32],
    })
}
fn mirror(mut e: [i32; 4], sz: [i32; 2], axis: usize, far: bool) -> [i32; 4] {
    let side = if far { sz[axis] - e[axis + 2] } else { e[axis] };
    let pad = side.clamp(0, (sz[axis] - 1) / 2);
    e[axis] = pad;
    e[axis + 2] = sz[axis] - pad;
    e
}
pub(super) fn symmetric(raw: &str, sz: [i32; 2], axis: usize, far: bool) -> String {
    nine::describe(nine::center(mirror(edges(raw, sz), sz, axis, far)))
}
impl Assist {
    pub(super) fn target(&self, cx: &App) -> Option<[i32; 2]> {
        let s = self.input.as_ref()?.read(cx).content.as_ref();
        let (x, y) = s.split_once(',')?;
        let sz = [x.trim().parse().ok()?, y.trim().parse().ok()?];
        sz.iter().all(|n| (1..=65536).contains(n)).then_some(sz)
    }
}
impl Editor {
    pub(super) fn start_assist(&mut self, cx: &mut Context<Self>) {
        self.pickers.assist = Assist::default();
        let Some((frame, sz)) = self.pickers.image.clone() else {
            return;
        };
        let input = cx.new(|cx| TextInput::new("宽,高", cx));
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        self.pickers.assist.input = Some(input);
        self.set_target(sz.map(|n| (n * 2).min(65536)), cx);
        cx.spawn(async move |this, cx| {
            let pixels = frame.clone();
            let result = cx
                .background_executor()
                .spawn(async move { analyze(pixels.as_bytes(0)?, sz) })
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.pickers
                    .image
                    .as_ref()
                    .is_some_and(|(current, _)| Arc::ptr_eq(current, &frame))
                {
                    s.pickers.assist.analysis = Some(result);
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub(super) fn set_target(&mut self, sz: [i32; 2], cx: &mut Context<Self>) {
        self.pickers.assist.placed = None;
        self.pickers.assist.drag = None;
        if let Some(input) = &self.pickers.assist.input {
            input.update(cx, |v, cx| v.set(format!("{},{}", sz[0], sz[1]), cx));
        }
        cx.notify();
    }
    fn move_preview(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(d) = self.pickers.assist.drag else {
            return;
        };
        let (view, target) = d.update(pos);
        let a = &mut self.pickers.assist;
        a.placed = Some((view, target));
        if a.target(cx) != Some(target) {
            a.input.as_ref().unwrap().update(cx, |v, cx| {
                v.set(format!("{},{}", target[0], target[1]), cx)
            });
        }
        cx.notify();
    }
    pub(super) fn stretch_panel(
        &self,
        frame: Arc<RenderImage>,
        sz: [i32; 2],
        grid: [i32; 4],
        target: [i32; 2],
        cx: &mut Context<Self>,
    ) -> Div {
        let a = &self.pickers.assist;
        let marks = self
            .checking_grid()
            .then(|| compare::seams::preview_marks(&frame, sz, target, grid));
        let last = a.last.clone();
        let painted = last.clone();
        let placed = a.placed;
        let owner = cx.weak_entity();
        div()
            .debug_selector(|| "nine-result".into())
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(rgb(0x202328))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    let Some(start) = last.get() else {
                        return;
                    };
                    let Some(corner) = start.hit(e.position) else {
                        return;
                    };
                    s.pickers.assist.drag = Some(Drag {
                        start,
                        corner,
                        press: e.position,
                        target,
                    });
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |area, _, w, _| {
                        let view = placed
                            .filter(|(v, sz)| v.area == area && *sz == target)
                            .map(|(v, _)| v)
                            .unwrap_or_else(|| Placement::fit(area, target));
                        painted.set(Some(view));
                        w.with_content_mask(Some(gpui::ContentMask { bounds: view.rect }), |w| {
                            nine::paint_slices(w, view.rect, &frame, sz, target, grid);
                            if let Some(marks) = &marks {
                                for m in marks {
                                    m.paint(w, view);
                                }
                            }
                        });
                        view.paint_corners(w);
                        let moving = owner.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                            if phase.capture() {
                                let _ = moving.update(cx, |s, cx| {
                                    if s.pickers.assist.drag.is_some() {
                                        if e.pressed_button == Some(MouseButton::Left) {
                                            s.move_preview(e.position, cx);
                                        } else {
                                            s.pickers.assist.drag = None;
                                        }
                                    }
                                });
                            }
                        });
                        w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                            if phase.capture() && e.button == MouseButton::Left {
                                let _ = owner.update(cx, |s, cx| {
                                    if s.pickers.assist.drag.is_some() {
                                        s.move_preview(e.position, cx);
                                        s.pickers.assist.drag = None;
                                        cx.notify();
                                    }
                                });
                            }
                        });
                    },
                )
                .size_full(),
            )
    }
    pub(super) fn assist_bar(
        &self,
        sz: [i32; 2],
        grid: Option<[i32; 4]>,
        cx: &mut Context<Self>,
    ) -> Div {
        let a = &self.pickers.assist;
        let info = match a.analysis {
            None => "正在分析边距…".into(),
            Some(None) => "全透明，无推荐".into(),
            Some(Some(data)) => format!("透明边距 左/上/右/下  {}", nine::describe(data.margins)),
        };
        let mut bar = div().flex().flex_wrap().items_center().gap_2().child(info);
        if let Some(data) = a.analysis.flatten() {
            bar = bar.child(
                button("采用推荐")
                    .debug_selector(|| "nine-suggest".into())
                    .on_click(cx.listener(move |s, _, _, cx| {
                        let mut e = data.suggestion;
                        for axis in 0..2 {
                            if s.pickers.assist.symmetry[axis] {
                                e = mirror(e, sz, axis, false);
                            }
                        }
                        s.value
                            .update(cx, |v, cx| v.set(nine::describe(nine::center(e)), cx));
                        s.status.clear();
                        cx.notify();
                    })),
            );
        }
        for (axis, label) in ["左右对称", "上下对称"].into_iter().enumerate() {
            bar = bar.child(
                button(label)
                    .debug_selector(move || format!("nine-sym-{axis}"))
                    .when(a.symmetry[axis], |s| s.bg(rgb(0x37668c)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        let on = &mut s.pickers.assist.symmetry[axis];
                        *on = !*on;
                        if *on {
                            let value =
                                symmetric(s.value.read(cx).content.as_ref(), sz, axis, false);
                            s.value.update(cx, |v, cx| v.set(value, cx));
                        }
                        cx.notify();
                    })),
            );
        }
        bar.child(
            button("复制切线")
                .debug_selector(|| "nine-copy".into())
                .when(grid.is_none(), |v| v.opacity(0.4))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some([x, y, r, b]) = grid {
                        s.pickers.copied = Some([x, y, sz[0] - r, sz[1] - b]);
                        s.status = "已复制四边固定宽度".into();
                        cx.notify();
                    }
                })),
        )
        .child(
            button("粘贴切线")
                .debug_selector(|| "nine-paste".into())
                .when(self.pickers.copied.is_none(), |v| v.opacity(0.4))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if let Some([x, y, r, b]) = s.pickers.copied {
                        if x + r >= sz[0] || y + b >= sz[1] {
                            s.status = "目标图太小，无法保留这组边距".into();
                        } else {
                            s.pickers.assist.symmetry = [false; 2];
                            s.value.update(cx, |v, cx| {
                                v.set(nine::describe([x, y, sz[0] - x - r, sz[1] - y - b]), cx)
                            });
                            s.status = "已粘贴，请预览后保存".into();
                        }
                        cx.notify();
                    }
                })),
        )
    }
    #[cfg(test)]
    pub(in crate::desktop) fn preview_corners(&self) -> ([Point<Pixels>; 4], [i32; 2]) {
        let v = self.pickers.assist.last.get().unwrap();
        (
            std::array::from_fn(|i| v.corner(i)),
            self.pickers.assist.placed.map_or([0; 2], |p| p.1),
        )
    }
    #[cfg(test)]
    pub(in crate::desktop) fn preview_input(&self) -> Entity<TextInput> {
        self.pickers.assist.input.as_ref().unwrap().clone()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nine_assist_transparency_and_symmetry() {
        let mut pixels = vec![0; 12 * 9 * 4];
        assert!(analyze(&pixels, [12, 9]).is_none());
        for y in 1..7 {
            for x in 2..9 {
                pixels[(y * 12 + x) * 4 + 3] = 255;
            }
        }
        let a = analyze(&pixels, [12, 9]).unwrap();
        assert_eq!(a.margins, [2, 1, 3, 2]);
        assert_eq!(a.suggestion, [5, 3, 6, 4]);
        assert_eq!(mirror([2, 1, 9, 7], [12, 9], 0, true), [3, 1, 9, 7]);
        assert_eq!(mirror([7, 1, 9, 7], [12, 9], 0, false), [5, 1, 7, 7]);
    }
}

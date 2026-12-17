//! Inspection gestures share one image-space center across all comparison modes.
pub(super) mod probe;
use super::{button, div, px, rgb, Arc, Context, Div, Editor, Plan, RenderImage};
use gpui::{point, prelude::*, size, Bounds, MouseButton, Pixels, Point, Window};
type Rect = Bounds<Pixels>;
type Pos = Point<Pixels>;

#[derive(Clone, Copy)]
pub(super) struct Viewport {
    loupe: probe::loupe::Loupe,
    zoom: f32,
    center: [f32; 2],
    drag: Option<Drag>,
}
#[derive(Clone, Copy)]
enum Drag {
    Pending { origin: Pos },
    Divider,
    Pan { origin: Pos, center: [f32; 2] },
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            loupe: Default::default(),
            zoom: 1.,
            center: [0.5; 2],
            drag: None,
        }
    }
}
#[derive(Clone, Copy)]
struct Layout {
    image: [f32; 2],
    paired: bool,
    slider: bool,
}
impl Layout {
    fn pane(self, area: Rect, right: bool) -> Rect {
        if !self.paired {
            return area;
        }
        let width = ((f32::from(area.size.width) - 8.) / 2.).max(1.);
        let mut pane = area;
        pane.size.width = px(width);
        if right {
            pane.origin.x += px(width + 8.);
        }
        pane
    }
    fn extent(self, pane: Rect, zoom: f32) -> [f32; 2] {
        let scale = (f32::from(pane.size.width) / self.image[0])
            .min(f32::from(pane.size.height) / self.image[1])
            * zoom;
        self.image.map(|n| (n * scale).max(1.))
    }
    fn destination(self, pane: Rect, v: Viewport) -> Rect {
        let [width, height] = self.extent(pane, v.zoom);
        let p = pane.center();
        Bounds::new(
            point(
                p.x - px(v.center[0] * width),
                p.y - px(v.center[1] * height),
            ),
            size(px(width), px(height)),
        )
    }
}
fn delta(p: Pos, origin: Pos) -> [f32; 2] {
    [f32::from(p.x - origin.x), f32::from(p.y - origin.y)]
}
impl Viewport {
    pub(super) fn stop(&mut self) {
        self.drag = None;
    }
    #[cfg(test)]
    pub(super) fn dragging(self) -> bool {
        self.drag.is_some()
    }
    fn zoom_at(&mut self, layout: Layout, pane: Rect, at: Pos, factor: f32) {
        if self.drag.is_some() {
            return;
        }
        let next = (self.zoom * factor).clamp(1., 16.);
        if next == 1. {
            *self = Self {
                loupe: self.loupe,
                ..Self::default()
            };
            return;
        }
        let old = layout.extent(pane, self.zoom);
        let new = layout.extent(pane, next);
        let offset = delta(at, pane.center());
        for (i, x) in self.center.iter_mut().enumerate() {
            *x = (*x + offset[i] * (1. / old[i] - 1. / new[i])).clamp(0., 1.);
        }
        self.zoom = next;
    }
    fn track(&mut self, layout: Layout, area: Rect, at: Pos, split: &mut f32) {
        if let Some(Drag::Pending { origin }) = self.drag {
            let [dx, dy] = delta(at, origin);
            if dx * dx + dy * dy < 9. {
                return;
            }
            let dist = delta(origin, area.origin)[0] - *split * f32::from(area.size.width);
            self.drag = if layout.slider && (self.zoom == 1. || dist.abs() <= 10.) {
                Some(Drag::Divider)
            } else if self.zoom > 1. {
                Some(Drag::Pan {
                    origin,
                    center: self.center,
                })
            } else {
                None
            };
        }
        match self.drag {
            Some(Drag::Divider) => {
                *split = (f32::from(at.x - area.origin.x) / f32::from(area.size.width).max(1.))
                    .clamp(0., 1.)
            }
            Some(Drag::Pan { origin, center }) => {
                let ext = layout.extent(layout.pane(area, false), self.zoom);
                let d = delta(at, origin);
                for (i, x) in self.center.iter_mut().enumerate() {
                    *x = (center[i] - d[i] / ext[i]).clamp(0., 1.);
                }
            }
            Some(Drag::Pending { .. }) | None => {}
        }
    }
}
// Clip each layer after applying the same transform, including the transparent mask.
fn layer(
    image: &Arc<RenderImage>,
    layout: Layout,
    v: Viewport,
    right: bool,
    clip: Option<f32>,
) -> Div {
    let data = image.clone();
    div().absolute().inset_0().child(
        gpui::canvas(
            |_, _, _| (),
            move |area, _, w, _| {
                let pane = layout.pane(area, right);
                let mut bounds = pane;
                if let Some(split) = clip {
                    bounds.size.width = px(f32::from(pane.size.width) * split);
                }
                if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
                    return;
                }
                w.with_content_mask(Some(gpui::ContentMask { bounds }), |w| {
                    if clip.is_some() {
                        w.paint_quad(gpui::fill(bounds, rgb(0x151b21)));
                    }
                    let _ = w.paint_image(
                        layout.destination(pane, v),
                        Default::default(),
                        data,
                        0,
                        false,
                    );
                });
            },
        )
        .size_full(),
    )
}
// Project the half-open source bounds into each pane before clipping, including at 16×.
fn outline(layout: Layout, v: Viewport, [x, y, right, bottom]: [u32; 4]) -> Div {
    div().absolute().inset_0().child(
        gpui::canvas(
            |_, _, _| (),
            move |area, _, w, _| {
                for second in [false, true]
                    .into_iter()
                    .take(if layout.paired { 2 } else { 1 })
                {
                    let bounds = layout.pane(area, second);
                    let dest = layout.destination(bounds, v);
                    let sx = f32::from(dest.size.width) / layout.image[0];
                    let sy = f32::from(dest.size.height) / layout.image[1];
                    let origin = point(
                        dest.origin.x + px(x as f32 * sx),
                        dest.origin.y + px(y as f32 * sy),
                    );
                    let width = px((right - x) as f32 * sx);
                    let height = px((bottom - y) as f32 * sy);
                    w.with_content_mask(Some(gpui::ContentMask { bounds }), |w| {
                        for (pad, color) in [(3., 0x102333), (2., 0x65e6ff)] {
                            let a = px(pad);
                            let pos = point(origin.x - a, origin.y - a);
                            let span = size(width + a + a, height + a + a);
                            for rect in [
                                Bounds::new(pos, size(span.width, a)),
                                Bounds::new(point(pos.x, origin.y + height), size(span.width, a)),
                                Bounds::new(pos, size(a, span.height)),
                                Bounds::new(point(origin.x + width, pos.y), size(a, span.height)),
                            ] {
                                w.paint_quad(gpui::fill(rect, rgb(color)));
                            }
                        }
                    });
                }
            },
        )
        .size_full(),
    )
}
fn events(editor: gpui::WeakEntity<Editor>, layout: Layout, area: Rect, w: &mut Window) {
    probe::events(editor.clone(), layout, area, w);
    let wheel = editor.clone();
    w.on_mouse_event(move |e: &gpui::ScrollWheelEvent, phase, _, cx| {
        if !phase.capture() || !area.contains(&e.position) {
            return;
        }
        let y = f32::from(e.delta.pixel_delta(px(24.)).y);
        if y == 0. || !y.is_finite() {
            return;
        }
        let pane = layout.pane(area, e.position.x > area.center().x);
        if !pane.contains(&e.position) {
            return;
        }
        let _ = wheel.update(cx, |v, cx| {
            if let Some(p) = v.skin_plan() {
                p.viewport
                    .zoom_at(layout, pane, e.position, (y / 120.).clamp(-4., 4.).exp2());
                cx.notify();
                cx.stop_propagation();
            }
        });
    });
    let down = editor.clone();
    w.on_mouse_event(move |e: &gpui::MouseDownEvent, phase, _, cx| {
        if !phase.capture() || e.button != MouseButton::Left || !area.contains(&e.position) {
            return;
        }
        let _ = down.update(cx, |v, cx| {
            if let Some(p) = v.skin_plan() {
                let view = &mut p.viewport;
                if e.click_count >= 2 {
                    *view = Viewport {
                        loupe: view.loupe,
                        ..Viewport::default()
                    };
                } else {
                    if layout.slider
                        && view.zoom == 1.
                        && !layout
                            .pixel(area, *view, e.position)
                            .is_some_and(|at| p.difference.has_region(at))
                    {
                        view.drag = Some(Drag::Divider);
                        view.track(layout, area, e.position, &mut p.split);
                    } else {
                        view.drag = Some(Drag::Pending { origin: e.position });
                    }
                }
                cx.notify();
            }
        });
    });
    let moving = editor.clone();
    w.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
        if phase.capture() {
            let _ = moving.update(cx, |v, cx| {
                if let Some(p) = v.skin_plan().filter(|p| p.viewport.drag.is_some()) {
                    if e.pressed_button == Some(MouseButton::Left) {
                        p.viewport.track(layout, area, e.position, &mut p.split);
                    } else {
                        p.viewport.stop();
                    }
                    cx.notify();
                }
            });
        }
    });
    w.on_mouse_event(move |e: &gpui::MouseUpEvent, phase, _, cx| {
        if phase.capture() && e.button == MouseButton::Left {
            let _ = editor.update(cx, |v, cx| {
                if let Some(p) = v.skin_plan().filter(|p| p.viewport.drag.is_some()) {
                    p.viewport.track(layout, area, e.position, &mut p.split);
                    if let Some(Drag::Pending { origin }) = p.viewport.drag {
                        if let Some(at) = layout
                            .pixel(area, p.viewport, origin)
                            .filter(|at| p.difference.pick_region(*at))
                        {
                            p.focus_region(at);
                        } else if layout.slider && p.viewport.zoom == 1. {
                            p.viewport.drag = Some(Drag::Divider);
                            p.viewport.track(layout, area, e.position, &mut p.split);
                        }
                    }
                    p.viewport.stop();
                    cx.notify();
                }
            });
        }
    });
}
impl Editor {
    fn skin_plan(&mut self) -> Option<&mut Plan> {
        self.batch_skin.as_mut()?.plan.as_mut()
    }
    #[cfg(test)]
    pub(in crate::desktop) fn skin_inspection(&self) -> (f32, [f32; 2]) {
        let view = self
            .batch_skin
            .as_ref()
            .unwrap()
            .plan
            .as_ref()
            .unwrap()
            .viewport;
        (view.zoom, view.center)
    }
}
impl Plan {
    pub(super) fn inspection_bar(&self, cx: &mut Context<Editor>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .items_center()
            .text_xs()
            .child(format!("适配 ×{:.2}", self.viewport.zoom))
            .child(
                button("恢复适配")
                    .debug_selector(|| "skin-fit".into())
                    .on_click(cx.listener(|v, _, _, cx| {
                        if let Some(p) = v.skin_plan() {
                            p.viewport = Viewport {
                                loupe: p.viewport.loupe,
                                ..Viewport::default()
                            };
                            cx.notify();
                        }
                    })),
            )
            .child("单击差异定位 · 滚轮缩放 · 拖动平移 · 双击复位")
            .child(self.loupe_controls(cx))
    }
    pub(super) fn compare(&self, cx: &mut Context<Editor>) -> Div {
        let mut area = div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden();
        let (Some(before), Some(after)) = (&self.before, &self.image) else {
            return area;
        };
        let diff = self.difference.active();
        let v = self.viewport;
        let layout = Layout {
            image: self.image_size,
            paired: !diff && self.side_by_side,
            slider: !diff && !self.side_by_side,
        };
        if diff {
            let (overlay, mask, opacity) = self.difference.layers();
            if overlay {
                area = area.child(layer(after, layout, v, false, None));
            }
            if let Some(mask) = mask {
                area = area.child(layer(mask, layout, v, false, None).opacity(opacity));
            }
        } else if layout.paired {
            area = area
                .child(layer(before, layout, v, false, None))
                .child(layer(after, layout, v, true, None));
        } else {
            area = area
                .child(layer(after, layout, v, false, None))
                .child(layer(before, layout, v, false, Some(self.split)))
                .child(
                    div()
                        .absolute()
                        .left(gpui::relative(self.split))
                        .top_0()
                        .bottom_0()
                        .w(px(2.))
                        .bg(rgb(0x8fcaff))
                        .child(
                            div()
                                .absolute()
                                .top(gpui::relative(0.5))
                                .left(px(-13.))
                                .w(px(28.))
                                .text_center()
                                .rounded_md()
                                .bg(rgb(0x335e84))
                                .child("↔"),
                        ),
                );
        }
        if let Some(region) = self.difference.region_outline() {
            area = area.child(outline(layout, v, region));
        } else {
            area = self.loupe_view(area, layout);
        }
        let editor = cx.weak_entity();
        area = area.child(
            div()
                .id("skin-divider")
                .debug_selector(|| "skin-divider".into())
                .absolute()
                .inset_0()
                .when(v.zoom > 1., |d| d.cursor(gpui::CursorStyle::OpenHand))
                .when(layout.slider && v.zoom == 1., |d| {
                    d.cursor(gpui::CursorStyle::ResizeLeftRight)
                })
                .child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, _, w, _| events(editor, layout, bounds, w),
                    )
                    .size_full(),
                ),
        );
        if layout.slider && v.zoom > 1. {
            area = area.child(
                div()
                    .absolute()
                    .left(gpui::relative(self.split))
                    .top_0()
                    .bottom_0()
                    .child(
                        div()
                            .absolute()
                            .left(px(-10.))
                            .w(px(20.))
                            .h_full()
                            .cursor(gpui::CursorStyle::ResizeLeftRight),
                    ),
            );
        }
        area
    }
}
#[test]
fn skin_inspection_anchor_and_paired_alignment() {
    let area = Bounds::new(point(px(20.), px(50.)), size(px(808.), px(400.)));
    let layout = Layout {
        image: [200., 120.],
        paired: true,
        slider: false,
    };
    let mut v = Viewport::default();
    let right = layout.pane(area, true);
    let anchor = point(right.center().x + px(80.), right.center().y - px(45.));
    let sample = |view| {
        let rect = layout.destination(right, view);
        let d = delta(anchor, rect.origin);
        [
            d[0] / f32::from(rect.size.width),
            d[1] / f32::from(rect.size.height),
        ]
    };
    let old = sample(v);
    v.zoom_at(layout, right, anchor, 4.);
    let now = sample(v);
    for (a, b) in old.into_iter().zip(now) {
        assert!((a - b).abs() < 0.0001);
    }
    let a = layout.destination(layout.pane(area, false), v);
    let b = layout.destination(right, v);
    assert_eq!(a.size, b.size);
    assert_eq!(delta(b.origin, a.origin), [408., 0.]);
    v.zoom_at(layout, right, anchor, 64.);
    assert_eq!(v.zoom, 16.);
    v.zoom_at(layout, right, anchor, 0.01);
    assert_eq!(v.center, [0.5; 2]);
}

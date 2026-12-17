//! Image coordinates, sample values and guide positions refer to the original decoded asset.
use super::*;
use std::{cell::Cell, rc::Rc};
type Rect = [u32; 4]; // half-open edges
#[derive(Default)]
pub(in crate::desktop::resource_preview) struct Picture {
    pub(in crate::desktop::resource_preview) requested: bool,
    pub(in crate::desktop::resource_preview) grid: Option<[i32; 4]>,
    image: Option<Arc<RenderImage>>,
    alpha: Option<Option<Rect>>,
    position: Option<Pos>,
    show_grid: bool,
    show_bounds: bool,
    area: Rc<Cell<Option<Area>>>,
}
#[cfg(test)]
thread_local! {static READING:std::cell::RefCell<String>=const {std::cell::RefCell::new(String::new())};}
#[cfg(test)]
pub(in crate::desktop) fn reading() -> String {
    READING.with(|r| r.borrow().clone())
}
fn ink(bytes: &[u8], width: u32) -> Option<Rect> {
    if width == 0 {
        return None;
    }
    let mut bounds = [u32::MAX, u32::MAX, 0, 0];
    for (y, row) in bytes.chunks_exact(width as usize * 4).enumerate() {
        let Some(left) = row.chunks_exact(4).position(|p| p[3] != 0) else {
            continue;
        };
        let right = row.chunks_exact(4).rposition(|p| p[3] != 0).unwrap();
        bounds[0] = bounds[0].min(left as u32);
        bounds[1] = bounds[1].min(y as u32);
        bounds[2] = bounds[2].max(right as u32 + 1);
        bounds[3] = y as u32 + 1;
    }
    (bounds[3] > 0).then_some(bounds)
}
fn cuts([x, y, w, h]: [i32; 4], [iw, ih]: [u32; 2]) -> Option<Rect> {
    let right = x.checked_add(w)?;
    let bottom = y.checked_add(h)?;
    (x >= 0 && y >= 0 && w > 0 && h > 0 && right as u32 <= iw && bottom as u32 <= ih).then_some([
        x as u32,
        y as u32,
        right as u32,
        bottom as u32,
    ])
}
fn dims(image: &RenderImage) -> [u32; 2] {
    let s = image.size(0);
    [s.width.0 as u32, s.height.0 as u32]
}
fn fitted(a: Area, [w, h]: [u32; 2]) -> f32 {
    (f32::from(a.size.width) / w as f32)
        .min(f32::from(a.size.height) / h as f32)
        .max(0.000001)
}
fn dest(a: Area, sz: [u32; 2], view: Inspection) -> Area {
    let scale = if view.native {
        1.
    } else {
        fitted(a, sz) * view.zoom
    };
    let [w, h] = sz.map(|n| px(n as f32 * scale));
    let c = a.center();
    let mut p = point(
        c.x - w * 0.5 + a.size.width * view.offset[0],
        c.y - h * 0.5 + a.size.height * view.offset[1],
    );
    if view.native {
        p.x =
            p.x.clamp(a.left().min(a.right() - w), a.left().max(a.right() - w))
                .round();
        p.y =
            p.y.clamp(a.top().min(a.bottom() - h), a.top().max(a.bottom() - h))
                .round();
    }
    Bounds::new(p, size(w, h))
}
fn pixel(dst: Area, pos: Pos, sz: [u32; 2]) -> Option<[u32; 2]> {
    if pos.x < dst.left() || pos.x >= dst.right() || pos.y < dst.top() || pos.y >= dst.bottom() {
        return None;
    }
    let point = [
        (f32::from(pos.x - dst.left()) * sz[0] as f32 / f32::from(dst.size.width)) as u32,
        (f32::from(pos.y - dst.top()) * sz[1] as f32 / f32::from(dst.size.height)) as u32,
    ];
    (point[0] < sz[0] && point[1] < sz[1]).then_some(point)
}
fn marker(w: &mut Window, dst: Area, sz: [u32; 2], r: Rect, grid: bool) {
    let x = |n| dst.left() + dst.size.width * (n as f32 / sz[0] as f32);
    let y = |n| dst.top() + dst.size.height * (n as f32 / sz[1] as f32);
    let left = x(r[0]);
    let top = y(r[1]);
    let right = x(r[2]);
    let bottom = y(r[3]);
    let color = if grid { 0x53dbff } else { 0xffbb4c };
    let horizontal = if grid {
        (dst.left(), dst.size.width)
    } else {
        (left, right - left)
    };
    let vertical = if grid {
        (dst.top(), dst.size.height)
    } else {
        (top, bottom - top)
    };
    for x in [left, right.min(dst.right() - px(1.))] {
        w.paint_quad(gpui::fill(
            Bounds::new(point(x, vertical.0), size(px(1.), vertical.1)),
            rgb(color),
        ));
    }
    for y in [top, bottom.min(dst.bottom() - px(1.))] {
        w.paint_quad(gpui::fill(
            Bounds::new(point(horizontal.0, y), size(horizontal.1, px(1.))),
            rgb(color),
        ));
    }
}
impl Sample {
    pub(in crate::desktop::resource_preview) fn image_dock(
        &mut self,
        data: Arc<RenderImage>,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = self.dock.as_ref().unwrap().clone();
        let view = *state.read(cx);
        let sz = dims(&data);
        let pic = &mut self.picture;
        if !pic
            .image
            .as_ref()
            .is_some_and(|old| Arc::ptr_eq(old, &data))
        {
            pic.image = Some(data.clone());
            pic.alpha = None;
            let frame = data.clone();
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move { ink(frame.as_bytes(0)?, sz[0]) })
                    .await;
                let _ = this.update(cx, |v, cx| {
                    if v.picture
                        .image
                        .as_ref()
                        .is_some_and(|old| Arc::ptr_eq(old, &data))
                    {
                        v.picture.alpha = Some(result);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        let data = pic.image.as_ref().unwrap().clone();
        let grid = pic.grid.and_then(|g| cuts(g, sz));
        let outline = pic.alpha.flatten();
        let show_grid = pic.show_grid;
        let show_bounds = pic.show_bounds;
        let area = pic.area.clone();
        let pointer = pic.position;
        let sample = area.get().and_then(|a| {
            let pos = pointer?;
            if !a.contains(&pos) {
                return None;
            }
            let [x, y] = pixel(dest(a, sz, view), pos, sz)?;
            let k = (y as usize * sz[0] as usize + x as usize) * 4;
            let [b, g, r, a]: [u8; 4] = data.as_bytes(0)?.get(k..k + 4)?.try_into().ok()?;
            Some(format!("({x},{y})  RGBA {r},{g},{b},{a}"))
        });
        let info = sample.unwrap_or_else(|| {
            if show_bounds {
                match pic.alpha {
                    Some(Some([x, y, r, b])) => format!("边界 ({x},{y})  {} × {}", r - x, b - y),
                    Some(None) => "全透明".into(),
                    None => "计算边界…".into(),
                }
            } else {
                format!("{} × {}  ·  悬停取色", sz[0], sz[1])
            }
        });
        let toggle = state.clone();
        let mut buttons = div()
            .flex()
            .gap(px(3.))
            .flex_none()
            .items_center()
            .h(px(24.))
            .child(
                control("image-native", "1:1")
                    .when(view.native, |s| s.bg(rgb(0x356687)))
                    .on_click(move |_, _, cx| {
                        toggle.update(cx, |v, cx| {
                            let native = !v.native;
                            v.reset();
                            v.native = native;
                            cx.notify();
                        })
                    }),
            )
            .child(
                control("image-alpha", "边界")
                    .when(show_bounds, |s| s.bg(rgb(0x895a22)))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.picture.show_bounds = !s.picture.show_bounds;
                        cx.notify();
                    })),
            );
        if grid.is_some() {
            buttons = buttons.child(
                control("image-grid", "九宫格")
                    .when(show_grid, |s| s.bg(rgb(0x24657c)))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.picture.show_grid = !s.picture.show_grid;
                        cx.notify();
                    })),
            );
        }
        let zoom = state.clone();
        let down = state.clone();
        let weak = state.downgrade();
        let bounds = area.clone();
        let viewport = div()
            .id("dock-viewport")
            .debug_selector(|| "dock-viewport".to_string())
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .on_hover(cx.listener(|s, inside, _, cx| {
                if !inside {
                    s.picture.position = None;
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(|s, e: &gpui::MouseMoveEvent, _, cx| {
                s.picture.position = Some(e.position);
                cx.notify();
            }))
            .on_scroll_wheel(move |e, _, cx| {
                if let Some(a) = bounds.get() {
                    zoom.update(cx, |v, cx| {
                        if v.native {
                            v.native = false;
                            v.zoom = 1. / fitted(a, sz);
                        }
                        v.wheel(a, e.position, f32::from(e.delta.pixel_delta(px(24.)).y));
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            })
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                down.update(cx, |v, cx| {
                    if e.click_count >= 2 {
                        v.reset();
                    } else if v.zoom > 1. || v.native {
                        v.drag = Some((e.position, v.offset));
                    }
                    cx.notify();
                });
                cx.stop_propagation();
            })
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |a, _, w, _| {
                        area.set(Some(a));
                        view.background(a, w);
                        let dst = dest(a, sz, view);
                        w.with_content_mask(Some(gpui::ContentMask { bounds: a }), |w| {
                            let _ = w.paint_image(dst, Default::default(), data, 0, false);
                            if let Some(r) = outline.filter(|_| show_bounds) {
                                marker(w, dst, sz, r, false);
                            }
                            if let Some(r) = grid.filter(|_| show_grid) {
                                marker(w, dst, sz, r, true);
                            }
                        });
                        if view.drag.is_some() {
                            events(weak, a, w);
                        }
                    },
                )
                .size_full(),
            );
        #[cfg(test)]
        READING.with(|r| r.replace(info.clone()));
        let title = info.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(buttons)
            .child(viewport)
            .child(
                div()
                    .debug_selector(move || format!("pixel-{title}"))
                    .flex_none()
                    .h(px(18.))
                    .text_color(rgb(0xcdd8e4))
                    .text_size(px(11.))
                    .truncate()
                    .child(info),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_sample_edges() {
        let a = Area::new(point(px(10.), px(20.)), size(px(200.), px(100.)));
        let mut v = Inspection::default();
        let d = dest(a, [20, 20], v);
        assert_eq!(pixel(d, point(px(59.), px(20.)), [20, 20]), None);
        assert_eq!(
            pixel(d, point(px(159.), px(119.)), [20, 20]),
            Some([19, 19])
        );
        v.native = true;
        assert_eq!(dest(a, [20, 20], v).size, size(px(20.), px(20.)));
        assert_eq!(ink(&[0; 32], 4), None);
        let mut data = [0; 32];
        data[7] = 1;
        data[27] = 128;
        assert_eq!(ink(&data, 4), Some([1, 0, 3, 2]));
        assert_eq!(cuts([1, 2, 4, 3], [10, 8]), Some([1, 2, 5, 5]));
        assert_eq!(cuts([1, 2, i32::MAX, 3], [10, 8]), None);
    }
}

//! Invert the preview transform; always read the original frames, never the highlight layer.
use super::{
    div, px, rgb, Context, Div, Editor, Layout, Plan, Pos, Rect, RenderImage, Viewport, Window,
};
use crate::desktop::stage::palette;
use gpui::prelude::*;
pub(super) mod loupe;
type Pixel = [usize; 2];
type Color = [u8; 4];
#[derive(Default)]
pub(in crate::desktop::stage::colors::batch) struct Probe {
    at: Option<Pixel>,
    pinned: bool,
    copied: Option<&'static str>,
}
impl Layout {
    pub(super) fn pixel(self, area: Rect, view: Viewport, mouse: Pos) -> Option<Pixel> {
        let pane = self.pane(area, mouse.x > area.center().x);
        let dest = self.destination(pane, view);
        let mut at = [0; 2];
        for (i, (m, p, w, d, size)) in [
            (
                mouse.x,
                pane.origin.x,
                pane.size.width,
                dest.origin.x,
                dest.size.width,
            ),
            (
                mouse.y,
                pane.origin.y,
                pane.size.height,
                dest.origin.y,
                dest.size.height,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if m < p || m >= p + w || m < d || m >= d + size {
                return None;
            }
            at[i] = ((f32::from(m - d) / f32::from(size) * self.image[i]).floor() as usize)
                .min((self.image[i] as usize).saturating_sub(1));
        }
        Some(at)
    }
}
fn read(image: &RenderImage, width: usize, [x, y]: Pixel) -> Option<Color> {
    let bytes = image.as_bytes(0)?;
    let i = 4 * (y * width + x);
    let &[b, g, r, a] = bytes.get(i..i + 4)? else {
        return None;
    };
    Some([r, g, b, a])
}
fn rgba([r, g, b, a]: Color) -> String {
    format!("{r},{g},{b},{a}")
}
impl Plan {
    pub(in crate::desktop::stage::colors::batch) fn jump_region(
        &mut self,
        key: &gpui::Keystroke,
    ) -> bool {
        let m = key.modifiers;
        if key.key != "tab" || m.control || m.alt || m.platform || self.viewport.drag.is_some() {
            return false;
        }
        let Some(at) = self.difference.next_region(m.shift) else {
            return false;
        };
        self.focus_region(at);
        true
    }
    pub(in crate::desktop::stage::colors::batch) fn focus_region(&mut self, at: Pixel) {
        self.trace_region(false);
        self.probe = Probe {
            at: Some(at),
            pinned: true,
            copied: None,
        };
        if matches!(self.viewport.loupe, loupe::Loupe::Off) {
            self.viewport.loupe = loupe::Loupe::X16;
        }
        if self.viewport.zoom > 1. {
            self.viewport.center =
                std::array::from_fn(|i| (at[i] as f32 + 0.5) / self.image_size[i]);
        }
    }
    // Use source coordinates so one step is independent of zoom and pane size.
    pub(in crate::desktop::stage::colors::batch) fn nudge_probe(
        &mut self,
        key: &gpui::Keystroke,
    ) -> bool {
        let m = key.modifiers;
        if !self.probe.pinned
            || self.before.is_none()
            || self.image.is_none()
            || m.control
            || m.alt
            || m.platform
        {
            return false;
        }
        let Some(at) = self.probe.at.as_mut() else {
            return false;
        };
        let (axis, forward) = match key.key.as_str() {
            "left" => (0, false),
            "right" => (0, true),
            "up" => (1, false),
            "down" => (1, true),
            _ => return false,
        };
        let step = if m.shift { 10 } else { 1 };
        let last = (self.image_size[axis] as usize).saturating_sub(1);
        let next = if forward {
            at[axis].saturating_add(step).min(last)
        } else {
            at[axis].saturating_sub(step)
        };
        if at[axis] != next {
            at[axis] = next;
            self.probe.copied = None;
        }
        true
    }

    fn sampled(&self) -> Option<(Pixel, Color, Color)> {
        let at = self.probe.at?;
        let width = self.image_size[0] as usize;
        Some((
            at,
            read(self.before.as_ref()?, width, at)?,
            read(self.image.as_ref()?, width, at)?,
        ))
    }
    pub(in crate::desktop::stage::colors::batch) fn probe_bar(
        &self,
        cx: &mut Context<Editor>,
    ) -> Div {
        // Keep the viewport fixed when moving between the image and its margins.
        let mut bar = div()
            .flex()
            .flex_col()
            .flex_none()
            .h(px(78.))
            .justify_center()
            .text_xs()
            .bg(rgb(0x202a34))
            .px_2()
            .rounded_sm();
        let Some(([x, y], a, b)) = self.sampled() else {
            return bar
                .child("悬停查看像素 · 右键固定取样点")
                .child("固定后点击 HEX 或 RGBA 复制");
        };
        let mut top = div()
            .flex()
            .items_center()
            .gap_2()
            .child(format!("X {x}   Y {y}"));
        if self.probe.pinned {
            top = top.child("方向键 1px · Shift 10px").child(
                div()
                    .id("probe-free")
                    .debug_selector(|| "probe-free".into())
                    .cursor_pointer()
                    .text_color(rgb(0x9ad6ff))
                    .child("解除固定")
                    .on_click(cx.listener(|v, _, _, cx| {
                        if let Some(p) = v.skin_plan() {
                            p.probe = Probe::default();
                            cx.notify();
                        }
                    })),
            );
        } else {
            top = top.child("右键固定 · 点击色值复制");
        }
        if let Some(msg) = self.probe.copied {
            top = top.child(div().text_color(rgb(0x9bdfbb)).child(msg));
        }
        bar = bar.child(top);
        for (index, (label, color)) in [("前", a), ("后", b)].into_iter().enumerate() {
            let mut row = div()
                .flex()
                .items_center()
                .gap_1()
                .child(label)
                .child(palette::chip(color));
            for (format, value) in [palette::hex(color), rgba(color)].into_iter().enumerate() {
                let id = 2 * index + format;
                row = row.child(
                    div()
                        .id(("probe-copy", id))
                        .debug_selector(move || format!("probe-copy-{id}"))
                        .cursor_pointer()
                        .px_1()
                        .py(px(2.))
                        .rounded_sm()
                        .bg(rgb(0x30475b))
                        .hover(|d| d.bg(rgb(0x40678a)))
                        .child(value.clone())
                        .on_click(cx.listener(move |v, _, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(value.clone()));
                            if let Some(p) = v.skin_plan() {
                                p.probe.copied = Some(if format == 0 {
                                    "HEX 已复制"
                                } else {
                                    "RGBA 已复制"
                                });
                                cx.notify();
                            }
                        })),
                );
            }
            bar = bar.child(row.child(format!("α {:.1}%", 100. * f32::from(color[3]) / 255.)));
        }
        bar
    }
}
pub(super) fn events(editor: gpui::WeakEntity<Editor>, layout: Layout, area: Rect, w: &mut Window) {
    let hover = editor.clone();
    w.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
        if !phase.capture() {
            return;
        }
        let _ = hover.update(cx, |v, cx| {
            let Some(p) = v.skin_plan().filter(|p| !p.probe.pinned) else {
                return;
            };
            let at = if e.pressed_button.is_some() {
                None
            } else {
                layout.pixel(area, p.viewport, e.position)
            };
            if p.probe.at != at {
                p.probe.at = at;
                p.probe.copied = None;
                cx.notify();
            }
        });
    });
    w.on_mouse_event(move |e: &gpui::MouseDownEvent, phase, _, cx| {
        if !phase.capture() || e.button != gpui::MouseButton::Right || !area.contains(&e.position) {
            return;
        }
        let _ = editor.update(cx, |v, cx| {
            let Some(p) = v.skin_plan() else {
                return;
            };
            let at = layout.pixel(area, p.viewport, e.position);
            p.probe = Probe {
                at,
                pinned: at.is_some() && !p.probe.pinned,
                copied: None,
            };
            cx.notify();
            cx.stop_propagation();
        });
    });
}
#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn skin_probe(&self) -> Option<(Pixel, Color, Color)> {
        self.batch_skin.as_ref()?.plan.as_ref()?.sampled()
    }
}
#[test]
fn skin_probe_maps_panes_gutter_and_zoom() {
    use gpui::{point, size};
    let area = Rect::new(point(px(10.), px(20.)), size(px(808.), px(400.)));
    let layout = Layout {
        image: [200., 120.],
        paired: true,
        slider: false,
    };
    let mut v = Viewport::default();
    let hit = |v, x, y| layout.pixel(area, v, point(px(x), px(y)));
    assert_eq!(hit(v, 10., 100.), Some([0, 0]));
    assert_eq!(hit(v, 818., 100.), None);
    assert_eq!(hit(v, 409.9, 339.9), Some([199, 119]));
    assert_eq!(hit(v, 414., 150.), None);
    assert_eq!(hit(v, 400., 99.), None);
    v.zoom = 2.;
    v.center = [0.25, 0.75];
    assert_eq!(hit(v, 210., 220.), Some([50, 90]));
    assert_eq!(hit(v, 618., 220.), Some([50, 90]));
    let mut pixels = image::RgbaImage::new(1, 1);
    pixels.put_pixel(0, 0, image::Rgba([9, 70, 255, 128]));
    let frame = crate::desktop::render_image(pixels);
    let c = read(&frame, 1, [0, 0]).unwrap();
    assert_eq!(palette::hex(c), "#800946FF");
    assert_eq!(rgba(c), "9,70,255,128");
}

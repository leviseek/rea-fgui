use super::*;
use fgui_render::MovieClip;
use gpui::{canvas, MouseButton, Pixels, Point};
use image::RgbaImage;
use std::{cell::Cell, rc::Rc};

#[derive(Default)]
pub(super) struct Overlay {
    pub ghosts: bool,
    pub moving: bool,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    drag: Option<Drag>,
}
struct Drag {
    frame: usize,
    origin: Point<Pixels>,
    scale: f32,
    original: (i32, i32),
    target: (i32, i32),
}
impl Drag {
    fn update(&mut self, pt: Point<Pixels>) {
        let axis = |initial: i32, delta: Pixels| {
            initial
                .saturating_add((f32::from(delta) / self.scale).round() as i32)
                .clamp(i16::MIN as i32, i16::MAX as i32)
        };
        self.target = (
            axis(self.original.0, pt.x - self.origin.x),
            axis(self.original.1, pt.y - self.origin.y),
        );
    }
}

// Ghosts belong only to this viewport, never to the frame cache or exported PNGs.
pub(super) fn composite(
    clip: &mut MovieClip,
    index: usize,
    target: Option<(i32, i32)>,
    ghosts: bool,
) -> Result<RgbaImage, String> {
    let mut out = match target {
        Some((x, y)) => clip.pixels_at(index, x, y)?,
        None => (*clip.pixels(index)?).clone(),
    };
    if ghosts {
        for i in [
            index.checked_sub(1),
            (index + 1 < clip.frame_count()).then_some(index + 1),
        ]
        .into_iter()
        .flatten()
        {
            let mut ghost = (*clip.pixels(i)?).clone();
            for px in ghost.pixels_mut() {
                px[3] /= 4;
            }
            image::imageops::overlay(&mut out, &ghost, 0, 0);
        }
    }
    Ok(out)
}
impl Player {
    pub(super) fn preview_pixels(&mut self, i: usize) -> Result<RgbaImage, String> {
        let target = self
            .overlay
            .drag
            .as_ref()
            .filter(|d| d.frame == i)
            .map(|d| d.target);
        composite(&mut self.draft.clip, i, target, self.overlay.ghosts)
    }
    pub(super) fn cancel_offset(&mut self) {
        if self.overlay.drag.take().is_some() {
            self.painted = None;
        }
    }
    pub(in crate::desktop) fn toggle_offset(&mut self) {
        if self.draft.readonly.is_some() || !self.rail_enabled() {
            return;
        }
        self.pause(Instant::now());
        self.overlay.moving = !self.overlay.moving;
        self.notice.clear();
    }
    fn can_move(&self) -> bool {
        self.overlay.moving
            && self.started.is_none()
            && self.rail_enabled()
            && self.draft.readonly.is_none()
    }
    pub(in crate::desktop) fn frame_xy(&self) -> (i32, i32) {
        let f = &self.draft.clip.state().frames[self.index(Instant::now())];
        (f.x, f.y)
    }
    pub(super) fn offset_key(&mut self, key: &str) -> bool {
        if !self.can_move() {
            return false;
        }
        if key == "escape" {
            if self.overlay.drag.is_some() {
                self.cancel_offset();
            } else {
                self.overlay.moving = false;
            }
            return true;
        }
        let (dx, dy) = match key {
            "left" => (-1, 0),
            "right" => (1, 0),
            "up" => (0, -1),
            "down" => (0, 1),
            _ => return false,
        };
        if self.overlay.drag.is_some() {
            return true;
        }
        let i = self.index(Instant::now());
        let f = &self.draft.clip.state().frames[i];
        if f.texture < 0 {
            self.notice = "空帧没有可移动的图片".into();
            return true;
        }
        self.change(Change::Offset(f.x + dx, f.y + dy));
        true
    }
    pub(in crate::desktop) fn start_offset(&mut self, pt: Point<Pixels>, bounds: Bounds<Pixels>) {
        if !self.can_move() {
            return;
        }
        let frame = self.index(Instant::now());
        let state = self.draft.clip.state();
        let f = &state.frames[frame];
        if f.texture < 0 {
            self.notice = "空帧没有可移动的图片".into();
            return;
        }
        let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let scale = (w / state.width as f32).min(h / state.height as f32);
        if scale <= 0.
            || !scale.is_finite()
            || (f32::from(pt.x - bounds.origin.x) - w / 2.).abs() > state.width as f32 * scale / 2.
            || (f32::from(pt.y - bounds.origin.y) - h / 2.).abs() > state.height as f32 * scale / 2.
        {
            return;
        }
        let original = (f.x, f.y);
        self.overlay.drag = Some(Drag {
            frame,
            origin: pt,
            scale,
            original,
            target: original,
        });
    }
    pub(in crate::desktop) fn move_offset(&mut self, pt: Point<Pixels>) {
        if let Some(d) = &mut self.overlay.drag {
            let old = d.target;
            d.update(pt);
            if old != d.target {
                self.painted = None;
            }
        }
    }
    pub(in crate::desktop) fn end_offset(&mut self, pt: Point<Pixels>) {
        let Some(mut d) = self.overlay.drag.take() else {
            return;
        };
        self.painted = None;
        d.update(pt);
        if self.can_move() && self.index(Instant::now()) == d.frame && d.target != d.original {
            self.change(Change::Offset(d.target.0, d.target.1));
        }
    }
    pub(super) fn overlay_tools(&self, mut tools: Div, cx: &mut Context<Editor>) -> Div {
        if self.draft.clip.frame_count() > 1 {
            tools = tools.child(
                button(if self.overlay.ghosts {
                    "洋葱皮：开"
                } else {
                    "洋葱皮：关"
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(p) = &mut this.movie {
                        p.overlay.ghosts = !p.overlay.ghosts;
                        p.painted = None;
                        cx.notify();
                    }
                })),
            );
        }
        if self.draft.readonly.is_none() {
            tools = tools.child(
                button(if self.overlay.moving {
                    "结束偏移"
                } else {
                    "调整偏移"
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(p) = &mut this.movie {
                        p.toggle_offset();
                        cx.notify();
                    }
                })),
            );
        }
        if self.can_move() {
            let (x, y) = self
                .overlay
                .drag
                .as_ref()
                .map(|d| d.target)
                .unwrap_or_else(|| self.frame_xy());
            tools = tools.child(format!("当前帧 X {x}  Y {y} · 拖动或方向键微调 · Esc 取消"));
        }
        tools
    }
    pub(super) fn offset_layer(&self, img: Arc<RenderImage>, cx: &mut Context<Editor>) -> Div {
        let view = div().relative().size_full().child(
            gpui::img(img)
                .size_full()
                .object_fit(gpui::ObjectFit::Contain),
        );
        if !self.can_move() {
            return view;
        }
        let bounds = self.overlay.bounds.clone();
        view.cursor_pointer()
            .child(
                canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                    if let Some(p) = &mut this.movie {
                        p.start_offset(e.position, p.overlay.bounds.get());
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                if let Some(p) = this.movie.as_mut().filter(|p| p.overlay.drag.is_some()) {
                    if e.pressed_button == Some(MouseButton::Left) {
                        p.move_offset(e.position);
                    } else {
                        p.cancel_offset();
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    if let Some(p) = &mut this.movie {
                        p.end_offset(e.position);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if let Some(p) = this.movie.as_mut().filter(|p| p.overlay.drag.is_some()) {
                        p.cancel_offset();
                        cx.notify();
                    }
                }),
            )
    }
}

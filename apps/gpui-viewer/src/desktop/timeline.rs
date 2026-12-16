//! Timeline playback and transactional track editing.
pub(super) mod audio;
mod curve;
pub(super) mod form;
mod record;
mod tracks;
use super::*;
use gpui::{canvas, point, MouseButton};
use std::{cell::Cell, rc::Rc, time::Instant};

pub(super) struct Player {
    audio: audio::Audio,
    tracks: tracks::Tracks,
    record: record::Recorder,
    base: fgui_model::Component,
    pub(super) clip: fgui_render::Transition,
    pub(super) frame: f64,
    pub(super) started: Option<(Instant, f64)>,
    last_frame: Option<f64>,
    pub(super) bounds: Rc<Cell<Bounds<gpui::Pixels>>>,
    pub(super) dragging: bool,
    error: Option<String>,
}
fn linked_clips(ws: &Workspace, base: &fgui_model::Component) -> Vec<fgui_render::Transition> {
    let Some(doc) = ws.doc() else {
        return vec![];
    };
    let pkg = &ws.project.packages[ws.entries[doc.entry].package];
    fgui_render::Transition::read_linked(&ws.project, pkg, base)
}
impl Player {
    pub(super) fn deactivate(&mut self) {
        self.started = None;
        self.dragging = false;
        self.audio.stop();
    }
    pub(super) fn advance(&mut self, now: Instant) {
        if let Some((start, first)) = self.started {
            self.frame = first + now.saturating_duration_since(start).as_secs_f64() * self.clip.fps;
            if !self.clip.looping && self.frame >= self.clip.duration {
                self.frame = self.clip.duration;
                self.started = None;
            }
        }
    }
    pub(super) fn toggle(&mut self, now: Instant) {
        if self.started.is_some() {
            self.advance(now);
            self.started = None;
            self.audio.stop();
        } else if self.clip.duration > 0. || self.clip.has_audio() {
            if !self.clip.looping && self.frame >= self.clip.duration {
                self.frame = 0.;
            }
            self.audio.begin(self.frame);
            self.started = Some((now, self.frame));
        }
    }
    pub(super) fn seek_fraction(&mut self, f: f64) {
        self.audio.stop();
        self.started = None;
        self.frame = (f.clamp(0., 1.) * self.extent()).round().min(self.extent());
    }
    pub(super) fn scrub(&mut self, x: gpui::Pixels) {
        let bounds = self.bounds.get();
        let width = f32::from(bounds.size.width);
        if width > 0. {
            self.seek_fraction(f64::from(f32::from(x - bounds.origin.x) / width));
        }
    }
    fn step(&mut self, delta: f64) {
        self.audio.stop();
        self.started = None;
        self.frame = (self.frame.round() + delta).max(0.);
        if !self.clip.looping {
            self.frame = self.frame.min(self.extent());
        }
    }
    fn rail(&self, cx: &mut Context<Editor>) -> impl IntoElement {
        let bounds = self.bounds.clone();
        let duration = self.extent().max(1.);
        let ratio = if self.clip.looping {
            self.frame.rem_euclid(duration) / duration
        } else {
            self.frame / duration
        } as f32;
        let ticks = self
            .clip
            .markers
            .iter()
            .map(|f| (*f / duration) as f32)
            .collect::<Vec<_>>();
        let line = canvas(
            move |b, _, _| bounds.set(b),
            move |b, _, window, _| {
                let width = f32::from(b.size.width);
                let left = b.origin.x;
                let top = b.origin.y;
                let mut rect = |x: f32, y: f32, w: f32, h: f32, color| {
                    window.paint_quad(gpui::fill(
                        Bounds::new(point(left + px(x), top + px(y)), size(px(w), px(h))),
                        rgb(color),
                    ))
                };
                rect(0., 12., width, 4., 0x354459);
                rect(0., 12., width * ratio, 4., 0x45c3a5);
                for x in ticks {
                    rect(x * (width - 2.), 7., 2., 14., 0x95abc4);
                }
                rect(ratio * (width - 4.), 1., 4., 26., 0x65e3bc);
            },
        )
        .size_full();
        div()
            .id("playhead")
            .h(px(28.))
            .w_full()
            .cursor_pointer()
            .child(line)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                    if let Some(p) = &mut this.motion {
                        p.dragging = true;
                        p.scrub(e.position.x);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                if let Some(p) = &mut this.motion {
                    if p.dragging && e.pressed_button == Some(MouseButton::Left) {
                        p.scrub(e.position.x);
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    if let Some(p) = &mut this.motion {
                        if p.dragging {
                            p.scrub(e.position.x);
                            p.dragging = false;
                            cx.notify();
                        }
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    if let Some(p) = &mut this.motion {
                        p.dragging = false;
                    }
                }),
            )
    }
}
impl Editor {
    pub(super) fn open_motion(&mut self, index: usize, cx: &mut Context<Self>) {
        self.stop_audition();
        if !self.leave(cx) {
            return;
        }
        let Some(doc) = self.ws.doc() else {
            return;
        };
        let result = doc.motion_snapshot(&self.ws).and_then(|base| {
            let clip = linked_clips(&self.ws, &base)
                .into_iter()
                .nth(index)
                .ok_or("动效不存在")?;
            Ok(Player {
                audio: Default::default(),
                tracks: Default::default(),
                record: Default::default(),
                base,
                clip,
                frame: 0.,
                started: None,
                last_frame: None,
                bounds: Default::default(),
                dragging: false,
                error: None,
            })
        });
        match result {
            Ok(player) => self.motion = Some(player),
            Err(e) => {
                self.motion = None;
                self.status = e;
            }
        }
        cx.notify();
    }
    pub(super) fn motion_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        self.update_draft(cx);
        let tools = self.motion_tools(cx);
        let doc = self.ws.doc().unwrap();
        let entry = &self.ws.entries[doc.entry];
        let p = self.motion.as_mut().unwrap();
        let playing = p.started.is_some();
        p.advance(Instant::now());
        if playing {
            if let Some((lo, hi)) = p.audio.interval(p.frame) {
                for event in p.clip.audio_events(lo, hi) {
                    if let Some((url, volume)) = event.sound {
                        match self.ws.sound_path(url) {
                            Ok(path) => p.audio.play_scoped(&path, volume, event.scope),
                            Err(e) => p.audio.error = Some(e),
                        }
                    } else {
                        p.audio.stop_scope(&event.scope);
                    }
                }
            }
        }
        let frame = p.frame.floor();
        if p.last_frame != Some(frame) {
            if let Some(old) = self.motion_image.take() {
                cx.drop_image(old, Some(window));
            }
            self.preview.renderer.list_selection = doc.item_preview.clone();
            match self.preview.renderer.render_transition(
                &self.ws.project,
                &self.ws.project.packages[entry.package],
                &p.base,
                &doc.pages,
                &p.clip,
                frame,
            ) {
                Ok(rendered) => {
                    p.record.update(
                        rendered.hits,
                        [rendered.pixels.width(), rendered.pixels.height()],
                    );
                    self.motion_image = Some(render_image(rendered.pixels));
                    p.error = None;
                }
                Err(e) => {
                    p.error = Some(e);
                    p.started = None;
                }
            }
            p.last_frame = Some(frame);
        }
        if p.started.is_some() {
            window.request_animation_frame();
        }
        let mut tabs = div()
            .id("clips")
            .flex()
            .flex_1()
            .min_w_0()
            .gap_2()
            .overflow_x_scroll();
        for (index, name) in doc.motion_names.iter().enumerate() {
            tabs = tabs.child(
                div()
                    .id(("clip", index))
                    .relative()
                    .child(official::surface("tab", *name == p.clip.name))
                    .px_3()
                    .py_1()
                    .flex_none()
                    .rounded_md()
                    .bg(rgb(if *name == p.clip.name {
                        0x226452
                    } else {
                        0x26384d
                    }))
                    .cursor_pointer()
                    .child(name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.motion_form.is_none() {
                            this.open_motion(index, cx);
                        }
                    })),
            );
        }
        let header = div()
            .flex()
            .items_center()
            .gap_3()
            .child(if self.motion_form.is_some() {
                "草稿 · 未保存"
            } else {
                "动效时间轴"
            })
            .child(tabs)
            .child(button("返回编辑").on_click(cx.listener(|this, _, _, cx| {
                if this.motion_form.is_none() {
                    this.motion = None;
                    cx.notify();
                }
            })));
        let mut view = div().flex_1().min_h_0().overflow_hidden().bg(rgb(0x10151d));
        if let Some(image) = &self.motion_image {
            if p.record.enabled() && self.motion_form.is_none() {
                view = view.child(p.record_view(image.clone(), cx));
            } else {
                view = view.child(
                    gpui::img(image.clone())
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain),
                );
            }
        }
        if let Some(overlay) = self
            .motion_form
            .as_ref()
            .and_then(|form| form.overlay(p.record.size, cx))
        {
            view = view.relative().child(overlay);
        }
        if let Some(message) = &p.error {
            view = view.child(message.clone());
        }
        let mut controls = div().flex().flex_wrap().gap_2().items_center();
        for action in [
            "回到开头",
            "上一帧",
            if p.started.is_some() {
                "暂停"
            } else {
                "播放"
            },
            "下一帧",
        ] {
            controls = controls.child(official::transport(self.skin.as_deref(), action).on_click(
                cx.listener(move |this, _, _, cx| {
                    if let Some(p) = &mut this.motion {
                        match action {
                            "回到开头" => p.seek_fraction(0.),
                            "上一帧" => p.step(-1.),
                            "下一帧" => p.step(1.),
                            _ => p.toggle(Instant::now()),
                        }
                        cx.notify();
                    }
                }),
            ));
        }
        if p.clip.has_audio() {
            controls = controls.child(
                button(if p.audio.muted {
                    "开启声音"
                } else {
                    "静音"
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(p) = &mut this.motion {
                        p.audio.muted = !p.audio.muted;
                        if p.audio.muted {
                            p.audio.stop();
                        } else if p.started.is_some() {
                            p.audio.begin(p.frame);
                        }
                        cx.notify();
                    }
                })),
            );
            if let Some(e) = &p.audio.error {
                controls = controls.child(e.clone());
            }
        }
        controls = controls.child(format!(
            "第 {frame} / {} 帧    {:.2} s    {} fps",
            if p.clip.looping {
                "∞".to_owned()
            } else {
                p.extent().to_string()
            },
            frame / p.clip.fps,
            p.clip.fps
        ));
        if self.ws.writable() && self.motion_form.is_none() {
            controls = p.record_buttons(controls, cx);
        }
        if p.clip.looping {
            controls = controls.child(div().text_color(rgb(0x65e3bc)).child("持续循环"));
        }
        if p.clip.skipped > 0 {
            controls = controls.child(
                div()
                    .text_color(rgb(0xffbb91))
                    .child(format!("{} 项暂不支持", p.clip.skipped)),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .bg(rgb(self.skin.as_ref().map_or(0x141c27, |s| s.background)))
            .text_color(rgb(0xd7e1ed))
            .text_sm()
            .child(header)
            .child(view)
            .child(p.rail(cx))
            .child(controls)
            .child(tools)
    }
}

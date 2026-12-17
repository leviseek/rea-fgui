use super::{div, px, rgb, Context, Editor, Stage, View, Workspace};
use crate::input::TextInput;
use gpui::{prelude::*, Entity, Focusable, Window};

#[derive(Clone, Copy)]
pub(in crate::desktop) enum Zoom {
    Canvas,
    Center,
    Selection,
    Scale(f32),
}

pub(super) fn percent(scale: f32) -> String {
    let n = format!("{:.2}", scale * 100.);
    format!("{}%", n.trim_end_matches('0').trim_end_matches('.'))
}
fn parse(raw: &str) -> Option<f32> {
    let s = raw.trim();
    let value = s
        .strip_suffix('%')
        .unwrap_or(s)
        .trim()
        .parse::<f32>()
        .ok()?;
    (12.5..=1600.).contains(&value).then_some(value / 100.)
}
impl Stage {
    pub(in crate::desktop) fn hand_active(&self) -> bool {
        self.hand_tool || self.space_down
    }
    pub(in crate::desktop) fn release_space(&mut self) -> bool {
        if !std::mem::take(&mut self.space_down) {
            return false;
        }
        if !self.hand_tool
            && matches!(
                self.gesture,
                Some(super::Gesture::Pan {
                    button: gpui::MouseButton::Left,
                    ..
                })
            )
        {
            self.cancel();
        }
        true
    }
    fn zoom_view(&self, ws: &Workspace, action: Zoom) -> Result<View, &'static str> {
        let doc = ws.doc().ok_or("请先打开组件")?;
        let bounds = self.bounds.get();
        let viewport = [f32::from(bounds.size.width), f32::from(bounds.size.height)];
        if viewport.iter().any(|&v| v <= 0.) || self.image.iter().any(|&v| v <= 0.) {
            return Err("画布尚未就绪");
        }
        let t = self.transform();
        if let Zoom::Scale(scale) = action {
            // Preserve the design point currently under the viewport center.
            return Ok(View {
                zoom: scale,
                actual_size: true,
                pan: self.view.pan.map(|p| p * scale / t.scale),
            });
        }
        let inset = if self.rulers {
            super::rulers::BAND
        } else {
            [0., 0.]
        };
        let mut low = [0., 0.];
        let mut high = self.image;
        let selection = matches!(action, Zoom::Selection | Zoom::Center);
        if selection {
            low = [f32::INFINITY; 2];
            high = [f32::NEG_INFINITY; 2];
            for rect in doc
                .visual_selection()
                .into_iter()
                .filter_map(|i| self.hits.rect(i))
            {
                for i in 0..2 {
                    low[i] = low[i].min(rect[i] as f32);
                    high[i] = high[i].max((rect[i] + rect[i + 2]) as f32);
                }
            }
            if !low[0].is_finite() {
                return Err("请先选择可见对象");
            }
        } else if !self.rulers {
            return Ok(View::default());
        }
        if matches!(action, Zoom::Center) {
            let pan =
                [0, 1].map(|i| inset[i] / 2. + (self.image[i] - low[i] - high[i]) * t.scale / 2.);
            return Ok(View { pan, ..self.view });
        }
        let pad = if selection { 48. } else { 0. };
        let zoom = (0..2)
            .map(|i| (viewport[i] - inset[i] - pad).max(1.) / (high[i] - low[i]).max(1.))
            .fold(16_f32, f32::min);
        let pan = [0, 1].map(|i| inset[i] / 2. + (self.image[i] - low[i] - high[i]) * zoom / 2.);
        Ok(View {
            zoom,
            actual_size: true,
            pan,
        })
    }
}
impl Editor {
    pub(in crate::desktop) fn apply_zoom(
        &mut self,
        action: Zoom,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        match stage.zoom_view(&self.ws, action) {
            Ok(view) => {
                stage.view = view;
                stage.hover = None;
                self.status = if matches!(action, Zoom::Center) {
                    "选区已在画布中居中".into()
                } else {
                    format!("画布缩放 {}", stage.percent())
                };
            }
            Err(e) => self.status = e.into(),
        }
        stage.zoom_input = None;
        window.focus(&self.canvas_focus);
        cx.notify();
    }
    pub(in crate::desktop) fn toggle_zoom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ws.doc().is_none() || self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        if stage.zoom_input.take().is_none() {
            let input = cx.new(|cx| TextInput::new("12.5–1600%", cx));
            input.update(cx, |f, cx| f.set(stage.percent(), cx));
            window.focus(&input.focus_handle(cx));
            stage.zoom_input = Some(input);
        } else {
            window.focus(&self.canvas_focus);
        }
        cx.notify();
    }
    fn submit_zoom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.preview.stage.zoom_input.as_ref() else {
            return;
        };
        if let Some(scale) = parse(&input.read(cx).content) {
            self.apply_zoom(Zoom::Scale(scale), window, cx);
        } else {
            self.status = "请输入 12.5% 至 1600% 的缩放比例".into();
            window.focus(&input.focus_handle(cx));
            cx.notify();
        }
    }
}
pub(in crate::desktop) fn menu(
    input: &Entity<TextInput>,
    cx: &mut Context<Editor>,
) -> impl IntoElement {
    let mut panel = div()
        .id("zoom-panel")
        .absolute()
        .top(px(24.))
        .right_0()
        .w(px(172.))
        .occlude()
        .flex()
        .flex_col()
        .p_1()
        .rounded_sm()
        .bg(rgb(0x343a42))
        .text_color(rgb(0xe1e7ee))
        .text_xs()
        .shadow_lg()
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            this.preview.stage.zoom_input = None;
            cx.notify();
        }))
        .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
            match e.keystroke.key.as_str() {
                "enter" => this.submit_zoom(w, cx),
                "escape" => {
                    this.preview.stage.zoom_input = None;
                    w.focus(&this.canvas_focus);
                    cx.notify();
                }
                _ => return,
            }
            cx.stop_propagation();
        }))
        .child(
            div()
                .flex()
                .gap_1()
                .items_center()
                .child(div().flex_1().min_w_0().child(input.clone()))
                .child(
                    div()
                        .id("zoom-submit")
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .bg(rgb(0x356791))
                        .rounded_sm()
                        .child("应用")
                        .on_click(cx.listener(|this, _, w, cx| {
                            cx.stop_propagation();
                            this.submit_zoom(w, cx);
                        })),
                ),
        )
        .child(
            div()
                .px_2()
                .py_1()
                .text_color(rgb(0xb7c6d6))
                .child("12.5% – 1600%"),
        );
    for (label, action) in [
        ("适合画布", Zoom::Canvas),
        ("适合选区", Zoom::Selection),
        ("100%  实际尺寸", Zoom::Scale(1.)),
        ("25%", Zoom::Scale(0.25)),
        ("50%", Zoom::Scale(0.5)),
        ("75%", Zoom::Scale(0.75)),
        ("150%", Zoom::Scale(1.5)),
        ("200%", Zoom::Scale(2.)),
        ("400%", Zoom::Scale(4.)),
    ] {
        panel = panel.child(
            div()
                .id(label)
                .debug_selector(move || format!("zoom-{label}"))
                .px_2()
                .py_1()
                .cursor_pointer()
                .hover(|d| d.bg(rgb(0x456780)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    cx.stop_propagation();
                    this.apply_zoom(action, w, cx);
                })),
        );
    }
    gpui::deferred(panel).with_priority(3)
}

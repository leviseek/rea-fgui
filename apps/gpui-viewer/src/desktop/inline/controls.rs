//! Numeric stepping, tag dragging and the inspector's fixed option menus.
use super::*;
use gpui::{MouseButton, MouseMoveEvent, MouseUpEvent, ScrollWheelEvent};

pub(super) struct Scrub {
    start: f32,
    value: f64,
    moved: bool,
}
impl Cell {
    fn step(&self) -> Option<f64> {
        match self.key.as_str() {
            "alpha" | "fillAmount" => Some(0.01),
            "scale" | "pivot" if self.axis.is_some() => Some(0.01),
            "xy" | "skew" | "size" | "shadowOffset" if self.axis.is_some() => Some(1.),
            "strokeSize" => Some(1.),
            "lineItemCount" | "colGap" | "lineGap" | "rotation" | "fontSize" | "leading"
            | "letterSpacing" | "lineSize" | "batchWidth" | "batchHeight" => Some(1.),
            _ => None,
        }
    }
    fn number(&self, cx: &App) -> Option<f64> {
        let f = self.input.read(cx);
        if f.composing() {
            return None;
        }
        f.content
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
    }
    fn adjust(&self, base: f64, steps: f64, fast: bool, cx: &mut Context<Editor>) {
        let Some(step) = self.step() else {
            return;
        };
        let next = base + steps * step * if fast { 10. } else { 1. };
        let next = match self.key.as_str() {
            "alpha" | "fillAmount" => next.clamp(0., 1.),
            "batchWidth" | "batchHeight" | "size" => next.clamp(1., 65536.),
            "fontSize" => next.clamp(1., 65535.),
            "lineSize" => next.clamp(0., 65535.),
            "strokeSize" => next.clamp(1., 16.),
            "shadowOffset" => next.clamp(-4096., 4096.),
            "lineItemCount" => next.clamp(0., 4096.),
            "lineGap" | "colGap" => next.clamp(-4096., 4096.),
            "leading" | "letterSpacing" => next.clamp(-32768., 32767.),
            _ => next.clamp(-65536., 65536.),
        };
        let next = (next * 1e6).round() / 1e6;
        self.input.update(cx, |v, cx| v.set(next.to_string(), cx));
    }
    pub(super) fn nudge(&self, up: bool, fast: bool, cx: &mut Context<Editor>) -> bool {
        if self.step().is_none() {
            return false;
        }
        let Some(base) = self.number(cx) else {
            return false;
        };
        self.adjust(base, if up { 1. } else { -1. }, fast, cx);
        true
    }
}
impl Editor {
    pub(super) fn cell_wheel(
        &mut self,
        e: &ScrollWheelEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(c) = self
            .cell
            .as_mut()
            .filter(|c| c.input.focus_handle(cx).is_focused(w))
        else {
            return;
        };
        let fast = e.modifiers.shift;
        match e.delta {
            gpui::ScrollDelta::Lines(lines) => {
                // Windows includes the system scroll-line count and maps Shift+wheel to X.
                let delta = if fast && lines.y == 0. {
                    lines.x
                } else {
                    lines.y
                };
                if delta != 0. && c.nudge(delta > 0., fast, cx) {
                    c.wheel = 0.;
                    cx.stop_propagation();
                }
            }
            gpui::ScrollDelta::Pixels(pixels) => {
                if pixels.y == px(0.) || c.step().is_none() {
                    return;
                }
                let Some(base) = c.number(cx) else {
                    return;
                };
                cx.stop_propagation();
                c.wheel += f32::from(pixels.y);
                let steps = (c.wheel / 24.).trunc();
                if steps != 0. {
                    c.wheel -= steps * 24.;
                    c.adjust(base, steps as f64, fast, cx);
                }
            }
        }
    }
    pub(in crate::desktop) fn axis_tag(
        &self,
        name: &'static str,
        key: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(gpui::SharedString::from(format!("scrub-{name}")))
            .debug_selector(move || format!("scrub-{name}"))
            .absolute()
            .left_0()
            .top_0()
            .bottom_0()
            .w(px(20.))
            .cursor(gpui::CursorStyle::ResizeLeftRight)
            .hover(|s| s.bg(gpui::rgba(0x82bcff35)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &gpui::MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    s.begin_cell(name, key, "", w, cx);
                    if let Some(c) = s.cell.as_mut().filter(|c| c.slot == name) {
                        if let Some(value) = c.number(cx) {
                            c.scrub = Some(Scrub {
                                start: f32::from(e.position.x),
                                value,
                                moved: false,
                            });
                        }
                    }
                }),
            )
    }
    pub(super) fn scrub_events(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let weak = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                let m = weak.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                    if !phase.capture() {
                        return;
                    }
                    let _ = m.update(cx, |s, cx| {
                        let Some(c) = s.cell.as_mut() else {
                            return;
                        };
                        let Some(drag) = c.scrub.as_mut() else {
                            return;
                        };
                        if e.pressed_button != Some(MouseButton::Left) {
                            s.finish_cell(false, w, cx);
                            return;
                        }
                        let dx = f32::from(e.position.x) - drag.start;
                        if !drag.moved && dx.abs() < 3. {
                            return;
                        }
                        drag.moved = true;
                        let base = drag.value;
                        c.adjust(base, (dx / 3.).trunc() as f64, e.modifiers.shift, cx);
                        cx.stop_propagation();
                    });
                });
                w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                    if !phase.capture() || e.button != MouseButton::Left {
                        return;
                    }
                    let _ = weak.update(cx, |s, cx| {
                        if let Some(drag) = s.cell.as_mut().and_then(|c| c.scrub.take()) {
                            if drag.moved {
                                s.finish_cell(true, w, cx);
                            }
                            cx.notify();
                            cx.stop_propagation();
                        }
                    });
                });
            },
        )
        .absolute()
        .size(px(0.))
    }
    pub(in crate::desktop) fn stop_scrub(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.cell.as_ref().is_some_and(|c| c.scrub.is_some()) {
            self.finish_cell(false, w, cx);
        }
    }
    pub(in crate::desktop) fn inspector_color(
        &mut self,
        key: &str,
        raw: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.has_palette() {
            return;
        }
        self.begin_cell("swatch", key, raw, w, cx);
        let Some(c) = self.cell.as_ref().filter(|c| c.slot == "swatch") else {
            return;
        };
        let field = c.input.clone();
        self.open_palette(stage::palette::Target::Field(field), w, cx);
        if !self.preview.stage.has_palette() {
            self.cell = None;
            w.focus(&self.canvas_focus);
        }
    }
    pub(in crate::desktop) fn image_select(
        &self,
        field: Stateful<Div>,
        key: &'static str,
        value: &str,
        h: i32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let method = self
            .ws
            .doc()
            .and_then(|d| d.elements.get(d.node))
            .and_then(|n| n.attrs.get("fillMethod"))
            .map(String::as_str)
            .unwrap_or("none");
        let options: &[(&'static str, &'static str)] = match key {
            "autoSize" => &[
                ("both", "自动宽高"),
                ("height", "自动高度"),
                ("none", "固定尺寸"),
                ("shrink", "缩小适应"),
            ],
            "layout" => &[
                ("col", "单列"),
                ("row", "单行"),
                ("flow_hz", "横向流动"),
                ("flow_vt", "纵向流动"),
            ],
            "flip" => &[
                ("none", "无"),
                ("hz", "水平"),
                ("vt", "垂直"),
                ("both", "水平和垂直"),
            ],
            "fillMethod" => &[
                ("none", "无"),
                ("horizontal", "水平"),
                ("vertical", "垂直"),
                ("radial90", "径向 90°"),
                ("radial180", "径向 180°"),
                ("radial360", "径向 360°"),
            ],
            "fillOrigin" if method == "horizontal" => &[("0", "左"), ("1", "右")],
            "fillOrigin" if method == "vertical" => &[("0", "上"), ("1", "下")],
            "fillOrigin" => &[("0", "0"), ("1", "1"), ("2", "2"), ("3", "3")],
            _ => return field,
        };
        let value = match (key, value) {
            ("flip", "horizontal") => "hz",
            ("flip", "vertical") => "vt",
            _ => value,
        };
        let open = self.docks.menu == Some(key);
        let title = options
            .iter()
            .find(|v| v.0 == value)
            .map_or(value, |v| v.1)
            .to_owned();
        let mut field = field
            .debug_selector(move || format!("prop-{key}"))
            .cursor_pointer()
            .hover(|d| d.bg(rgb(0x37556d)))
            .child(div().min_w_0().flex_1().truncate().child(title))
            .child("▾")
            .on_click(cx.listener(move |s, _, w, cx| {
                if s.leave(cx) {
                    s.docks.menu = (!open).then_some(key);
                    w.focus(&s.canvas_focus);
                    cx.notify();
                }
            }));
        if open {
            let mut list = div()
                .id("inspector-choices")
                .absolute()
                .left_0()
                .top(px(h as f32))
                .w_full()
                .min_w(px(102.))
                .bg(rgb(0x35383d))
                .border_1()
                .border_color(rgb(0x232526))
                .shadow_md()
                .occlude()
                .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                    s.docks.menu = None;
                    cx.notify();
                }));
            for &(next, label) in options {
                let selected = value == next;
                list = list.child(
                    div()
                        .id(next)
                        .debug_selector(move || format!("option-{key}-{next}"))
                        .h(px(23.))
                        .flex()
                        .items_center()
                        .px_1()
                        .cursor_pointer()
                        .when(selected, |d| d.bg(rgb(0x37556d)))
                        .hover(|d| d.bg(rgb(0x476585)))
                        .child(label)
                        .on_click(cx.listener(move |s, _, w, cx| {
                            cx.stop_propagation();
                            s.docks.menu = None;
                            if !selected && s.leave(cx) {
                                if key == "layout" {
                                    s.status =
                                        s.ws.list_edit("layout", next)
                                            .map(|_| "已更新列表布局".to_string())
                                            .unwrap_or_else(|e| e);
                                } else {
                                    s.set_inline_choice(
                                        key,
                                        match key {
                                            "fillOrigin" => "0",
                                            "autoSize" => "both",
                                            _ => "none",
                                        },
                                        next,
                                        w,
                                        cx,
                                    );
                                }
                            }
                            cx.notify();
                        })),
                );
            }
            field = field.child(gpui::deferred(list).with_priority(3));
        }
        field
    }
}

use super::{coords, div, px, rgb, Context, Div, Editor};
use crate::{input::TextInput, workspace::Palette};
use gpui::{prelude::*, Entity, Focusable, Pixels, Point, Window};

mod hsv;
pub(in crate::desktop) enum Target {
    Field(Entity<TextInput>),
    Brush(&'static str),
}
pub(super) struct Picker {
    pub input: Entity<TextInput>,
    target: Target,
    colors: Palette,
    original: Option<[u8; 4]>,
    hsv: hsv::Hsv,
    drag: Option<hsv::Drag>,
    pub sampling: bool,
    message: String,
}
pub(super) fn parse(raw: &str) -> Option<[u8; 4]> {
    let raw = raw.trim();
    if let Some(hex) = raw.strip_prefix('#') {
        if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let [a, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
        return Some([r, g, b, if hex.len() == 6 { 255 } else { a }]);
    }
    let raw = if let Some(inner) = raw.strip_prefix("rgba(") {
        inner.strip_suffix(')')?
    } else {
        raw
    };
    let mut channels = raw.split(',');
    let mut result = [0; 4];
    for v in &mut result {
        *v = channels.next()?.trim().parse::<u8>().ok()?;
    }
    channels.next().is_none().then_some(result)
}
pub(super) fn hex([r, g, b, a]: [u8; 4]) -> String {
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
    }
}
impl Editor {
    pub(in crate::desktop) fn open_palette(
        &mut self,
        target: Target,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stage = &mut self.preview.stage;
        if stage.gesture.is_some() || stage.matrix_input.is_some() {
            return;
        }
        let raw = match &target {
            Target::Field(f) => f.read(cx).content.to_string(),
            Target::Brush(key) => {
                let Some(field) = stage
                    .brush
                    .as_ref()
                    .and_then(|b| b.fields.iter().find(|f| f.key == *key))
                else {
                    return;
                };
                field.value.clone()
            }
        };
        let colors = match Palette::load(&self.ws) {
            Ok(v) => v,
            Err(e) => {
                self.status = e;
                cx.notify();
                return;
            }
        };
        let input = cx.new(|cx| TextInput::new("#RRGGBB 或 R,G,B,A", cx));
        let original = parse(&raw);
        input.update(cx, |f, cx| f.set(raw, cx));
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        w.focus(&input.focus_handle(cx));
        stage.picker = Some(Picker {
            original,
            hsv: hsv::Hsv::new(original.unwrap_or([255; 4])),
            drag: None,
            input,
            target,
            colors,
            sampling: false,
            message: String::new(),
        });
        cx.notify();
    }
    pub(super) fn palette_cancel(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        if let Some(p) = &mut stage.picker {
            if p.sampling {
                p.sampling = false;
                p.message.clear();
                w.focus(&p.input.focus_handle(cx));
                cx.notify();
                return;
            }
        }
        if let Some(p) = stage.picker.take() {
            match p.target {
                Target::Field(f)
                    if self
                        .cell
                        .as_ref()
                        .is_some_and(|c| c.slot == "swatch" && c.input == f) =>
                {
                    self.finish_cell(false, w, cx);
                }
                Target::Field(f) => w.focus(&f.focus_handle(cx)),
                Target::Brush(_) => w.focus(&self.canvas_focus),
            };
        }
        cx.notify();
    }
    fn palette_use(&mut self, favorite: bool, w: &mut Window, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        let Some(p) = &mut stage.picker else {
            return;
        };
        let Some(color) = parse(&p.input.read(cx).content) else {
            p.message = "请输入 #RRGGBB、#AARRGGBB 或四个 0–255 的 RGBA 值".into();
            cx.notify();
            return;
        };
        if let Err(e) = p.colors.record(&self.ws, color, favorite) {
            p.message = e;
            cx.notify();
            return;
        }
        p.message.clear();
        cx.notify();
        if favorite {
            return;
        }
        match &p.target {
            Target::Field(field) => {
                field.update(cx, |f, cx| f.set(hex(color), cx));
                w.focus(&field.focus_handle(cx));
            }
            Target::Brush(key) => {
                if let Some(field) = stage
                    .brush
                    .as_mut()
                    .and_then(|b| b.fields.iter_mut().find(|f| f.key == *key))
                {
                    field.value = hex(color);
                    field.enabled = true;
                }
                w.focus(&self.canvas_focus);
            }
        }
        let direct = matches!(&p.target,Target::Field(f) if self.cell.as_ref().is_some_and(|c|c.slot=="swatch"&&c.input==*f));
        if direct {
            if !self.finish_cell(true, w, cx) {
                if let Some(p) = self.preview.stage.picker.as_mut() {
                    p.message = self.status.clone();
                    w.focus(&p.input.focus_handle(cx));
                }
                return;
            }
        }
        self.preview.stage.picker = None;
    }
    pub(super) fn sample_color(
        &mut self,
        point: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stage = &mut self.preview.stage;
        let [x, y] = stage.transform().local(coords(point));
        let [width, height] = stage.image;
        let bounds = stage.bounds.get();
        let over_ui = stage.map_at(point).is_some()
            || stage.rulers
                && (point.x < bounds.origin.x + px(super::rulers::BAND[0])
                    || point.y < bounds.origin.y + px(super::rulers::BAND[1]));
        let Some(p) = &mut stage.picker else {
            return;
        };
        if !p.sampling {
            return;
        }
        if over_ui || !(0.0..width).contains(&x) || !(0.0..height).contains(&y) {
            p.message = "请在组件图像内取色".into();
            cx.notify();
            return;
        }
        let offset = (y as usize * width as usize + x as usize) * 4;
        let Some(bytes) = self
            .preview
            .frame
            .as_ref()
            .and_then(|f| f.as_bytes(0))
            .and_then(|bytes| bytes.get(offset..offset + 4))
        else {
            return;
        };
        // The canvas frame is BGRA, before editor chrome and selection overlays.
        let value = hex([bytes[2], bytes[1], bytes[0], bytes[3]]);
        p.input.update(cx, |f, cx| f.set(value, cx));
        p.sampling = false;
        p.message.clear();
        w.focus(&p.input.focus_handle(cx));
        cx.notify();
    }
}
impl super::Stage {
    pub(in crate::desktop) fn has_palette(&self) -> bool {
        self.picker.is_some()
    }
    pub(in crate::desktop) fn stop_color_drag(&mut self) {
        if let Some(p) = &mut self.picker {
            p.drag = None;
        }
    }
    pub(in crate::desktop) fn picker_preview(
        &self,
        field: &Entity<TextInput>,
        cx: &gpui::App,
    ) -> Option<String> {
        let picker = self.picker.as_ref()?;
        if !matches!(&picker.target,Target::Field(f) if f==field) || picker.sampling {
            return None;
        }
        parse(&picker.input.read(cx).content).map(hex)
    }
}
pub(super) fn chip(color: [u8; 4]) -> Div {
    div()
        .size(px(22.))
        .rounded_sm()
        .border_1()
        .border_color(rgb(0x929292))
        .bg(gpui::rgba(u32::from_be_bytes(color)))
}
pub(super) fn panel(p: &Picker, cx: &mut Context<Editor>) -> Div {
    let color = parse(&p.input.read(cx).content);
    let saved = color.is_some_and(|c| p.colors.favorites.contains(&c));
    let mut body = div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .py_1()
        .px_2()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x252d35));
    body = body.child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child("调色板")
            .child(div().w(px(168.)).child(p.input.clone()))
            .when_some(color, |d, c| {
                d.child(chip(c))
                    .child(format!("{} · {},{},{},{}", hex(c), c[0], c[1], c[2], c[3]))
            })
            .child(
                super::button(if saved { "取消收藏" } else { "收藏" })
                    .debug_selector(|| "palette-favorite".into())
                    .on_click(cx.listener(|this, _, w, cx| this.palette_use(true, w, cx))),
            )
            .child(
                super::button("画布吸色")
                    .debug_selector(|| "palette-sample".into())
                    .on_click(cx.listener(|this, _, w, cx| {
                        if let Some(p) = &mut this.preview.stage.picker {
                            p.sampling = true;
                            p.message.clear();
                            w.focus(&this.canvas_focus);
                            cx.notify();
                        }
                    })),
            )
            .child(
                super::button("使用颜色")
                    .debug_selector(|| "palette-use".into())
                    .on_click(cx.listener(|this, _, w, cx| this.palette_use(false, w, cx))),
            )
            .child(
                super::button("取消")
                    .debug_selector(|| "palette-cancel".into())
                    .on_click(cx.listener(|this, _, w, cx| this.palette_cancel(w, cx))),
            ),
    );
    body = body.child(hsv::controls(p, cx));
    for (id, label, colors) in [
        ("favorites", "收藏", &p.colors.favorites),
        ("recent", "最近使用", &p.colors.recent),
    ] {
        if colors.is_empty() {
            continue;
        }
        let mut row = div().flex().flex_wrap().gap_1().items_center().child(label);
        for (i, &color) in colors.iter().enumerate() {
            row = row.child(
                chip(color)
                    .id((id, i))
                    .cursor_pointer()
                    .debug_selector(move || format!("palette-{id}-{i}"))
                    .hover(|d| d.border_color(rgb(0xffffff)))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        if let Some(p) = &mut this.preview.stage.picker {
                            p.input.update(cx, |f, cx| f.set(hex(color), cx));
                            p.sampling = false;
                            p.message.clear();
                            w.focus(&p.input.focus_handle(cx));
                            cx.notify();
                        }
                    })),
            );
        }
        body = body.child(row);
    }
    let hint = if !p.message.is_empty() {
        p.message.as_str()
    } else if p.sampling {
        "点击组件取色 · Esc 退出吸色"
    } else {
        "#RRGGBB / #AARRGGBB / R,G,B,A（每项 0–255）"
    };
    body.child(
        div()
            .text_color(rgb(if p.message.is_empty() {
                0xbacbdc
            } else {
                0xffae8c
            }))
            .child(hint.to_owned()),
    )
    .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
        if matches!(e.keystroke.key.as_str(), "escape" | "enter") {
            if !e.is_held {
                if e.keystroke.key == "escape" {
                    this.palette_cancel(w, cx);
                } else {
                    this.palette_use(false, w, cx);
                }
            }
            cx.stop_propagation();
        }
    }))
}
#[cfg(test)]
#[test]
fn palette_channels_roundtrip() {
    for (raw, expected) in [
        ("255,0,0,128", "#80FF0000"),
        ("#aa0123", "#AA0123"),
        ("rgba(16, 32, 48, 0)", "#00102030"),
    ] {
        let c = parse(raw).unwrap();
        assert_eq!(hex(c), expected);
        assert_eq!(parse(expected), Some(c));
    }
    for raw in ["#fff", "#gg1100", "0,0,0,256", "1,2,3", "0,0,0,0,0"] {
        assert_eq!(parse(raw), None);
    }
}

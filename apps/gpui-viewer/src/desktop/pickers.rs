use super::*;
use gpui::{MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point};
use std::{cell::Cell, rc::Rc};

mod assist;
pub(super) mod batch;
mod nine;
mod presets;
#[derive(Default)]
pub(super) struct Pickers {
    pub(super) presets: Option<presets::Panel>,
    target: Option<usize>,
    assist: assist::Assist,
    copied: Option<[i32; 4]>,
    image: Option<(Arc<RenderImage>, [i32; 2])>,
    drag: Option<Slide>,
}
#[derive(Clone, Copy)]
enum Slide {
    Channel(usize),
    Grid(usize),
}
pub(super) fn rgba_bytes(value: &str) -> Option<[u8; 4]> {
    let hex = value.strip_prefix('#')?;
    if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|v| v.is_ascii_hexdigit()) {
        return None;
    }
    let [a, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some([r, g, b, if hex.len() == 6 { 255 } else { a }])
}
fn channel_value(raw: &str, i: usize, n: u8) -> String {
    let mut values = rgba_bytes(raw).unwrap_or([255; 4]);
    values[i] = n;
    let [r, g, b, a] = values;
    if a == 255 && raw.len() != 9 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
    }
}
fn valid_edges(raw: &str, [w, h]: [i32; 2]) -> Option<[i32; 4]> {
    if let Some([x, y, dx, dy]) = raw
        .split(',')
        .map(|s| s.trim().parse::<i32>().ok())
        .collect::<Option<Vec<_>>>()
        .and_then(|v| <[i32; 4]>::try_from(v).ok())
    {
        if x >= 0
            && y >= 0
            && dx > 0
            && dy > 0
            && x.checked_add(dx).is_some_and(|v| v <= w)
            && y.checked_add(dy).is_some_and(|v| v <= h)
        {
            return Some([x, y, x + dx, y + dy]);
        }
    }
    None
}
fn edges(raw: &str, [w, h]: [i32; 2]) -> [i32; 4] {
    valid_edges(raw, [w, h]).unwrap_or([w / 3, h / 3, w - w / 3, h - h / 3])
}
fn grid_value(raw: &str, size: [i32; 2], edge: usize, n: i32) -> String {
    let mut v = edges(raw, size);
    v[edge] = if edge < 2 {
        n.clamp(0, v[edge + 2] - 1)
    } else {
        n.clamp(v[edge - 2] + 1, size[edge - 2])
    };
    format!("{},{},{},{}", v[0], v[1], v[2] - v[0], v[3] - v[1])
}
fn relative(pos: Point<Pixels>, b: Bounds<Pixels>) -> [f32; 2] {
    [
        (f32::from(pos.x - b.origin.x) / f32::from(b.size.width).max(1.)).clamp(0., 1.),
        (f32::from(pos.y - b.origin.y) / f32::from(b.size.height).max(1.)).clamp(0., 1.),
    ]
}
impl Editor {
    pub(super) fn load_grid(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.pickers.target = Some(index);
        self.pickers.drag = None;

        if let Some((old, _)) = self.pickers.image.take() {
            cx.drop_image(old, Some(w));
        }
        let entry = &self.ws.entries[index];
        let package = &self.ws.project.packages[entry.package];
        let res = &package.info.resources[entry.resource];
        if let Some(pixels) = fgui_render::decode_image(&package.resource_file(res), [None, None]) {
            let (width, height) = pixels.dimensions();
            if width > 0 && height > 0 {
                self.pickers.image = Some((render_image(pixels), [width as i32, height as i32]));
            }
        }
        self.start_assist(cx);
    }
    fn slide(&mut self, pos: Point<Pixels>, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let fractions = relative(pos, bounds);
        let raw = self.value.read(cx).content.as_ref();
        let value = match self.pickers.drag {
            Some(Slide::Channel(i)) => channel_value(raw, i, (fractions[0] * 255.).round() as u8),
            Some(Slide::Grid(i)) => {
                let Some((_, size)) = &self.pickers.image else {
                    return;
                };
                let axis = i % 2;
                let value = grid_value(
                    raw,
                    *size,
                    i,
                    (fractions[axis] * size[axis] as f32).round() as i32,
                );
                if self.pickers.assist.symmetry[axis] {
                    assist::symmetric(&value, *size, axis, i >= 2)
                } else {
                    value
                }
            }
            None => return,
        };
        self.value.update(cx, |v, cx| v.set(value, cx));
        cx.notify();
    }
    fn track(&self, panel: Div, channel: Option<usize>, cx: &mut Context<Self>) -> Div {
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let painted = bounds.clone();
        let start = bounds.clone();
        panel
            .relative()
            .cursor_pointer()
            .child(
                gpui::canvas(move |b, _, _| painted.set(b), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    let bounds = start.get();
                    let pt = relative(e.position, bounds);
                    this.pickers.drag = if let Some(i) = channel {
                        Some(Slide::Channel(i))
                    } else if let Some((_, size)) = &this.pickers.image {
                        let edges = edges(this.value.read(cx).content.as_ref(), *size);
                        let lengths = [f32::from(bounds.size.width), f32::from(bounds.size.height)];
                        (0..4)
                            .min_by_key(|i| {
                                let a = i % 2;
                                ((pt[a] - edges[*i] as f32 / size[a] as f32).abs()
                                    * lengths[a]
                                    * 100.) as i32
                            })
                            .map(Slide::Grid)
                    } else {
                        None
                    };
                    this.slide(e.position, bounds, cx);
                    cx.stop_propagation();
                }),
            )
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                if e.pressed_button != Some(MouseButton::Left) {
                    this.pickers.drag = None;
                    return;
                }
                if matches!((channel,this.pickers.drag),(Some(a),Some(Slide::Channel(b))) if a==b)
                    || matches!((channel, this.pickers.drag), (None, Some(Slide::Grid(_))))
                {
                    this.slide(e.position, bounds.get(), cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.pickers.drag = None),
            )
    }
    pub(super) fn channels(&self, cx: &mut Context<Self>) -> Div {
        let raw = self.value.read(cx).content.as_ref();
        let bytes = rgba_bytes(raw).unwrap_or([255; 4]);
        let [r, g, b, a] = bytes;
        let color = gpui::rgba(u32::from_be_bytes([r, g, b, a]));
        let mut view = div().mt_2().child(
            div()
                .flex()
                .child(
                    div()
                        .flex_1()
                        .bg(rgb(0xffffff))
                        .child(div().h(px(24.)).bg(color)),
                )
                .child(
                    div()
                        .flex_1()
                        .bg(rgb(0x222222))
                        .child(div().h(px(24.)).bg(color)),
                ),
        );
        for (i, (label, tint)) in [
            ("R", 0xd76262),
            ("G", 0x49a875),
            ("B", 0x488fd6),
            ("A", 0xaaaaaa),
        ]
        .into_iter()
        .enumerate()
        {
            let ratio = bytes[i] as f32 / 255.;
            let track = div().flex_1().h(px(20.)).bg(rgb(0x242424)).child(
                div()
                    .h_full()
                    .w(gpui::relative(ratio))
                    .bg(rgb(tint))
                    .border_r_2()
                    .border_color(rgb(0xffffff)),
            );
            view = view.child(
                div()
                    .mt_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(label)
                    .child(self.track(track, Some(i), cx))
                    .child(div().w(px(32.)).child(bytes[i].to_string())),
            );
        }
        view
    }
    pub(super) fn grid_view(&self, _: &mut Context<Self>) -> Div {
        div().child("图片预览不可用，可输入中心区域坐标")
    }
    pub(super) fn grid_target(&self, index: usize) -> Result<(), String> {
        if self.pickers.target != Some(index) {
            return Err("图片选择已变化，请重新打开图片缩放".into());
        }
        if let Some((_, sz)) = &self.pickers.image {
            let entry = self.ws.entries.get(index).ok_or("资源已变化")?;
            let pkg = &self.ws.project.packages[entry.package];
            let r = &pkg.info.resources[entry.resource];
            let path = pkg.resource_file(r);
            let pixels = fgui_render::decode_image(&path, [None, None])
                .ok_or("无法重新读取源图，请检查文件")?;
            if [pixels.width() as i32, pixels.height() as i32] != *sz {
                return Err("图片尺寸已变化，请重新打开图片缩放".into());
            }
            let displayed = self
                .pickers
                .image
                .as_ref()
                .and_then(|(frame, _)| frame.as_bytes(0))
                .ok_or("预览数据不可用")?;
            if !pixels
                .pixels()
                .zip(displayed.chunks_exact(4))
                .all(|(p, b)| [p[2], p[1], p[0], p[3]] == b)
            {
                return Err("源图已变化，请重新打开图片缩放".into());
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_cannot_invert_or_overflow() {
        assert_eq!(grid_value("2,1,6,4", [12, 8], 0, 9), "7,1,1,4");
        assert_eq!(grid_value("normal", [1, 1], 3, 0), "0,0,1,1");
        assert_eq!(edges("2147483647,0,3,3", [12, 9]), [4, 3, 8, 6]);
    }
    #[test]
    fn alpha_and_hex_roundtrip() {
        assert_eq!(channel_value("#A0123456", 1, 255), "#A012FF56");
        assert_eq!(channel_value("#123456", 3, 0), "#00123456");
        assert_eq!(channel_value("#123456", 2, 5), "#123405");
    }
}

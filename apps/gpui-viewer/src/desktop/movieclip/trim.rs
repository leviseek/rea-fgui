use super::*;
use fgui_model::MovieclipFrame;
use fgui_render::MovieClip;
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Rect {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
impl Rect {
    fn union(self, other: Self) -> Self {
        Self {
            l: self.l.min(other.l),
            t: self.t.min(other.t),
            r: self.r.max(other.r),
            b: self.b.max(other.b),
        }
    }
    fn shifted(self, x: i32, y: i32) -> Self {
        Self {
            l: self.l + x,
            r: self.r + x,
            t: self.t + y,
            b: self.b + y,
        }
    }
    fn padded(self, p: i32) -> Self {
        Self {
            l: self.l - p,
            t: self.t - p,
            r: self.r + p,
            b: self.b + p,
        }
    }
}
fn visible(img: &image::RgbaImage, threshold: u8) -> Option<Rect> {
    let mut bounds = None::<Rect>;
    for (x, y, pixel) in img.enumerate_pixels() {
        if pixel[3] < threshold {
            continue;
        }
        let (l, t) = (x as i32, y as i32);
        let pt = Rect {
            l,
            t,
            r: l + 1,
            b: t + 1,
        };
        bounds = Some(bounds.map_or(pt, |b| b.union(pt)));
    }
    bounds
}
fn position(f: &mut MovieclipFrame, x: i32, y: i32) -> Result<(), String> {
    if i16::try_from(x).is_err() || i16::try_from(y).is_err() {
        return Err("裁剪后偏移超出允许范围".into());
    }
    f.x = x;
    f.y = y;
    Ok(())
}

// Read scaled source pixels before the old canvas clips them. The caller owns
// a candidate snapshot and commits it only after all dimensions are valid.
pub(super) fn crop(
    clip: &MovieClip,
    frames: &mut [MovieclipFrame],
    textures: &mut Vec<Arc<Vec<u8>>>,
    only: Option<usize>,
    threshold: u8,
    pad: i32,
) -> Result<Option<(i32, i32)>, String> {
    if threshold == 0 || !(0..=8191).contains(&pad) {
        return Err("Alpha 阈值须为 1–255，边距须为 0–8191 像素".into());
    }
    let empty = "没有达到阈值的像素，请降低阈值或选择其他帧";
    if let Some(i) = only {
        let img = clip.frame_image(i)?.ok_or(empty)?;
        let rect = visible(&img, threshold).ok_or(empty)?.padded(pad);
        let f = &mut frames[i];
        let (x, y) = (rect.l.max(0), rect.t.max(0));
        let (w, h) = (rect.r.min(f.width) - x, rect.b.min(f.height) - y);
        if (w, h) == (f.width, f.height) {
            return Ok(None);
        }
        if w.max(h) > 8192 {
            return Err("裁剪后纹理尺寸超过 8192".into());
        }
        position(f, f.x + x, f.y + y)?;
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::imageops::crop_imm(&img, x as u32, y as u32, w as u32, h as u32)
            .to_image()
            .write_to(&mut bytes, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        let bytes = bytes.into_inner();
        let slot = f.texture as usize;
        let shared = frames
            .iter()
            .enumerate()
            .any(|(j, f)| j != i && f.texture == slot as i32);
        let texture = if let Some(j) = textures.iter().position(|t| **t == bytes) {
            j
        } else if !shared {
            textures[slot] = Arc::new(bytes);
            slot
        } else {
            if textures.len() >= 32767 {
                return Err("已达纹理数量上限".into());
            }
            textures.push(Arc::new(bytes));
            textures.len() - 1
        };
        let f = &mut frames[i];
        f.texture = texture as i32;
        f.width = w;
        f.height = h;
        return Ok(None);
    }
    // Whole-clip trim changes the common canvas only. Keep the original texture
    // table and preserve the relative placement of even faint or transparent frames.
    let mut cache = HashMap::new();
    let mut union = None::<Rect>;
    for (i, f) in frames.iter().enumerate() {
        if f.texture < 0 || f.width <= 0 || f.height <= 0 {
            continue;
        }
        let entry = cache.entry((f.texture, f.width, f.height));
        let bounds = match entry {
            std::collections::hash_map::Entry::Occupied(e) => *e.get(),
            std::collections::hash_map::Entry::Vacant(e) => *e.insert(
                clip.frame_image(i)?
                    .as_ref()
                    .and_then(|img| visible(img, threshold)),
            ),
        };
        if let Some(b) = bounds {
            let world = b.shifted(f.x, f.y);
            union = Some(union.map_or(world, |old| old.union(world)));
        }
    }
    let b = union.ok_or(empty)?.padded(pad);
    let (w, h) = (b.r - b.l, b.b - b.t);
    if w.max(h) > 8192 || i64::from(w) * i64::from(h) > 16_777_216 {
        return Err(format!("裁剪画布 {w} × {h} 过大，请减小边距"));
    }
    for f in frames
        .iter_mut()
        .filter(|f| f.texture >= 0 && f.width > 0 && f.height > 0)
    {
        position(f, f.x - b.l, f.y - b.t)?;
    }
    Ok(Some((w, h)))
}

impl Player {
    pub(in crate::desktop) fn trim_fields(&mut self, cx: &mut Context<Editor>) {
        if !self.rail_enabled() || self.draft.readonly.is_some() {
            return;
        }
        self.pause(Instant::now());
        self.notice.clear();
        self.trim = Some([("Alpha 阈值", "1"), ("边距", "0")].map(|(label, v)| {
            cx.new(|cx| {
                let mut input = TextInput::new(label, cx);
                input.set(v.into(), cx);
                input
            })
        }));
        cx.notify();
    }
    pub(in crate::desktop) fn cancel_trim(&mut self) {
        self.trim = None;
        self.notice.clear();
    }
    pub(in crate::desktop) fn trim_apply(&mut self, all: bool, cx: &App) {
        let Some([alpha, margin]) = &self.trim else {
            return;
        };
        let alpha = alpha.read(cx).content.trim().parse::<u8>();
        let margin = margin.read(cx).content.trim().parse::<i32>();
        match (alpha, margin) {
            (Ok(threshold), Ok(pad)) => self.change(Change::Trim {
                all,
                threshold,
                pad,
            }),
            _ => self.notice = "请输入 1–255 的 Alpha 阈值和 0–8191 的整数边距".into(),
        }
    }
    pub(super) fn trim_tools(&self, mut tools: Div, cx: &mut Context<Editor>) -> Div {
        let Some(fields) = &self.trim else {
            return tools;
        };
        for (label, input) in ["Alpha 阈值 (1–255)", "边距 (px)"].into_iter().zip(fields) {
            tools = tools.child(
                div()
                    .w(px(140.))
                    .text_xs()
                    .child(label)
                    .child(input.clone()),
            );
        }
        for (label, all) in [("裁当前帧纹理", false), ("裁整段画布", true)] {
            tools = tools.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(p) = &mut this.movie {
                    p.trim_apply(all, cx);
                    cx.notify();
                }
            })));
        }
        tools.child(button("取消裁剪").on_click(cx.listener(|this, _, _, cx| {
            if let Some(p) = &mut this.movie {
                p.cancel_trim();
                cx.notify();
            }
        })))
    }
}

use super::preview::{mul, num, Box2, Frame};
use image::RgbaImage;
use serde::Deserialize;
use std::collections::HashMap;
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Glyph {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    bearing_x: i32,
    bearing_y: i32,
    advance: i32,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    glyphs: HashMap<char, Glyph>,
    line_height: i32,
}
struct Font {
    data: Data,
    image: RgbaImage,
}
#[derive(Default)]
pub(super) struct Fonts(HashMap<String, Font>);
fn atlas_bytes(key: &str) -> Option<(&'static [u8], &'static [u8])> {
    macro_rules! atlas {
        ($($name:literal),*) => {
            match key {
                $($name => (
                    include_bytes!(concat!("../../../apps/viewer/public/glyph-atlas/atlas-", $name, ".json")).as_slice(),
                    include_bytes!(concat!("../../../apps/viewer/public/glyph-atlas/atlas-", $name, ".png")).as_slice(),
                )),*,
                _ => return None,
            }
        }
    }
    Some(atlas!(
        "10", "11", "12", "12-bold", "13", "14", "16", "16-bold", "18", "24", "30", "36"
    ))
}
fn font(key: &str) -> Option<Font> {
    let (data, png) = atlas_bytes(key)?;
    Some(Font {
        data: serde_json::from_slice(data).ok()?,
        image: image::load_from_memory(png).ok()?.into_rgba8(),
    })
}
// 只剥离成对的链接标记；普通文本和未闭合标记保留原样。
fn strip_links(mut text: &str) -> String {
    let mut result = String::new();
    while let Some((prefix, after)) = text.split_once("[url") {
        if !after.starts_with(['=', ']']) {
            result.push_str(prefix);
            result.push_str("[url");
            text = after;
            continue;
        }
        let Some((_, body)) = after.split_once(']') else {
            break;
        };
        let Some((label, tail)) = body.split_once("[/url]") else {
            break;
        };
        result.push_str(prefix);
        result.push_str(label);
        text = tail;
    }
    result.push_str(text);
    result
}
// 单个段落的 UBB 颜色延续到该段折出的所有行。
fn line_color(text: &str, base: [u8; 4]) -> (&str, [u8; 4]) {
    let Some((hex, body)) = text
        .strip_prefix("[color=#")
        .and_then(|s| s.strip_suffix("[/color]"))
        .and_then(|s| s.split_once(']'))
    else {
        return (text, base);
    };
    if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return (text, base);
    }
    let mut ink = super::preview::color(hex);
    ink[3] = mul(ink[3], base[3]);
    (body, ink)
}
impl Data {
    fn measure(&self, text: &str, spacing: i32, leading: i32) -> Option<[i32; 2]> {
        let mut width = 0;
        let mut lines = 0;
        for line in text.split('\n').take(4096) {
            let mut w = 0i32;
            for (i, ch) in line.chars().enumerate() {
                w = w.saturating_add(self.glyphs.get(&ch)?.advance.saturating_add(if i == 0 {
                    0
                } else {
                    spacing
                }));
            }
            width = width.max(w);
            lines += 1;
        }
        let step = self.line_height + (leading.clamp(1, 65536) - 1);
        Some([
            width.min(1_000_000) + 4,
            self.line_height + 4 + step * (lines - 1),
        ])
    }
}

/// Measure plain content or a single supported UBB link. Unrecognized markup
/// cannot be safely counted as visible glyphs.
pub fn label_size(el: &fgui_model::ElementInfo, declared: [f64; 2]) -> Option<[f64; 2]> {
    if el.kind == "text" {
        return plain_text_size(el, declared);
    }
    if el.kind != "richtext" {
        return None;
    }
    let raw = el.attrs.get("text")?;
    if raw.contains(['<', '>']) {
        return None;
    }
    let mut label = el.clone();
    label.kind = "text".into();
    if matches!(label.attrs.remove("ubb").as_deref(), Some("true" | "1")) {
        let visible = strip_links(raw);
        if visible.contains(['[', ']']) {
            return None;
        }
        label.attrs.insert("text".into(), visible);
    }
    plain_text_size(&label, declared)
}

/// Read-only size for a plain label. Unsupported fonts, markup and wrapping
/// keep their authored dimensions rather than guessing a layout.
pub fn plain_text_size(el: &fgui_model::ElementInfo, declared: [f64; 2]) -> Option<[f64; 2]> {
    let attr = |key: &str| el.attrs.get(key).map(String::as_str);
    let auto = attr("autoSize").unwrap_or("both");
    if el.kind != "text"
        || !matches!(auto, "both" | "height")
        || declared.iter().any(|v| *v <= 0.)
        || attr("font").is_some_and(|v| !v.is_empty())
        || matches!(attr("ubb"), Some("true" | "1"))
        || matches!(attr("template"), Some("true" | "1"))
    {
        return None;
    }
    let text = attr("text")?;
    if text.is_empty() || text.contains(['\n', '\r']) {
        return None;
    }
    let size = attr("fontSize").unwrap_or("12").parse::<u16>().ok()?;
    let bold = matches!(attr("bold"), Some("true" | "1"));
    let spacing = attr("letterSpacing").unwrap_or("0").parse::<i32>().ok()?;
    if spacing.unsigned_abs() > 65536 {
        return None;
    }
    // Cache only the finite set of bundled metrics, without decoding atlas pixels.
    static METRICS: std::sync::LazyLock<std::sync::Mutex<HashMap<(u16, bool), Data>>> =
        std::sync::LazyLock::new(Default::default);
    let mut metrics = METRICS.lock().ok()?;
    let data = match metrics.entry((size, bold)) {
        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
        std::collections::hash_map::Entry::Vacant(entry) => {
            let key = format!("{size}{}", if bold { "-bold" } else { "" });
            let (json, _) = atlas_bytes(&key)?;
            entry.insert(serde_json::from_slice(json).ok()?)
        }
    };
    let [width, height] = data.measure(text, spacing, 3).or_else(|| {
        // For an unrepresented all-Han label, infer a full-em advance only
        // when the bundled face has a uniform Han advance of exactly one em.
        let han = |ch: char| ('\u{4e00}'..='\u{9fff}').contains(&ch);
        if !text.chars().all(han) {
            return None;
        }
        let mut widths = data
            .glyphs
            .iter()
            .filter(|(ch, _)| han(**ch))
            .map(|(_, g)| g.advance);
        let em = i32::from(size);
        if widths.next() != Some(em) || !widths.all(|w| w == em) {
            return None;
        }
        let n = i32::try_from(text.chars().count()).ok()?;
        let width = em
            .checked_mul(n)?
            .checked_add(spacing.checked_mul(n - 1)?)?
            .checked_add(4)?;
        Some([width.max(4), data.line_height + 4])
    })?;
    if width > 65536 {
        return None;
    }
    if auto == "height" {
        if f64::from(width) > declared[0] && !matches!(attr("singleLine"), Some("true" | "1")) {
            return None;
        }
        Some([declared[0], height.into()])
    } else {
        Some([width.into(), height.into()])
    }
}
impl Fonts {
    fn get(&mut self, key: &str) -> Option<&Font> {
        if !self.0.contains_key(key) {
            self.0.insert(key.to_owned(), font(key)?);
        }
        self.0.get(key)
    }
    pub(super) fn measure(&mut self, el: &fgui_xml::Element, text: &str) -> Option<[i32; 2]> {
        let size = num(el.attr("fontSize"), 12);
        let key = format!(
            "{size}{}",
            if el.attr("bold") == Some("true") {
                "-bold"
            } else {
                ""
            }
        );
        let font = self.get(&key)?;
        font.data.measure(
            text,
            num(el.attr("letterSpacing"), 0),
            num(el.attr("leading"), 3),
        )
    }

    pub(super) fn draw(
        &mut self,
        frame: &mut Frame,
        el: &fgui_xml::Element,
        text: &str,
        mut b: Box2,
        clip: Box2,
        tint: [u8; 4],
    ) {
        if text.is_empty() {
            return;
        }
        let link = el.attr("ubb") == Some("true") && text.contains("[url");
        let plain;
        let text = if link {
            plain = strip_links(text);
            plain.as_str()
        } else {
            text
        };
        let size = num(el.attr("fontSize"), 12);
        let key = format!(
            "{size}{}",
            if el.attr("bold") == Some("true") {
                "-bold"
            } else {
                ""
            }
        );
        let Some(font) = self.get(&key) else {
            frame.warnings.insert(format!("font {key}"));
            return;
        };
        let glyphs = &font.data.glyphs;
        let line = font.data.line_height;
        let spacing = num(el.attr("letterSpacing"), 0);
        let step = line + (num(el.attr("leading"), 3) - 1).max(0);
        let advance = |ch: &char| glyphs.get(ch).map_or(size, |g| g.advance);
        let width = |s: &str| {
            s.chars()
                .map(|ch| advance(&ch) + spacing)
                .fold(0i32, i32::saturating_add)
                .saturating_sub(spacing)
                .clamp(0, 1_000_000)
        };
        let declared_height = b.h;
        let auto = el.attr("autoSize").unwrap_or("both");
        let single = matches!(el.attr("singleLine"), Some("true" | "1"));
        let flat;
        let text = if single && text.contains('\n') {
            flat = text.replace("\r\n", " ").replace('\n', " ");
            flat.as_str()
        } else {
            text
        };
        let wrap = matches!(auto, "none" | "height") && !single;
        let mut lines = Vec::new();
        'paragraphs: for raw in text.split('\n') {
            let raw = raw.strip_suffix('\r').unwrap_or(raw);
            let (s, ink) = if el.attr("ubb") == Some("true") {
                line_color(raw, tint)
            } else {
                (raw, tint)
            };
            let mut start = 0;
            let mut used = 0i32;
            if wrap {
                for (i, ch) in s.char_indices() {
                    let w = advance(&ch);
                    let next =
                        used.saturating_add(w)
                            .saturating_add(if i > start { spacing } else { 0 });
                    if i > start && next > (b.w - 4).max(1) {
                        lines.push((&s[start..i], ink));
                        if lines.len() >= 4096 {
                            break 'paragraphs;
                        }
                        start = i;
                        used = w;
                    } else {
                        used = next;
                    }
                }
            }
            lines.push((&s[start..], ink));
            if lines.len() >= 4096 {
                break;
            }
        }
        let height = line + 4 + step * (lines.len() as i32 - 1);
        let natural = lines.iter().map(|(s, _)| width(s)).max().unwrap_or(0) + 4;
        if auto == "both" {
            b.w = natural;
            b.h = height;
        } else if auto == "height" {
            b.h = height;
        }
        let scale = if auto == "shrink" {
            (b.w as f64 / natural as f64)
                .min(b.h as f64 / height as f64)
                .min(1.)
        } else {
            1.
        };
        if scale <= 0. || b.w <= 0 || b.h <= 0 {
            return;
        }
        let bounds = clip.clip(b);
        let scaled = |n: i32| (n as f64 * scale).round() as i32;
        let effect_ink = |raw: &str| {
            let mut ink = super::preview::color(raw);
            if el
                .attr("color")
                .map(super::preview::color)
                .is_none_or(|c| c[3] == 255)
            {
                ink[3] = mul(ink[3], tint[3]);
            }
            ink
        };
        let stroke = el.attr("strokeColor").map(effect_ink);
        let radius = num(el.attr("strokeSize"), 1).clamp(1, 16);
        let shadow = el.attr("shadowColor").map(effect_ink);
        let offset = el
            .attr("shadowOffset")
            .and_then(|v| v.split_once(','))
            .map_or([1, 1], |(x, y)| {
                [x, y].map(|s| num(Some(s.trim()), 1).clamp(-4096, 4096))
            });
        let mut mask = if stroke.is_some() || shadow.is_some() {
            Effects::new(bounds)
        } else {
            None
        };
        let height = scaled(height);
        let mut y = b.y
            + 2
            + match el.attr("vAlign") {
                Some("middle") => (b.h - height).max(0) / 2,
                Some("bottom") => (b.h - height).max(0),
                _ => 0,
            };
        for (s, tint) in lines {
            let mut x = b.x
                + match el.attr("align") {
                    Some("center") => (b.w - scaled(width(s))) / 2,
                    Some("right") => b.w - scaled(width(s)) - 2,
                    _ => 2,
                };
            if link || el.attr("underline") == Some("true") {
                let py = y - 2
                    + if el.name == "richtext" {
                        line
                    } else {
                        declared_height
                    };
                if py >= bounds.y && py < bounds.y + bounds.h {
                    for px in x.max(bounds.x)..(x + scaled(width(s))).min(bounds.x + bounds.w) {
                        frame.blend(px, py, tint);
                    }
                }
            }
            let origin = x;
            let mut pen = 0i32;
            for ch in s.chars() {
                if let Some(g) = glyphs.get(&ch) {
                    for dy in 0..scaled(g.h as i32).max(1) {
                        let py = y + scaled(g.bearing_y) + dy;
                        if py < bounds.y || py >= bounds.y + bounds.h {
                            continue;
                        }
                        for dx in 0..scaled(g.w as i32).max(1) {
                            if g.w == 0 || g.h == 0 {
                                continue;
                            }
                            let px = x + scaled(g.bearing_x) + dx;
                            if px < bounds.x || px >= bounds.x + bounds.w {
                                continue;
                            }
                            let mut c = tint;
                            let sample = |d: i32, n: u32| ((d as f64 / scale) as u32).min(n - 1);
                            let a = font.image[(g.x + sample(dx, g.w), g.y + sample(dy, g.h))].0[3];
                            if a == 0 {
                                continue;
                            }
                            c[3] = mul(c[3], a);
                            if let Some(layer) = &mut mask {
                                layer.put(px, py, a, c);
                            } else {
                                frame.blend(px, py, c);
                            }
                        }
                    }
                } else {
                    frame.warnings.insert(format!("glyph {key}"));
                }
                pen = pen.saturating_add(advance(&ch) + spacing);
                x = origin.saturating_add(scaled(pen));
                if x > bounds.x + bounds.w && spacing >= 0 {
                    break;
                }
            }
            y += scaled(step).max(1);
        }
        if let Some(layer) = mask {
            layer.paint(frame, clip, shadow, offset, stroke, radius);
        }
    }
}

// Rasterize the glyphs first so shadows and strokes never cover adjacent letters.
// A bounded alpha mask keeps large or off-screen text from allocating a full document.
struct Effects {
    area: Box2,
    alpha: image::GrayImage,
    ink: RgbaImage,
}
impl Effects {
    fn new(area: Box2) -> Option<Self> {
        let (w, h) = (area.w as u32, area.h as u32);
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 8 * 1024 * 1024 {
            return None;
        }
        Some(Self {
            area,
            alpha: image::GrayImage::new(w, h),
            ink: RgbaImage::new(w, h),
        })
    }
    fn put(&mut self, x: i32, y: i32, a: u8, c: [u8; 4]) {
        let at = ((x - self.area.x) as u32, (y - self.area.y) as u32);
        if self.alpha[at].0[0] <= a {
            self.alpha[at].0[0] = a;
            self.ink[at] = image::Rgba(c);
        }
    }
    fn paint(
        self,
        frame: &mut Frame,
        clip: Box2,
        shadow: Option<[u8; 4]>,
        offset: [i32; 2],
        stroke: Option<[u8; 4]>,
        radius: i32,
    ) {
        let draw = |frame: &mut Frame, x: i32, y: i32, mut c: [u8; 4], a: u8| {
            if x >= clip.x && y >= clip.y && x < clip.x + clip.w && y < clip.y + clip.h {
                c[3] = mul(c[3], a);
                if c[3] != 0 {
                    frame.blend(x, y, c);
                }
            }
        };
        let b = self.area;
        if let Some(color) = shadow {
            for (x, y, a) in self.alpha.enumerate_pixels() {
                if a[0] != 0 {
                    draw(
                        frame,
                        b.x + x as i32 + offset[0],
                        b.y + y as i32 + offset[1],
                        color,
                        a[0],
                    );
                }
            }
        }
        if let Some(color) = stroke {
            let stride = (b.w + radius * 2) as usize;
            let mut outline = vec![0u8; stride * (b.h + radius * 2) as usize];
            for (x, y, a) in self.alpha.enumerate_pixels() {
                if a[0] == 0 {
                    continue;
                }
                if x > 0
                    && y > 0
                    && x + 1 < self.alpha.width()
                    && y + 1 < self.alpha.height()
                    && [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                        .iter()
                        .all(|&at| self.alpha[at][0] == 255)
                {
                    continue;
                }
                for dy in -radius..=radius {
                    let half = ((radius * radius - dy * dy) as f64).sqrt() as usize;
                    let i =
                        (y as i32 + radius + dy) as usize * stride + x as usize + radius as usize;
                    for v in &mut outline[i - half..=i + half] {
                        *v = (*v).max(a[0]);
                    }
                }
            }
            for (i, a) in outline.into_iter().enumerate() {
                if a != 0 {
                    draw(
                        frame,
                        b.x + (i % stride) as i32 - radius,
                        b.y + (i / stride) as i32 - radius,
                        color,
                        a,
                    );
                }
            }
        }
        for (x, y, c) in self.ink.enumerate_pixels() {
            if c[3] != 0 {
                frame.blend(b.x + x as i32, b.y + y as i32, c.0);
            }
        }
    }
}

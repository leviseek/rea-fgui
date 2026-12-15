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
fn font(key: &str) -> Option<Font> {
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
    let (data, png) =
        atlas!("10", "11", "12", "12-bold", "13", "14", "16", "16-bold", "18", "24", "30", "36");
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
        let spacing = num(el.attr("letterSpacing"), 0);
        let mut width = 0;
        let mut lines = 0;
        for line in text.split('\n').take(4096) {
            let mut w = 0i32;
            for (i, ch) in line.chars().enumerate() {
                w = w.saturating_add(
                    font.data.glyphs.get(&ch)?.advance + if i == 0 { 0 } else { spacing },
                );
            }
            width = width.max(w);
            lines += 1;
        }
        let step = font.data.line_height + (num(el.attr("leading"), 3) - 1).max(0);
        Some([
            width.min(1_000_000) + 4,
            font.data.line_height + 4 + step * (lines - 1),
        ])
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
        let wrap = el.attr("autoSize") == Some("none") && el.attr("singleLine") != Some("true");
        let mut lines = Vec::new();
        let mut wrapped = false;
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
                        wrapped = true;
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
        if el.attr("autoSize").is_none() {
            b.w = lines.iter().map(|(s, _)| width(s)).max().unwrap_or(0) + 4;
            b.h = height;
        } else if wrapped {
            b.h = b.h.max(height);
        }
        let bounds = clip.clip(b);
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
                    Some("center") => (b.w - width(s)) / 2,
                    Some("right") => b.w - width(s) - 2,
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
                    for px in x.max(bounds.x)..(x + width(s)).min(bounds.x + bounds.w) {
                        frame.blend(px, py, tint);
                    }
                }
            }
            for ch in s.chars() {
                if let Some(g) = glyphs.get(&ch) {
                    for dy in 0..g.h {
                        let py = y + g.bearing_y + dy as i32;
                        if py < bounds.y || py >= bounds.y + bounds.h {
                            continue;
                        }
                        for dx in 0..g.w {
                            let px = x + g.bearing_x + dx as i32;
                            if px < bounds.x || px >= bounds.x + bounds.w {
                                continue;
                            }
                            let mut c = tint;
                            c[3] = mul(c[3], font.image[(g.x + dx, g.y + dy)].0[3]);
                            frame.blend(px, py, c);
                        }
                    }
                } else {
                    frame.warnings.insert(format!("glyph {key}"));
                }
                x = x.saturating_add(advance(&ch) + spacing);
                if x > bounds.x + bounds.w && spacing >= 0 {
                    break;
                }
            }
            y += step;
        }
    }
}

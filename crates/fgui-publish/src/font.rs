//! BMFont `.fnt` → 官方 font 资源 rawData。
//!
//! 官方（PublishHandler）把 .fnt 解析后内嵌成 font item 的 rawData，不写 `file`。
//! 实测（合成包 + 官方发布）格式为**大端**：
//!
//! ```text
//! 16 字节头：02 00 00 00 00 0a 00 00 00 1a 01 01 00 <pages-1:u16be> 00
//! u16be fontSize
//! 6 字节 0
//! u16be lineHeight
//! 2 字节 0
//! u16be 字形数
//! 每个字形（35 字节）：
//!   u16be 33（记录长度）
//!   u16be charId
//!   i16be -2
//!   i32be x, y, xOffset, yOffset, width, height, xAdvance
//!   u8 channel（缺省 0）
//! ```
//!
//! 已用官方字节核对：1 字形 65 B、2 字形 100 B、3 字形（含 page/chnl/非 ASCII）135 B。
//! `spacing/smooth/aa/stretchH/face` 与页面图片尺寸都不进入 rawData。

use crate::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glyph {
    pub id: u16,
    pub x: i32,
    pub y: i32,
    pub x_offset: i32,
    pub y_offset: i32,
    pub width: i32,
    pub height: i32,
    pub x_advance: i32,
    pub channel: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BmFont {
    pub size: u16,
    pub line_height: u16,
    pub pages: u16,
    pub glyphs: Vec<Glyph>,
}

fn attrs(line: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        let key_start = i;
        while i < bytes.len() && bytes[i] != b'=' && !(bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            // 没有 `=` 的 token（如 tag 本身）跳过
            while i < bytes.len() && !(bytes[i] as char).is_whitespace() {
                i += 1;
            }
            continue;
        }
        let key = &line[key_start..i];
        i += 1;
        let value = if i < bytes.len() && bytes[i] == b'"' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            let v = &line[start..i];
            if i < bytes.len() {
                i += 1;
            }
            v
        } else {
            let start = i;
            while i < bytes.len() && !(bytes[i] as char).is_whitespace() {
                i += 1;
            }
            &line[start..i]
        };
        out.push((key, value));
    }
    out
}

fn get<'a>(pairs: &[(&'a str, &'a str)], key: &str) -> Option<&'a str> {
    pairs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

fn num<T: std::str::FromStr>(pairs: &[(&str, &str)], key: &str) -> Option<T> {
    get(pairs, key)?.parse().ok()
}

/// 解析 BMFont 文本；`size` / `lineHeight` 缺失或字形越界时报错。
pub fn parse(text: &str) -> Result<BmFont, Error> {
    let mut size = None;
    let mut line_height = None;
    let mut pages = 1u16;
    let mut glyphs = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let tag = line.split_whitespace().next().unwrap_or("");
        let pairs = attrs(line);
        match tag {
            "info" => size = num::<u16>(&pairs, "size"),
            "common" => {
                line_height = num::<u16>(&pairs, "lineHeight");
                if let Some(p) = num::<u16>(&pairs, "pages") {
                    pages = p.max(1);
                }
            }
            "page" => {
                if let Some(id) = num::<u16>(&pairs, "id") {
                    pages = pages.max(id + 1);
                }
            }
            "char" => {
                let id = num::<u32>(&pairs, "id")
                    .ok_or_else(|| Error::Format("font char 缺少 id".into()))?;
                if id > u16::MAX as u32 {
                    return Err(Error::Unsupported(format!(
                        "字形 {id} 超出 BMP（官方 font 的 charId 是 u16）"
                    )));
                }
                let need = |k: &str| {
                    num::<i32>(&pairs, k)
                        .ok_or_else(|| Error::Format(format!("font char {id} 缺少 {k}")))
                };
                glyphs.push(Glyph {
                    id: id as u16,
                    x: need("x")?,
                    y: need("y")?,
                    x_offset: need("xoffset")?,
                    y_offset: need("yoffset")?,
                    width: need("width")?,
                    height: need("height")?,
                    x_advance: need("xadvance")?,
                    channel: num::<u8>(&pairs, "chnl").unwrap_or(0),
                });
            }
            _ => {}
        }
    }
    let size = size.ok_or_else(|| Error::Format("font 缺少 info size".into()))?;
    let line_height =
        line_height.ok_or_else(|| Error::Format("font 缺少 common lineHeight".into()))?;
    Ok(BmFont {
        size,
        line_height,
        pages,
        glyphs,
    })
}

/// 编码成官方 font rawData（大端）。字形顺序沿用 .fnt 行序（官方不排序）。
pub fn encode(font: &BmFont) -> Vec<u8> {
    let mut out = Vec::with_capacity(30 + font.glyphs.len() * 35);
    out.extend([0x02, 0, 0, 0, 0, 0x0a, 0, 0, 0, 0x1a, 1, 1, 0]);
    out.push((font.pages.saturating_sub(1).min(255)) as u8);
    out.extend([0u8; 2]);
    out.extend(font.size.to_be_bytes());
    out.extend([0u8; 6]);
    out.extend(font.line_height.to_be_bytes());
    out.extend([0u8; 2]);
    let count = u16::try_from(font.glyphs.len()).unwrap_or(u16::MAX);
    out.extend(count.to_be_bytes());
    for g in &font.glyphs {
        out.extend(33u16.to_be_bytes());
        out.extend(g.id.to_be_bytes());
        out.extend((-2i16).to_be_bytes());
        for v in [
            g.x,
            g.y,
            g.x_offset,
            g.y_offset,
            g.width,
            g.height,
            g.x_advance,
        ] {
            out.extend(v.to_be_bytes());
        }
        out.push(g.channel);
    }
    out
}

/// UIBuilder stores one resource ID per glyph instead of a shared BMFont atlas.
pub(crate) fn image_ids(text: &str) -> Result<Vec<String>, Error> {
    let mut ids = Vec::new();
    let mut count = 0;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| line.split_whitespace().next() == Some("char"))
    {
        count += 1;
        if let Some((_, id)) = attrs(line).into_iter().find(|(k, _)| *k == "img") {
            if id.is_empty() {
                return Err(Error::Format("字体字形缺少图片 ID".into()));
            }
            ids.push(id.to_owned());
        }
    }
    if !ids.is_empty() && ids.len() != count {
        return Err(Error::Format("不支持混合图集和独立图片的字体".into()));
    }
    Ok(ids)
}
/// Bind image indices only after the package string table has been allocated.
pub(crate) fn bind_images(
    bytes: &mut [u8],
    text: &str,
    images: &std::collections::HashSet<String>,
    buf: &mut crate::rawdata::WriteBuffer,
) -> Result<(), Error> {
    let ids = image_ids(text)?;
    if ids.is_empty() {
        return Ok(());
    }
    // Header and record offsets are shared with encode() above.
    if bytes.len() != 30 + 35 * ids.len() {
        return Err(Error::Format("字体记录与图片数量不一致".into()));
    }
    bytes[10] = 0;
    bytes[11] = u8::from(!text.split_whitespace().any(|v| v == "colored=true"));
    bytes[12] = u8::from(text.split_whitespace().any(|v| v == "resizable=true"));
    bytes[13] = 0;
    for (glyph, id) in bytes[30..].chunks_exact_mut(35).zip(ids) {
        if !images.contains(&id) {
            return Err(Error::Format(format!("字体引用的图片未发布：{id}")));
        }
        let index = buf.add_string(Some(&id));
        if index >= 0xfffd {
            return Err(Error::Format("字形图片索引越界".into()));
        }
        glyph[4..6].copy_from_slice(&index.to_be_bytes());
    }
    Ok(())
}
/// 读 `.fnt` 并编码；供发布构建使用。
pub fn encode_file(path: &std::path::Path) -> Result<Vec<u8>, Error> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::Io(format!("读 {} 失败：{e}", path.display())))?;
    Ok(encode(&parse(&text)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    // 官方 Probe5：3 字形、2 页、chnl 缺省/0/7、非 ASCII 20013、行序不排序。
    #[test]
    fn matches_official_three_glyph_sample() {
        let text = r#"info face="Arial" size=16 bold=0 italic=0 charset="" unicode=1 stretchH=100 smooth=1 aa=1 padding=0,0,0,0 spacing=1,1
common lineHeight=20 base=14 scaleW=16 scaleH=32 pages=2 packed=0
page id=0 file="f6a.png"
page id=1 file="f6b.png"
chars count=3
char id=66 x=1 y=2 width=3 height=4 xoffset=5 yoffset=6 xadvance=7 page=1 chnl=0
char id=65 x=11 y=12 width=13 height=14 xoffset=15 yoffset=16 xadvance=17 page=0
char id=20013 x=21 y=22 width=23 height=24 xoffset=25 yoffset=26 xadvance=27 page=1 chnl=7
"#;
        let font = parse(text).expect("parse");
        let want = "02000000000a0000001a010100010000001000000000000000140000000300210042fffe000000010000000200000005000000060000000300000004000000070000210041fffe0000000b0000000c0000000f000000100000000d0000000e000000110000214e2dfffe0000001500000016000000190000001a00000017000000180000001b07";
        assert_eq!(hex(&encode(&font)), want);
    }

    #[test]
    fn defaults_and_order_follow_fnt() {
        let text = "info size=12\ncommon lineHeight=14\nchar id=2 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=2\nchar id=1 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=2\n";
        let font = parse(text).expect("parse");
        assert_eq!(font.pages, 1);
        assert_eq!(font.glyphs[0].id, 2);
        assert_eq!(font.glyphs[1].id, 1);
        assert_eq!(font.glyphs[0].channel, 0);
        assert_eq!(encode(&font).len(), 30 + 2 * 35);
    }

    #[test]
    fn missing_required_fields_are_errors() {
        assert!(parse("common lineHeight=14\n").is_err());
        assert!(parse("info size=12\n").is_err());
    }
}

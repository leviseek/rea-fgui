//! 用 `ag-psd` 只读取 PSD 文本层（内容/字号/颜色/位置）。
//!
//! `psd` crate 不解析文本引擎；这里保留一个独立 sidecar，生成 FGUI `<text>`。

use crate::psd_meta::GearColor;
use crate::Error;
use ag_psd::psd::{Layer, ReadOptions};
use ag_psd::read_psd;
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PsdGroupMeta {
    /// 含祖先组的累计 opacity（0..=1）。
    pub opacity: f32,
    /// 任一祖先组隐藏。
    pub hidden: bool,
}

impl Default for PsdGroupMeta {
    fn default() -> Self {
        Self {
            opacity: 1.0,
            hidden: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct PsdMeta {
    /// 组路径（仅组名）→ 累计 opacity / 隐藏。
    pub groups: HashMap<Vec<String>, PsdGroupMeta>,
    /// 叶子层完整路径（组名… + 图层名）→ hidden。
    pub layers: HashMap<Vec<String>, bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PsdTextReport {
    pub layer: String,
    /// PSD 扁平图层数组中的 index（自顶向下）；用于 displayList z-order。
    pub index: Option<usize>,
    pub content: String,
    pub font_size: i32,
    pub color: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub align: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    /// PSD tracking（1/1000 em）换算后的 FGUI 像素字距。
    pub letter_spacing: i32,
    /// PSD 文本描边颜色/宽度（FGUI strokeColor / strokeSize）。
    pub stroke_color: Option<String>,
    pub stroke_size: i32,
    /// PSD 明确关闭自动行距时换算的 FGUI leading；None = 用 FGUI 默认。
    pub leading: Option<i32>,
    /// 文本层自身 opacity × 祖先组 opacity（0..=1）。
    pub alpha: f32,
    pub group_path: Vec<String>,
    /// 由图层名 `@gearColor(...)` 注解填充（import_psd 解析）。
    pub gear_color: Option<GearColor>,
}

fn hex(c: &ag_psd::psd::Color) -> String {
    let f = |v: f64| v.round().clamp(0.0, 255.0) as u8;
    let rgba = |r: u8, g: u8, b: u8, a: u8| {
        if a < 255 {
            format!("#{a:02x}{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}")
        }
    };
    match c {
        ag_psd::psd::Color::Rgb(c) => rgba(f(c.r), f(c.g), f(c.b), 255),
        ag_psd::psd::Color::Rgba(c) => rgba(f(c.r), f(c.g), f(c.b), f(c.a)),
        ag_psd::psd::Color::Frgb(c) => rgba(
            f(c.fr * 255.0),
            f(c.fg * 255.0),
            f(c.fb * 255.0),
            255,
        ),
        ag_psd::psd::Color::Grayscale(c) => {
            let v = (c.k * 255.0).round().clamp(0.0, 255.0) as u8;
            format!("#{v:02x}{v:02x}{v:02x}")
        }
        _ => "#ffffff".into(),
    }
}

fn text_color(style: Option<&ag_psd::psd::TextStyle>) -> String {
    if style.and_then(|s| s.fill_flag) == Some(false) {
        // PSD 关闭填充、只留描边：FGUI 用透明填充色 + strokeColor 表达。
        "#00000000".into()
    } else {
        style
            .and_then(|s| s.fill_color.as_ref())
            .map(hex)
            .unwrap_or_else(|| "#ffffff".into())
    }
}

fn walk(
    layer: &Layer,
    include_hidden: bool,
    path: &mut Vec<String>,
    alpha: f32,
    group_hidden: bool,
    out: &mut Vec<PsdTextReport>,
) {
    let layer_alpha = alpha * layer.opacity.unwrap_or(1.0) as f32;
    let layer_hidden = group_hidden || layer.hidden == Some(true);
    if let Some(text) = &layer.additional_info.text {
        if include_hidden || !layer_hidden {
            let style = text.style.as_ref();
            let color = text_color(style);
            let align = text
                .paragraph_style
                .as_ref()
                .and_then(|p| p.justification)
                .map(|j| match j {
                    ag_psd::psd::Justification::Center => "center",
                    ag_psd::psd::Justification::Right => "right",
                    _ => "left",
                })
                .unwrap_or("left")
                .to_string();
            let x = layer.left.unwrap_or(0.0).round() as i32;
            let y = layer.top.unwrap_or(0.0).round() as i32;
            let w = (layer.right.unwrap_or(0.0) - layer.left.unwrap_or(0.0)).max(0.0).round() as i32;
            let h = (layer.bottom.unwrap_or(0.0) - layer.top.unwrap_or(0.0)).max(0.0).round() as i32;
            let font_size = style.and_then(|s| s.font_size).unwrap_or(12.0).round() as i32;
            let stroke_color = if style.and_then(|s| s.stroke_flag) == Some(false) {
                None
            } else {
                style
                    .and_then(|s| s.stroke_color.as_ref())
                    .map(hex)
            };
            let stroke_size = style
                .and_then(|s| s.outline_width)
                .map(|w| w.round().max(1.0) as i32)
                .unwrap_or(1);
            let leading = if style.and_then(|s| s.auto_leading) == Some(false) {
                style.and_then(|s| s.leading).map(|l| {
                    // PSD leading 是基线距；FGUI leading 是额外行距（默认 3）。
                    let line_h = (font_size as f64 * 1.25).round() as i32;
                    (l.round() as i32 - line_h + 1).clamp(1, i16::MAX as i32)
                })
            } else {
                None
            };
            out.push(PsdTextReport {
                layer: layer.additional_info.name.clone().unwrap_or_default(),
                index: None,
                content: text.text.replace('\r', ""),
                font_size,
                color,
                x,
                y,
                width: w,
                height: h,
                align,
                bold: style.and_then(|s| s.faux_bold).unwrap_or(false),
                italic: style.and_then(|s| s.faux_italic).unwrap_or(false),
                underline: style.and_then(|s| s.underline).unwrap_or(false),
                strikethrough: style.and_then(|s| s.strikethrough).unwrap_or(false),
                letter_spacing: style
                    .and_then(|s| s.tracking)
                    .map(|t| {
                        ((t / 1000.0 * font_size as f64).round() as i32)
                            .clamp(i16::MIN as i32, i16::MAX as i32)
                    })
                    .unwrap_or(0),
                stroke_color,
                stroke_size,
                leading,
                alpha: layer_alpha.clamp(0.0, 1.0),
                group_path: path.clone(),
                gear_color: None,
            });
        }
    }
    if let Some(children) = &layer.children {
        let named = if let Some(name) = &layer.additional_info.name {
            path.push(name.clone());
            true
        } else {
            false
        };
        let child_alpha = layer_alpha;
        let child_hidden = layer_hidden;
        for c in children {
            walk(
                c,
                include_hidden,
                path,
                child_alpha,
                child_hidden,
                out,
            );
        }
        if named {
            path.pop();
        }
    }
}

pub fn extract_texts(path: &Path, include_hidden: bool) -> Result<Vec<PsdTextReport>, Error> {
    let bytes = std::fs::read(path)
        .map_err(|e| Error::Io(format!("读 PSD {} 失败：{e}", path.display())))?;
    let opts = ReadOptions {
        skip_layer_image_data: Some(true),
        skip_composite_image_data: Some(true),
        skip_thumbnail: Some(true),
        ..Default::default()
    };
    let psd = read_psd(&bytes, &opts)
        .map_err(|e| Error::Invalid(format!("ag-psd 解析 {} 失败：{e}", path.display())))?;
    let mut out = Vec::new();
    if let Some(children) = &psd.children {
        let mut path = Vec::new();
        for c in children {
            walk(c, include_hidden, &mut path, 1.0, false, &mut out);
        }
    }
    Ok(out)
}


fn walk_meta(
    layer: &Layer,
    path: &mut Vec<String>,
    opacity: f32,
    hidden: bool,
    meta: &mut PsdMeta,
) {
    let Some(children) = &layer.children else {
        if let Some(name) = &layer.additional_info.name {
            let mut key = path.clone();
            key.push(name.clone());
            meta.layers.insert(key, layer.hidden == Some(true));
        }
        return;
    };
    let (has_name, next_opacity, next_hidden) = if let Some(name) = &layer.additional_info.name {
        path.push(name.clone());
        let op = opacity * layer.opacity.unwrap_or(1.0) as f32;
        let hid = hidden || layer.hidden == Some(true);
        meta.groups.insert(
            path.clone(),
            PsdGroupMeta {
                opacity: op,
                hidden: hid,
            },
        );
        (true, op, hid)
    } else {
        (false, opacity, hidden)
    };
    for c in children {
        walk_meta(c, path, next_opacity, next_hidden, meta);
    }
    if has_name {
        path.pop();
    }
}

/// 读取 ag-psd 的组 opacity/隐藏与叶子层 hidden。`psd` crate 的 visible 位
/// 在真实 PSD 上会全部读成 false，不能用于 `--include-hidden` 判断。
pub fn extract_meta(path: &Path) -> Result<PsdMeta, Error> {
    let bytes = std::fs::read(path)
        .map_err(|e| Error::Io(format!("读 PSD {} 失败：{e}", path.display())))?;
    let opts = ReadOptions {
        skip_layer_image_data: Some(true),
        skip_composite_image_data: Some(true),
        skip_thumbnail: Some(true),
        ..Default::default()
    };
    let psd = read_psd(&bytes, &opts)
        .map_err(|e| Error::Invalid(format!("ag-psd 解析 {} 失败：{e}", path.display())))?;
    let mut meta = PsdMeta::default();
    if let Some(children) = &psd.children {
        let mut path = Vec::new();
        for c in children {
            walk_meta(c, &mut path, 1.0, false, &mut meta);
        }
    }
    Ok(meta)
}

fn alpha_attr(alpha: f32) -> String {
    if alpha >= 0.9995 {
        return String::new();
    }
    let text = format!("{:.3}", alpha.clamp(0.0, 1.0));
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!(" alpha=\"{text}\"")
}

pub fn text_element(t: &PsdTextReport, id: &str) -> String {
    let auto = if t.width <= 0 || t.height <= 0 {
        "both"
    } else {
        "none"
    };
    let align = if t.align == "left" {
        String::new()
    } else {
        format!(" align=\"{}\"", fgui_xml::escape(&t.align))
    };
    let mut style = String::new();
    if t.bold {
        style.push_str(" bold=\"true\"");
    }
    if t.italic {
        style.push_str(" italic=\"true\"");
    }
    if t.underline {
        style.push_str(" underline=\"true\"");
    }
    if t.strikethrough {
        style.push_str(" strikethrough=\"true\"");
    }
    if t.letter_spacing != 0 {
        style.push_str(&format!(" letterSpacing=\"{}\"", t.letter_spacing));
    }
    if let Some(leading) = t.leading {
        style.push_str(&format!(" leading=\"{leading}\""));
    }
    if let Some(color) = &t.stroke_color {
        style.push_str(&format!(
            " strokeColor=\"{}\" strokeSize=\"{}\"",
            fgui_xml::escape(color),
            t.stroke_size
        ));
    }
    // 单行文本：无硬换行且 bbox 高度不超过约 1.5 行；避免 FGUI 在紧 bbox 内自动折行。
    let single_line = !t.content.contains('\n')
        && t.height > 0
        && t.height as f32 <= t.font_size as f32 * 1.25 * 1.5;
    let single = if single_line {
        " singleLine=\"true\""
    } else {
        ""
    };
    format!(
        "    <text id=\"{}\" name=\"{}\" xy=\"{},{}\" size=\"{},{}\" fontSize=\"{}\" color=\"{}\" autoSize=\"{}\"{}{}{}{} text=\"{}\"/>",
        id,
        fgui_xml::escape(&t.layer),
        t.x,
        t.y,
        t.width,
        t.height,
        t.font_size,
        t.color,
        auto,
        align,
        style,
        single,
        alpha_attr(t.alpha),
        fgui_xml::escape(&t.content)
    )
}


pub fn text_element_at(
    t: &PsdTextReport,
    id: &str,
    dx: i32,
    dy: i32,
    gears: &[(String, usize)],
    gear_color: Option<&GearColor>,
    relation: &str,
) -> String {
    let local = PsdTextReport {
        layer: t.layer.clone(),
        index: t.index,
        content: t.content.clone(),
        font_size: t.font_size,
        color: t.color.clone(),
        x: t.x - dx,
        y: t.y - dy,
        width: t.width,
        height: t.height,
        align: t.align.clone(),
        bold: t.bold,
        italic: t.italic,
        underline: t.underline,
        strikethrough: t.strikethrough,
        letter_spacing: t.letter_spacing,
        stroke_color: t.stroke_color.clone(),
        stroke_size: t.stroke_size,
        leading: t.leading,
        alpha: t.alpha,
        group_path: t.group_path.clone(),
        gear_color: t.gear_color.clone(),
    };
    if gears.is_empty() && gear_color.is_none() && relation.is_empty() {
        return text_element(&local, id);
    }
    let mut out = text_element(&local, id);
    // 自闭合 <text .../> → <text ...><gearDisplay .../><relation .../></text>
    // 子元素顺序与官方编辑器一致：齿轮在前，关系在后。
    out = out.trim_end_matches("/>").to_string();
    out.push_str(">\n");
    for (ctrl, page) in gears {
        out.push_str(&format!(
            "      <gearDisplay controller=\"{}\" pages=\"{}\"/>\n",
            fgui_xml::escape(ctrl),
            page
        ));
    }
    if let Some(color) = gear_color {
        out.push_str("      ");
        out.push_str(&color.element());
        out.push('\n');
    }
    if !relation.is_empty() {
        out.push_str(&format!(
            "      <relation target=\"\" sidePair=\"{}\"/>\n",
            fgui_xml::escape(relation)
        ));
    }
    out.push_str("    </text>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_flag_false_makes_text_transparent() {
        let style = ag_psd::psd::TextStyle {
            fill_flag: Some(false),
            fill_color: Some(ag_psd::psd::Color::Rgb(ag_psd::psd::Rgb {
                r: 255.0,
                g: 0.0,
                b: 0.0,
            })),
            ..Default::default()
        };
        assert_eq!(text_color(Some(&style)), "#00000000");
    }

    #[test]
    fn hex_keeps_rgba_alpha() {
        let c = ag_psd::psd::Color::Rgba(ag_psd::psd::Rgba {
            r: 255.0,
            g: 0.0,
            b: 16.0,
            a: 128.0,
        });
        assert_eq!(hex(&c), "#80ff0010");
        let c = ag_psd::psd::Color::Rgb(ag_psd::psd::Rgb {
            r: 255.0,
            g: 0.0,
            b: 16.0,
        });
        assert_eq!(hex(&c), "#ff0010");
    }
}

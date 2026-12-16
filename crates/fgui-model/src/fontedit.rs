//! 位图字体（`.fnt`）字形表读取/写回。
//!
//! FGUI 有两条 `.fnt` 来源（都能在官方编辑器里打开并编辑）：
//!
//! 1. **UIBuilder 格式**（编辑器自己创建/编辑的字体；每个字符引用一张图片资源）：
//!    ```text
//!    info creator=UIBuilder
//!    common lineHeight=0
//!    char id=48 img=duef6n xoffset=0 yoffset=0 xadvance=33
//!    ```
//!    证据：`ai-game-kit/third-party/fairygui/demo/UIProject/assets/Basics/font/HitNumber.fnt`
//!    等 4 个官方 demo 工程文件。
//! 2. **BMFont 格式**（BMFont / ShoeBox 等外部工具导入；字符在一张纹理集上）：
//!    ```text
//!    info face="..." size=32 bold=0 ...
//!    common lineHeight=32 base=26 scaleW=256 scaleH=256 pages=1 packed=0 ...
//!    page id=0 file="11_0.png"
//!    chars count=15
//!    char id=0 x=0 y=0 width=22 height=36 xoffset=0 yoffset=0 xadvance=22 page=0 chnl=15
//!    ```
//!    证据：同工程 `Basics/font/BMFontTest.fnt`。
//!
//! 设计：**按行保真**。认识的 `info`/`common`/`page`/`chars`/`char` 行只改被编辑的属性，
//! 其它行（注释、`kernings=`、未知属性）原样保留；没有修改时输出与输入逐字节相同。
//! 这样既能编辑 FGUI 自己的字体，也不会把 BMFont 导出的字体洗成另一种格式。

use crate::journal::fnv_hex;
use crate::{write_atomic, Error, Project, ProjectLock, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 一个字形。`id` 是 Unicode 码位（BMFont 的 `char id=`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontGlyph {
    pub id: i64,
    /// 码位对应的字符；0 / 控制字符给空串。
    #[serde(default)]
    pub ch: String,
    /// UIBuilder 格式：图片资源 id；BMFont 格式为 `None`（图在纹理集里）。
    #[serde(default)]
    pub img: Option<String>,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
    #[serde(default)]
    pub xoffset: i32,
    #[serde(default)]
    pub yoffset: i32,
    #[serde(default)]
    pub xadvance: i32,
    #[serde(default)]
    pub page: i32,
    #[serde(default)]
    pub chnl: i32,
}

/// `.fnt` 的可编辑状态。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontState {
    /// `uibuilder` / `bmfont`
    pub format: String,
    pub face: String,
    /// `info size=`；0 表示未写（运行时按图片高度推断）。
    pub size: i32,
    /// `common lineHeight=`；0 表示按字号。
    pub line_height: i32,
    /// `common xadvance=`（默认占位；字形自己的 `xadvance=0` 时用它）。
    pub default_advance: i32,
    pub resizable: bool,
    pub colored: bool,
    /// BMFont 的 `page file=`；UIBuilder 为 `None`。
    pub atlas: Option<String>,
    /// 与 `atlas` 文件名匹配的图片资源 id（找不到则 `None`）。
    pub atlas_image: Option<String>,
    pub glyphs: Vec<FontGlyph>,
}

/// 读取结果：资源定位 + 当前文件哈希 + 字体状态。
#[derive(Debug)]
pub struct FontFile {
    pub package: String,
    pub id: String,
    pub name: String,
    /// 相对工程根的路径（`/` 分隔）。
    pub file: String,
    pub hash: String,
    pub state: FontState,
}

/// 保存时提交的完整状态（字形列表按 id 对照：缺的删除、多的新增）。
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontEdit {
    pub size: i32,
    pub line_height: i32,
    #[serde(default)]
    pub default_advance: i32,
    #[serde(default)]
    pub resizable: bool,
    #[serde(default)]
    pub colored: bool,
    pub glyphs: Vec<FontGlyph>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontSaveReport {
    pub package: String,
    pub id: String,
    pub file: String,
    pub written: bool,
    pub bytes: usize,
    pub hash: String,
    pub format: String,
    pub glyph_count: usize,
}

// ---------------------------------------------------------------------------
// 行模型
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Line {
    text: String,
    eol: String,
    /// 解析出的类型（用于定位要改的行）；`None` 表示原样保留。
    kind: LineKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LineKind {
    Info,
    Common,
    Page,
    CharsCount,
    Char,
    Other,
}

#[derive(Debug, Clone)]
struct CharLine {
    /// `lines` 下标
    line: usize,
    glyph: FontGlyph,
}

#[derive(Debug, Clone)]
struct ParsedFont {
    lines: Vec<Line>,
    chars: Vec<CharLine>,
    state: FontState,
    /// 原文件是否是 BMFont 格式。
    bmfont: bool,
}

fn split_lines(s: &str) -> Vec<(String, String)> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            let mut end = i;
            let mut eol = "\n";
            if end > start && bytes[end - 1] == b'\r' {
                end -= 1;
                eol = "\r\n";
            }
            out.push((s[start..end].to_string(), eol.to_string()));
            start = i + 1;
        }
        i += 1;
    }
    if start < s.len() {
        out.push((s[start..].to_string(), String::new()));
    }
    out
}

fn join_lines(lines: &[Line]) -> String {
    let mut out = String::new();
    for l in lines {
        out.push_str(&l.text);
        out.push_str(&l.eol);
    }
    out
}

/// 把一行拆成 `key=value` 对；保留裸 token 与引号形式（`face="..."` 的引号留在 value 里）。
fn parse_attrs(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let ks = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        let key = String::from_utf8_lossy(&bytes[ks..i]).to_string();
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            let vs = i;
            if i < bytes.len() && bytes[i] == b'"' {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1; // closing quote
                }
                out.push((key, String::from_utf8_lossy(&bytes[vs..i]).to_string()));
            } else {
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                out.push((key, String::from_utf8_lossy(&bytes[vs..i]).to_string()));
            }
        } else if !key.is_empty() {
            out.push((key, String::new()));
        }
    }
    out
}

fn attr<'a>(attrs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn num(attrs: &[(String, String)], key: &str) -> Option<i32> {
    attr(attrs, key).and_then(|v| v.parse::<i32>().ok())
}

fn flag(attrs: &[(String, String)], key: &str) -> bool {
    matches!(
        attr(attrs, key).map(|v| v.to_ascii_lowercase()),
        Some(v) if v == "true" || v == "1"
    )
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

/// 原地改一行里的若干键：保留键顺序与其它 token；`None` 表示删除。
/// 新键追加到行尾；值里有空白时加引号（`face` 这类）。
fn set_attrs(text: &str, updates: &[(&str, Option<String>)]) -> String {
    let head_end = text
        .find(|c: char| c.is_ascii_whitespace())
        .unwrap_or(text.len());
    let head = &text[..head_end];
    let mut attrs = parse_attrs(&text[head_end..]);
    for (key, next) in updates {
        let found = attrs.iter().position(|(k, _)| k == key);
        match (found, next) {
            (Some(i), Some(v)) => attrs[i].1 = v.clone(),
            (Some(i), None) => {
                attrs.remove(i);
            }
            (None, Some(v)) => attrs.push((key.to_string(), v.clone())),
            (None, None) => {}
        }
    }
    let mut out = String::from(head);
    for (k, v) in attrs {
        out.push(' ');
        out.push_str(&k);
        if !v.is_empty() {
            out.push('=');
            if v.contains(' ') && !(v.starts_with('"') && v.ends_with('"')) {
                out.push('"');
                out.push_str(&v);
                out.push('"');
            } else {
                out.push_str(&v);
            }
        }
    }
    out
}

fn glyph_char(id: i64) -> String {
    if id <= 0 {
        return String::new();
    }
    char::from_u32(id as u32)
        .filter(|c| !c.is_control())
        .map(|c| c.to_string())
        .unwrap_or_default()
}

fn parse_font(content: &str) -> Result<ParsedFont> {
    let raw_lines = split_lines(content);
    let mut lines: Vec<Line> = raw_lines
        .into_iter()
        .map(|(text, eol)| Line {
            text,
            eol,
            kind: LineKind::Other,
        })
        .collect();
    let mut chars: Vec<CharLine> = Vec::new();
    let mut info_attrs: Vec<(String, String)> = Vec::new();
    let mut common_attrs: Vec<(String, String)> = Vec::new();
    let mut page_file: Option<String> = None;
    let mut any_img = false;
    let mut any_page_char = false;

    for (idx, line) in lines.iter_mut().enumerate() {
        let t = line.text.trim_start();
        if t.is_empty() {
            continue;
        }
        let (kind, rest) = if let Some(r) = t.strip_prefix("info") {
            (LineKind::Info, r)
        } else if let Some(r) = t.strip_prefix("common") {
            (LineKind::Common, r)
        } else if let Some(r) = t.strip_prefix("page") {
            (LineKind::Page, r)
        } else if let Some(r) = t.strip_prefix("chars") {
            (LineKind::CharsCount, r)
        } else if let Some(r) = t.strip_prefix("char") {
            (LineKind::Char, r)
        } else {
            (LineKind::Other, "")
        };
        if kind == LineKind::Other {
            continue;
        }
        line.kind = kind.clone();
        let attrs = parse_attrs(rest);
        match kind {
            LineKind::Info => {
                // 多行 info（`info creator=` 与 `info size=...`）合并；写回时只改带该键的行。
                for (k, v) in attrs {
                    if !info_attrs.iter().any(|(ek, _)| *ek == k) {
                        info_attrs.push((k, v));
                    }
                }
            }
            LineKind::Common => {
                for (k, v) in attrs {
                    if !common_attrs.iter().any(|(ek, _)| *ek == k) {
                        common_attrs.push((k, v));
                    }
                }
            }
            LineKind::Page => {
                if page_file.is_none() {
                    if let Some(f) = attr(&attrs, "file") {
                        page_file = Some(unquote(f));
                    }
                }
            }
            LineKind::CharsCount => {}
            LineKind::Char => {
                let Some(id) = num(&attrs, "id") else {
                    return Err(Error::Parse(format!("第 {} 行的 char 没有 id", idx + 1)));
                };
                let id = i64::from(id);
                if !(0..=0x10FFFF).contains(&id) {
                    return Err(Error::Parse(format!(
                        "第 {} 行的 char id 不是有效码位：{id}",
                        idx + 1
                    )));
                }
                let img = attr(&attrs, "img").map(|s| s.to_string());
                if img.is_some() {
                    any_img = true;
                }
                if attr(&attrs, "page").is_some() || attr(&attrs, "x").is_some() {
                    any_page_char = true;
                }
                chars.push(CharLine {
                    line: idx,
                    glyph: FontGlyph {
                        id,
                        ch: glyph_char(id),
                        img,
                        x: num(&attrs, "x").unwrap_or(0),
                        y: num(&attrs, "y").unwrap_or(0),
                        width: num(&attrs, "width").unwrap_or(0),
                        height: num(&attrs, "height").unwrap_or(0),
                        xoffset: num(&attrs, "xoffset").unwrap_or(0),
                        yoffset: num(&attrs, "yoffset").unwrap_or(0),
                        xadvance: num(&attrs, "xadvance").unwrap_or(0),
                        page: num(&attrs, "page").unwrap_or(0),
                        chnl: num(&attrs, "chnl").unwrap_or(15),
                    },
                });
            }
            LineKind::Other => {}
        }
    }

    // 空字体没有 char 行：`info creator=UIBuilder` 仍按 UIBuilder 看待。
    let creator = attr(&info_attrs, "creator").unwrap_or("");
    if any_img && chars.iter().any(|c| c.glyph.img.is_none()) {
        return Err(Error::Parse("不支持混合图集和独立图片的字体".into()));
    }
    let bmfont = !any_img && (any_page_char || creator != "UIBuilder");
    let mut state = FontState {
        format: if bmfont { "bmfont" } else { "uibuilder" }.to_string(),
        face: attr(&info_attrs, "face").map(unquote).unwrap_or_default(),
        size: num(&info_attrs, "size")
            .or_else(|| num(&common_attrs, "size"))
            .unwrap_or(0),
        line_height: num(&common_attrs, "lineHeight")
            .or_else(|| num(&info_attrs, "lineHeight"))
            .unwrap_or(0),
        default_advance: num(&common_attrs, "xadvance")
            .or_else(|| num(&info_attrs, "xadvance"))
            .or_else(|| num(&info_attrs, "defaultAdvance"))
            .unwrap_or(0),
        resizable: flag(&info_attrs, "resizable") || flag(&common_attrs, "resizable"),
        colored: flag(&info_attrs, "colored")
            || flag(&common_attrs, "colored")
            || flag(&info_attrs, "canTint")
            || flag(&common_attrs, "canTint"),
        atlas: page_file.clone(),
        atlas_image: None,
        glyphs: chars.iter().map(|c| c.glyph.clone()).collect(),
    };
    state.atlas_image = None; // 由 Project 读取包资源后补（见 read_font）
    Ok(ParsedFont {
        lines,
        chars,
        state,
        bmfont,
    })
}

fn default_eol(lines: &[Line]) -> String {
    lines
        .iter()
        .find(|l| !l.eol.is_empty())
        .map(|l| l.eol.clone())
        .unwrap_or_else(|| "\n".to_string())
}

/// 该行的属性里是否有这个键（用于多行 `info` 只改带该键的那行）。
fn line_has_attr(line: &str, key: &str) -> bool {
    let rest = line
        .find(|c: char| c.is_ascii_whitespace())
        .map(|i| &line[i..])
        .unwrap_or("");
    parse_attrs(rest).iter().any(|(k, _)| k == key)
}

fn build_font(parsed: &ParsedFont, edit: &FontEdit) -> Result<String> {
    let mut lines = parsed.lines.clone();
    let eol = default_eol(&lines);

    // 0) 重复 id 直接拒绝（前端按 id 对照增删）。
    let mut seen = std::collections::BTreeSet::new();
    for g in &edit.glyphs {
        if !seen.insert(g.id) {
            return Err(Error::Invalid(format!("字体里有两个 id={} 的字符", g.id)));
        }
    }

    // 1) info：size / resizable / colored。多行 info 时只改原本带这个键的行，
    //    缺失的键补到第一行（`info size=50 colored=true` 这种第二行写法也能被覆盖）。
    let mut info_updates: Vec<(&str, Option<String>)> = Vec::new();
    if edit.size != parsed.state.size {
        info_updates.push(("size", (edit.size > 0).then(|| edit.size.to_string())));
    }
    if edit.resizable != parsed.state.resizable {
        info_updates.push(("resizable", edit.resizable.then(|| "true".to_string())));
    }
    if edit.colored != parsed.state.colored {
        info_updates.push(("colored", edit.colored.then(|| "true".to_string())));
    }
    let info_indices: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.kind == LineKind::Info)
        .map(|(i, _)| i)
        .collect();
    if info_indices.is_empty() {
        if info_updates.iter().any(|(_, v)| v.is_some()) {
            let text = set_attrs("info creator=UIBuilder", &info_updates);
            lines.insert(
                0,
                Line {
                    text,
                    eol: eol.clone(),
                    kind: LineKind::Info,
                },
            );
        }
    } else {
        let first = info_indices[0];
        for (key, next) in &info_updates {
            let mut found = false;
            for &i in &info_indices {
                if line_has_attr(&lines[i].text, key) {
                    lines[i].text = set_attrs(&lines[i].text, &[(key, next.clone())]);
                    found = true;
                }
            }
            if !found && next.is_some() {
                lines[first].text = set_attrs(&lines[first].text, &[(key, next.clone())]);
            }
        }
    }

    // 2) common：lineHeight / xadvance（默认占位）。
    let mut common_updates: Vec<(&str, Option<String>)> = Vec::new();
    if edit.line_height != parsed.state.line_height {
        common_updates.push((
            "lineHeight",
            (edit.line_height > 0).then(|| edit.line_height.to_string()),
        ));
    }
    if edit.default_advance != parsed.state.default_advance {
        common_updates.push((
            "xadvance",
            (edit.default_advance > 0).then(|| edit.default_advance.to_string()),
        ));
    }
    let common_indices: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.kind == LineKind::Common)
        .map(|(i, _)| i)
        .collect();
    if common_indices.is_empty() {
        if common_updates.iter().any(|(_, v)| v.is_some()) {
            let insert_at = lines
                .iter()
                .rposition(|l| l.kind == LineKind::Info)
                .map(|i| i + 1)
                .unwrap_or(0);
            let text = set_attrs("common", &common_updates);
            lines.insert(
                insert_at,
                Line {
                    text,
                    eol: eol.clone(),
                    kind: LineKind::Common,
                },
            );
        }
    } else {
        let first = common_indices[0];
        for (key, next) in &common_updates {
            let mut found = false;
            for &i in &common_indices {
                if line_has_attr(&lines[i].text, key) {
                    lines[i].text = set_attrs(&lines[i].text, &[(key, next.clone())]);
                    found = true;
                }
            }
            if !found && next.is_some() {
                lines[first].text = set_attrs(&lines[first].text, &[(key, next.clone())]);
            }
        }
    }

    // 3) 已有字形：更新或标记删除。
    let mut deleted: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    for cl in &parsed.chars {
        let Some(next) = edit.glyphs.iter().find(|g| g.id == cl.glyph.id) else {
            deleted.insert(cl.line);
            continue;
        };
        let changed = if parsed.bmfont {
            next.xoffset != cl.glyph.xoffset
                || next.yoffset != cl.glyph.yoffset
                || next.xadvance != cl.glyph.xadvance
        } else {
            next.img != cl.glyph.img
                || next.xoffset != cl.glyph.xoffset
                || next.yoffset != cl.glyph.yoffset
                || next.xadvance != cl.glyph.xadvance
        };
        if changed {
            lines[cl.line].text = if parsed.bmfont {
                format!(
                    "char id={} x={} y={} width={} height={} xoffset={} yoffset={} xadvance={} page={} chnl={}",
                    next.id,
                    next.x,
                    next.y,
                    next.width,
                    next.height,
                    next.xoffset,
                    next.yoffset,
                    next.xadvance,
                    next.page,
                    next.chnl
                )
            } else {
                let mut updates = vec![
                    ("img", next.img.clone()),
                    ("xoffset", Some(next.xoffset.to_string())),
                    ("yoffset", Some(next.yoffset.to_string())),
                    ("xadvance", Some(next.xadvance.to_string())),
                ];
                if next.img != cl.glyph.img {
                    updates.extend([
                        ("width", Some(next.width.to_string())),
                        ("height", Some(next.height.to_string())),
                    ]);
                }
                set_attrs(&lines[cl.line].text, &updates)
            };
        }
    }
    // 从后往前删，行号不受影响。
    for i in deleted.iter().rev() {
        lines.remove(*i);
    }

    // 4) 新字形：插到最后一个 char 行之后；没有 char 行就插到 common/page 之后。
    let add_at = lines
        .iter()
        .rposition(|l| l.kind == LineKind::Char)
        .map(|i| i + 1)
        .or_else(|| {
            lines
                .iter()
                .rposition(|l| matches!(l.kind, LineKind::Common | LineKind::Page))
                .map(|i| i + 1)
        })
        .unwrap_or(lines.len());
    let mut added = 0usize;
    for g in &edit.glyphs {
        if parsed.chars.iter().any(|c| c.glyph.id == g.id) {
            continue;
        }
        let text = if parsed.bmfont {
            format!(
                "char id={} x={} y={} width={} height={} xoffset={} yoffset={} xadvance={} page={} chnl={}",
                g.id, g.x, g.y, g.width, g.height, g.xoffset, g.yoffset, g.xadvance, g.page, g.chnl
            )
        } else {
            let img = g
                .img
                .as_deref()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Error::Invalid(format!("字符 id={} 没有图片资源", g.id)))?;
            format!(
                "char id={} img={} xoffset={} yoffset={} xadvance={} x={} y={} width={} height={} page={} chnl={}",
                g.id, img, g.xoffset, g.yoffset, g.xadvance,g.x,g.y,g.width,g.height,g.page,g.chnl
            )
        };
        if add_at + added > 0 && lines[add_at + added - 1].eol.is_empty() {
            lines[add_at + added - 1].eol = eol.clone();
        }
        lines.insert(
            add_at + added,
            Line {
                text,
                eol: eol.clone(),
                kind: LineKind::Char,
            },
        );
        added += 1;
    }

    // 5) chars count（有这一行时跟随实际数量）。
    if let Some(i) = lines.iter().position(|l| l.kind == LineKind::CharsCount) {
        let count = edit.glyphs.len();
        lines[i].text = set_attrs(&lines[i].text, &[("count", Some(count.to_string()))]);
    }

    Ok(join_lines(&lines))
}
fn relative_file(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

impl Project {
    fn font_resource(&self, package: &str, key: &str) -> Result<(String, String, String, PathBuf)> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("{package} 中的资源 {key}")))?;
        if res.kind != "font" {
            return Err(Error::Invalid(format!("{} 不是字体资源", res.name)));
        }
        let path = pkg.resource_path(&res.id)?;
        Ok((res.id.clone(), res.name.clone(), res.path.clone(), path))
    }

    /// 读取字体资源（字形表 + 文件哈希）。
    pub fn read_font(&self, package: &str, key: &str) -> Result<FontFile> {
        let (id, name, _path, path) = self.font_resource(package, key)?;
        let bytes = std::fs::read(&path)?;
        let content =
            String::from_utf8(bytes).map_err(|_| Error::Parse("字体文件不是 UTF-8 文本".into()))?;
        let mut parsed = parse_font(&content)?;
        // BMFont 的 page 文件名 → 图片资源 id（预览用）。
        if let Some(atlas) = parsed.state.atlas.clone() {
            let pkg = self.package(package)?;
            if let Some(res) = pkg
                .info
                .resources
                .iter()
                .find(|r| r.kind == "image" && r.name == atlas)
            {
                parsed.state.atlas_image = Some(res.id.clone());
            }
        }
        Ok(FontFile {
            package: package.to_string(),
            id,
            name,
            file: relative_file(&self.root, &path),
            hash: fnv_hex(content.as_bytes()),
            state: parsed.state,
        })
    }

    /// 保存字体。`expect` 是读取时的文件哈希；不一致时拒绝覆盖。
    pub fn save_font(
        &self,
        package: &str,
        key: &str,
        edit: &FontEdit,
        expect: Option<&str>,
        dry_run: bool,
    ) -> Result<FontSaveReport> {
        let (id, _name, _path, path) = self.font_resource(package, key)?;
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        let original = std::fs::read(&path)?;
        let content = String::from_utf8(original.clone())
            .map_err(|_| Error::Parse("字体文件不是 UTF-8 文本".into()))?;
        if let Some(expect) = expect {
            if fnv_hex(content.as_bytes()) != expect {
                return Err(Error::Invalid(
                    ".fnt 在读取之后又被改过，拒绝覆盖（请重新打开字体编辑器）".into(),
                ));
            }
        }
        if !(0..=1000).contains(&edit.size) {
            return Err(Error::Invalid("字体大小必须在 0..=1000".into()));
        }
        if !(0..=1000).contains(&edit.line_height) {
            return Err(Error::Invalid("行高必须在 0..=1000".into()));
        }
        if !(0..=10000).contains(&edit.default_advance) {
            return Err(Error::Invalid("默认占位必须在 0..=10000".into()));
        }
        let parsed = parse_font(&content)?;
        if !parsed.bmfont {
            let pkg = self.package(package)?;
            for g in &edit.glyphs {
                let img = g
                    .img
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| Error::Invalid(format!("字符 id={} 没有图片资源", g.id)))?;
                let found = pkg
                    .info
                    .resources
                    .iter()
                    .any(|r| r.id == img && r.kind == "image");
                if !found {
                    return Err(Error::Invalid(format!(
                        "字符 id={} 的图片资源 {img} 不在包 {package} 里",
                        g.id
                    )));
                }
            }
        }
        for g in &edit.glyphs {
            if !(0..=0x10FFFF).contains(&g.id) {
                return Err(Error::Invalid(format!("字符 id={} 不是有效码位", g.id)));
            }
            for (label, v) in [
                ("x", g.x),
                ("y", g.y),
                ("width", g.width),
                ("height", g.height),
                ("xoffset", g.xoffset),
                ("yoffset", g.yoffset),
                ("xadvance", g.xadvance),
                ("page", g.page),
                ("chnl", g.chnl),
            ] {
                if !(-32768..=32767).contains(&v) {
                    return Err(Error::Invalid(format!(
                        "字符 id={} 的 {label}={v} 超出 i16 范围",
                        g.id
                    )));
                }
            }
        }
        let next = build_font(&parsed, edit)?;
        let bytes = next.into_bytes();
        let hash = fnv_hex(&bytes);
        if !dry_run {
            write_atomic(&path, &bytes)?;
        }
        Ok(FontSaveReport {
            package: package.to_string(),
            id,
            file: relative_file(&self.root, &path),
            written: !dry_run,
            bytes: bytes.len(),
            hash,
            format: parsed.state.format,
            glyph_count: edit.glyphs.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UI_BUILDER: &str = "info creator=UIBuilder\ncommon lineHeight=0\nchar id=48 img=duef6n xoffset=0 yoffset=0 xadvance=33\nchar id=49 img=duef6o xoffset=1 yoffset=-2 xadvance=34\n";
    const BM_FONT: &str = "info face=\"Test\" size=32 bold=0 italic=0\ncommon lineHeight=32 base=26 scaleW=256 scaleH=256 pages=1 packed=0\npage id=0 file=\"11_0.png\"\nchars count=2\nchar id=35   x=22    y=37    width=15    height=20    xoffset=0     yoffset=6     xadvance=14    page=0  chnl=15\nchar id=73   x=59    y=25    width=5     height=17    xoffset=0     yoffset=9     xadvance=5     page=0  chnl=15\n";

    fn edit_of(state: &FontState) -> FontEdit {
        FontEdit {
            size: state.size,
            line_height: state.line_height,
            default_advance: state.default_advance,
            resizable: state.resizable,
            colored: state.colored,
            glyphs: state.glyphs.clone(),
        }
    }

    #[test]
    fn uibuilder_roundtrip_is_byte_identical() {
        let parsed = parse_font(UI_BUILDER).expect("parse");
        let edit = edit_of(&parsed.state);
        let out = build_font(&parsed, &edit).expect("build");
        assert_eq!(out, UI_BUILDER);
    }

    #[test]
    fn bmfont_roundtrip_is_byte_identical() {
        let parsed = parse_font(BM_FONT).expect("parse");
        assert!(parsed.bmfont);
        let edit = edit_of(&parsed.state);
        let out = build_font(&parsed, &edit).expect("build");
        assert_eq!(out, BM_FONT);
    }

    #[test]
    fn edits_metrics_and_flags_in_place() {
        let parsed = parse_font(UI_BUILDER).expect("parse");
        let mut edit = edit_of(&parsed.state);
        edit.size = 50;
        edit.resizable = true;
        edit.colored = true;
        edit.line_height = 40;
        edit.default_advance = 30;
        edit.glyphs[0].xoffset = 3;
        edit.glyphs.push(FontGlyph {
            id: 50,
            ch: "2".into(),
            img: Some("duef6p".into()),
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            xoffset: 0,
            yoffset: -1,
            xadvance: 32,
            page: 0,
            chnl: 15,
        });
        let out = build_font(&parsed, &edit).expect("build");
        assert!(out.contains("info creator=UIBuilder size=50 resizable=true colored=true"));
        assert!(out.contains("common lineHeight=40 xadvance=30"));
        assert!(out.contains("char id=48 img=duef6n xoffset=3 yoffset=0 xadvance=33"));
        assert!(out.contains("char id=50 img=duef6p xoffset=0 yoffset=-1 xadvance=32"));
        let again = parse_font(&out).expect("reparse");
        assert_eq!(again.state.size, 50);
        assert!(again.state.resizable && again.state.colored);
        assert_eq!(again.state.line_height, 40);
        assert_eq!(again.state.default_advance, 30);
        assert_eq!(again.state.glyphs.len(), 3);
    }

    #[test]
    fn deletes_glyph_and_updates_chars_count() {
        let parsed = parse_font(BM_FONT).expect("parse");
        let mut edit = edit_of(&parsed.state);
        edit.glyphs.remove(0);
        let out = build_font(&parsed, &edit).expect("build");
        assert!(out.contains("chars count=1"));
        assert!(!out.contains("char id=35"));
        assert!(out.contains("char id=73"));
        let again = parse_font(&out).expect("reparse");
        assert_eq!(again.state.glyphs.len(), 1);
    }

    #[test]
    fn keeps_unknown_lines() {
        let content =
            format!("{UI_BUILDER}kernings count=1\nkerning first=65 second=86 amount=-1\n");
        let parsed = parse_font(&content).expect("parse");
        let edit = edit_of(&parsed.state);
        let out = build_font(&parsed, &edit).expect("build");
        assert_eq!(out, content);
    }

    #[test]
    fn crlf_is_preserved() {
        let content = UI_BUILDER.replace('\n', "\r\n");
        let parsed = parse_font(&content).expect("parse");
        let edit = edit_of(&parsed.state);
        let out = build_font(&parsed, &edit).expect("build");
        assert_eq!(out, content);
    }
}

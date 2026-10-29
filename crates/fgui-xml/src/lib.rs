//! FGUI XML：保真解析、原样写回、规范化输出。
//!
//! 设计目标（P0）：
//! 1. 保留原始字节（属性值的原始字符串、引号、自闭合风格），做到 parse → write 字节级还原；
//! 2. 提供解码后的语义树（实体解码），可与外部解析器交叉验证；
//! 3. 提供规范化输出（2 空格缩进 / CRLF / FGUI 的转义习惯），用于"改完回写"。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attr {
    pub name: String,
    /// 属性在文件中的原始文本（未解码）
    pub raw: String,
    /// 实体解码后的值
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Elem(Element),
    Text(String),
    Comment(String),
    Processing(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
    pub self_closing: bool,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.value.as_str())
    }

    pub fn elems(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Elem(e) => Some(e),
            _ => None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// 根元素之前的原始字节（BOM + XML 声明 + 分隔空白）
    pub leading: String,
    pub root: Element,
    /// 根元素之后的原始字节（通常是换行，也可能是空）
    pub trailing: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Eof(usize),
    Expected {
        at: usize,
        byte: u8,
    },
    BadName(usize),
    Unterminated {
        at: usize,
        what: &'static str,
    },
    MismatchedClose {
        at: usize,
        expected: String,
        found: String,
    },
    BadEntity(String),
    TrailingData(usize),
    NoRoot,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Eof(at) => write!(f, "unexpected EOF at byte {at}"),
            ParseError::Expected { at, byte } => {
                write!(f, "expected '{at}' got byte 0x{byte:02x} at {at}")
            }
            ParseError::BadName(at) => write!(f, "bad name at byte {at}"),
            ParseError::Unterminated { at, what } => {
                write!(f, "unterminated {what} starting at byte {at}")
            }
            ParseError::MismatchedClose {
                at,
                expected,
                found,
            } => {
                write!(
                    f,
                    "mismatched close at {at}: expected </{expected}>, found </{found}>"
                )
            }
            ParseError::BadEntity(e) => write!(f, "bad entity &{e}"),
            ParseError::TrailingData(at) => write!(f, "trailing data at byte {at}"),
            ParseError::NoRoot => write!(f, "no root element"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse(src: &str) -> Result<Document, ParseError> {
    let mut p = Parser {
        src,
        b: src.as_bytes(),
        i: 0,
    };
    if p.b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        p.i = 3;
    }
    p.skip_ws();
    let _ = p.maybe_prolog();
    p.skip_ws();
    if p.peek().is_none() {
        return Err(ParseError::NoRoot);
    }
    let root_start = p.i;
    let root = p.element()?;
    let trailing_start = p.i;
    p.skip_ws();
    if p.i < p.b.len() {
        return Err(ParseError::TrailingData(p.i));
    }
    Ok(Document {
        leading: src[..root_start].to_string(),
        root,
        trailing: src[trailing_start..].to_string(),
    })
}

struct Parser<'a> {
    src: &'a str,
    b: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.i += 1;
        Some(c)
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, want: u8) -> Result<(), ParseError> {
        match self.next() {
            Some(c) if c == want => Ok(()),
            Some(c) => Err(ParseError::Expected {
                at: self.i - 1,
                byte: c,
            }),
            None => Err(ParseError::Eof(self.i)),
        }
    }

    fn starts_with(&self, s: &str) -> bool {
        self.b[self.i..].starts_with(s.as_bytes())
    }

    fn find(&self, pat: &str) -> Option<usize> {
        let hay = &self.b[self.i..];
        hay.windows(pat.len())
            .position(|w| w == pat.as_bytes())
            .map(|p| self.i + p)
    }

    fn maybe_prolog(&mut self) -> Option<String> {
        if !self.starts_with("<?xml") {
            return None;
        }
        let end = self.find("?>")?;
        let raw = self.src[self.i..end + 2].to_string();
        self.i = end + 2;
        Some(raw)
    }

    fn take_name(&mut self) -> Result<String, ParseError> {
        let start = self.i;
        while let Some(c) = self.peek() {
            match c {
                b' ' | b'\t' | b'\r' | b'\n' | b'/' | b'>' | b'=' | b'<' => break,
                _ => self.i += 1,
            }
        }
        if start == self.i {
            return Err(ParseError::BadName(start));
        }
        Ok(self.src[start..self.i].to_string())
    }

    fn element(&mut self) -> Result<Element, ParseError> {
        self.expect(b'<')?;
        let name = self.take_name()?;
        let mut attrs = Vec::new();
        let self_closing;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'/') => {
                    self.i += 1;
                    self.expect(b'>')?;
                    self_closing = true;
                    break;
                }
                Some(b'>') => {
                    self.i += 1;
                    self_closing = false;
                    break;
                }
                Some(_) => {
                    let an = self.take_name()?;
                    self.skip_ws();
                    self.expect(b'=')?;
                    self.skip_ws();
                    let q = self.next().ok_or(ParseError::Eof(self.i))?;
                    if q != b'"' && q != b'\'' {
                        return Err(ParseError::Expected {
                            at: self.i - 1,
                            byte: q,
                        });
                    }
                    let vs = self.i;
                    while self.peek() != Some(q) {
                        if self.peek().is_none() {
                            return Err(ParseError::Unterminated {
                                at: vs,
                                what: "attribute value",
                            });
                        }
                        self.i += 1;
                    }
                    let raw = self.src[vs..self.i].to_string();
                    self.i += 1;
                    let value = unescape(&raw)?;
                    attrs.push(Attr {
                        name: an,
                        raw,
                        value,
                    });
                }
                None => return Err(ParseError::Eof(self.i)),
            }
        }

        let mut children = Vec::new();
        if !self_closing {
            loop {
                if self.i >= self.b.len() {
                    return Err(ParseError::Eof(self.i));
                }
                if self.starts_with("</") {
                    let at = self.i;
                    self.i += 2;
                    let close = self.take_name()?;
                    self.skip_ws();
                    self.expect(b'>')?;
                    if close != name {
                        return Err(ParseError::MismatchedClose {
                            at,
                            expected: name,
                            found: close,
                        });
                    }
                    break;
                } else if self.starts_with("<!--") {
                    let end = self.find("-->").ok_or(ParseError::Unterminated {
                        at: self.i,
                        what: "comment",
                    })?;
                    children.push(Node::Comment(self.src[self.i..end + 3].to_string()));
                    self.i = end + 3;
                } else if self.starts_with("<?") {
                    let end = self.find("?>").ok_or(ParseError::Unterminated {
                        at: self.i,
                        what: "processing instruction",
                    })?;
                    children.push(Node::Processing(self.src[self.i..end + 2].to_string()));
                    self.i = end + 2;
                } else if self.peek() == Some(b'<') {
                    children.push(Node::Elem(self.element()?));
                } else {
                    let start = self.i;
                    while let Some(c) = self.peek() {
                        if c == b'<' {
                            break;
                        }
                        self.i += 1;
                    }
                    children.push(Node::Text(self.src[start..self.i].to_string()));
                }
            }
        }

        Ok(Element {
            name,
            attrs,
            children,
            self_closing,
        })
    }
}

pub fn unescape(raw: &str) -> Result<String, ParseError> {
    if !raw.contains('&') {
        return Ok(raw.to_string());
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        let semi = after
            .find(';')
            .ok_or_else(|| ParseError::BadEntity(after.to_string()))?;
        let ent = &after[..semi];
        match ent {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                let code = u32::from_str_radix(&ent[2..], 16)
                    .map_err(|_| ParseError::BadEntity(ent.to_string()))?;
                out.push(
                    char::from_u32(code).ok_or_else(|| ParseError::BadEntity(ent.to_string()))?,
                );
            }
            _ if ent.starts_with('#') => {
                let code: u32 = ent[1..]
                    .parse()
                    .map_err(|_| ParseError::BadEntity(ent.to_string()))?;
                out.push(
                    char::from_u32(code).ok_or_else(|| ParseError::BadEntity(ent.to_string()))?,
                );
            }
            _ => return Err(ParseError::BadEntity(ent.to_string())),
        }
        rest = &after[semi + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// 按 FGUI 的转义习惯编码属性值（LF/TAB 保留为字面量，CR 转 &#xD;）。
pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\r' => out.push_str("&#xD;"),
            _ => out.push(c),
        }
    }
    out
}

/// 原样写回：使用解析时保留的原始片断，结果必须与输入字节一致。
pub fn write_raw(doc: &Document) -> String {
    let mut out = String::with_capacity(doc.leading.len() + doc.trailing.len() + 256);
    out.push_str(&doc.leading);
    write_raw_elem(&doc.root, &mut out);
    out.push_str(&doc.trailing);
    out
}

/// 原样写回单个元素（供结构编辑的撤销日志保存被删元素）。
pub fn write_raw_element(e: &Element) -> String {
    let mut out = String::new();
    write_raw_elem(e, &mut out);
    out
}

fn write_raw_elem(e: &Element, out: &mut String) {
    out.push('<');
    out.push_str(&e.name);
    for a in &e.attrs {
        out.push(' ');
        out.push_str(&a.name);
        out.push_str("=\"");
        out.push_str(&a.raw);
        out.push('"');
    }
    if e.self_closing {
        out.push_str("/>");
        return;
    }
    out.push('>');
    for c in &e.children {
        match c {
            Node::Elem(child) => write_raw_elem(child, out),
            Node::Text(t) => out.push_str(t),
            Node::Comment(t) => out.push_str(t),
            Node::Processing(t) => out.push_str(t),
        }
    }
    out.push_str("</");
    out.push_str(&e.name);
    out.push('>');
}

/// 规范化输出：2 空格缩进、CRLF、无尾随换行（与编辑器写盘格式一致）。
pub fn write_canonical(doc: &Document) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n");
    write_elem(&doc.root, 0, &mut out);
    out
}

fn write_elem(e: &Element, depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
    out.push('<');
    out.push_str(&e.name);
    for a in &e.attrs {
        out.push(' ');
        out.push_str(&a.name);
        out.push_str("=\"");
        out.push_str(&escape(&a.value));
        out.push('"');
    }
    let has_meaningful_children = e.children.iter().any(|c| {
        !matches!(c, Node::Text(t) if t.trim().is_empty()) && !matches!(c, Node::Comment(_))
    });
    if !has_meaningful_children {
        out.push_str("/>");
        return;
    }
    out.push('>');
    let only_text = e.children.iter().all(|c| matches!(c, Node::Text(_)));
    if only_text {
        for c in &e.children {
            if let Node::Text(t) = c {
                out.push_str(&escape(t.trim()));
            }
        }
        out.push_str("</");
        out.push_str(&e.name);
        out.push('>');
        return;
    }
    out.push_str("\r\n");
    for c in &e.children {
        match c {
            Node::Elem(child) => {
                write_elem(child, depth + 1, out);
                out.push_str("\r\n");
            }
            Node::Text(t) if !t.trim().is_empty() => out.push_str(&escape(t.trim())),
            _ => {}
        }
    }
    for _ in 0..depth {
        out.push_str("  ");
    }
    out.push_str("</");
    out.push_str(&e.name);
    out.push('>');
}

/// 语义树 → JSON（供跨实现交叉验证）。
pub fn to_json(doc: &Document) -> serde_json::Value {
    elem_json(&doc.root)
}

fn elem_json(e: &Element) -> serde_json::Value {
    let attrs: Vec<serde_json::Value> = e
        .attrs
        .iter()
        .map(|a| serde_json::json!([a.name, a.value]))
        .collect();
    let mut children = Vec::new();
    for c in &e.children {
        match c {
            Node::Elem(child) => children.push(elem_json(child)),
            Node::Text(t) => {
                if !t.trim().is_empty() {
                    children.push(serde_json::json!({ "#text": t }));
                }
            }
            Node::Comment(_) | Node::Processing(_) => {}
        }
    }
    serde_json::json!({ "name": e.name, "attrs": attrs, "children": children })
}

/// 去掉纯空白文本节点后的语义树（用于跨格式比较）。
pub fn normalize(e: &Element) -> Element {
    let children = e
        .children
        .iter()
        .filter_map(|n| match n {
            Node::Elem(c) => Some(Node::Elem(normalize(c))),
            Node::Text(t) if !t.trim().is_empty() => Some(Node::Text(t.clone())),
            _ => None,
        })
        .collect();
    Element {
        name: e.name.clone(),
        // 语义比较只看解码后的值，不看原始转义写法
        attrs: e
            .attrs
            .iter()
            .map(|a| Attr {
                name: a.name.clone(),
                raw: a.value.clone(),
                value: a.value.clone(),
            })
            .collect(),
        children,
        // 语义比较不看自闭合风格：<x/> 与 <x></x> 等价
        self_closing: false,
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Stats {
    pub elements: usize,
    pub attrs: usize,
    pub max_depth: usize,
    pub bytes: usize,
}

pub fn stats(doc: &Document, bytes: usize) -> Stats {
    let mut s = Stats {
        bytes,
        ..Default::default()
    };
    fn walk(e: &Element, d: usize, s: &mut Stats) {
        s.elements += 1;
        s.attrs += e.attrs.len();
        if d > s.max_depth {
            s.max_depth = d;
        }
        for c in &e.children {
            if let Node::Elem(child) = c {
                walk(child, d + 1, s);
            }
        }
    }
    walk(&doc.root, 1, &mut s);
    s
}

impl Attr {
    /// 修改属性值：同时更新解码值与原始文本，保证其余内容按字节保留。
    pub fn set(&mut self, value: &str) {
        self.value = value.to_string();
        self.raw = escape(value);
    }
}

impl Element {
    pub fn attr_mut(&mut self, name: &str) -> Option<&mut Attr> {
        self.attrs.iter_mut().find(|a| a.name == name)
    }

    pub fn set_attr(&mut self, name: &str, value: &str) {
        if let Some(a) = self.attr_mut(name) {
            a.set(value);
        } else {
            self.attrs.push(Attr {
                name: name.to_string(),
                raw: escape(value),
                value: value.to_string(),
            });
        }
    }

    pub fn remove_attr(&mut self, name: &str) {
        self.attrs.retain(|a| a.name != name);
    }

    pub fn children_mut(&mut self) -> impl Iterator<Item = &mut Element> {
        self.children.iter_mut().filter_map(|n| match n {
            Node::Elem(e) => Some(e),
            _ => None,
        })
    }
}

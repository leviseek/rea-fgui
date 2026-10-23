//! 结构编辑：增删元素、移动、克隆，以及工程级写锁。
//!
//! 约定（P2.5）：
//! - 结构操作作用在组件的 `displayList` 直接子级（FGUI 树里最常用的一层）；
//! - 插入的元素按同级缩进与该文件的行尾风格生成，未触碰的字节保持不变；
//! - 与属性编辑同样走"事务 + 校验 + 回滚"。

use crate::{Change, Component, Error, Issue, Project, Result};
use fgui_xml::{Attr, Element, Node};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// 一条结构操作。
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct StructOp {
    /// add | remove | move | clone
    pub op: String,
    pub package: String,
    pub component: String,
    /// remove / move / clone 的目标元素（id 或 name）
    #[serde(default)]
    pub element: String,
    /// 目标位置（displayList 内的元素下标，0 起）
    #[serde(default)]
    pub index: Option<usize>,
    /// add 时的元素类型：image / text / component / graph / list …
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub attrs: Option<BTreeMap<String, String>>,
    /// 显式指定新元素 id（默认自动分配）
    #[serde(default)]
    pub new_id: Option<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct StructReport {
    pub dry_run: bool,
    pub changed_files: usize,
    pub changes: Vec<Change>,
    pub issues: Vec<Issue>,
    pub written: bool,
    pub rolled_back: bool,
    /// 新建元素的实际 id
    pub created_ids: Vec<String>,
}

// ---------------------------------------------------------------------------
// 工程写锁
// ---------------------------------------------------------------------------

pub struct ProjectLock {
    path: PathBuf,
}

impl ProjectLock {
    /// 排他锁：同一工程同一时刻只允许一个写者；超过 10 分钟的残留锁会被回收。
    pub fn acquire(root: &Path) -> Result<ProjectLock> {
        let path = root.join(".fgui-mcp.lock");
        for _ in 0..2 {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut f) => {
                    use std::io::Write;
                    let _ = writeln!(f, "{} {}", std::process::id(), now_secs());
                    return Ok(ProjectLock { path });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = std::fs::read_to_string(&path)
                        .ok()
                        .and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok())
                        .map(|t| now_secs().saturating_sub(t) > 600)
                        .unwrap_or(true);
                    if stale {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    let holder = std::fs::read_to_string(&path).unwrap_or_default();
                    return Err(Error::Invalid(format!(
                        "工程正被其他进程写入（{holder}）。稍后重试，或删除 {}",
                        path.display()
                    )));
                }
                Err(e) => return Err(Error::Io(e.to_string())),
            }
        }
        Err(Error::Invalid("无法获取工程写锁".into()))
    }
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 格式探测
// ---------------------------------------------------------------------------

struct Style {
    eol: &'static str,
    unit: usize,
}

fn detect_style(comp: &Component) -> Style {
    let text = comp.to_bytes();
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut unit = 2;
    for line in text.split('\n').take(20) {
        let line = line.trim_end_matches('\r');
        if line.trim_start().starts_with('<') {
            let n = line.len() - line.trim_start().len();
            if n > 0 {
                unit = n;
                break;
            }
        }
    }
    Style { eol, unit }
}

fn indent(style: &Style, depth: usize) -> String {
    " ".repeat(style.unit * depth)
}

// ---------------------------------------------------------------------------
// children 层面的插入 / 删除
// ---------------------------------------------------------------------------

fn display_list(root: &mut Element) -> Option<&mut Element> {
    root.children_mut().find(|e| e.name == "displayList")
}

fn ensure_display_list<'a>(root: &'a mut Element, style: &Style) -> Result<&'a mut Element> {
    if root.children_mut().any(|e| e.name == "displayList") {
        return Ok(display_list(root).expect("checked"));
    }
    let elem = build_element("displayList", &BTreeMap::new());
    let pos = root.children.len();
    root.children.insert(pos, Node::Elem(elem));
    // 换行 + 一级缩进
    root.children.insert(pos, Node::Text(format!("{}{}", style.eol, indent(style, 1))));
    Ok(display_list(root).expect("just created"))
}

fn child_element_index(parent: &Element, key: &str) -> Option<usize> {
    let mut n = 0;
    for c in &parent.children {
        if let Node::Elem(e) = c {
            if crate::elem_matches(e, key) {
                return Some(n);
            }
            n += 1;
        }
    }
    None
}

fn children_position(parent: &Element, element_index: usize) -> usize {
    let mut seen = 0;
    for (i, c) in parent.children.iter().enumerate() {
        if matches!(c, Node::Elem(_)) {
            if seen == element_index {
                return i;
            }
            seen += 1;
        }
    }
    parent.children.len()
}

fn remove_element_from(parent: &mut Element, element_index: usize) {
    let pos = children_position(parent, element_index);
    if pos >= parent.children.len() {
        return;
    }
    let take_prev = pos > 0 && matches!(&parent.children[pos - 1], Node::Text(t) if t.trim().is_empty());
    parent.children.remove(pos);
    if take_prev {
        parent.children.remove(pos - 1);
    }
}

fn insert_element_at(
    parent: &mut Element,
    element_index: usize,
    elem: Element,
    parent_depth: usize,
    style: &Style,
) {
    let count = parent.elems().count();
    // 规则：插在"目标元素之前的空白文本"前面，保证每个元素都有自己的前导缩进。
    let pos = if element_index < count {
        let at = children_position(parent, element_index);
        if at > 0 && matches!(&parent.children[at - 1], Node::Text(t) if t.trim().is_empty()) {
            at - 1
        } else {
            at
        }
    } else if matches!(parent.children.last(), Some(Node::Text(t)) if t.trim().is_empty()) {
        parent.children.len() - 1
    } else {
        parent.children.len()
    };
    let ws = format!("{}{}", style.eol, indent(style, parent_depth + 1));
    parent.children.insert(pos, Node::Text(ws));
    parent.children.insert(pos + 1, Node::Elem(elem));
}

fn build_element(kind: &str, attrs: &BTreeMap<String, String>) -> Element {
    Element {
        name: kind.to_string(),
        attrs: attrs
            .iter()
            .map(|(k, v)| Attr {
                name: k.clone(),
                raw: fgui_xml::escape(v),
                value: v.clone(),
            })
            .collect(),
        children: Vec::new(),
        self_closing: true,
    }
}

/// 按 FGUI 习惯生成元素 id：`n<序号>_<组件后缀>`。
pub fn next_element_id(comp: &Component) -> String {
    let mut max = 0usize;
    let mut suffix: Option<String> = None;
    for e in comp.elements() {
        if let Some(rest) = e.id.strip_prefix('n') {
            let (num, tail) = match rest.split_once('_') {
                Some((n, t)) => (n, Some(t)),
                None => (rest, None),
            };
            if let Ok(n) = num.parse::<usize>() {
                max = max.max(n);
            }
            if suffix.is_none() {
                if let Some(t) = tail {
                    if !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric()) {
                        suffix = Some(t.to_string());
                    }
                }
            }
        }
    }
    let suffix = suffix.unwrap_or_else(|| short_hash(&comp.name));
    let mut n = max + 1;
    loop {
        let id = format!("n{n}_{suffix}");
        if !comp.elements().iter().any(|e| e.id == id) {
            return id;
        }
        n += 1;
    }
}

fn short_hash(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    let alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyz0123456789".chars().collect();
    (0..4)
        .map(|i| alphabet[((h >> (i * 6)) % 36) as usize])
        .collect()
}

// ---------------------------------------------------------------------------
// 执行
// ---------------------------------------------------------------------------

impl Project {
    pub fn apply_struct(&self, ops: &[StructOp], dry_run: bool) -> Result<StructReport> {
        let baseline_errors = self
            .validate()
            .iter()
            .filter(|i| i.level == "error")
            .count();

        let mut by_component: BTreeMap<(String, String), Vec<&StructOp>> = BTreeMap::new();
        for op in ops {
            by_component
                .entry((op.package.clone(), op.component.clone()))
                .or_default()
                .push(op);
        }

        let mut changes = Vec::new();
        let mut created_ids = Vec::new();
        let mut pending: Vec<(PathBuf, String, String)> = Vec::new();

        for ((pkg_key, comp_key), group) in by_component {
            let pkg = self.package(&pkg_key)?;
            let mut comp = self.load_component(pkg, &comp_key)?;
            let original = std::fs::read_to_string(&comp.path)?;
            let file = comp.path.display().to_string();
            let style = detect_style(&comp);

            for op in group {
                match op.op.as_str() {
                    "add" => {
                        let kind = op
                            .kind
                            .clone()
                            .ok_or_else(|| Error::Invalid("add 需要 kind".into()))?;
                        let mut attrs: BTreeMap<String, String> =
                            op.attrs.clone().unwrap_or_default();
                        let id = match &op.new_id {
                            Some(id) => id.clone(),
                            None => next_element_id(&comp),
                        };
                        if comp.elements().iter().any(|e| e.id == id) {
                            return Err(Error::Invalid(format!("元素 id 已存在：{id}")));
                        }
                        attrs.insert("id".into(), id.clone());
                        let name = op.name.clone().unwrap_or_else(|| id.clone());
                        attrs.insert("name".into(), name.clone());
                        let elem = build_element(&kind, &attrs);
                        let parent = ensure_display_list(&mut comp.doc.root, &style)?;
                        let idx = op.index.unwrap_or_else(|| parent.elems().count());
                        insert_element_at(parent, idx, elem, 1, &style);
                        created_ids.push(id.clone());
                        changes.push(Change {
                            kind: "add_element".into(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: id.clone(),
                            attr: kind,
                            from: None,
                            to: Some(format!("{name} @{idx}")),
                        });
                    }
                    "remove" => {
                        let key = op.element.clone();
                        let parent = ensure_display_list(&mut comp.doc.root, &style)?;
                        let idx = child_element_index(parent, &key)
                            .ok_or_else(|| Error::NotFound(format!("{} 中找不到元素 {key}", comp.name)))?;
                        remove_element_from(parent, idx);
                        changes.push(Change {
                            kind: "remove_element".into(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: key,
                            attr: String::new(),
                            from: Some(format!("index {idx}")),
                            to: None,
                        });
                    }
                    "move" => {
                        let key = op.element.clone();
                        let to = op
                            .index
                            .ok_or_else(|| Error::Invalid("move 需要 index".into()))?;
                        let parent = ensure_display_list(&mut comp.doc.root, &style)?;
                        let idx = child_element_index(parent, &key)
                            .ok_or_else(|| Error::NotFound(format!("元素 {key}")))?;
                        let pos = children_position(parent, idx);
                        let taken = match parent.children.remove(pos) {
                            Node::Elem(e) => e,
                            _ => return Err(Error::Invalid("结构异常".into())),
                        };
                        if pos > 0
                            && matches!(&parent.children[pos - 1], Node::Text(t) if t.trim().is_empty())
                        {
                            parent.children.remove(pos - 1);
                        }
                        let target = to.min(parent.elems().count());
                        insert_element_at(parent, target, taken, 1, &style);
                        changes.push(Change {
                            kind: "move_element".into(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: key,
                            attr: String::new(),
                            from: Some(format!("index {idx}")),
                            to: Some(format!("index {to}")),
                        });
                    }
                    "clone" => {
                        let key = op.element.clone();
                        let new_id = match &op.new_id {
                            Some(id) => id.clone(),
                            None => next_element_id(&comp),
                        };
                        let parent = ensure_display_list(&mut comp.doc.root, &style)?;
                        let idx = child_element_index(parent, &key)
                            .ok_or_else(|| Error::NotFound(format!("元素 {key}")))?;
                        let mut copy = parent
                            .elems()
                            .nth(idx)
                            .cloned()
                            .ok_or_else(|| Error::Invalid("克隆失败".into()))?;
                        copy.set_attr("id", &new_id);
                        if let Some(name) = &op.name {
                            copy.set_attr("name", name);
                        }
                        for (k, v) in op.attrs.clone().unwrap_or_default() {
                            copy.set_attr(&k, &v);
                        }
                        let at = op.index.unwrap_or(idx + 1).min(parent.elems().count());
                        insert_element_at(parent, at, copy, 1, &style);
                        created_ids.push(new_id.clone());
                        changes.push(Change {
                            kind: "clone_element".into(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: new_id,
                            attr: String::new(),
                            from: Some(key),
                            to: Some(format!("index {at}")),
                        });
                    }
                    other => return Err(Error::Invalid(format!("未知结构操作：{other}"))),
                }
            }

            pending.push((comp.path.clone(), original, comp.to_bytes()));
        }

        let mut issues = Vec::new();
        let mut rolled_back = false;
        if !dry_run {
            let _lock = ProjectLock::acquire(&self.root)?;
            for (path, _old, text) in &pending {
                std::fs::write(path, text)?;
            }
            issues = self.validate();
            let now_errors = issues.iter().filter(|i| i.level == "error").count();
            if now_errors > baseline_errors {
                for (path, old, _new) in &pending {
                    std::fs::write(path, old)?;
                }
                rolled_back = true;
                issues = self.validate();
            }
        } else {
            issues = self.validate();
        }

        Ok(StructReport {
            dry_run,
            changed_files: pending.len(),
            changes,
            issues,
            written: !dry_run && !rolled_back,
            rolled_back,
            created_ids,
        })
    }
}

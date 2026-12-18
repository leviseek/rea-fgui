//! 结构编辑：增删元素、移动、克隆，以及工程级写锁。
//!
//! 约定（P2.5）：
//! - 结构操作作用在组件的 `displayList` 直接子级（FGUI 树里最常用的一层）；
//! - 插入的元素按同级缩进与该文件的行尾风格生成，未触碰的字节保持不变；
//! - 与属性编辑同样走"事务 + 校验 + 回滚"。

use crate::lock::ProjectLock;
use crate::{Change, Component, Error, Issue, Project, Result};
use fgui_xml::{Attr, Element, Node};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// 一条结构操作。
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StructOp {
    /// IDs of the display-list siblings selected for grouping.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,

    /// add | remove | move | clone | restore | gear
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
    /// restore 用的元素原文（撤销删除时由引擎回填）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
    /// remove 时：父 displayList 变空且原本自闭合，则恢复 `<displayList/>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapse_if_empty: Option<bool>,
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
    /// 逆操作（按撤销顺序排列）
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inverse: Vec<StructOp>,
}

// ---------------------------------------------------------------------------
// 格式探测
// ---------------------------------------------------------------------------

pub(crate) struct Style {
    pub(crate) eol: &'static str,
    pub(crate) unit: usize,
}

pub(crate) fn detect_style(comp: &Component) -> Style {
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

pub(crate) fn indent(style: &Style, depth: usize) -> String {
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
    root.children.insert(
        pos,
        Node::Text(format!("{}{}", style.eol, indent(style, 1))),
    );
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

pub(crate) fn remove_element_from(parent: &mut Element, element_index: usize) {
    let pos = children_position(parent, element_index);
    if pos >= parent.children.len() {
        return;
    }
    let take_prev =
        pos > 0 && matches!(&parent.children[pos - 1], Node::Text(t) if t.trim().is_empty());
    parent.children.remove(pos);
    if take_prev {
        parent.children.remove(pos - 1);
    }
}

pub(crate) fn insert_element_at(
    parent: &mut Element,
    element_index: usize,
    elem: Element,
    parent_depth: usize,
    style: &Style,
) {
    // 自闭合的 <displayList/> 一旦插入子节点就必须展开，否则 write_raw 仍输出 `/>`，
    // 子节点会被静默丢掉（2026-10-28 实测：add 报告 written=true 但文件没变）。
    parent.self_closing = false;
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

pub(crate) fn parse_element_fragment(raw: &str) -> Result<Element> {
    let wrapped = format!("<rea-restore>{raw}</rea-restore>");
    let doc = fgui_xml::parse(&wrapped)
        .map_err(|e| Error::Invalid(format!("restore 片段解析失败：{e}")))?;
    doc.root
        .children
        .iter()
        .find_map(|n| match n {
            Node::Elem(e) => Some(e.clone()),
            _ => None,
        })
        .ok_or_else(|| Error::Invalid("restore 片段里没有元素".into()))
}

pub(crate) fn build_element(kind: &str, attrs: &BTreeMap<String, String>) -> Element {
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

// Instance extension data belongs to the containing document. Keep other Button
// attributes and child nodes untouched, including selectedTitle and sounds.
fn edit_button_override(comp: &mut Component, op: &StructOp) -> Result<()> {
    let style = detect_style(comp);
    let key = op
        .kind
        .as_deref()
        .filter(|k| matches!(*k, "title" | "icon"))
        .ok_or_else(|| Error::Invalid("无效按钮字段".into()))?;
    let value = op
        .name
        .as_deref()
        .ok_or_else(|| Error::Invalid("缺少按钮属性值".into()))?;
    if value.chars().any(char::is_control) || op.element.is_empty() {
        return Err(Error::Invalid("请使用单行按钮属性".into()));
    }
    let list = comp
        .doc
        .root
        .children_mut()
        .find(|e| e.name == "displayList")
        .ok_or_else(|| Error::Invalid("缺少显示列表".into()))?;
    if list
        .elems()
        .filter(|n| n.attr("id") == Some(&op.element))
        .count()
        != 1
    {
        return Err(Error::Invalid("按钮实例标识无效".into()));
    }
    let node = list
        .children_mut()
        .find(|n| n.attr("id") == Some(&op.element))
        .unwrap();
    let gear = if key == "title" {
        "gearText"
    } else {
        "gearIcon"
    };
    if node.name != "component"
        || node.attr("src").is_none()
        || matches!(node.attr("locked"), Some("true" | "1"))
        || node.elems().any(|e| e.name == gear)
        || node.elems().filter(|e| e.name == "Button").count() > 1
    {
        return Err(Error::Invalid("按钮实例只读、受控或扩展节点重复".into()));
    }
    if !node.elems().any(|n| n.name == "Button") {
        if value.is_empty() {
            return Ok(());
        }
        let button = build_element(
            "Button",
            &BTreeMap::from([(key.to_owned(), value.to_owned())]),
        );
        let index = node.elems().count();
        insert_element_at(node, index, button, 2, &style);
    } else {
        let button = node.children_mut().find(|n| n.name == "Button").unwrap();
        if value.is_empty() {
            button.remove_attr(key);
        } else {
            button.set_attr(key, value);
        }
    }
    Ok(())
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
        // 锁在读工程之前拿：结构编辑同样是「读-改-写」，不能只锁写盘那一步。
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        self.apply_struct_locked(ops, dry_run)
    }

    /// 调用方必须已持有写锁（或 dry_run）。
    pub(crate) fn apply_struct_locked(
        &self,
        ops: &[StructOp],
        dry_run: bool,
    ) -> Result<StructReport> {
        self.prepare_struct(ops, dry_run, None)
    }
    pub(crate) fn prepare_struct(
        &self,
        ops: &[StructOp],
        dry_run: bool,
        output: Option<&mut Option<(PathBuf, String)>>,
    ) -> Result<StructReport> {
        if !dry_run && !self.overlays.is_empty() {
            return Err(Error::Invalid("请先保存或放弃文档草稿".into()));
        }
        let baseline_errors = if output.is_some() {
            0
        } else {
            self.validate()
                .iter()
                .filter(|i| i.level == "error")
                .count()
        };

        let mut by_component: BTreeMap<(String, String), Vec<&StructOp>> = BTreeMap::new();
        for op in ops {
            by_component
                .entry((op.package.clone(), op.component.clone()))
                .or_default()
                .push(op);
        }

        let mut changes = Vec::new();
        let mut created_ids = Vec::new();
        let mut inverse_ops: Vec<StructOp> = Vec::new();
        let mut pending: Vec<(PathBuf, String, String)> = Vec::new();

        for ((pkg_key, comp_key), group) in by_component {
            let pkg = self.package(&pkg_key)?;
            let mut comp = self.load_component(pkg, &comp_key)?;
            let original = self.component_text(&comp.path)?;
            let file = comp.path.display().to_string();
            let style = detect_style(&comp);

            for op in group {
                match op.op.as_str() {
                    "motion" | "button_override" | "list_edit" | "group" | "ungroup"
                    | "group_layout" | "relation" | "unrelate" | "resize_layout"
                    | "restore_layout" => {
                        let old = fgui_xml::write_raw_element(&comp.doc.root);
                        match op.op.as_str() {
                            "restore_layout" => {
                                let restored = parse_element_fragment(
                                    op.raw
                                        .as_deref()
                                        .ok_or_else(|| Error::Invalid("缺少布局快照".into()))?,
                                )?;
                                if restored.name != "component" {
                                    return Err(Error::Invalid("布局快照无效".into()));
                                }
                                comp.doc.root = restored;
                            }
                            "resize_layout" => {
                                let (x, y) = op
                                    .name
                                    .as_deref()
                                    .and_then(|s| s.split_once(','))
                                    .ok_or_else(|| Error::Invalid("无效尺寸".into()))?;
                                let parse = |s: &str| {
                                    s.parse::<i32>()
                                        .map_err(|_| Error::Invalid("无效尺寸".into()))
                                };
                                comp.resize_layout([parse(x)?, parse(y)?])?;
                            }
                            "group" | "ungroup" | "group_layout" => {
                                if let Some(id) = comp.edit_group(op)? {
                                    created_ids.push(id);
                                }
                            }
                            "motion" => comp.edit_motion(op)?,
                            "button_override" => edit_button_override(&mut comp, op)?,
                            "list_edit" => comp.edit_list(op)?,
                            _ => comp.edit_relation(op)?,
                        }
                        inverse_ops.push(StructOp {
                            op: "restore_layout".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            raw: Some(old),
                            ..Default::default()
                        });
                        changes.push(Change {
                            kind: op.op.clone(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: op.element.clone(),
                            attr: op.kind.clone().unwrap_or_default(),
                            from: None,
                            to: op.name.clone(),
                        });
                    }
                    "controller" | "restore_controller" => {
                        let old = fgui_xml::write_raw_element(&comp.doc.root);
                        if op.op == "controller" {
                            crate::controlleredit::apply_controller(&mut comp.doc.root, op)?;
                        } else {
                            let raw = op
                                .raw
                                .as_deref()
                                .ok_or_else(|| Error::Invalid("缺少控制器撤销快照".into()))?;
                            let restored = parse_element_fragment(raw)?;
                            if restored.name != "component" {
                                return Err(Error::Invalid("控制器快照无效".into()));
                            }
                            comp.doc.root = restored;
                        }
                        inverse_ops.push(StructOp {
                            op: "restore_controller".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            raw: Some(old),
                            ..Default::default()
                        });
                        changes.push(Change {
                            kind: op.op.clone(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: op.element.clone(),
                            attr: op.kind.clone().unwrap_or_default(),
                            from: None,
                            to: op.name.clone(),
                        });
                    }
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
                        let was_self_closing = parent.self_closing;
                        let idx = op.index.unwrap_or_else(|| parent.elems().count());
                        insert_element_at(parent, idx, elem, 1, &style);
                        created_ids.push(id.clone());
                        inverse_ops.push(StructOp {
                            op: "remove".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: id.clone(),
                            collapse_if_empty: Some(was_self_closing),
                            ..Default::default()
                        });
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
                        let idx = child_element_index(parent, &key).ok_or_else(|| {
                            Error::NotFound(format!("{} 中找不到元素 {key}", comp.name))
                        })?;
                        let raw = parent
                            .elems()
                            .nth(idx)
                            .map(fgui_xml::write_raw_element)
                            .unwrap_or_default();
                        remove_element_from(parent, idx);
                        if parent.elems().count() == 0 && op.collapse_if_empty == Some(true) {
                            // 原来是 `<displayList/>`：撤销 add 时连空壳一起还原，保证逐字节一致。
                            parent.children.clear();
                            parent.self_closing = true;
                        }
                        inverse_ops.push(StructOp {
                            op: "restore".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: key.clone(),
                            index: Some(idx),
                            raw: Some(raw),
                            ..Default::default()
                        });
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
                        // Reorder just the element slots. Re-inserting through the XML
                        // formatter would change whitespace even after a matching undo.
                        let slots: Vec<_> = parent
                            .children
                            .iter()
                            .enumerate()
                            .filter_map(|(i, node)| matches!(node, Node::Elem(_)).then_some(i))
                            .collect();
                        let target = to.min(slots.len() - 1);
                        if idx < target {
                            for i in idx..target {
                                parent.children.swap(slots[i], slots[i + 1]);
                            }
                        } else {
                            for i in (target..idx).rev() {
                                parent.children.swap(slots[i], slots[i + 1]);
                            }
                        }
                        inverse_ops.push(StructOp {
                            op: "move".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: key.clone(),
                            index: Some(idx),
                            ..Default::default()
                        });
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
                        let was_self_closing = parent.self_closing;
                        let at = op.index.unwrap_or(idx + 1).min(parent.elems().count());
                        insert_element_at(parent, at, copy, 1, &style);
                        created_ids.push(new_id.clone());
                        inverse_ops.push(StructOp {
                            op: "remove".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: new_id.clone(),
                            collapse_if_empty: Some(was_self_closing),
                            ..Default::default()
                        });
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
                    "bind_gear" | "unbind_gear" => {
                        let kind = op
                            .kind
                            .as_deref()
                            .filter(|k| {
                                matches!(
                                    *k,
                                    "gearDisplay"
                                        | "gearLook"
                                        | "gearDisplay2"
                                        | "gearAnimation"
                                        | "gearIcon"
                                        | "gearFontSize"
                                        | "gearXY"
                                        | "gearSize"
                                        | "gearColor"
                                        | "gearText"
                                )
                            })
                            .ok_or_else(|| Error::Invalid("不支持该 Gear".into()))?;
                        let binding = op.op == "bind_gear";
                        let next = if binding {
                            let elem = parse_element_fragment(
                                op.raw
                                    .as_deref()
                                    .ok_or_else(|| Error::Invalid("缺少 Gear 内容".into()))?,
                            )?;
                            if elem.name != kind
                                || elem.elems().next().is_some()
                                || !comp.doc.root.elems().any(|c| {
                                    c.name == "controller"
                                        && c.attr("name").is_some()
                                        && c.attr("name") == elem.attr("controller")
                                })
                            {
                                return Err(Error::Invalid("Gear 或控制器不匹配".into()));
                            }
                            Some(elem)
                        } else {
                            None
                        };
                        let parent = comp.element_mut(&op.element)?;
                        let positions = parent
                            .children
                            .iter()
                            .enumerate()
                            .filter_map(|(i, n)| {
                                matches!(n,Node::Elem(e) if e.name==kind).then_some(i)
                            })
                            .collect::<Vec<_>>();
                        let mut inverse = StructOp {
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            kind: op.kind.clone(),
                            ..Default::default()
                        };
                        if let Some(elem) = next {
                            if !positions.is_empty() {
                                return Err(Error::Invalid("已存在同类 Gear".into()));
                            }
                            let at = op.index.unwrap_or(parent.children.len());
                            if at > parent.children.len() {
                                return Err(Error::Invalid("Gear 位置失效".into()));
                            }
                            inverse.op = "unbind_gear".into();
                            inverse.collapse_if_empty = Some(parent.self_closing);
                            parent.self_closing = false;
                            parent.children.insert(at, Node::Elem(elem));
                        } else {
                            let [at] = positions.as_slice() else {
                                return Err(Error::Invalid("Gear 缺失或不唯一".into()));
                            };
                            let Node::Elem(old) = &parent.children[*at] else {
                                unreachable!()
                            };
                            if old.elems().next().is_some() {
                                return Err(Error::Invalid("不支持带子节点的 Gear".into()));
                            }
                            inverse.op = "bind_gear".into();
                            inverse.raw = Some(fgui_xml::write_raw_element(old));
                            inverse.index = Some(*at);
                            parent.children.remove(*at);
                            if parent.children.is_empty() && op.collapse_if_empty == Some(true) {
                                parent.self_closing = true;
                            }
                        }
                        changes.push(Change {
                            kind: op.op.clone(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: op.element.clone(),
                            attr: kind.into(),
                            from: inverse.raw.clone(),
                            to: op.raw.clone(),
                        });
                        inverse_ops.push(inverse);
                    }
                    "gear" => {
                        // Replace an existing, unambiguous gear in place, keeping the parent and sibling order intact.
                        let kind = op
                            .kind
                            .as_deref()
                            .filter(|k| {
                                matches!(
                                    *k,
                                    "gearXY"
                                        | "gearDisplay"
                                        | "gearLook"
                                        | "gearDisplay2"
                                        | "gearAnimation"
                                        | "gearIcon"
                                        | "gearFontSize"
                                        | "gearSize"
                                        | "gearText"
                                        | "gearColor"
                                )
                            })
                            .ok_or_else(|| Error::Invalid("不支持该 Gear".into()))?;
                        let raw = op
                            .raw
                            .as_deref()
                            .ok_or_else(|| Error::Invalid("缺少 Gear 内容".into()))?;
                        let next = parse_element_fragment(raw)?;
                        let parent = comp.element_mut(&op.element)?;
                        let mut children = parent.children_mut().filter(|e| e.name == kind);
                        let gear = children
                            .next()
                            .ok_or_else(|| Error::Invalid("找不到 Gear".into()))?;
                        if children.next().is_some()
                            || next.name != kind
                            || next.attr("controller") != gear.attr("controller")
                            || next.elems().next().is_some()
                        {
                            return Err(Error::Invalid("Gear 不唯一或控制器不匹配".into()));
                        }
                        let old = fgui_xml::write_raw_element(gear);
                        *gear = next;
                        drop(children);
                        inverse_ops.push(StructOp {
                            op: "gear".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            kind: op.kind.clone(),
                            raw: Some(old.clone()),
                            ..Default::default()
                        });
                        changes.push(Change {
                            kind: "edit_gear".into(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: op.element.clone(),
                            attr: kind.into(),
                            from: Some(old),
                            to: Some(raw.to_owned()),
                        });
                    }
                    "restore" => {
                        // 撤销删除：把当初删掉的元素原文放回原下标。
                        let raw = op
                            .raw
                            .clone()
                            .ok_or_else(|| Error::Invalid("restore 需要 raw".into()))?;
                        let elem = parse_element_fragment(&raw)?;
                        let id = elem.attr("id").unwrap_or_default().to_string();
                        if comp.elements().iter().any(|e| e.id == id) {
                            return Err(Error::Invalid(format!("元素 id 已存在，无法恢复：{id}")));
                        }
                        let parent = ensure_display_list(&mut comp.doc.root, &style)?;
                        let idx = op
                            .index
                            .unwrap_or_else(|| parent.elems().count())
                            .min(parent.elems().count());
                        let was_self_closing = parent.self_closing;
                        insert_element_at(parent, idx, elem, 1, &style);
                        created_ids.push(id.clone());
                        inverse_ops.push(StructOp {
                            op: "remove".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: id.clone(),
                            collapse_if_empty: Some(was_self_closing),
                            ..Default::default()
                        });
                        changes.push(Change {
                            kind: "restore_element".into(),
                            file: file.clone(),
                            component: comp.name.clone(),
                            element: id,
                            attr: String::new(),
                            from: None,
                            to: Some(format!("index {idx}")),
                        });
                    }
                    other => return Err(Error::Invalid(format!("未知结构操作：{other}"))),
                }
            }

            pending.push((comp.path.clone(), original, comp.to_bytes()));
        }

        if let Some(out) = output {
            let row = pending
                .first()
                .ok_or_else(|| Error::Invalid("空编辑".into()))?;
            *out = Some((row.0.clone(), row.2.clone()));
            inverse_ops.reverse();
            return Ok(StructReport {
                dry_run: true,
                changed_files: 1,
                changes,
                issues: vec![],
                written: false,
                rolled_back: false,
                created_ids,
                inverse: inverse_ops,
            });
        }
        let mut issues;
        let mut rolled_back = false;
        let batch = crate::atomic::BatchWrite::new(
            pending
                .iter()
                .map(|(path, old, new)| {
                    (
                        path.clone(),
                        old.as_bytes().to_vec(),
                        new.as_bytes().to_vec(),
                    )
                })
                .collect(),
        );
        if !dry_run {
            batch.commit()?;
            issues = self.validate();
            let now_errors = issues.iter().filter(|i| i.level == "error").count();
            if now_errors > baseline_errors {
                batch.rollback()?;
                rolled_back = true;
                issues = self.validate();
            }
        } else {
            issues = self.validate();
        }

        inverse_ops.reverse();
        Ok(StructReport {
            dry_run,
            changed_files: pending.len(),
            changes,
            issues,
            written: !dry_run && !rolled_back,
            rolled_back,
            created_ids,
            inverse: inverse_ops,
        })
    }
}

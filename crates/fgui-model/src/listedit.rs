//! List `<item>` 级编辑命令：增删、排序、改属性。
//!
//! `SetOp` 只能按 id/name 改元素属性，`StructOp` 只作用于 `displayList` 直接子级；
//! 列表项是 `<list>` 的 `<item>` 子节点（没有 id），所以单独提供这一层命令。
//! 与其它编辑一样：一次命令 = 一次事务，失败/校验新增 error 整批回滚；逆命令可撤销。

use crate::atomic::BatchWrite;
use crate::structedit::{
    build_element, detect_style, indent, insert_element_at, parse_element_fragment,
    remove_element_from, Style,
};
use crate::{elem_matches, Change, Component, Error, Issue, Project, ProjectLock, Result};
use fgui_xml::{write_raw_element, Element, Node};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// 一条列表项操作。JSON 形如 `{"type":"list_item","op":"insert",...}`。
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ListItemOp {
    /// insert | remove | move | set | restore
    pub op: String,
    pub package: String,
    pub component: String,
    /// list 元素的 id 或 name
    pub element: String,
    /// 目标项下标（0 起，按 `<item>` 顺序）
    #[serde(default)]
    pub index: Option<usize>,
    /// move 的终点下标
    #[serde(default)]
    pub to: Option<usize>,
    /// insert/set 的属性
    #[serde(default)]
    pub attrs: BTreeMap<String, String>,
    /// set 时删除的属性
    #[serde(default)]
    pub remove: Vec<String>,
    /// restore 用的 `<item .../>` 原文（撤销删除时由引擎回填）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
    /// remove 后列表变空且原本自闭合时，撤销/删除要恢复 `<list .../>`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapse_if_empty: Option<bool>,
}

#[derive(Debug, serde::Serialize)]
pub struct ListItemReport {
    pub dry_run: bool,
    pub changed_files: usize,
    pub changes: Vec<Change>,
    pub issues: Vec<Issue>,
    pub written: bool,
    pub rolled_back: bool,
    /// 逆操作（按撤销顺序排列）
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inverse: Vec<ListItemOp>,
}

fn is_list_element(e: &Element) -> bool {
    e.name == "list" || e.name == "tree"
}

fn element_depth(root: &Element, key: &str) -> Option<usize> {
    fn walk(e: &Element, key: &str, depth: usize) -> Option<usize> {
        if depth > 0 && elem_matches(e, key) {
            return Some(depth);
        }
        for c in e.elems() {
            if let Some(d) = walk(c, key, depth + 1) {
                return Some(d);
            }
        }
        None
    }
    walk(root, key, 0)
}

fn item_child_positions(parent: &Element) -> Vec<usize> {
    let mut out = Vec::new();
    for (pos, node) in parent.children.iter().enumerate() {
        if let Node::Elem(e) = node {
            if e.name == "item" {
                out.push(pos);
            }
        }
    }
    out
}

fn item_count(parent: &Element) -> usize {
    item_child_positions(parent).len()
}

/// `<item>` 在父元素所有 element children 里的序号（给 insert_element_at 用）。
fn item_element_index(parent: &Element, item_index: usize) -> Option<usize> {
    let pos = *item_child_positions(parent).get(item_index)?;
    let mut n = 0;
    for (i, node) in parent.children.iter().enumerate() {
        if matches!(node, Node::Elem(_)) {
            if i == pos {
                return Some(n);
            }
            n += 1;
        }
    }
    None
}

fn item_mut(parent: &mut Element, item_index: usize) -> Option<&mut Element> {
    let pos = *item_child_positions(parent).get(item_index)?;
    match &mut parent.children[pos] {
        Node::Elem(e) => Some(e),
        _ => None,
    }
}

fn insert_item(
    parent: &mut Element,
    item_index: usize,
    item: Element,
    depth: usize,
    style: &Style,
) {
    let was_self_closing = parent.self_closing;
    if was_self_closing {
        parent.self_closing = false;
        parent
            .children
            .push(Node::Text(format!("{}{}", style.eol, indent(style, depth))));
    }
    let count = item_count(parent);
    let elem_index = if item_index >= count {
        parent.elems().count()
    } else {
        item_element_index(parent, item_index).unwrap_or_else(|| parent.elems().count())
    };
    insert_element_at(parent, elem_index, item, depth, style);
}

fn remove_item(parent: &mut Element, item_index: usize, collapse: bool) -> Result<String> {
    let elem_index = item_element_index(parent, item_index)
        .ok_or_else(|| Error::NotFound(format!("列表项下标越界：{item_index}")))?;
    let raw = parent
        .elems()
        .nth(elem_index)
        .map(write_raw_element)
        .unwrap_or_default();
    remove_element_from(parent, elem_index);
    if collapse && parent.elems().count() == 0 {
        parent.children.clear();
        parent.self_closing = true;
    }
    Ok(raw)
}

fn list_of<'a>(comp: &'a mut Component, key: &str) -> Result<&'a mut Element> {
    let name = comp.name.clone();
    let elem = comp.element_mut(key)?;
    if !is_list_element(elem) {
        return Err(Error::Invalid(format!("{name} 不是 list/tree 元素：{key}")));
    }
    Ok(elem)
}

fn change(
    file: &str,
    component: &str,
    element: &str,
    attr: &str,
    from: Option<String>,
    to: Option<String>,
) -> Change {
    Change {
        kind: "list_item".into(),
        file: file.to_string(),
        component: component.to_string(),
        element: element.to_string(),
        attr: attr.to_string(),
        from,
        to,
    }
}

impl Project {
    pub fn apply_list_item(&self, ops: &[ListItemOp], dry_run: bool) -> Result<ListItemReport> {
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        self.apply_list_item_locked(ops, dry_run)
    }

    /// 调用方必须已持有写锁（或 dry_run）。
    pub(crate) fn apply_list_item_locked(
        &self,
        ops: &[ListItemOp],
        dry_run: bool,
    ) -> Result<ListItemReport> {
        let baseline_errors = self
            .validate()
            .iter()
            .filter(|i| i.level == "error")
            .count();

        let mut by_component: BTreeMap<(String, String), Vec<&ListItemOp>> = BTreeMap::new();
        for op in ops {
            by_component
                .entry((op.package.clone(), op.component.clone()))
                .or_default()
                .push(op);
        }

        let mut changes = Vec::new();
        let mut inverse_ops: Vec<ListItemOp> = Vec::new();
        let mut pending: Vec<(PathBuf, String, String)> = Vec::new();

        for ((pkg_key, comp_key), group) in by_component {
            let pkg = self.package(&pkg_key)?;
            let mut comp = self.load_component(pkg, &comp_key)?;
            let original = std::fs::read_to_string(&comp.path)?;
            let file = comp.path.display().to_string();
            let comp_name = comp.name.clone();
            let style = detect_style(&comp);

            for op in group {
                let depth = element_depth(&comp.doc.root, &op.element).ok_or_else(|| {
                    Error::NotFound(format!("{} 中找不到 {} ", comp_name, op.element))
                })?;
                let list = list_of(&mut comp, &op.element)?;
                let key = format!("{}#item", op.element);
                match op.op.as_str() {
                    "insert" => {
                        let count = item_count(list);
                        let at = op.index.unwrap_or(count).min(count);
                        let attrs = op.attrs.clone();
                        let item = build_element("item", &attrs);
                        let was_self_closing = list.self_closing;
                        insert_item(list, at, item, depth, &style);
                        changes.push(change(
                            &file,
                            &comp_name,
                            &format!("{key}{at}"),
                            "item",
                            None,
                            Some(format!("insert @{at}")),
                        ));
                        inverse_ops.push(ListItemOp {
                            op: "remove".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            index: Some(at),
                            collapse_if_empty: Some(was_self_closing),
                            ..Default::default()
                        });
                    }
                    "remove" => {
                        let at = op
                            .index
                            .ok_or_else(|| Error::Invalid("remove 需要 index".into()))?;
                        let raw = remove_item(list, at, op.collapse_if_empty == Some(true))?;
                        changes.push(change(
                            &file,
                            &comp_name,
                            &format!("{key}{at}"),
                            "item",
                            Some(format!("index {at}")),
                            None,
                        ));
                        inverse_ops.push(ListItemOp {
                            op: "restore".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            index: Some(at),
                            raw: Some(raw),
                            ..Default::default()
                        });
                    }
                    "move" => {
                        let from = op
                            .index
                            .ok_or_else(|| Error::Invalid("move 需要 index".into()))?;
                        let to = op.to.ok_or_else(|| Error::Invalid("move 需要 to".into()))?;
                        let count = item_count(list);
                        if from >= count {
                            return Err(Error::NotFound(format!("列表项下标越界：{from}")));
                        }
                        let raw = remove_item(list, from, false)?;
                        let item = parse_element_fragment(&raw)?;
                        let remaining = item_count(list);
                        let at = to.min(remaining);
                        insert_item(list, at, item, depth, &style);
                        changes.push(change(
                            &file,
                            &comp_name,
                            &format!("{key}{from}"),
                            "item",
                            Some(format!("index {from}")),
                            Some(format!("index {at}")),
                        ));
                        inverse_ops.push(ListItemOp {
                            op: "move".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            index: Some(at),
                            to: Some(from),
                            ..Default::default()
                        });
                    }
                    "set" => {
                        let at = op
                            .index
                            .ok_or_else(|| Error::Invalid("set 需要 index".into()))?;
                        let item = item_mut(list, at)
                            .ok_or_else(|| Error::NotFound(format!("列表项下标越界：{at}")))?;
                        let mut inv = ListItemOp {
                            op: "set".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            index: Some(at),
                            ..Default::default()
                        };
                        let elem_key = format!("{key}{at}");
                        for (k, v) in &op.attrs {
                            let from = item.attr(k).map(|s| s.to_string());
                            match &from {
                                Some(old) => {
                                    inv.attrs.insert(k.clone(), old.clone());
                                }
                                None => inv.remove.push(k.clone()),
                            }
                            item.set_attr(k, v);
                            changes.push(change(
                                &file,
                                &comp_name,
                                &elem_key,
                                k,
                                from,
                                Some(v.clone()),
                            ));
                        }
                        for k in &op.remove {
                            let from = item.attr(k).map(|s| s.to_string());
                            match &from {
                                Some(old) => {
                                    inv.attrs.insert(k.clone(), old.clone());
                                }
                                None => inv.remove.push(k.clone()),
                            }
                            item.remove_attr(k);
                            changes.push(change(&file, &comp_name, &elem_key, k, from, None));
                        }
                        inverse_ops.push(inv);
                    }
                    "restore" => {
                        let raw = op
                            .raw
                            .clone()
                            .ok_or_else(|| Error::Invalid("restore 需要 raw".into()))?;
                        let item = parse_element_fragment(&raw)?;
                        let count = item_count(list);
                        let at = op.index.unwrap_or(count).min(count);
                        insert_item(list, at, item, depth, &style);
                        changes.push(change(
                            &file,
                            &comp_name,
                            &format!("{key}{at}"),
                            "item",
                            None,
                            Some(format!("restore @{at}")),
                        ));
                        inverse_ops.push(ListItemOp {
                            op: "remove".into(),
                            package: op.package.clone(),
                            component: op.component.clone(),
                            element: op.element.clone(),
                            index: Some(at),
                            ..Default::default()
                        });
                    }
                    other => return Err(Error::Invalid(format!("未知列表项操作：{other}"))),
                }
            }

            pending.push((comp.path.clone(), original, comp.to_bytes()));
        }

        let mut issues;
        let mut rolled_back = false;
        let batch = BatchWrite::new(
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
        Ok(ListItemReport {
            dry_run,
            changed_files: pending.len(),
            changes,
            issues,
            written: !dry_run && !rolled_back,
            rolled_back,
            inverse: inverse_ops,
        })
    }
}
// Tree rows are stored in preorder. An edit changes one contiguous subtree, never its neighbours' levels.
fn invalid_list(msg: &str) -> Error {
    Error::Invalid(msg.into())
}
impl Component {
    pub(crate) fn edit_list(&mut self, op: &crate::StructOp) -> Result<()> {
        let style = detect_style(self);
        let action = op.kind.as_deref().unwrap_or_default();
        let value = op.name.as_deref().unwrap_or_default();
        if op.element.is_empty() || value.chars().any(char::is_control) {
            return Err(invalid_list("请单选列表并使用单行文本"));
        }
        let dl = self
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
            .ok_or_else(|| invalid_list("缺少显示列表"))?;
        if dl
            .elems()
            .filter(|e| e.attr("id") == Some(&op.element))
            .count()
            != 1
        {
            return Err(invalid_list("列表 ID 无效或重复"));
        }
        let list = dl
            .children_mut()
            .find(|e| e.attr("id") == Some(&op.element))
            .unwrap();
        if !is_list_element(list) || matches!(list.attr("locked"), Some("true" | "1")) {
            return Err(invalid_list("请先选择未锁定的列表或树"));
        }
        let tree = list.name == "tree" || matches!(list.attr("treeView"), Some("true" | "1"));
        match action {
            "autoItemSize" => {
                if !matches!(value, "true" | "false") {
                    return Err(invalid_list("自动调整须用 true 或 false"));
                }
                list.remove_attr("autoResizeItem");
                list.set_attr("autoItemSize", value);
                return Ok(());
            }
            "lineItemCount" | "indent" => {
                let n = value
                    .parse::<u16>()
                    .map_err(|_| invalid_list("请输入 0 到 4096 的整数"))?;
                if n > 4096 || action == "indent" && !tree {
                    return Err(invalid_list("数量或树缩进无效"));
                }
                if n == 0 && action != "indent" {
                    list.remove_attr(action);
                } else {
                    list.set_attr(action, &n.to_string());
                }
                return Ok(());
            }
            "selectionMode" => {
                if !matches!(
                    value,
                    "single" | "multiple" | "multipleSingleClick" | "none"
                ) {
                    return Err(invalid_list("无效选择模式"));
                }
                if value == "single" {
                    list.remove_attr(action)
                } else {
                    list.set_attr(action, value)
                }
                return Ok(());
            }
            "layout" => {
                if !matches!(value, "col" | "row" | "flow_hz" | "flow_vt") {
                    return Err(invalid_list("不支持的列表布局"));
                }
                if value == "col" {
                    list.remove_attr("layout");
                } else {
                    list.set_attr("layout", value);
                }
                return Ok(());
            }
            "gaps" => {
                let (x, y) = value
                    .split_once(',')
                    .ok_or_else(|| invalid_list("请输入列间距,行间距"))?;
                let gap = |s: &str| {
                    s.trim()
                        .parse::<i32>()
                        .ok()
                        .filter(|v| (-4096..=4096).contains(v))
                        .ok_or_else(|| invalid_list("间距须为 -4096 至 4096 的整数"))
                };
                let (x, y) = (gap(x)?, gap(y)?);
                list.set_attr("colGap", &x.to_string());
                list.set_attr("lineGap", &y.to_string());
                return Ok(());
            }
            "defaultItem" => {
                if !value.starts_with("ui://") {
                    return Err(invalid_list("请选择组件模板"));
                }
                list.set_attr("defaultItem", value);
                return Ok(());
            }
            _ => {}
        }
        let index = op.index.unwrap_or(0);
        let positions = item_child_positions(list);
        let count = positions.len();
        if index >= count && !(count == 0 && index == 0 && action == "add") {
            return Err(invalid_list("请先选择列表项"));
        }
        if matches!(
            action,
            "title" | "icon" | "url" | "selectedTitle" | "selectedIcon" | "name"
        ) {
            let item = item_mut(list, index).unwrap();
            if value.is_empty() && action != "title" {
                item.remove_attr(action);
            } else {
                item.set_attr(action, value);
            }
            return Ok(());
        }
        let mut levels = Vec::<usize>::new();
        for item in list.elems().filter(|e| e.name == "item") {
            let level = if tree {
                match item.attr("level") {
                    None | Some("undefined") => 0,
                    Some(s) => s.parse::<usize>().map_err(|_| invalid_list("树层级无效"))?,
                }
            } else {
                0
            };
            if level > levels.last().map_or(0, |n| n + 1) {
                return Err(invalid_list("树层级不连续"));
            }
            levels.push(level);
        }
        let level = levels.get(index).copied().unwrap_or(0);
        let end_of = |i: usize| {
            (i + 1..count)
                .find(|j| levels[*j] <= levels[i])
                .unwrap_or(count)
        };
        let end = end_of(index);
        match action {
            "add" | "child" => {
                if action == "child" && !tree {
                    return Err(invalid_list("请先选择树节点"));
                }
                if list.attr("defaultItem").is_none_or(str::is_empty) {
                    return Err(invalid_list("请先选择默认模板"));
                }
                let mut item = crate::structedit::build_element("item", &BTreeMap::new());
                if tree {
                    item.set_attr(
                        "level",
                        &(level + usize::from(action == "child")).to_string(),
                    );
                }
                insert_item(list, end, item, 2, &style);
            }
            "remove" => {
                if end > index + 1 && value != "删除" {
                    return Err(invalid_list("删除将包括子节点，请输入删除确认"));
                }
                for i in (index..end).rev() {
                    remove_item(list, i, false)?;
                }
            }
            "nest" | "lift" => {
                if !tree {
                    return Err(invalid_list("只能调整树节点层级"));
                }
                let nest = action == "nest";
                if nest && (index == 0 || levels[index - 1] < level) {
                    return Err(invalid_list("请先选择有前一个同级节点的条目"));
                }
                if !nest && (level == 0 || end < levels.len() && levels[end] == level) {
                    return Err(invalid_list("仅可提升同级末项，请先下移到末尾"));
                }
                for j in index..end {
                    let depth = if nest {
                        levels[j].checked_add(1)
                    } else {
                        levels[j].checked_sub(1)
                    }
                    .filter(|v| *v <= 127)
                    .ok_or_else(|| invalid_list("层级超出范围"))?;
                    let Node::Elem(item) = &mut list.children[positions[j]] else {
                        unreachable!()
                    };
                    item.set_attr("level", &depth.to_string());
                }
            }
            "up" | "down" => {
                let (first, mid, last) = if action == "up" {
                    let prev = (0..index)
                        .rev()
                        .find(|i| levels[*i] <= level)
                        .filter(|i| levels[*i] == level)
                        .ok_or_else(|| invalid_list("已是同级首项"))?;
                    (prev, index, end)
                } else {
                    if levels.get(end) != Some(&level) {
                        return Err(invalid_list("已是同级末项"));
                    }
                    (index, end, end_of(end))
                };
                // Rotate only item slots so comments, relations and Gear nodes stay in place.
                for (lo, hi) in [(first, mid), (mid, last), (first, last)] {
                    for n in 0..(hi - lo) / 2 {
                        list.children.swap(positions[lo + n], positions[hi - 1 - n]);
                    }
                }
            }
            _ => return Err(invalid_list("不支持的列表操作")),
        }
        Ok(())
    }
}

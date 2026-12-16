//! 控制器编辑：新建 / 删除 / 重命名 / 改页。
//!
//! 只改组件根下的 `<controller>` 节点及其引用属性，displayList / transition 的
//! 其它字节保持不变；走工程写锁与原子写。重命名会同步 `controller` /
//! `selectionController` / `controllers` 引用（gear、list 页签都靠这些属性）。

use crate::{Error, Project, ProjectLock, Result};
use fgui_xml::{escape, Attr, Element, Node};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct ControllerEditReport {
    pub name: String,
    pub pages: String,
    pub selected: String,
}

fn attr(name: &str, value: &str) -> Attr {
    Attr {
        name: name.to_string(),
        raw: escape(value),
        value: value.to_string(),
    }
}

fn set_attr(e: &mut Element, key: &str, value: &str) {
    if let Some(a) = e.attrs.iter_mut().find(|a| a.name == key) {
        a.value = value.to_string();
        a.raw = escape(value);
    } else {
        e.attrs.push(attr(key, value));
    }
}

fn controller_index(root: &Element, name: &str) -> Option<usize> {
    let ctrls: Vec<usize> = root
        .children
        .iter()
        .enumerate()
        .filter_map(|(i, n)| match n {
            Node::Elem(e) if e.name == "controller" => Some(i),
            _ => None,
        })
        .collect();
    for i in ctrls {
        if let Node::Elem(e) = &root.children[i] {
            if e.attr("name") == Some(name) {
                return Some(i);
            }
        }
    }
    None
}

fn controller_names(root: &Element) -> Vec<String> {
    root.children
        .iter()
        .filter_map(|n| match n {
            Node::Elem(e) if e.name == "controller" => {
                Some(e.attr("name").unwrap_or_default().to_string())
            }
            _ => None,
        })
        .collect()
}

fn validate_controller_name(name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("控制器名不能为空".into()));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(Error::Invalid(format!(
            "控制器名必须是 ASCII 字母/数字/下划线/短横线：{name}"
        )));
    }
    Ok(())
}

fn insert_controller(root: &mut Element, el: Element) {
    if root.self_closing {
        root.self_closing = false;
        root.children.clear();
    }
    let last = root
        .children
        .iter()
        .rposition(|n| matches!(n, Node::Elem(e) if e.name == "controller"));
    match last {
        Some(i) => {
            root.children.insert(i + 1, Node::Text("\n  ".into()));
            root.children.insert(i + 2, Node::Elem(el));
        }
        None => {
            root.children.insert(0, Node::Text("\n  ".into()));
            root.children.insert(1, Node::Elem(el));
        }
    }
}

fn remove_child(root: &mut Element, idx: usize) {
    if idx > 0 && matches!(root.children.get(idx - 1), Some(Node::Text(t)) if t.trim().is_empty()) {
        root.children.remove(idx - 1);
        root.children.remove(idx - 1);
    } else {
        root.children.remove(idx);
    }
}

fn rename_references(el: &mut Element, old: &str, new: &str) {
    if matches!(el.name.as_str(), "component" | "list" | "tree")
        && el.attr("pageController") == Some(old)
    {
        el.set_attr("pageController", new);
    }
    for a in &mut el.attrs {
        match a.name.as_str() {
            "controller" | "selectionController" if a.value == old => {
                a.value = new.to_string();
                a.raw = escape(new);
            }
            "controllers" => {
                let parts: Vec<&str> = a.value.split(',').collect();
                let next = parts
                    .iter()
                    .map(|p| if p.trim() == old { new } else { *p })
                    .collect::<Vec<_>>()
                    .join(",");
                if next != a.value {
                    a.value = next.clone();
                    a.raw = escape(&next);
                }
            }
            _ => {}
        }
    }
    for child in &mut el.children {
        if let Node::Elem(e) = child {
            rename_references(e, old, new);
        }
    }
}

// Keep the ids of surviving pages stable; gear values are parallel to gear page ids.
fn update_links(
    el: &mut Element,
    name: &str,
    rename: Option<&str>,
    removed: Option<&str>,
) -> Result<()> {
    let deleting = rename.is_none() && removed.is_none();
    if deleting {
        el.children.retain(|n|!matches!(n,Node::Elem(g) if g.name.starts_with("gear")&&g.attr("controller")==Some(name)));
    }
    if el.attr("controller") == Some(name)
        && !(el.name == "action" && el.attr("objectId").is_some_and(|id| !id.is_empty()))
    {
        if let Some(new) = rename {
            el.set_attr("controller", new);
        } else if let Some(page) = removed {
            if el.name.starts_with("gear") {
                let mut pages = el
                    .attr("pages")
                    .unwrap_or_default()
                    .split(',')
                    .map(String::from)
                    .collect::<Vec<_>>();
                if let Some(i) = pages.iter().position(|p| p == page) {
                    if let Some(values) = el.attr("values") {
                        let mut values = values.split('|').map(String::from).collect::<Vec<_>>();
                        if values.len() != pages.len() {
                            return Err(Error::Invalid("Gear 页和值数量不一致，已取消".into()));
                        }
                        values.remove(i);
                        el.set_attr("values", &values.join("|"));
                    }
                    pages.remove(i);
                    el.set_attr("pages", &pages.join(","));
                }
            } else if el.attr("page") == Some(page)
                || el.name == "action" && el.attr("targetPage") == Some(page)
            {
                return Err(Error::Invalid("页面仍被引用，请先解除关联".into()));
            }
        } else {
            return Err(Error::Invalid(
                "控制器仍被其他元素引用，请先解除关联".into(),
            ));
        }
    }
    if matches!(el.name.as_str(), "component" | "list" | "tree")
        && el.attr("pageController") == Some(name)
    {
        if deleting {
            return Err(Error::Invalid("请先解除分页控制器绑定".into()));
        }
        if let Some(new) = rename {
            el.set_attr("pageController", new);
        }
    }
    if el.attr("selectionController") == Some(name) {
        if let Some(new) = rename {
            el.set_attr("selectionController", new);
        } else if deleting {
            return Err(Error::Invalid("控制器仍被列表引用".into()));
        }
    }
    for child in el.children_mut() {
        update_links(child, name, rename, removed)?;
    }
    Ok(())
}

pub(crate) fn apply_controller(root: &mut Element, op: &crate::StructOp) -> Result<()> {
    let name = op.element.as_str();
    let action = op.kind.as_deref().unwrap_or_default();
    if matches!(
        action,
        "page_link"
            | "unlink_page"
            | "child_link"
            | "unlink_child"
            | "play_motion"
            | "unlink_motion"
    ) {
        let source = op.element.as_str();
        let page = op
            .new_id
            .as_deref()
            .ok_or_else(|| Error::Invalid("缺少源页面".into()))?;
        let has = |name: &str, id: &str| {
            root.elems()
                .filter(|e| e.name == "controller" && e.attr("name") == Some(name))
                .any(|e| {
                    e.attr("pages")
                        .unwrap_or("")
                        .split(',')
                        .step_by(2)
                        .any(|p| p == id)
                })
        };
        if !has(source, page) {
            return Err(Error::Invalid("源页面不存在".into()));
        }
        let value = op.name.as_deref().unwrap_or_default().trim();
        let mut attrs = Vec::new();
        let motion = matches!(action, "play_motion" | "unlink_motion");
        let child = matches!(action, "child_link" | "unlink_child");
        let mut object = "";
        match action {
            "page_link" => {
                let (name, id) = value
                    .split_once(',')
                    .ok_or_else(|| Error::Invalid("请输入目标控制器名,页面 ID".into()))?;
                let (name, id) = (name.trim(), id.trim());
                if name == source || !has(name, id) {
                    return Err(Error::Invalid("请指定其他控制器的有效页面".into()));
                }
                attrs.extend([
                    ("controller", name.to_owned()),
                    ("targetPage", id.to_owned()),
                ]);
            }
            "child_link" | "unlink_child" => {
                let fields = value.split(',').map(str::trim).collect::<Vec<_>>();
                object = fields[0];
                if object.is_empty()
                    || !root
                        .elems()
                        .filter(|e| e.name == "displayList")
                        .flat_map(|e| e.elems())
                        .any(|e| e.name == "component" && e.attr("id") == Some(object))
                {
                    return Err(Error::Invalid("子组件不存在".into()));
                }
                if action == "child_link" {
                    if fields.len() != 3 || fields.iter().any(|v| v.is_empty()) {
                        return Err(Error::Invalid("请输入对象 ID,控制器名,页面 ID".into()));
                    }
                    attrs.extend([
                        ("objectId", object.to_owned()),
                        ("controller", fields[1].to_owned()),
                        ("targetPage", fields[2].to_owned()),
                    ]);
                } else if fields.len() != 1 {
                    return Err(Error::Invalid("请输入子组件对象 ID".into()));
                }
            }
            "play_motion" => {
                let fields = value.split(',').map(str::trim).collect::<Vec<_>>();
                let name = fields[0];
                let times = fields
                    .get(1)
                    .copied()
                    .unwrap_or("1")
                    .parse::<i32>()
                    .ok()
                    .filter(|v| (1..=9999).contains(v))
                    .ok_or_else(|| Error::Invalid("播放次数须为 1–9999".into()))?;
                let delay = fields
                    .get(2)
                    .copied()
                    .unwrap_or("0")
                    .parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite() && (0.0..=3600.0).contains(v))
                    .ok_or_else(|| Error::Invalid("延迟须为 0–3600 秒".into()))?;
                let stop = fields.get(3).copied().unwrap_or("true");
                if fields.len() > 4
                    || !matches!(stop, "true" | "false")
                    || name.is_empty()
                    || !root
                        .elems()
                        .any(|e| e.name == "transition" && e.attr("name") == Some(name))
                {
                    return Err(Error::Invalid("请检查动效名及退出时停止选项".into()));
                }
                attrs.extend([
                    ("transitionName", name.to_owned()),
                    ("playTimes", times.to_string()),
                    ("delay", delay.to_string()),
                    ("stopOnExit", stop.to_owned()),
                ]);
            }
            _ => {}
        }
        let ty = if motion {
            "play_transition"
        } else {
            "change_page"
        };
        let ctl = root
            .children_mut()
            .find(|e| e.name == "controller" && e.attr("name") == Some(source))
            .ok_or_else(|| Error::Invalid("未找到控制器".into()))?;
        let matched = |a: &Element| {
            a.name == "action"
                && a.attr("type") == Some(ty)
                && a.attr("toPage") == Some(page)
                && a.attr("fromPage").unwrap_or("").is_empty()
                && a.attr("objectId").unwrap_or("") == object
                && a.attr("object").unwrap_or("").is_empty()
        };
        let count = ctl.elems().filter(|a| matched(a)).count();
        if count > 1 {
            return Err(Error::Invalid("该页已有多条同类动作，请先核对".into()));
        }
        if attrs.is_empty() {
            if count == 0 {
                return Err(Error::Invalid("未找到对应动作".into()));
            }
            ctl.children
                .retain(|node| !matches!(node,Node::Elem(e) if matched(e)));
        } else {
            if count == 0 {
                ctl.self_closing = false;
                let mut a = Element {
                    name: "action".into(),
                    attrs: vec![attr("type", ty), attr("toPage", page)],
                    children: vec![],
                    self_closing: true,
                };
                if child {
                    a.set_attr("objectId", object);
                }
                ctl.children.push(Node::Elem(a));
            }
            let a = ctl.children_mut().find(|a| matched(a)).unwrap();
            for (k, v) in attrs {
                a.set_attr(k, &v);
            }
        }
        return Ok(());
    }
    let value = op.name.as_deref().unwrap_or_default().trim();
    if action == "create" || action == "rename" {
        validate_controller_name(value)?;
        if controller_index(root, value).is_some() {
            return Err(Error::Invalid("控制器名称重复".into()));
        }
        if action == "create" {
            insert_controller(
                root,
                Element {
                    name: "controller".into(),
                    attrs: vec![
                        attr("name", value),
                        attr("pages", "0,Page1"),
                        attr("selected", "0"),
                    ],
                    children: vec![],
                    self_closing: true,
                },
            );
            return Ok(());
        }
    }
    let idx = controller_index(root, name).ok_or_else(|| Error::NotFound(name.into()))?;
    let Node::Elem(ctl) = &mut root.children[idx] else {
        unreachable!()
    };
    if action == "rename" {
        ctl.set_attr("name", value);
        return update_links(root, name, Some(value), None);
    }
    if action == "remove" {
        remove_child(root, idx);
        return update_links(root, name, None, None);
    }
    let parts = pages_of(ctl);
    let parts = parts.split(',').collect::<Vec<_>>();
    let mut pages = parts
        .chunks_exact(2)
        .map(|a| (a[0].to_owned(), a[1].to_owned()))
        .collect::<Vec<_>>();
    if pages.len() * 2 != parts.len()
        || pages.iter().any(|p| p.0.is_empty())
        || pages
            .iter()
            .map(|p| &p.0)
            .collect::<std::collections::HashSet<_>>()
            .len()
            != pages.len()
    {
        return Err(Error::Invalid("控制器页面格式不明确".into()));
    }
    let page = op.new_id.as_deref().unwrap_or_default();
    let i = pages
        .iter()
        .position(|p| p.0 == page)
        .ok_or_else(|| Error::Invalid("页面不存在".into()))?;
    if matches!(action, "add_page" | "page_name")
        && (value.is_empty()
            || value.contains(',')
            || value.chars().any(char::is_control)
            || pages.iter().any(|p| p.1 == value))
    {
        return Err(Error::Invalid("页名不得为空、重复或含逗号".into()));
    }
    let default = ctl.attr("selected").unwrap_or(&pages[0].0).to_owned();
    match action {
        "default" => {
            if ctl.attr("selected") == Some(page) {
                return Err(Error::Invalid("已是默认页".into()));
            }
            ctl.set_attr("selected", page);
            return Ok(());
        }
        "add_page" => {
            let id = (0..=pages.len())
                .map(|n| n.to_string())
                .find(|id| pages.iter().all(|p| &p.0 != id))
                .unwrap();
            pages.push((id, value.into()));
        }
        "page_name" => pages[i].1 = value.into(),
        "earlier" if i > 0 => pages.swap(i, i - 1),
        "later" if i + 1 < pages.len() => pages.swap(i, i + 1),
        "remove_page" if pages.len() > 1 => {
            if ctl.elems().next().is_some() {
                return Err(Error::Invalid("请先检查控制器动作对页面的引用".into()));
            }
            pages.remove(i);
        }
        _ => return Err(Error::Invalid("无法继续移动或删除最后一页".into())),
    }
    if action == "remove_page" && default == page {
        ctl.set_attr("selected", &pages[0].0);
    } else if ctl.attr("selected").is_none() && default != pages[0].0 {
        ctl.set_attr("selected", &default);
    }
    ctl.set_attr(
        "pages",
        &pages
            .into_iter()
            .flat_map(|(id, label)| [id, label])
            .collect::<Vec<_>>()
            .join(","),
    );
    if action == "remove_page" {
        update_links(root, name, None, Some(page))?;
    }
    Ok(())
}

fn pages_of(el: &Element) -> String {
    el.attr("pages").unwrap_or("0,").to_string()
}

fn selected_of(el: &Element) -> String {
    el.attr("selected").unwrap_or("0").to_string()
}

impl Project {
    /// action：add / remove / rename / set。
    #[allow(clippy::too_many_arguments)]
    pub fn edit_controller(
        &self,
        package: &str,
        component: &str,
        action: &str,
        name: &str,
        new_name: Option<&str>,
        pages: Option<&str>,
        selected: Option<&str>,
    ) -> Result<ControllerEditReport> {
        let pkg = self.package(package)?;
        let name = name.trim();
        let mut comp = self.load_component(pkg, component)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        {
            let root = &mut comp.doc.root;
            match action {
                "add" => {
                    validate_controller_name(name)?;
                    if controller_names(root).iter().any(|n| n == name) {
                        return Err(Error::Invalid(format!("控制器已存在：{name}")));
                    }
                    let pages = pages.filter(|p| !p.trim().is_empty()).unwrap_or("0,Page1");
                    let selected = selected.filter(|s| !s.trim().is_empty()).unwrap_or("0");
                    let el = Element {
                        name: "controller".into(),
                        attrs: vec![
                            attr("name", name),
                            attr("pages", pages),
                            attr("selected", selected),
                        ],
                        children: Vec::new(),
                        self_closing: true,
                    };
                    insert_controller(root, el);
                }
                "remove" => {
                    if root
                        .elems()
                        .filter(|e| e.name == "displayList")
                        .flat_map(|e| e.elems())
                        .any(|e| e.attr("pageController") == Some(name))
                    {
                        return Err(Error::Invalid("请先解除分页控制器绑定".into()));
                    }
                    let idx = controller_index(root, name)
                        .ok_or_else(|| Error::NotFound(format!("控制器 {name}")))?;
                    remove_child(root, idx);
                }
                "rename" => {
                    let new_name = new_name
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| Error::Invalid("rename 需要 new_name".into()))?;
                    validate_controller_name(new_name)?;
                    if new_name != name && controller_names(root).iter().any(|n| n == new_name) {
                        return Err(Error::Invalid(format!("控制器已存在：{new_name}")));
                    }
                    let idx = controller_index(root, name)
                        .ok_or_else(|| Error::NotFound(format!("控制器 {name}")))?;
                    if let Node::Elem(el) = &mut root.children[idx] {
                        set_attr(el, "name", new_name);
                    }
                    rename_references(root, name, new_name);
                }
                "set" => {
                    let idx = controller_index(root, name)
                        .ok_or_else(|| Error::NotFound(format!("控制器 {name}")))?;
                    if let Node::Elem(el) = &mut root.children[idx] {
                        if let Some(p) = pages.filter(|p| !p.trim().is_empty()) {
                            set_attr(el, "pages", p);
                        }
                        if let Some(s) = selected.filter(|s| !s.trim().is_empty()) {
                            set_attr(el, "selected", s);
                        }
                    }
                }
                other => return Err(Error::Invalid(format!("未知 action：{other}"))),
            }
        }
        let idx = controller_index(&comp.doc.root, new_name.unwrap_or(name));
        let (final_name, final_pages, final_selected) = match idx {
            Some(i) => match &comp.doc.root.children[i] {
                Node::Elem(e) => (
                    e.attr("name").unwrap_or_default().to_string(),
                    pages_of(e),
                    selected_of(e),
                ),
                _ => (name.to_string(), String::new(), String::new()),
            },
            None => (name.to_string(), String::new(), String::new()),
        };
        let text = comp.to_bytes();
        let check = fgui_xml::parse(&text)
            .map_err(|e| Error::Invalid(format!("写入后组件 XML 非法：{e}")))?;
        if check.root.name != "component" {
            return Err(Error::Invalid("写入后根节点不是 component".into()));
        }
        crate::write_atomic(&comp.path, text.as_bytes())?;
        Ok(ControllerEditReport {
            name: final_name,
            pages: final_pages,
            selected: final_selected,
        })
    }
}

/// 读取组件根下的控制器（给 HTTP / 测试用；编辑面板已有 Comp.controllers）。
pub fn read_controllers(root: &Element) -> Vec<BTreeMap<String, String>> {
    root.children
        .iter()
        .filter_map(|n| match n {
            Node::Elem(e) if e.name == "controller" => {
                let mut m = BTreeMap::new();
                for a in &e.attrs {
                    m.insert(a.name.clone(), a.value.clone());
                }
                Some(m)
            }
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-controlleredit-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let pkg = root.join("assets/Test");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(
            pkg.join("package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n    <component id=\"comp1\" name=\"Probe.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        std::fs::write(
            pkg.join("Probe.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"100,100\">\n  <controller name=\"c1\" pages=\"0,A,1,B\" selected=\"0\"/>\n  <displayList>\n    <text id=\"n0\" name=\"title\" xy=\"0,0\" size=\"100,20\" text=\"A\">\n      <gearDisplay controller=\"c1\" pages=\"0\"/>\n    </text>\n  </displayList>\n</component>\n",
        )
        .unwrap();
        root
    }

    fn read(root: &std::path::Path) -> String {
        std::fs::read_to_string(root.join("assets/Test/Probe.xml")).unwrap()
    }

    #[test]
    fn adds_renames_and_removes_controller() {
        let root = temp_project("all");
        let p = Project::open(&root).unwrap();
        p.edit_controller("Test", "Probe.xml", "add", "c2", None, None, None)
            .unwrap();
        let text = read(&root);
        assert!(text.contains("<controller name=\"c2\" pages=\"0,Page1\" selected=\"0\"/>"));
        assert!(text.contains("<displayList>"));
        fgui_xml::parse(&text).unwrap();

        p.edit_controller(
            "Test",
            "Probe.xml",
            "rename",
            "c1",
            Some("state"),
            None,
            None,
        )
        .unwrap();
        let text = read(&root);
        assert!(text.contains("name=\"state\""));
        assert!(text.contains("<gearDisplay controller=\"state\" pages=\"0\"/>"));
        assert!(!text.contains("controller=\"c1\""));
        fgui_xml::parse(&text).unwrap();

        p.edit_controller("Test", "Probe.xml", "remove", "c2", None, None, None)
            .unwrap();
        let text = read(&root);
        assert!(!text.contains("name=\"c2\""));
        assert!(text.contains("<displayList>"));
        fgui_xml::parse(&text).unwrap();
    }

    #[test]
    fn updates_pages_and_selected() {
        let root = temp_project("set");
        let p = Project::open(&root).unwrap();
        p.edit_controller(
            "Test",
            "Probe.xml",
            "set",
            "c1",
            None,
            Some("0,Idle,1,Run"),
            Some("1"),
        )
        .unwrap();
        let text = read(&root);
        assert!(text.contains("pages=\"0,Idle,1,Run\""));
        assert!(text.contains("selected=\"1\""));
        assert!(text.contains("<text id=\"n0\""));
        fgui_xml::parse(&text).unwrap();
    }
}

//! 元件子节点编辑：relation / gear*（关系与齿轮）。
//!
//! 只改指定父元件的子节点，其余字节保持原样；走工程写锁与原子写。
//! 这是编辑器 Inspect 层的最小写入口，后续可并入命令层做逆命令。

use crate::{elem_matches, Error, Project, ProjectLock, Result};
use fgui_xml::{escape, Attr, Element, Node};
use std::collections::BTreeMap;

fn build_element(kind: &str, attrs: &BTreeMap<String, String>) -> Element {
    Element {
        name: kind.to_string(),
        attrs: attrs
            .iter()
            .map(|(k, v)| Attr {
                name: k.clone(),
                raw: escape(v),
                value: v.clone(),
            })
            .collect(),
        children: Vec::new(),
        self_closing: true,
    }
}

fn set_attr(e: &mut Element, key: &str, value: &str) {
    if let Some(a) = e.attrs.iter_mut().find(|a| a.name == key) {
        a.value = value.to_string();
        a.raw = escape(value);
    } else {
        e.attrs.push(Attr {
            name: key.to_string(),
            raw: escape(value),
            value: value.to_string(),
        });
    }
}

fn find_element<'a>(root: &'a mut Element, key: &str) -> Option<&'a mut Element> {
    if elem_matches(root, key) {
        return Some(root);
    }
    for child in &mut root.children {
        if let Node::Elem(e) = child {
            if let Some(hit) = find_element(e, key) {
                return Some(hit);
            }
        }
    }
    None
}

fn child_index(parent: &Element, kind: &str, index: usize) -> Option<usize> {
    let mut n = 0;
    for (i, child) in parent.children.iter().enumerate() {
        if let Node::Elem(e) = child {
            if e.name == kind {
                if n == index {
                    return Some(i);
                }
                n += 1;
            }
        }
    }
    None
}

fn add_child(parent: &mut Element, kind: &str, attrs: &BTreeMap<String, String>) {
    if parent.self_closing {
        parent.self_closing = false;
        parent.children.clear();
    }
    while matches!(parent.children.last(), Some(Node::Text(t)) if t.trim().is_empty()) {
        parent.children.pop();
    }
    parent.children.push(Node::Text("\n      ".into()));
    parent.children.push(Node::Elem(build_element(kind, attrs)));
    parent.children.push(Node::Text("\n    ".into()));
}

fn remove_child(parent: &mut Element, kind: &str, index: usize) -> Result<()> {
    let pos = child_index(parent, kind, index)
        .ok_or_else(|| Error::NotFound(format!("{kind}[{index}]")))?;
    if matches!(parent.children.get(pos.wrapping_sub(1)), Some(Node::Text(t)) if t.trim().is_empty())
    {
        parent.children.remove(pos - 1);
        parent.children.remove(pos - 1);
    } else {
        parent.children.remove(pos);
    }
    if !parent.children.iter().any(|c| matches!(c, Node::Elem(_))) {
        parent.children.clear();
        parent.self_closing = true;
    }
    Ok(())
}

impl Project {
    /// 修改某个元件的 relation/gear 子节点。
    /// action：set（attrs 覆盖）/ add / remove。
    #[allow(clippy::too_many_arguments)]
    pub fn edit_node(
        &self,
        package: &str,
        component: &str,
        parent: &str,
        kind: &str,
        index: Option<usize>,
        action: &str,
        attrs: &BTreeMap<String, String>,
    ) -> Result<()> {
        if kind != "relation" && !kind.starts_with("gear") {
            return Err(Error::Invalid(format!(
                "只支持 relation/gear* 子节点：{kind}"
            )));
        }
        let pkg = self.package(package)?;
        let mut comp = self.load_component(pkg, component)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        {
            let parent_el = find_element(&mut comp.doc.root, parent)
                .ok_or_else(|| Error::NotFound(format!("元件 {parent}")))?;
            match action {
                "set" => {
                    let pos =
                        child_index(parent_el, kind, index.unwrap_or(0)).ok_or_else(|| {
                            Error::NotFound(format!("{kind}[{}]", index.unwrap_or(0)))
                        })?;
                    let Node::Elem(child) = &mut parent_el.children[pos] else {
                        unreachable!()
                    };
                    for (k, v) in attrs {
                        set_attr(child, k, v);
                    }
                }
                "add" => add_child(parent_el, kind, attrs),
                "remove" => remove_child(parent_el, kind, index.unwrap_or(0))?,
                other => return Err(Error::Invalid(format!("未知 action：{other}"))),
            }
        }
        let text = comp.to_bytes();
        let check = fgui_xml::parse(&text)
            .map_err(|e| Error::Invalid(format!("写入后组件 XML 非法：{e}")))?;
        if check.root.name != "component" {
            return Err(Error::Invalid("写入后根节点不是 component".into()));
        }
        crate::write_atomic(&comp.path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-nodeedit-{tag}-{}-{}",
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
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"100,100\">\n  <displayList>\n    <image id=\"n0\" name=\"bg\" xy=\"0,0\" size=\"100,100\" src=\"x\"/>\n  </displayList>\n</component>\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn adds_updates_and_removes_relation() {
        let root = temp_project("rel");
        let p = Project::open(&root).unwrap();
        let rels = BTreeMap::from([
            ("target".to_string(), "n0".to_string()),
            ("sidePair".to_string(), "center-center".to_string()),
        ]);
        p.edit_node("Test", "Probe.xml", "bg", "relation", None, "add", &rels)
            .unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/Probe.xml")).unwrap();
        assert!(text.contains("<relation"));
        assert!(text.contains("target=\"n0\""));
        assert!(text.contains("sidePair=\"center-center\""));
        let rels2 = BTreeMap::from([("sidePair".to_string(), "left-left".to_string())]);
        p.edit_node(
            "Test",
            "Probe.xml",
            "bg",
            "relation",
            Some(0),
            "set",
            &rels2,
        )
        .unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/Probe.xml")).unwrap();
        assert!(text.contains("sidePair=\"left-left\""));
        p.edit_node(
            "Test",
            "Probe.xml",
            "bg",
            "relation",
            Some(0),
            "remove",
            &BTreeMap::new(),
        )
        .unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/Probe.xml")).unwrap();
        assert!(!text.contains("<relation"));
        assert!(text.contains("<image id=\"n0\""));
        fgui_xml::parse(&text).unwrap();
    }

    #[test]
    fn adds_gear_to_self_closing_parent() {
        let root = temp_project("gear");
        let p = Project::open(&root).unwrap();
        let gears = BTreeMap::from([
            ("controller".to_string(), "button".to_string()),
            ("pages".to_string(), "0".to_string()),
        ]);
        p.edit_node(
            "Test",
            "Probe.xml",
            "bg",
            "gearDisplay",
            None,
            "add",
            &gears,
        )
        .unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/Probe.xml")).unwrap();
        assert!(text.contains("<gearDisplay controller=\"button\" pages=\"0\"/>"));
        assert!(text.contains("<image id=\"n0\""));
        fgui_xml::parse(&text).unwrap();
    }
}

//! 动效（transition）编辑：从编辑器面板整体重建组件的 `<transition>` 节点。
//!
//! 只重写 transition 节点本身，displayList/controller 等原字节保持不变；走工程写锁
//! 与原子写。字段语义与 API 下发的 `Comp.transitions` 一致。

use crate::{Error, Project, ProjectLock, Result};
use fgui_xml::{escape, Attr, Element, Node};
use serde_json::Value;

fn attr(name: &str, value: &str) -> Attr {
    Attr {
        name: name.to_string(),
        raw: escape(value),
        value: value.to_string(),
    }
}

fn scalar(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Null => String::new(),
        _ => v.to_string(),
    }
}

fn transition_element(v: &Value) -> Result<Element> {
    let obj = v
        .as_object()
        .ok_or_else(|| Error::Invalid("transition 必须是对象".into()))?;
    let name = obj
        .get("name")
        .map(scalar)
        .unwrap_or_default()
        .trim()
        .to_string();
    if name.is_empty() {
        return Err(Error::Invalid("transition.name 不能为空".into()));
    }
    let mut attrs = vec![attr("name", &name)];
    for key in ["options", "autoPlay", "autoPlayRepeat", "fps"] {
        if let Some(v) = obj.get(key) {
            let s = scalar(v);
            if !s.is_empty() {
                let xml_key = if key == "fps" { "frameRate" } else { key };
                attrs.push(attr(xml_key, &s));
            }
        }
    }
    let items = obj
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut children = Vec::new();
    for item in &items {
        let item_obj = item
            .as_object()
            .ok_or_else(|| Error::Invalid("transition.items 必须是对象".into()))?;
        let mut item_attrs: Vec<Attr> = Vec::new();
        let mut used = std::collections::HashSet::new();
        for key in [
            "time",
            "type",
            "target",
            "value",
            "tween",
            "startValue",
            "endValue",
            "duration",
            "ease",
            "repeat",
            "yoyo",
            "label",
        ] {
            if let Some(v) = item_obj.get(key) {
                let s = scalar(v);
                if !s.is_empty() {
                    item_attrs.push(attr(key, &s));
                    used.insert(key);
                }
            }
        }
        let mut rest: Vec<_> = item_obj
            .keys()
            .filter(|k| !used.contains(k.as_str()))
            .collect();
        rest.sort();
        for key in rest {
            let s = scalar(&item_obj[key]);
            if !s.is_empty() {
                item_attrs.push(attr(key, &s));
            }
        }
        children.push(Node::Text("\n    ".into()));
        children.push(Node::Elem(Element {
            name: "item".into(),
            attrs: item_attrs,
            children: Vec::new(),
            self_closing: true,
        }));
    }
    if !children.is_empty() {
        children.push(Node::Text("\n  ".into()));
    }
    Ok(Element {
        name: "transition".into(),
        attrs,
        children,
        self_closing: items.is_empty(),
    })
}

impl Project {
    /// 用编辑器时间轴的数据替换组件里的全部 `<transition>`。
    pub fn save_transitions(
        &self,
        package: &str,
        component: &str,
        transitions: &[Value],
    ) -> Result<()> {
        let pkg = self.package(package)?;
        let mut comp = self.load_component(pkg, component)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        // 删除旧 transition，并连带删除其前面的缩进/换行文本节点。
        let mut children = Vec::new();
        for node in comp.doc.root.children.drain(..) {
            match &node {
                Node::Elem(e) if e.name == "transition" => {
                    if matches!(children.last(), Some(Node::Text(t)) if t.trim().is_empty()) {
                        children.pop();
                    }
                }
                _ => children.push(node),
            }
        }
        while matches!(children.last(), Some(Node::Text(t)) if t.trim().is_empty()) {
            children.pop();
        }
        for v in transitions {
            children.push(Node::Text("\n  ".into()));
            children.push(Node::Elem(transition_element(v)?));
        }
        children.push(Node::Text("\n".into()));
        comp.doc.root.children = children;
        comp.doc.root.self_closing = false;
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
            "fgui-transitionedit-{tag}-{}-{}",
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
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"100,100\">\n  <displayList>\n    <text id=\"n0\" name=\"title\" xy=\"0,0\" size=\"100,20\" text=\"A\"/>\n  </displayList>\n  <transition name=\"old\">\n    <item time=\"0\" type=\"XY\" target=\"n0\" value=\"0,0\"/>\n  </transition>\n</component>\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn replaces_transitions_and_preserves_display_list() {
        let root = temp_project("replace");
        let p = Project::open(&root).unwrap();
        let transitions = serde_json::json!([
            {"name":"show","autoPlay":true,"items":[
                {"time":"0","type":"XY","target":"n0","tween":"true","startValue":"0,0","endValue":"10,20","duration":"12","ease":"Linear"},
                {"time":"12","type":"Visible","target":"n0","value":"false"}
            ]},
            {"name":"hide","fps":30,"items":[]}
        ]);
        p.save_transitions("Test", "Probe.xml", transitions.as_array().unwrap())
            .unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/Probe.xml")).unwrap();
        assert!(text.contains("<text id=\"n0\""));
        assert!(text.contains("<transition name=\"show\" autoPlay=\"true\">"));
        assert!(text.contains("<item time=\"0\" type=\"XY\""));
        assert!(text.contains("<transition name=\"hide\" frameRate=\"30\"/>"));
        let package = p.package("Test").unwrap();
        let saved = p.load_component(package, "Probe.xml").unwrap();
        let json = p.component_json_with_pages(package, &saved, &saved.controller_pages());
        assert_eq!(json["transitions"][1]["fps"], 30);
        assert!(!text.contains("name=\"old\""));
        fgui_xml::parse(&text).unwrap();
    }

    #[test]
    fn can_clear_all_transitions() {
        let root = temp_project("clear");
        let p = Project::open(&root).unwrap();
        p.save_transitions("Test", "Probe.xml", &[]).unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/Probe.xml")).unwrap();
        assert!(!text.contains("<transition"));
        assert!(text.contains("<displayList>"));
        fgui_xml::parse(&text).unwrap();
    }
}

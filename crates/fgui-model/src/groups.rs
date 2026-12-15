//! Groups are display-list siblings. Never reorder members or move unrelated nodes.
use crate::structedit::{build_element, detect_style, insert_element_at, remove_element_from};
use crate::{next_element_id, Component, Error, Result, StructOp};
use fgui_xml::Element;
use std::collections::{BTreeMap, HashSet};
fn invalid(msg: &str) -> Error {
    Error::Invalid(msg.into())
}
fn pair(el: &Element, attr: &str) -> Result<[f64; 2]> {
    let (x, y) = el
        .attr(attr)
        .and_then(|s| s.split_once(','))
        .ok_or_else(|| invalid("组布局需要明确的坐标和尺寸"))?;
    let parse = |s: &str| {
        s.trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.abs() <= 65536.)
            .ok_or_else(|| invalid("组成员坐标或尺寸无效"))
    };
    Ok([parse(x)?, parse(y)?])
}
fn format_pair([x, y]: [f64; 2]) -> String {
    format!("{x},{y}")
}
fn referenced(el: &Element, id: &str) -> bool {
    ["target", "targetId", "hitTest", "mask"]
        .iter()
        .any(|key| el.attr(key).is_some_and(|s| s.split(',').any(|v| v == id)))
        || el.elems().any(|child| referenced(child, id))
}
fn protected(el: &Element) -> bool {
    matches!(el.attr("locked"), Some("true" | "1"))
        || el
            .elems()
            .any(|e| matches!(e.name.as_str(), "gearXY" | "gearSize"))
}
impl Component {
    pub(crate) fn edit_group(&mut self, op: &StructOp) -> Result<Option<String>> {
        let create = op.op == "group";
        let remove = op.op == "ungroup";
        let style = detect_style(self);
        let id = if create {
            next_element_id(self)
        } else {
            op.element.clone()
        };
        if id.is_empty() || (!create && referenced(&self.doc.root, &id)) {
            return Err(invalid("组仍被引用，请先解除关联"));
        }
        let list = self
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
            .ok_or_else(|| invalid("缺少显示列表"))?;
        let nodes = list.elems().collect::<Vec<_>>();
        let mut ids = HashSet::new();
        for el in &nodes {
            if let Some(key) = el.attr("id") {
                if !ids.insert(key) {
                    return Err(invalid("存在重复元素 ID"));
                }
            }
        }
        let group = nodes
            .iter()
            .position(|e| e.attr("id") == Some(&id) && e.name == "group");
        if create {
            if op.members.len() < 2
                || nodes
                    .iter()
                    .any(|e| e.attr("group") == Some(&id) || e.attr("name") == Some(&id))
            {
                return Err(invalid("至少需要两个独立元素，且组 ID 不能冲突"));
            }
        } else {
            let g = nodes[group.ok_or_else(|| invalid("请先选择组"))?];
            if protected(g)
                || g.attr("group").is_some()
                || g.elems().next().is_some()
                || matches!(g.attr("autoSizeDisabled"), Some("true" | "1"))
                || g.attr("mainGridIndex").is_some()
                || matches!(g.attr("visible"), Some("false" | "0"))
            {
                return Err(invalid("锁定、嵌套、固定网格或带关联节点的组不支持此操作"));
            }
        }
        let mut members = vec![];
        for (i, el) in nodes.iter().enumerate() {
            let key = el.attr("id").unwrap_or_default();
            let selected = if create {
                op.members.iter().any(|s| s == key)
            } else {
                el.attr("group") == Some(&id)
            };
            if !selected {
                continue;
            }
            if key.is_empty()
                || el.name == "group"
                || protected(el)
                || (create && el.attr("group").is_some())
            {
                return Err(invalid("请先解除已有分组，锁定或受控元素不能参与"));
            }
            members.push(i);
        }
        if members.is_empty() || (create && members.len() != op.members.len()) {
            return Err(invalid("组成员无效或重复"));
        }
        if remove {
            for el in list.children_mut().filter(|e| e.attr("group") == Some(&id)) {
                el.remove_attr("group");
            }
            remove_element_from(list, group.unwrap());
            return Ok(None);
        }
        let direction = if create {
            "none"
        } else {
            op.kind.as_deref().unwrap_or_default()
        };
        let axis = match direction {
            "none" => None,
            "hz" => Some(0),
            "vt" => Some(1),
            _ => return Err(invalid("组布局方向无效")),
        };
        let gap = op.index.unwrap_or(0);
        if gap > 65536 {
            return Err(invalid("间距需为 0 至 65536 的整数"));
        }
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        let mut cursor = f64::INFINITY;
        let mut boxes = vec![];
        for i in &members {
            let el = nodes[*i];
            let xy = pair(el, "xy")?;
            let size = pair(el, "size")?;
            if size.iter().any(|v| *v <= 0.)
                || matches!(el.attr("anchor"), Some("true" | "1"))
                || el.attr("rotation").is_some_and(|s| s != "0")
                || el.attr("scale").is_some_and(|s| s != "1,1")
                || (!create
                    && matches!(
                        nodes[group.unwrap()].attr("excludeInvisibles"),
                        Some("true" | "1")
                    )
                    && (matches!(el.attr("visible"), Some("false" | "0"))
                        || el.elems().any(|e| e.name.starts_with("gearDisplay"))))
            {
                return Err(invalid("组布局不支持变换、无效尺寸或动态隐藏的成员"));
            }
            if let Some(a) = axis {
                cursor = cursor.min(xy[a]);
            }
            boxes.push((xy, size));
        }
        for (xy, size) in &mut boxes {
            if let Some(a) = axis {
                xy[a] = cursor;
                cursor += size[a] + gap as f64;
            }
            for a in 0..2 {
                min[a] = min[a].min(xy[a]);
                max[a] = max[a].max(xy[a] + size[a]);
                if xy[a].abs() > 65536. || max[a] - min[a] > 65536. {
                    return Err(invalid("组布局超出范围"));
                }
            }
        }
        let size = format_pair([max[0] - min[0], max[1] - min[1]]);
        let origin = format_pair(min);
        let count = nodes.len();
        let mut next = members.iter().zip(boxes).peekable();
        for (i, el) in list.children_mut().enumerate() {
            if next.peek().is_some_and(|(index, _)| **index == i) {
                let (_, (xy, _)) = next.next().unwrap();
                if create {
                    el.set_attr("group", &id);
                } else if axis.is_some() {
                    el.set_attr("xy", &format_pair(xy));
                }
            }
        }
        if create {
            let attrs = BTreeMap::from([
                ("id".into(), id.clone()),
                ("name".into(), id.clone()),
                ("xy".into(), origin),
                ("size".into(), size),
                ("advanced".into(), "true".into()),
            ]);
            let element = build_element("group", &attrs);
            insert_element_at(list, count, element, 1, &style);
        } else {
            let el = list.children_mut().nth(group.unwrap()).unwrap();
            el.set_attr("advanced", "true");
            el.set_attr("xy", &origin);
            el.set_attr("size", &size);
            for key in ["layout", "lineGap", "colGap"] {
                el.remove_attr(key);
            }
            if let Some(a) = axis {
                el.set_attr("layout", direction);
                el.set_attr(if a == 0 { "colGap" } else { "lineGap" }, &gap.to_string());
            }
        }
        Ok(create.then_some(id))
    }
}

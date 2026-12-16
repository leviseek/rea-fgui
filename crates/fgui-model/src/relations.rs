//! Parent and sibling relations for an explicit design-size change.
use crate::{Component, Error, Result, StructOp};
use fgui_xml::{Element, Node};
use std::collections::{HashMap, VecDeque};

fn invalid(msg: &str) -> Error {
    Error::Invalid(msg.to_string())
}
fn pair(raw: Option<&str>) -> Option<[f64; 2]> {
    let (a, b) = raw?.split_once(',')?;
    let number = |s: &str| s.trim().parse::<f64>().ok().filter(|v| v.abs() <= 65536.);
    Some([number(a)?, number(b)?])
}
fn encode(p: [f64; 2]) -> String {
    format!("{},{}", p[0], p[1])
}
#[derive(Clone, Copy, Default)]
struct Rect {
    pos: [f64; 2],
    size: [f64; 2],
}
impl Rect {
    fn read(el: &Element) -> Self {
        Self {
            pos: pair(el.attr("xy")).unwrap_or_default(),
            size: pair(el.attr("size")).unwrap_or_default(),
        }
    }
}
#[derive(Clone, Copy)]
struct Rule {
    axis: usize,
    anchors: Option<(f64, f64)>,
    percent: bool,
}
fn parse(raw: &str) -> Option<Rule> {
    let percent = raw.ends_with('%');
    let side = raw.trim_end_matches('%');
    let (a, b) = side.split_once('-').unwrap_or((side, side));
    if a == b && matches!(a, "width" | "height") {
        return Some(Rule {
            axis: usize::from(a == "height"),
            anchors: None,
            percent,
        });
    }
    let edge = |s: &str| match s {
        "left" => Some((0, 0.)),
        "center" => Some((0, 0.5)),
        "right" => Some((0, 1.)),
        "top" => Some((1, 0.)),
        "middle" => Some((1, 0.5)),
        "bottom" => Some((1, 1.)),
        _ => None,
    };
    let (axis, x) = edge(a)?;
    let (other, y) = edge(b)?;
    (axis == other).then_some(Rule {
        axis,
        anchors: Some((x, y)),
        percent,
    })
}
struct Plan {
    order: Vec<usize>,
    links: Vec<Vec<(usize, String)>>,
}
impl Plan {
    fn build(list: &Element) -> Result<Self> {
        let nodes = list.elems().collect::<Vec<_>>();
        let n = nodes.len();
        let mut ids = HashMap::new();
        for (i, el) in nodes.iter().enumerate() {
            if let Some(id) = el.attr("id").filter(|s| !s.is_empty()) {
                if ids.insert(id, i).is_some() {
                    return Err(invalid("显示列表 ID 重复"));
                }
            }
        }
        let mut links = vec![vec![]; n];
        let mut dependents = vec![vec![]; n];
        let mut count = vec![0usize; n];
        for (i, el) in nodes.iter().enumerate() {
            for rel in el.elems().filter(|r| r.name == "relation") {
                let id = rel.attr("target").unwrap_or_default();
                let target = if id.is_empty() {
                    n
                } else {
                    *ids.get(id).ok_or_else(|| invalid("关系目标不存在"))?
                };
                if target != n {
                    dependents[target].push(i);
                    count[i] += 1;
                }
                links[i].push((target, rel.attr("sidePair").unwrap_or_default().to_owned()));
            }
        }
        let mut ready = (0..n).filter(|i| count[*i] == 0).collect::<VecDeque<_>>();
        let mut order = vec![];
        while let Some(i) = ready.pop_front() {
            order.push(i);
            for &j in &dependents[i] {
                count[j] -= 1;
                if count[j] == 0 {
                    ready.push_back(j);
                }
            }
        }
        if order.len() != n {
            return Err(invalid("关系会形成循环"));
        }
        Ok(Self { order, links })
    }
}
impl Component {
    pub fn resize_layout(&mut self, size: [i32; 2]) -> Result<()> {
        let [w, h] = size;
        if w <= 0 || h <= 0 || w.max(h) > 8192 || i64::from(w) * i64::from(h) > 16_777_216 {
            return Err(invalid("组件尺寸超出画布范围"));
        }
        self.reflow(size.map(f64::from), None)
    }
    /// Resolve sibling geometry after a single direct edit using the same
    /// topological order and anchor equations as a root resize.
    pub fn reflow_child(
        &mut self,
        id: &str,
        position: Option<[f64; 2]>,
        size: Option<[f64; 2]>,
    ) -> Result<()> {
        let root_size = pair(self.doc.root.attr("size")).ok_or_else(|| invalid("组件尺寸无效"))?;
        self.reflow(root_size, Some((id, position, size)))
    }
    fn reflow(
        &mut self,
        size: [f64; 2],
        edited: Option<(&str, Option<[f64; 2]>, Option<[f64; 2]>)>,
    ) -> Result<()> {
        let root = &mut self.doc.root;
        let original = pair(root.attr("size")).ok_or_else(|| invalid("组件尺寸无效"))?;
        if let Some(list) = root.children_mut().find(|e| e.name == "displayList") {
            let plan = Plan::build(list)?;
            let nodes = list.elems().collect::<Vec<_>>();
            let mut before = nodes.iter().map(|e| Rect::read(e)).collect::<Vec<_>>();
            before.push(Rect {
                pos: [0.; 2],
                size: original,
            });
            let mut after = before.clone();
            after[nodes.len()].size = size;
            if let Some((id, position, extent)) = edited {
                let i = nodes
                    .iter()
                    .position(|el| el.attr("id") == Some(id))
                    .ok_or_else(|| invalid("找不到关联目标"))?;
                if let Some(pos) = position {
                    after[i].pos = pos;
                }
                if let Some(extent) = extent {
                    after[i].size = extent;
                }
            }
            for i in plan.order {
                let el = nodes[i];
                let base = before[i];
                let mut next = after[i];
                // Each anchor is a linear equation pos + k * size = edge. Two
                // distinct anchors determine size; a third must agree with both.
                for a in 0..2 {
                    let mut extent: Option<f64> = None;
                    let mut edges: Vec<(f64, f64)> = Vec::new();
                    let affected = plan.links[i].iter().any(|(target, _)| {
                        before[*target].pos[a] != after[*target].pos[a]
                            || before[*target].size[a] != after[*target].size[a]
                    });
                    if !affected {
                        continue;
                    }
                    for (target, pairs) in &plan.links[i] {
                        let old = before[*target];
                        let new = after[*target];
                        for part in pairs.split(',') {
                            let rule = parse(part)
                                .ok_or_else(|| invalid(&format!("暂不支持关系 {part}")))?;
                            if rule.axis != a {
                                continue;
                            }
                            let ratio = if rule.percent {
                                if old.size[a] <= 0. {
                                    return Err(invalid("百分比关系目标缺少有效尺寸"));
                                }
                                new.size[a] / old.size[a]
                            } else {
                                1.
                            };
                            if let Some((own, other)) = rule.anchors {
                                let offset = base.pos[a] + base.size[a] * own
                                    - old.pos[a]
                                    - old.size[a] * other;
                                edges
                                    .push((own, new.pos[a] + new.size[a] * other + offset * ratio));
                            } else {
                                let value = if rule.percent {
                                    base.size[a] * ratio
                                } else {
                                    base.size[a] + new.size[a] - old.size[a]
                                };
                                if extent.is_some_and(|prev| (prev - value).abs() > 1e-6) {
                                    return Err(invalid("同一轴的尺寸关联冲突"));
                                }
                                extent = Some(value);
                            }
                        }
                    }
                    if let Some(&(k, edge)) = edges.first() {
                        if let Some(&(other, to)) = edges.iter().find(|(own, _)| *own != k) {
                            let value = (to - edge) / (other - k);
                            if extent.is_some_and(|prev| (prev - value).abs() > 1e-6) {
                                return Err(invalid("边缘与尺寸关联冲突"));
                            }
                            extent = Some(value);
                        }
                        let size = extent.unwrap_or(base.size[a]);
                        let pos = edge - k * size;
                        if edges
                            .iter()
                            .any(|(own, expected)| (pos + own * size - expected).abs() > 1e-6)
                        {
                            return Err(invalid("同一轴的边缘关联冲突"));
                        }
                        next.pos[a] = (edge - k * extent.map_or(size, f64::round)).round();
                    }
                    if let Some(size) = extent {
                        if pair(el.attr("size")).is_none() {
                            return Err(invalid("宽高跟随要求显式 size"));
                        }
                        next.size[a] = size.round();
                        if !(1.0..=65536.0).contains(&next.size[a]) {
                            return Err(invalid("跟随尺寸超出范围"));
                        }
                    }
                }
                if next.pos.iter().any(|v| v.abs() > 65536.) {
                    return Err(invalid("跟随坐标超出范围"));
                }
                let changed = next.pos != base.pos || next.size != base.size;
                let protected = matches!(el.attr("locked"), Some("true" | "1"))
                    || matches!(el.attr("anchor"), Some("true" | "1"))
                    || el
                        .elems()
                        .any(|e| matches!(e.name.as_str(), "gearXY" | "gearSize"));
                if changed && protected {
                    return Err(invalid("关系涉及锁定、锚点或 Gear 控制元素"));
                }
                after[i] = next;
            }
            for (i, el) in list.children_mut().enumerate() {
                if after[i].pos != before[i].pos {
                    el.set_attr("xy", &encode(after[i].pos));
                }
                if after[i].size != before[i].size {
                    el.set_attr("size", &encode(after[i].size));
                }
            }
        }
        if edited.is_none() {
            root.set_attr("size", &encode(size));
        }
        Ok(())
    }
    pub(crate) fn edit_relation(&mut self, op: &StructOp) -> Result<()> {
        let target = op.name.as_deref().unwrap_or_default();
        let raw = op.kind.as_deref().ok_or_else(|| invalid("缺少关系类型"))?;
        let rule = parse(raw).ok_or_else(|| invalid("关系类型无效"))?;
        let list = self
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
            .ok_or_else(|| invalid("缺少显示列表"))?;
        let el = list
            .children_mut()
            .find(|e| e.attr("id") == Some(op.element.as_str()))
            .ok_or_else(|| invalid("请单选元素"))?;
        if op.element.is_empty() || matches!(el.attr("locked"), Some("true" | "1")) {
            return Err(invalid("锁定或匿名元素不可编辑"));
        }
        let mut found = None;
        for (i, node) in el.children.iter().enumerate() {
            let Node::Elem(rel) = node else {
                continue;
            };
            if rel.name != "relation" {
                continue;
            }
            let same = rel.attr("target").unwrap_or_default() == target;
            if same && found.replace(i).is_some() {
                return Err(invalid("关系目标重复"));
            }
            if op.op == "relation" {
                for part in rel.attr("sidePair").unwrap_or_default().split(',') {
                    if let Some(existing) = parse(part) {
                        if rule.axis == existing.axis
                            && rule.anchors.map(|p| p.0) == existing.anchors.map(|p| p.0)
                            && (!same || rule.anchors != existing.anchors)
                        {
                            return Err(invalid("该轴已有关系，请先移除"));
                        }
                    }
                }
            }
        }
        if let Some(i) = found {
            let Node::Elem(rel) = &mut el.children[i] else {
                unreachable!()
            };
            let mut pairs = rel
                .attr("sidePair")
                .unwrap_or_default()
                .split(',')
                .map(String::from)
                .collect::<Vec<_>>();
            let previous = pairs
                .iter()
                .position(|p| p.trim_end_matches('%') == raw.trim_end_matches('%'));
            if op.op == "unrelate" {
                pairs.remove(previous.ok_or_else(|| invalid("关系不存在"))?);
            } else if let Some(j) = previous {
                if pairs[j] == raw {
                    return Err(invalid("关系未变化"));
                }
                pairs[j] = raw.into();
            } else {
                pairs.push(raw.into());
            }
            if pairs.is_empty() {
                el.children.remove(i);
            } else {
                rel.set_attr("sidePair", &pairs.join(","));
            }
        } else {
            if op.op == "unrelate" {
                return Err(invalid("关系不存在"));
            }
            let mut rel = Element {
                name: "relation".into(),
                attrs: vec![],
                children: vec![],
                self_closing: true,
            };
            rel.set_attr("target", target);
            rel.set_attr("sidePair", raw);
            el.self_closing = false;
            el.children.push(Node::Elem(rel));
        }
        Plan::build(list)?;
        Ok(())
    }
}

//! PSD 组层级 → 嵌套 FGUI 组件。
//!
//! `psd` crate 不暴露 group 的 range 字段，这里通过 `get_group_sub_layers` 的切片
//! 指针求出它在 layers 数组中的区间；同一 PSD 内安全。

use crate::psd::{
    attach_children, attach_relation, button_spec, infer_side_pair, text_relation,
    write_button_component, PsdLayerReport, PsdReport, PsdRequest,
};
use crate::psd_text::text_element_at;
use crate::{register_entry, Error};
use psd::Psd;
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Debug)]
struct GroupNode {
    name: String,
    start: usize,
    end: usize,
    children: Vec<usize>,
    leaves: Vec<usize>,
}

fn safe_stem(raw: &str, index: usize) -> String {
    let mut s = String::new();
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
            s.push(c);
        } else if c.is_whitespace() {
            s.push('_');
        }
    }
    let s = s.trim_matches(['_', '-', '.']).to_string();
    if s.is_empty() {
        format!("group_{index}")
    } else {
        s
    }
}

fn group_component_name(name: &str, index: usize) -> Option<String> {
    let map = [
        ("@Page(", "View"),
        ("@Component(", "Com"),
        ("@Panel(", "Com"),
        ("@Dialog(", "Popup"),
        ("@Item(", "Com"),
        ("@State(", "State"),
    ];
    for (prefix, suffix) in map {
        if let Some(inner) = name.strip_prefix(prefix).and_then(|s| s.strip_suffix(')')) {
            let inner = inner.trim();
            if inner.is_empty() {
                continue;
            }
            let safe = safe_stem(inner, index);
            return Some(format!("{safe}{suffix}"));
        }
    }
    None
}

fn group_tag(name: &str) -> Option<&str> {
    let rest = name.strip_prefix('@')?;
    Some(rest.split_once('(').map(|(tag, _)| tag).unwrap_or(rest))
}

fn same_group_tag(a: &str, b: &str) -> bool {
    match (group_tag(a), group_tag(b)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

fn group_nodes(psd: &Psd, leaf_count: usize) -> Vec<GroupNode> {
    let base = psd.layers().as_ptr();
    let mut nodes = Vec::new();
    for id in psd.group_ids_in_order() {
        let g = &psd.groups()[id];
        let Some(sub) = psd.get_group_sub_layers(id) else {
            continue;
        };
        let start = unsafe { sub.as_ptr().offset_from(base) as usize };
        nodes.push(GroupNode {
            name: g.name().to_string(),
            start,
            end: start + sub.len(),
            children: Vec::new(),
            leaves: Vec::new(),
        });
    }
    // 父组：同范围时取 group_ids_in_order 中**后出现**的组（PSD 图层自底向上，子先父后）；
    // 这样 @State > @Case > @Dialog 与 @List > @Item 的单子组嵌套都能成立。
    // 非相同范围时仍取最小的严格包含组。
    let mut parents = vec![None; nodes.len()];
    for i in 0..nodes.len() {
        let mut same_range: Option<(usize, usize)> = None;
        let mut strict: Option<(usize, usize)> = None;
        for j in 0..nodes.len() {
            if i == j {
                continue;
            }
            let n = &nodes[j];
            let m = &nodes[i];
            if n.start == m.start && n.end == m.end {
                // 同范围链：取最近的后继组当直接父组，再逐层向上。
                // 空组（range 长度 0）可能是同级的空 @Case，不能按顺序互挂。
                if n.end > n.start && j > i && same_range.is_none() {
                    same_range = Some((j, 0));
                }
                continue;
            }
            let contains = if m.start == m.end {
                // 空组落在两段相邻区间的边界上：只认「从该点开始」的后一段，
                // 不认「刚好在该点结束」的前一段。
                n.start <= m.start && m.start < n.end
            } else {
                n.start <= m.start && m.end <= n.end
            };
            if contains {
                // 空组还会同时落在同级非空组的区间内；
                // 同标签（如 @Case 内套 @Case）不是合法父子关系，跳过。
                if m.start == m.end && same_group_tag(&n.name, &m.name) {
                    continue;
                }
                let len = n.end - n.start;
                if strict.map(|(_, l)| len < l).unwrap_or(true) {
                    strict = Some((j, len));
                }
            }
        }
        parents[i] = same_range.or(strict).map(|(j, _)| j);
    }
    for (i, parent) in parents.iter().enumerate() {
        if let Some(p) = parent {
            nodes[*p].children.push(i);
        }
    }
    // 叶子挂最小的包含组；未覆盖的叶子由调用方挂根。
    for idx in 0..leaf_count {
        let mut best: Option<(usize, usize)> = None;
        for (i, n) in nodes.iter().enumerate() {
            if n.start <= idx && idx < n.end {
                let len = n.end - n.start;
                if best.map(|(_, l)| len < l).unwrap_or(true) {
                    best = Some((i, len));
                }
            }
        }
        if let Some((i, _)) = best {
            nodes[i].leaves.push(idx);
        }
    }
    nodes
}

fn union(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

fn node_bbox(
    i: usize,
    nodes: &[GroupNode],
    leaves: &HashMap<usize, [i32; 4]>,
    memo: &mut Vec<Option<[i32; 4]>>,
) -> Option<[i32; 4]> {
    if let Some(v) = memo[i] {
        return Some(v);
    }
    let mut out: Option<[i32; 4]> = None;
    for &l in &nodes[i].leaves {
        if let Some(&r) = leaves.get(&l) {
            out = Some(out.map(|a| union(a, r)).unwrap_or(r));
        }
    }
    for &c in &nodes[i].children {
        if let Some(r) = node_bbox(c, nodes, leaves, memo) {
            out = Some(out.map(|a| union(a, r)).unwrap_or(r));
        }
    }
    memo[i] = out;
    out
}

struct Rendered {
    id: String,
    file: String,
    width: i32,
    height: i32,
}

#[derive(Clone)]
struct TextPlacement {
    text: crate::psd_text::PsdTextReport,
    display: crate::psd_text::PsdTextReport,
    origin: (i32, i32),
    gears: Vec<(String, usize)>,
    rel: String,
    z: usize,
}

type TextMap = HashMap<String, Vec<TextPlacement>>;

fn append_texts(elems: &mut Vec<(usize, String)>, texts: Option<&Vec<TextPlacement>>) {
    let Some(texts) = texts else { return };
    for (i, p) in texts.iter().enumerate() {
        elems.push((
            p.z,
            text_element_at(
                &p.display,
                &format!("t{i}"),
                p.origin.0,
                p.origin.1,
                &p.gears,
                p.text.gear_color.as_ref(),
                &p.rel,
            ),
        ));
    }
}

fn state_name(name: &str) -> Option<String> {
    let inner = name.strip_prefix("@State(")?.strip_suffix(')')?;
    let n = inner.trim();
    if n.is_empty() {
        None
    } else {
        Some(n.to_string())
    }
}

fn case_name(name: &str) -> Option<String> {
    let inner = name.strip_prefix("@Case(")?.strip_suffix(')')?;
    let n = inner.trim();
    if n.is_empty() {
        None
    } else {
        Some(n.to_string())
    }
}

fn collect_leaves(node: usize, nodes: &[GroupNode], out: &mut Vec<usize>) {
    out.extend(nodes[node].leaves.iter().copied());
    for &c in &nodes[node].children {
        collect_leaves(c, nodes, out);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_leaf(
    elems: &mut Vec<(usize, String)>,
    leaf: usize,
    file_prefix: &str,
    leaf_report: &HashMap<usize, &PsdLayerReport>,
    leaves: &HashMap<usize, [i32; 4]>,
    origin: (i32, i32),
    gear: Option<(&str, usize)>,
) {
    let (Some(r), Some(b)) = (leaf_report.get(&leaf), leaves.get(&leaf)) else {
        return;
    };
    let (x0, y0) = origin;
    let file_name = format!("{file_prefix}{}", r.file);
    let base = format!(
        "    <image id=\"n{}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"",
        leaf,
        fgui_xml::escape(r.file.trim_end_matches(".png")),
        r.id,
        fgui_xml::escape(&file_name),
        b[0] - x0,
        b[1] - y0,
        r.width,
        r.height
    );
    let mut elem = format!("{base}>\n");
    let mut has_child = false;
    if let Some((ctrl, page)) = gear {
        elem.push_str(&format!(
            "      <gearDisplay controller=\"{}\" pages=\"{}\"/>\n",
            fgui_xml::escape(ctrl),
            page
        ));
        has_child = true;
    }
    if let Some(color) = &r.gear_color {
        elem.push_str("      ");
        elem.push_str(&color.element());
        elem.push('\n');
        has_child = true;
    }
    if has_child {
        elem.push_str("    </image>");
    } else {
        elem = format!("{base}/>");
    }
    elems.push((leaf, elem));
}

#[allow(clippy::too_many_arguments)]
fn push_component(
    elems: &mut Vec<(usize, String)>,
    z: usize,
    idx: usize,
    child: &Rendered,
    bboxes: &[Option<[i32; 4]>],
    origin: (i32, i32),
    component_prefix: &str,
    gear: Option<(&str, usize)>,
) {
    let Some(cb) = bboxes[idx] else {
        return;
    };
    let (x0, y0) = origin;
    let file_name = format!("{component_prefix}{}", child.file);
    let base = format!(
        "    <component id=\"c{}_{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"",
        idx,
        child.id,
        child.id,
        fgui_xml::escape(&file_name),
        cb[0] - x0,
        cb[1] - y0,
        child.width,
        child.height
    );
    let elem = if let Some((ctrl, page)) = gear {
        format!(
            "{base}>\n      <gearDisplay controller=\"{}\" pages=\"{}\"/>\n    </component>",
            fgui_xml::escape(ctrl),
            page
        )
    } else {
        format!("{base}/>")
    };
    elems.push((z, elem));
}

#[allow(clippy::too_many_arguments)]
fn render_state_group(
    i: usize,
    req: &PsdRequest,
    nodes: &[GroupNode],
    leaves: &HashMap<usize, [i32; 4]>,
    leaf_report: &HashMap<usize, &PsdLayerReport>,
    bboxes: &[Option<[i32; 4]>],
    pkg_dir: &Path,
    pkg_id: &str,
    path: &str,
    cpath: &str,
    root: bool,
    root_name: &str,
    names: &mut HashSet<String>,
    texts: &TextMap,
) -> Result<Option<Rendered>, Error> {
    let ctrl = state_name(&nodes[i].name).unwrap_or_else(|| "state".into());
    let Some(bb) = bboxes[i] else {
        return Ok(None);
    };
    let (x0, y0, x1, y1) = (bb[0], bb[1], bb[2], bb[3]);
    let width = (x1 - x0).max(1);
    let height = (y1 - y0).max(1);
    let mut elems: Vec<(usize, String)> = Vec::new();

    let mut child_order = nodes[i].children.clone();
    // PSD group 顺序是自底向上；@Case 的页序按画面自上而下取。
    // start 相同（空 @Case 与相邻页同起点）时，后记录的组在画面上更靠上。
    child_order.sort_by(|&a, &b| nodes[b].start.cmp(&nodes[a].start).then_with(|| b.cmp(&a)));
    let mut pages = Vec::new();
    let file_prefix = format!("{}{}", req.package, path);
    for &c in &child_order {
        let gear = case_name(&nodes[c].name).map(|page| {
            let page_index = pages.len();
            pages.push(page);
            (ctrl.as_str(), page_index)
        });
        for &l in &nodes[c].leaves {
            push_leaf(
                &mut elems,
                l,
                &file_prefix,
                leaf_report,
                leaves,
                (x0, y0),
                gear,
            );
        }
        for &cc in &nodes[c].children {
            if let Some(child) = render_group(
                cc,
                req,
                nodes,
                leaves,
                leaf_report,
                bboxes,
                pkg_dir,
                pkg_id,
                path,
                cpath,
                false,
                &nodes[i].name,
                names,
                texts,
            )? {
                push_component(
                    &mut elems,
                    nodes[cc].start,
                    cc,
                    &child,
                    bboxes,
                    (x0, y0),
                    &format!("{}{}", req.package, cpath),
                    gear,
                );
            } else {
                let mut ls = Vec::new();
                collect_leaves(cc, nodes, &mut ls);
                for l in ls {
                    push_leaf(
                        &mut elems,
                        l,
                        &file_prefix,
                        leaf_report,
                        leaves,
                        (x0, y0),
                        gear,
                    );
                }
            }
        }
    }
    for &l in &nodes[i].leaves {
        let (Some(r), Some(b)) = (leaf_report.get(&l), leaves.get(&l)) else {
            continue;
        };
        let file_name = format!("{}{}{}", req.package, path, r.file);
        let elem = format!(
            "    <image id=\"n{}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"/>",
            l,
            fgui_xml::escape(r.file.trim_end_matches(".png")),
            r.id,
            fgui_xml::escape(&file_name),
            b[0] - x0,
            b[1] - y0,
            r.width,
            r.height
        );
        elems.push((l, attach_children(elem, "", r.gear_color.as_ref())));
    }
    if pages.is_empty() {
        return Ok(None);
    }
    let name = if root {
        root_name.to_string()
    } else {
        let base =
            group_component_name(&nodes[i].name, i).unwrap_or_else(|| safe_stem(&nodes[i].name, i));
        let mut n = format!("{base}.xml");
        let mut k = 1;
        while names.contains(&n) {
            n = format!("{base}_{k}.xml");
            k += 1;
        }
        n
    };
    append_texts(&mut elems, texts.get(&name));
    // psd.layers() 自顶向下（index 0 = 最上层）；displayList 需要底→顶，故降序。
    elems.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut body = String::new();
    body.push_str(&format!("<component size=\"{width},{height}\">\n"));
    let mut page_attr = Vec::new();
    for (n, p) in pages.iter().enumerate() {
        page_attr.push(format!("{n},{}", fgui_xml::escape(p)));
    }
    body.push_str(&format!(
        "  <controller name=\"{}\" pages=\"{}\" selected=\"0\"/>\n",
        fgui_xml::escape(&ctrl),
        page_attr.join(",")
    ));
    body.push_str("  <displayList>\n");
    for (_, e) in elems {
        body.push_str(&e);
        body.push('\n');
    }
    body.push_str("  </displayList>\n</component>\n");
    names.insert(name.clone());
    let target = pkg_dir.join(cpath.trim_start_matches('/')).join(&name);
    if target.exists() {
        return Err(Error::Conflict(format!("组件已存在：{}", target.display())));
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    fgui_model::write_atomic(&target, body.as_bytes())?;
    let id = register_entry(pkg_dir, "component", &name, cpath, false, &[])?;
    Ok(Some(Rendered {
        id,
        file: name,
        width,
        height,
    }))
}

type ListSpec = (String, Vec<(String, String)>);

fn parse_list(name: &str) -> Result<Option<ListSpec>, Error> {
    let Some(rest) = name.strip_prefix("@List(") else {
        return Ok(None);
    };
    let inner = rest
        .strip_suffix(')')
        .ok_or_else(|| Error::Invalid(format!("@List 缺少右括号：{name}")))?;
    let mut parts = inner.split(',').map(str::trim);
    let list_name = parts.next().unwrap_or_default().to_string();
    if list_name.is_empty() {
        return Err(Error::Invalid(format!("@List 缺少列表名：{name}")));
    }
    let enums: [(&str, &[&str]); 4] = [
        (
            "layout",
            &[
                "single_column",
                "single_row",
                "flow_hz",
                "flow_vt",
                "flow_hz_auto",
                "flow_vt_auto",
                "pagination",
            ],
        ),
        ("overflow", &["visible", "hidden", "scroll"]),
        ("selection", &["single", "multiple", "none"]),
        ("selectionMode", &["single", "multiple", "none"]),
    ];
    let numbers = ["lineGap", "columnGap", "lineCount", "columnCount"];
    let mut attrs = Vec::new();
    for p in parts.filter(|p| !p.is_empty()) {
        let (k, v) = p
            .split_once('=')
            .ok_or_else(|| Error::Invalid(format!("@List 参数需为 key=value：{name}（{p}）")))?;
        let k = k.trim();
        let v = v.trim();
        if k.is_empty() || v.is_empty() {
            return Err(Error::Invalid(format!("@List 参数不能为空：{name}（{p}）")));
        }
        if let Some((_, allowed)) = enums.iter().find(|(key, _)| *key == k) {
            if !allowed.contains(&v) {
                return Err(Error::Invalid(format!(
                    "@List {k} 取值非法：{v}（可选 {}）",
                    allowed.join("/")
                )));
            }
        } else if numbers.contains(&k) {
            let n: i64 = v
                .parse()
                .map_err(|_| Error::Invalid(format!("@List {k} 需为非负整数：{v}")))?;
            if n < 0 {
                return Err(Error::Invalid(format!("@List {k} 需为非负整数：{v}")));
            }
        }
        attrs.push((k.to_string(), v.to_string()));
    }
    Ok(Some((list_name, attrs)))
}

#[allow(clippy::too_many_arguments)]
fn render_list_group(
    i: usize,
    req: &PsdRequest,
    nodes: &[GroupNode],
    leaves: &HashMap<usize, [i32; 4]>,
    leaf_report: &HashMap<usize, &PsdLayerReport>,
    bboxes: &[Option<[i32; 4]>],
    pkg_dir: &Path,
    pkg_id: &str,
    path: &str,
    cpath: &str,
    names: &mut HashSet<String>,
    texts: &TextMap,
) -> Result<Option<Rendered>, Error> {
    let Some((list_name, opts)) = parse_list(&nodes[i].name)? else {
        return Ok(None);
    };
    let Some(bb) = bboxes[i] else {
        return Ok(None);
    };
    let (x0, y0, x1, y1) = (bb[0], bb[1], bb[2], bb[3]);
    let width = (x1 - x0).max(1);
    let height = (y1 - y0).max(1);
    let mut elems: Vec<(usize, String)> = Vec::new();
    // @Item 子组生成模板组件，作为 defaultItem；不出现在 displayList。
    let item = nodes[i]
        .children
        .iter()
        .find(|&&c| nodes[c].name.starts_with("@Item("))
        .copied();
    let item_rendered = if let Some(c) = item {
        render_group(
            c,
            req,
            nodes,
            leaves,
            leaf_report,
            bboxes,
            pkg_dir,
            pkg_id,
            path,
            cpath,
            false,
            &nodes[i].name,
            names,
            texts,
        )?
    } else {
        None
    };
    let item_id = item_rendered.as_ref().map(|r| r.id.clone());
    // 列表背景等直接图层。
    for &l in &nodes[i].leaves {
        let (Some(r), Some(b)) = (leaf_report.get(&l), leaves.get(&l)) else {
            continue;
        };
        let file_name = format!("{}{}{}", req.package, path, r.file);
        let elem = format!(
            "    <image id=\"n{}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"/>",
            l,
            fgui_xml::escape(r.file.trim_end_matches(".png")),
            r.id,
            fgui_xml::escape(&file_name),
            b[0] - x0,
            b[1] - y0,
            r.width,
            r.height
        );
        elems.push((l, attach_children(elem, "", r.gear_color.as_ref())));
    }
    let mut attr = String::new();
    let has_overflow = opts.iter().any(|(k, _)| k == "overflow");
    let has_selection = opts
        .iter()
        .any(|(k, _)| k == "selection" || k == "selectionMode");
    for (k, v) in &opts {
        let key = if k == "selection" {
            "selectionMode"
        } else {
            k.as_str()
        };
        attr.push_str(&format!(" {}=\"{}\"", key, fgui_xml::escape(v)));
    }
    if !has_overflow {
        attr.push_str(" overflow=\"scroll\"");
    }
    if !has_selection {
        attr.push_str(" selectionMode=\"single\"");
    }
    let has_selection_controller = opts.iter().any(|(k, _)| k == "selectionController");
    if !has_selection_controller {
        if let Some(child) = &item_rendered {
            let item_path = pkg_dir
                .join(cpath.trim_start_matches('/'))
                .join(&child.file);
            if let Ok(xml) = std::fs::read_to_string(&item_path) {
                if let Ok(doc) = fgui_xml::parse(&xml) {
                    let controllers: Vec<&str> = doc
                        .root
                        .elems()
                        .filter(|e| e.name == "controller")
                        .filter_map(|e| e.attr("name"))
                        .collect();
                    if controllers.len() == 1 {
                        attr.push_str(&format!(
                            " selectionController=\"{}\"",
                            fgui_xml::escape(controllers[0])
                        ));
                    }
                }
            }
        }
    }
    if let Some(id) = item_id {
        attr.push_str(&format!(" defaultItem=\"ui://{}{}\"", pkg_id, id));
    }
    let list_elem = if let (Some(child), Some(c)) = (&item_rendered, item) {
        let cb = bboxes[c].unwrap_or([x0, y0, x0, y0]);
        let file_name = format!("{}{}{}", req.package, cpath, child.file);
        format!(
            "    <list id=\"list\" name=\"{}\" xy=\"0,0\" size=\"{},{}\"{}>
      <component id=\"preview\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\" />
    </list>",
            fgui_xml::escape(&list_name),
            width,
            height,
            attr,
            fgui_xml::escape(&nodes[c].name),
            child.id,
            fgui_xml::escape(&file_name),
            cb[0] - x0,
            cb[1] - y0,
            child.width,
            child.height
        )
    } else {
        format!(
            "    <list id=\"list\" name=\"{}\" xy=\"0,0\" size=\"{},{}\"{} />",
            fgui_xml::escape(&list_name),
            width,
            height,
            attr
        )
    };
    // list 容器盖在同组背景图层之上；降序时用 0 放在最后。
    elems.push((0, list_elem));
    let base = format!("{}Com", safe_stem(&list_name, i));
    let mut name = format!("{base}.xml");
    let mut k = 1;
    while names.contains(&name) {
        name = format!("{base}_{k}.xml");
        k += 1;
    }
    append_texts(&mut elems, texts.get(&name));
    elems.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut body = String::new();
    body.push_str(&format!(
        "<component size=\"{width},{height}\">\n  <displayList>\n"
    ));
    for (_, e) in elems {
        body.push_str(&e);
        body.push('\n');
    }
    body.push_str("  </displayList>\n</component>\n");
    names.insert(name.clone());
    let target = pkg_dir.join(cpath.trim_start_matches('/')).join(&name);
    if target.exists() {
        return Err(Error::Conflict(format!("组件已存在：{}", target.display())));
    }
    fgui_model::write_atomic(&target, body.as_bytes())?;
    let id = register_entry(pkg_dir, "component", &name, cpath, false, &[])?;
    Ok(Some(Rendered {
        id,
        file: name,
        width,
        height,
    }))
}

#[allow(clippy::too_many_arguments)]
fn render_group(
    i: usize,
    req: &PsdRequest,
    nodes: &[GroupNode],
    leaves: &HashMap<usize, [i32; 4]>,
    leaf_report: &HashMap<usize, &PsdLayerReport>,
    bboxes: &[Option<[i32; 4]>],
    pkg_dir: &Path,
    pkg_id: &str,
    path: &str,
    cpath: &str,
    root: bool,
    root_name: &str,
    names: &mut HashSet<String>,
    texts: &TextMap,
) -> Result<Option<Rendered>, Error> {
    let Some(bb) = bboxes[i] else {
        return Ok(None);
    };
    if !root && parse_list(&nodes[i].name)?.is_some() {
        return render_list_group(
            i,
            req,
            nodes,
            leaves,
            leaf_report,
            bboxes,
            pkg_dir,
            pkg_id,
            path,
            cpath,
            names,
            texts,
        );
    }
    if !root && state_name(&nodes[i].name).is_some() {
        return render_state_group(
            i,
            req,
            nodes,
            leaves,
            leaf_report,
            bboxes,
            pkg_dir,
            pkg_id,
            path,
            cpath,
            root,
            root_name,
            names,
            texts,
        );
    }
    let (x0, y0, x1, y1) = (bb[0], bb[1], bb[2], bb[3]);
    let width = (x1 - x0).max(1);
    let height = (y1 - y0).max(1);
    let mut elems: Vec<(usize, String)> = Vec::new();
    let all_layers: Vec<&PsdLayerReport> = leaf_report.values().copied().collect();
    let button_specs: Vec<crate::psd::ButtonSpec> = all_layers
        .iter()
        .filter_map(|r| button_spec(r, &all_layers))
        .collect();

    for &l in &nodes[i].leaves {
        if let (Some(r), Some(b)) = (leaf_report.get(&l), leaves.get(&l)) {
            if button_specs.iter().any(|s| {
                r.layer == format!("{}_up", s.base)
                    || r.layer == format!("{}_down", s.base)
                    || r.layer == format!("{}_over", s.base)
            }) {
                continue;
            }
            if let Some(spec) = button_spec(r, &all_layers) {
                write_button_component(req, pkg_dir, path, cpath, &spec, None)?;
                let file_name = format!("{}{}{}", req.package, cpath, spec.component);
                let rel = infer_side_pair(b[0] - x0, b[1] - y0, spec.w, spec.h, width, height);
                let elem = format!(
                    "    <component id=\"b{l}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"/>",
                    fgui_xml::escape(&spec.base),
                    spec.id,
                    fgui_xml::escape(&file_name),
                    b[0] - x0,
                    b[1] - y0,
                    spec.w,
                    spec.h
                );
                elems.push((l, attach_relation(elem, &rel)));
                continue;
            }
            let file_name = format!("{}{}{}", req.package, path, r.file);
            let rel = infer_side_pair(b[0] - x0, b[1] - y0, r.width, r.height, width, height);
            let elem = format!(
                "    <image id=\"n{}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"/>",
                l,
                fgui_xml::escape(r.file.trim_end_matches(".png")),
                r.id,
                fgui_xml::escape(&file_name),
                b[0] - x0,
                b[1] - y0,
                r.width,
                r.height
            );
            elems.push((l, attach_children(elem, &rel, r.gear_color.as_ref())));
        }
    }

    for &c in &nodes[i].children {
        if let Some(child) = render_group(
            c,
            req,
            nodes,
            leaves,
            leaf_report,
            bboxes,
            pkg_dir,
            pkg_id,
            path,
            cpath,
            false,
            root_name,
            names,
            texts,
        )? {
            let file_name = format!("{}{}{}", req.package, cpath, child.file);
            let cb = bboxes[c].unwrap();
            let rel = infer_side_pair(
                cb[0] - x0,
                cb[1] - y0,
                child.width,
                child.height,
                width,
                height,
            );
            let elem = format!(
                "    <component id=\"c{}_{}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"/>",
                c,
                child.id,
                fgui_xml::escape(&nodes[c].name),
                child.id,
                fgui_xml::escape(&file_name),
                cb[0] - x0,
                cb[1] - y0,
                child.width,
                child.height
            );
            elems.push((nodes[c].start, attach_relation(elem, &rel)));
        }
    }
    let name = if root {
        let mut n = root_name.to_string();
        if !n.to_ascii_lowercase().ends_with(".xml") {
            n.push_str(".xml");
        }
        n
    } else {
        let base =
            group_component_name(&nodes[i].name, i).unwrap_or_else(|| safe_stem(&nodes[i].name, i));
        let mut n = format!("{base}.xml");
        let mut k = 1;
        while names.contains(&n) {
            n = format!("{base}_{k}.xml");
            k += 1;
        }
        n
    };
    append_texts(&mut elems, texts.get(&name));
    elems.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut body = String::new();
    body.push_str(&format!(
        "<component size=\"{width},{height}\">\n  <displayList>\n"
    ));
    for (_, e) in elems {
        body.push_str(&e);
        body.push('\n');
    }
    body.push_str("  </displayList>\n</component>\n");
    names.insert(name.clone());
    let target = pkg_dir.join(cpath.trim_start_matches('/')).join(&name);
    if target.exists() {
        return Err(Error::Conflict(format!("组件已存在：{}", target.display())));
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    fgui_model::write_atomic(&target, body.as_bytes())?;
    let id = register_entry(pkg_dir, "component", &name, cpath, false, &[])?;
    Ok(Some(Rendered {
        id,
        file: name,
        width,
        height,
    }))
}

fn case_index(state_idx: usize, case: &str, nodes: &[GroupNode]) -> usize {
    let mut cases: Vec<&GroupNode> = nodes[state_idx]
        .children
        .iter()
        .map(|&c| &nodes[c])
        .filter(|n| case_name(&n.name).is_some())
        .collect();
    cases.sort_by_key(|x| std::cmp::Reverse(x.start));
    cases
        .iter()
        .position(|n| case_name(&n.name).as_deref() == Some(case))
        .unwrap_or(0)
}

fn claim_component_name(base: &str, used: &mut HashSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    let stem = base.strip_suffix(".xml").unwrap_or(base);
    let mut k = 1;
    loop {
        let name = format!("{stem}_{k}.xml");
        if used.insert(name.clone()) {
            return name;
        }
        k += 1;
    }
}

/// 预计算每个组会得到的实际组件文件名，规则与 render_* 的后序命名一致。
fn compute_component_names(
    nodes: &[GroupNode],
    bboxes: &[Option<[i32; 4]>],
    root: usize,
    root_name: &str,
) -> HashMap<usize, String> {
    fn visit(
        i: usize,
        root: bool,
        root_name: &str,
        nodes: &[GroupNode],
        bboxes: &[Option<[i32; 4]>],
        used: &mut HashSet<String>,
        map: &mut HashMap<usize, String>,
    ) -> Option<()> {
        bboxes[i]?;
        if !root {
            if let Some((list_name, _)) = parse_list(&nodes[i].name).ok().flatten() {
                if let Some(item) = nodes[i]
                    .children
                    .iter()
                    .find(|&&c| nodes[c].name.starts_with("@Item("))
                    .copied()
                {
                    visit(item, false, root_name, nodes, bboxes, used, map);
                }
                let base = format!("{}Com.xml", safe_stem(&list_name, i));
                let name = claim_component_name(&base, used);
                map.insert(i, name);
                return Some(());
            }
            if state_name(&nodes[i].name).is_some() {
                let mut child_order = nodes[i].children.clone();
                child_order
                    .sort_by(|&a, &b| nodes[b].start.cmp(&nodes[a].start).then_with(|| b.cmp(&a)));
                for &c in &child_order {
                    for &cc in &nodes[c].children {
                        visit(cc, false, root_name, nodes, bboxes, used, map);
                    }
                }
                let has_case = child_order
                    .iter()
                    .any(|&c| case_name(&nodes[c].name).is_some());
                if !has_case {
                    return None;
                }
                let base = group_component_name(&nodes[i].name, i)
                    .unwrap_or_else(|| safe_stem(&nodes[i].name, i));
                let name = claim_component_name(&format!("{base}.xml"), used);
                map.insert(i, name);
                return Some(());
            }
        }
        for &c in &nodes[i].children {
            visit(c, false, root_name, nodes, bboxes, used, map);
        }
        let base = if root {
            root_name.to_string()
        } else {
            let base = group_component_name(&nodes[i].name, i)
                .unwrap_or_else(|| safe_stem(&nodes[i].name, i));
            format!("{base}.xml")
        };
        let name = claim_component_name(&base, used);
        map.insert(i, name);
        Some(())
    }

    let mut used = HashSet::new();
    let mut map = HashMap::new();
    visit(root, true, root_name, nodes, bboxes, &mut used, &mut map);
    map
}

/// 同名组可能出现在不同位置；优先选包含文本坐标的最小 bbox。
fn node_for_text(
    seg: &str,
    t: &crate::psd_text::PsdTextReport,
    nodes: &[GroupNode],
    bboxes: &[Option<[i32; 4]>],
) -> Option<usize> {
    let candidates: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.name == seg)
        .map(|(i, _)| i)
        .collect();
    let mut best: Option<(usize, i64)> = None;
    for &i in &candidates {
        let Some(b) = bboxes[i] else { continue };
        if t.x >= b[0] && t.x <= b[2] && t.y >= b[1] && t.y <= b[3] {
            let area = (b[2] - b[0]) as i64 * (b[3] - b[1]) as i64;
            if best.map(|(_, a)| area < a).unwrap_or(true) {
                best = Some((i, area));
            }
        }
    }
    best.map(|(i, _)| i).or_else(|| candidates.first().copied())
}

type TextTarget = (String, (i32, i32), Vec<(String, usize)>, String);

fn text_target(
    t: &crate::psd_text::PsdTextReport,
    nodes: &[GroupNode],
    bboxes: &[Option<[i32; 4]>],
    names: &HashMap<usize, String>,
    root_name: &str,
    root_width: i32,
    root_height: i32,
) -> TextTarget {
    let root_fallback = || {
        (
            root_name.to_string(),
            (0, 0),
            Vec::new(),
            text_relation(t, 0, 0, root_width, root_height),
        )
    };
    let mut target = root_name.to_string();
    let mut origin = (0, 0);
    let mut size = (root_width, root_height);
    let mut gears: Vec<(String, usize)> = Vec::new();
    let mut states: Vec<(String, usize)> = Vec::new();
    for seg in &t.group_path {
        let Some(pi) = node_for_text(seg, t, nodes, bboxes) else {
            continue;
        };
        if seg.starts_with("@Case(") {
            if let Some((ctrl, state_idx)) = states.last() {
                let page = case_index(*state_idx, &case_name(seg).unwrap_or_default(), nodes);
                gears.push((ctrl.clone(), page));
            }
            continue;
        }
        if seg.starts_with("@State(") {
            let Some(name) = names.get(&pi) else {
                return root_fallback();
            };
            target = name.clone();
            if let Some(bb) = bboxes[pi] {
                origin = (bb[0], bb[1]);
                size = ((bb[2] - bb[0]).max(1), (bb[3] - bb[1]).max(1));
            }
            states.push((state_name(seg).unwrap_or_else(|| "state".into()), pi));
            continue;
        }
        // 进入子组件边界（含 @Page）后，外层 state 的 gear 挂在该组件引用上。
        let Some(name) = names.get(&pi) else {
            return root_fallback();
        };
        gears.clear();
        states.clear();
        target = name.clone();
        if let Some(bb) = bboxes[pi] {
            origin = (bb[0], bb[1]);
            size = ((bb[2] - bb[0]).max(1), (bb[3] - bb[1]).max(1));
        }
    }
    let rel = text_relation(t, origin.0, origin.1, size.0, size.1);
    (target, origin, gears, rel)
}

pub fn write_nested_component(
    req: &PsdRequest,
    psd: &Psd,
    report: &PsdReport,
    width: i32,
    height: i32,
    component: &str,
) -> Result<(), Error> {
    let mut nodes = group_nodes(psd, psd.layers().len());
    let mut leaves: HashMap<usize, [i32; 4]> = HashMap::new();
    let mut report_by_index: HashMap<usize, &PsdLayerReport> = HashMap::new();
    for l in &report.layer_details {
        leaves.insert(l.index, [l.x, l.y, l.x + l.width, l.y + l.height]);
        report_by_index.insert(l.index, l);
    }
    let group_count = nodes.len();
    nodes.push(GroupNode {
        name: "__root".into(),
        start: 0,
        end: psd.layers().len(),
        children: Vec::new(),
        leaves: Vec::new(),
    });
    let root = nodes.len() - 1;
    // 没有父组的组挂根；没有组覆盖的叶子也挂根。
    // 父组关系已含「同范围 → 后出现当父」的链，不能再用严格包含重算。
    let mut root_children = Vec::new();
    for i in 0..group_count {
        let has_parent = nodes[..group_count].iter().any(|p| p.children.contains(&i));
        if !has_parent {
            root_children.push(i);
        }
    }
    nodes[root].children = root_children;
    for idx in 0..psd.layers().len() {
        if leaves.contains_key(&idx) && !nodes.iter().any(|n| n.leaves.contains(&idx)) {
            nodes[root].leaves.push(idx);
        }
    }
    let mut memo = vec![None; nodes.len()];
    let mut bboxes: Vec<Option<[i32; 4]>> = (0..nodes.len())
        .map(|i| node_bbox(i, &nodes, &leaves, &mut memo))
        .collect();
    bboxes[root] = Some([0, 0, width.max(1), height.max(1)]);
    let pkg_dir = req.project.join("assets").join(&req.package);
    let pkg_id = std::fs::read_to_string(pkg_dir.join("package.xml"))
        .ok()
        .and_then(|t| fgui_xml::parse(&t).ok())
        .and_then(|d| d.root.attr("id").map(str::to_string))
        .unwrap_or_default();
    let path = crate::normalize_path(&req.path)?;
    let cpath = crate::normalize_path(&req.component_path)?;
    // 先把 @List 参数全部校验一遍，避免写盘到一半才发现。
    for n in &nodes {
        if n.name.starts_with("@List(") {
            let _ = parse_list(&n.name)?;
        }
    }
    let mut names = HashSet::new();
    let mut root_name = component.to_string();
    if !root_name.to_ascii_lowercase().ends_with(".xml") {
        root_name.push_str(".xml");
    }
    let component_names = compute_component_names(&nodes, &bboxes, root, &root_name);
    let root_name = component_names.get(&root).cloned().unwrap_or(root_name);

    // 按钮标题先定位并从普通文本中剔除；按钮组件内部始终把标题画在图片之上。
    let all_layers: Vec<&PsdLayerReport> = report.layer_details.iter().collect();
    let mut title_texts: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for l in &report.layer_details {
        let Some(spec) = button_spec(l, &all_layers) else {
            continue;
        };
        if !seen.insert(spec.id.clone()) {
            continue;
        }
        let title = report.texts.iter().enumerate().find(|(i, t)| {
            !title_texts.contains(i)
                && t.x >= spec.x
                && t.y >= spec.y
                && t.x <= spec.x + spec.w
                && t.y <= spec.y + spec.h
        });
        if let Some((i, _)) = title {
            title_texts.insert(i);
        }
    }

    // 文本按 PSD 图层 index 与图片/子组件混排；退化 bbox 的点文本同样保留。
    let mut texts_by_component: TextMap = HashMap::new();
    for (ti, t) in report.texts.iter().enumerate() {
        if title_texts.contains(&ti) {
            continue;
        }
        let (target, origin, gears, rel) = text_target(
            t,
            &nodes,
            &bboxes,
            &component_names,
            &root_name,
            width,
            height,
        );
        texts_by_component
            .entry(target)
            .or_default()
            .push(TextPlacement {
                text: t.clone(),
                display: crate::psd::pad_text(t, req.text_padding),
                origin,
                gears,
                rel,
                z: t.index.unwrap_or(0),
            });
    }

    render_group(
        root,
        req,
        &nodes,
        &leaves,
        &report_by_index,
        &bboxes,
        &pkg_dir,
        &pkg_id,
        &path,
        &cpath,
        true,
        component,
        &mut names,
        &texts_by_component,
    )?;

    if !report.texts.is_empty() {
        // 把已定位的标题文本搬进对应 Button 组件（每段文本只用一次）。
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut used_titles: std::collections::HashSet<usize> = std::collections::HashSet::new();
        for l in &report.layer_details {
            let Some(spec) = button_spec(l, &all_layers) else {
                continue;
            };
            if !seen.insert(spec.id.clone()) {
                continue;
            }
            let title = report.texts.iter().enumerate().find(|(i, t)| {
                title_texts.contains(i)
                    && !used_titles.contains(i)
                    && t.x >= spec.x
                    && t.y >= spec.y
                    && t.x <= spec.x + spec.w
                    && t.y <= spec.y + spec.h
            });
            let Some((ti, t)) = title else {
                continue;
            };
            used_titles.insert(ti);
            let target = pkg_dir.join(cpath.trim_start_matches('/')).join(&spec.file);
            if let Ok(mut button) = std::fs::read_to_string(&target) {
                if let Some(pos) = button.rfind("  </displayList>") {
                    let rel = text_relation(t, spec.x, spec.y, spec.w, spec.h);
                    let display = crate::psd::pad_text(t, req.text_padding);
                    let mut add = text_element_at(
                        &display,
                        "title",
                        spec.x,
                        spec.y,
                        &[],
                        t.gear_color.as_ref(),
                        &rel,
                    );
                    add.push('\n');
                    button.insert_str(pos, &add);
                    let _ = fgui_model::write_atomic(&target, button.as_bytes());
                }
            }
        }

        // 目标组件因空组/命名冲突未生成时，回退到根组件（保持旧行为）。
        let mut fallback = String::new();
        let mut fallback_id = 0;
        for (target, items) in &texts_by_component {
            if target == &root_name {
                continue;
            }
            let path = pkg_dir.join(cpath.trim_start_matches('/')).join(target);
            if path.is_file() {
                continue;
            }
            for p in items {
                let rel = text_relation(&p.text, 0, 0, width, height);
                fallback.push_str(&text_element_at(
                    &p.display,
                    &format!("f{fallback_id}"),
                    0,
                    0,
                    &[],
                    p.text.gear_color.as_ref(),
                    &rel,
                ));
                fallback.push('\n');
                fallback_id += 1;
            }
        }
        if !fallback.is_empty() {
            let target = pkg_dir.join(cpath.trim_start_matches('/')).join(&root_name);
            let mut text = std::fs::read_to_string(&target)?;
            if let Some(pos) = text.rfind("  </displayList>") {
                text.insert_str(pos, &fallback);
                fgui_model::write_atomic(&target, text.as_bytes())?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_options_are_validated() {
        let err = parse_list("@List(Items, lineGap)").unwrap_err().to_string();
        assert!(err.contains("key=value"), "{err}");

        let err = parse_list("@List(Items, layout=nope)")
            .unwrap_err()
            .to_string();
        assert!(err.contains("取值非法"), "{err}");

        let err = parse_list("@List(Items, lineGap=-1)")
            .unwrap_err()
            .to_string();
        assert!(err.contains("非负整数"), "{err}");

        let err = parse_list("@List(Items, columnGap=)")
            .unwrap_err()
            .to_string();
        assert!(err.contains("不能为空"), "{err}");

        let (name, opts) = parse_list("@List(Items, layout=flow_hz, lineGap=8, custom=x)")
            .unwrap()
            .unwrap();
        assert_eq!(name, "Items");
        assert!(opts.contains(&("layout".into(), "flow_hz".into())));
        assert!(opts.contains(&("lineGap".into(), "8".into())));
        // 未知属性保留，方便扩展 FGUI 原生属性。
        assert!(opts.contains(&("custom".into(), "x".into())));

        assert!(parse_list("@Panel(NotList)").unwrap().is_none());
    }
}

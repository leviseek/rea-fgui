//! Local transition edits for the native timeline; untouched items retain their original XML.
use crate::structedit::{build_element, detect_style, insert_element_at, remove_element_from};
use crate::{Component, Error, Result, StructOp};
use fgui_xml::Element;
use std::collections::BTreeMap;
fn bad(s: &str) -> Error {
    Error::Invalid(s.into())
}
fn referenced(el: &Element, name: &str) -> bool {
    el.attr("transitionName") == Some(name)
        || el.attr("transition") == Some(name)
        || (el.attr("type") == Some("Transition")
            && el.attr("value").and_then(|s| s.split(',').next()) == Some(name))
        || el.elems().any(|child| referenced(child, name))
}
fn valid(kind: &str, s: &str) -> bool {
    let num = |v: &str| {
        v.trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && n.abs() <= 65536.)
    };
    match kind {
        "Visible" => matches!(s, "true" | "false" | "0" | "1"),
        "Alpha" => num(s).is_some_and(|v| (0.0..=1.0).contains(&v)),
        "Rotation" => num(s).is_some(),
        "Color" => s
            .strip_prefix('#')
            .is_some_and(|v| matches!(v.len(), 6 | 8) && v.bytes().all(|c| c.is_ascii_hexdigit())),
        "XY" | "Size" | "Scale" | "Pivot" => s.split_once(',').is_some_and(|(a, b)| {
            [a, b]
                .iter()
                .all(|v| *v == "-" || num(v).is_some_and(|n| kind != "Size" || n > 0.))
        }),
        _ => false,
    }
}
/// Bake positions at integer frames. Both the XML publisher and the native
/// preview understand these linear spans without private path metadata.
fn bezier_segments(clip: &Element, item: &Element, raw: &str) -> Result<Vec<Element>> {
    if item.attr("type") != Some("XY")
        || item.attr("tween") != Some("true")
        || item.elems().next().is_some()
        || item.attrs.iter().any(|a| {
            !matches!(
                a.name.as_str(),
                "type"
                    | "time"
                    | "target"
                    | "duration"
                    | "startValue"
                    | "endValue"
                    | "tween"
                    | "ease"
            )
        })
    {
        return Err(bad("仅可转换无循环、无标签的普通 XY 补间"));
    }
    let parse = |key: &str| {
        item.attr(key)
            .unwrap_or("0")
            .parse::<u32>()
            .map_err(|_| bad("无效帧号"))
    };
    let start = parse("time")?;
    let length = parse("duration")?;
    if !(2..=240).contains(&length) || start > 1_000_000 - length {
        return Err(bad("曲线路径须为 2–240 帧，且帧号不越界"));
    }
    let pair = |value: &str| -> Result<[f64; 2]> {
        let (x, y) = value
            .split_once(',')
            .ok_or_else(|| bad("请输入 x,y 坐标"))?;
        let number = |v: &str| {
            v.trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.abs() <= 65536.)
                .ok_or_else(|| bad("坐标须为有效数字且不超过 65536"))
        };
        Ok([number(x)?, number(y)?])
    };
    let a = pair(item.attr("startValue").unwrap_or(""))?;
    let b = pair(item.attr("endValue").unwrap_or(""))?;
    let (c1, c2) = raw
        .split_once(';')
        .ok_or_else(|| bad("请输入两个控制点 x1,y1;x2,y2"))?;
    let (c1, c2) = (pair(c1)?, pair(c2)?);
    for e in clip.elems().filter(|e| {
        e.name == "item"
            && e.attr("type") == Some("XY")
            && e.attr("target") == item.attr("target")
            && !std::ptr::eq(*e, item)
    }) {
        let t = e
            .attr("time")
            .unwrap_or("0")
            .parse::<u32>()
            .map_err(|_| bad("其他关键帧时间无效"))?;
        let duration = e
            .attr("duration")
            .unwrap_or("0")
            .parse::<u32>()
            .map_err(|_| bad("其他关键帧时长无效"))?;
        if t < start + length
            && (t >= start
                || t.saturating_add(duration) > start
                || e.attr("repeat").is_some_and(|v| v != "0"))
        {
            return Err(bad("该时段与其他位置关键帧重叠"));
        }
    }
    let sample = |i: u32| {
        let t = f64::from(i) / f64::from(length);
        let u = 1. - t;
        let coord = |j: usize| {
            u * u * u * a[j] + 3. * u * u * t * c1[j] + 3. * u * t * t * c2[j] + t * t * t * b[j]
        };
        format!("{},{}", coord(0), coord(1))
    };
    let mut result = Vec::new();
    for i in 0..length {
        let mut part = item.clone();
        part.set_attr("time", &(start + i).to_string());
        part.set_attr("duration", "1");
        part.set_attr("ease", "Linear");
        part.set_attr("startValue", &sample(i));
        part.set_attr("endValue", &sample(i + 1));
        result.push(part);
    }
    Ok(result)
}
fn checked_item(
    root: &Element,
    mut item: Element,
    attrs: &BTreeMap<String, String>,
) -> Result<Element> {
    for (key, value) in attrs {
        if item.attr("path").is_some() && key == "duration" && value == "0" {
            return Err(bad("路径补间至少需要一帧"));
        }
        if item.attr("path").is_some()
            && matches!(key.as_str(), "startValue" | "endValue")
            && item.attr(key) != Some(value.as_str())
        {
            return Err(bad("请先解除路径再调整起止位置"));
        }
        if !matches!(
            key.as_str(),
            "time"
                | "duration"
                | "type"
                | "target"
                | "startValue"
                | "endValue"
                | "value"
                | "ease"
                | "repeat"
                | "yoyo"
                | "label"
                | "endLabel"
        ) || value.chars().any(char::is_control)
        {
            return Err(bad("无效关键帧属性"));
        }
        match key.as_str() {
            "repeat" => {
                if !value
                    .parse::<i32>()
                    .is_ok_and(|v| (-1..=1_000_000).contains(&v))
                {
                    return Err(bad("重复次数须为 -1（循环）或 0 至 1000000"));
                }
                if value == "0" {
                    item.remove_attr(key);
                    continue;
                }
            }
            "yoyo" => {
                if !matches!(value.as_str(), "true" | "false") {
                    return Err(bad("往返请输入 true 或 false"));
                }
                if value == "false" {
                    item.remove_attr(key);
                    continue;
                }
            }
            "label" | "endLabel" => {
                if value.trim().is_empty() {
                    item.remove_attr(key);
                    continue;
                }
                if value.trim() != value || value.len() > 255 {
                    return Err(bad("标签不能带首尾空格或超过 255 字节"));
                }
            }
            _ => {}
        }
        item.set_attr(key, value);
    }
    let kind = item.attr("type").ok_or_else(|| bad("请选择动效类型"))?;
    if attrs
        .keys()
        .any(|k| matches!(k.as_str(), "repeat" | "yoyo" | "endLabel"))
        && (matches!(kind, "Sound" | "Transition" | "Visible")
            || item
                .attr("duration")
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(0)
                == 0)
    {
        return Err(bad("仅补间支持重复、往返及结束标签"));
    }
    if kind == "Sound" {
        let raw = item
            .attr("value")
            .or_else(|| item.attr("startValue"))
            .ok_or_else(|| bad("请选择音效资源"))?;
        let (url, volume) = raw.split_once(',').unwrap_or((raw, "100"));
        if !url.starts_with("ui://")
            || url.len() <= 5
            || !volume
                .parse::<f32>()
                .is_ok_and(|n| (0.0..=100.).contains(&n))
            || !item
                .attr("time")
                .unwrap_or("0")
                .parse::<u32>()
                .is_ok_and(|n| n <= 1_000_000)
            || item.attr("tween") == Some("true")
            || item.attr("endValue").is_some()
            || item.attr("duration").is_some_and(|s| s != "0")
        {
            return Err(bad("音效需要有效资源、0 至 100 的音量和整数触发帧"));
        }
        let encoded = raw.to_owned();
        item.remove_attr("startValue");
        item.set_attr("value", &encoded);
        return Ok(item);
    }
    let id = item
        .attr("target")
        .filter(|id| !id.is_empty())
        .ok_or_else(|| bad("请选择目标元素"))?;
    let mut targets = root
        .elems()
        .filter(|e| e.name == "displayList")
        .flat_map(Element::elems)
        .filter(|e| e.attr("id") == Some(id));
    let target = targets.next().ok_or_else(|| bad("目标元素不存在"))?;
    if targets.next().is_some()
        || target.name == "group"
        || matches!(target.attr("locked"), Some("true" | "1"))
    {
        return Err(bad("目标重复、已锁定或是组"));
    }
    if kind == "Color"
        && !matches!(
            target.name.as_str(),
            "text" | "richtext" | "loader" | "image" | "graph"
        )
    {
        return Err(bad("该元素不支持颜色动效"));
    }
    let frame = |key: &str| {
        item.attr(key)
            .unwrap_or("0")
            .parse::<u32>()
            .ok()
            .filter(|v| *v <= 1_000_000)
            .ok_or_else(|| bad("帧数必须是 0 至 1000000 的整数"))
    };
    frame("time")?;
    let duration = frame("duration")?;
    if kind == "Transition" {
        let value = item
            .attr("value")
            .or_else(|| item.attr("startValue"))
            .ok_or_else(|| bad("请选择子动效"))?;
        let (name, count) = value.split_once(',').unwrap_or((value, "1"));
        if target.name != "component"
            || target.attr("src").is_none()
            || duration != 0
            || item.attr("tween") == Some("true")
            || item.attr("endValue").is_some()
            || name.trim().is_empty()
            || !count
                .parse::<i32>()
                .is_ok_and(|n| (-1..=1_000_000).contains(&n))
        {
            return Err(bad(
                "请选择子组件动效；次数为 1 至 1000000，-1 循环，0 停止",
            ));
        }
        if item.attr("value").is_none() || attrs.contains_key("value") {
            let encoded = value.to_owned();
            item.remove_attr("startValue");
            item.set_attr("value", &encoded);
        }
        return Ok(item);
    }

    if duration > 0 {
        if kind == "Visible"
            || item.attr("value").is_some()
            || !["startValue", "endValue"]
                .iter()
                .all(|key| item.attr(key).is_some_and(|s| valid(kind, s)))
        {
            return Err(bad("请检查起止值，显隐仅支持瞬时帧"));
        }
        if !matches!(
            item.attr("ease")
                .unwrap_or("QuadOut")
                .to_ascii_lowercase()
                .replace(['.', '_'], "")
                .as_str(),
            "linear"
                | "quadin"
                | "quadout"
                | "quadinout"
                | "sinein"
                | "sineout"
                | "sineinout"
                | "cubicin"
                | "cubicout"
                | "cubicinout"
                | "quartin"
                | "quartout"
                | "quartinout"
                | "quintin"
                | "quintout"
                | "quintinout"
        ) {
            return Err(bad("请选择支持的缓动曲线"));
        }
        item.set_attr("tween", "true");
    } else if item.attr("tween") == Some("true")
        || item.attr("endValue").is_some()
        || !item.attr("value").is_some_and(|s| valid(kind, s))
    {
        return Err(bad("请检查数值，补间的持续帧数至少为 1"));
    }
    Ok(item)
}

// A shared endpoint is one logical key. Validate both halves before modifying the tree.
fn splice(
    root: &mut Element,
    pos: usize,
    op: &StructOp,
    style: &crate::structedit::Style,
) -> Result<()> {
    let clip = root.elems().nth(pos).ok_or_else(|| bad("动效不存在"))?;
    let fields = op.attrs.as_ref().ok_or_else(|| bad("缺少录制值"))?;
    let value = fields.get("value").ok_or_else(|| bad("缺少录制值"))?;
    let at = fields
        .get("frame")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|f| *f <= 1_000_000)
        .ok_or_else(|| bad("无效录制帧"))?;
    let (left_slot, left) = clip
        .elems()
        .enumerate()
        .filter(|(_, e)| e.name == "item")
        .nth(op.index.ok_or_else(|| bad("缺少轨道索引"))?)
        .ok_or_else(|| bad("关键帧不存在"))?;
    let timing = |e: &Element| -> Result<(u32, u32)> {
        if e.attr("tween") != Some("true")
            || e.attr("repeat").is_some_and(|n| n != "0")
            || e.attr("yoyo") == Some("true")
            || e.attr("path").is_some()
            || e.elems().next().is_some()
        {
            return Err(bad("不能拆分循环、路径或复合补间"));
        }
        let parse = |key: &str| {
            e.attr(key)
                .unwrap_or("0")
                .parse::<u32>()
                .ok()
                .filter(|n| *n <= 1_000_000)
                .ok_or_else(|| bad("补间时间无效"))
        };
        let start = parse("time")?;
        let len = parse("duration")?;
        if len == 0 {
            return Err(bad("补间时长无效"));
        }
        Ok((start, start + len))
    };
    let (start, end) = timing(left)?;
    if at <= start || at > end {
        return Err(bad("录制帧不在补间内"));
    }
    let mut a = left.clone();
    let mut b;
    let right_slot;
    if at == end {
        let mut next = clip.elems().enumerate().filter(|(_, e)| {
            e.name == "item"
                && e.attr("target") == left.attr("target")
                && e.attr("type") == left.attr("type")
                && e.attr("time").and_then(|s| s.parse().ok()) == Some(at)
        });
        let (slot, right) = next.next().ok_or_else(|| bad("缺少相邻补间"))?;
        timing(right)?;
        if next.next().is_some() || left.attr("endValue") != right.attr("startValue") {
            return Err(bad("端点存在跳变或歧义，请使用表单编辑"));
        }
        b = right.clone();
        right_slot = Some(slot);
    } else {
        b = left.clone();
        right_slot = None;
        a.set_attr("duration", &(at - start).to_string());
        b.set_attr("time", &at.to_string());
        b.set_attr("duration", &(end - at).to_string());
        a.remove_attr("label2");
        a.remove_attr("endLabel");
        b.remove_attr("label");
    }
    let a = checked_item(
        root,
        a,
        &BTreeMap::from([("endValue".into(), value.clone())]),
    )?;
    let b = checked_item(
        root,
        b,
        &BTreeMap::from([("startValue".into(), value.clone())]),
    )?;
    let clip = root.children_mut().nth(pos).unwrap();
    *clip.children_mut().nth(left_slot).unwrap() = a;
    if let Some(slot) = right_slot {
        *clip.children_mut().nth(slot).unwrap() = b;
    } else {
        insert_element_at(clip, left_slot + 1, b, 1, style);
    }
    Ok(())
}
impl Component {
    pub fn edit_motion(&mut self, op: &StructOp) -> Result<()> {
        let action = op.kind.as_deref().unwrap_or_default();
        let name = op.name.as_deref().unwrap_or_default().trim();
        let current = op.element.as_str();
        let style = detect_style(self);
        let root = &mut self.doc.root;
        if matches!(action, "create" | "rename")
            && (name.is_empty()
                || name.chars().any(|c| c.is_control() || c == ',')
                || root
                    .elems()
                    .any(|e| e.name == "transition" && e.attr("name") == Some(name)))
        {
            return Err(bad("请输入非空且不重复的动效名，不能含逗号"));
        }
        if action == "create" {
            let n = root.elems().count();
            let clip = build_element(
                "transition",
                &BTreeMap::from([("name".into(), name.into())]),
            );
            insert_element_at(root, n, clip, 0, &style);
            return Ok(());
        }
        let mut matches = root
            .elems()
            .enumerate()
            .filter(|(_, e)| e.name == "transition" && e.attr("name") == Some(current));
        let (pos, clip) = matches.next().ok_or_else(|| bad("动效不存在"))?;
        if matches.next().is_some() {
            return Err(bad("动效名称重复"));
        }
        drop(matches);
        if matches!(action, "rename" | "delete") && referenced(root, current) {
            return Err(bad("动效仍被引用，无法重命名或删除"));
        }
        if matches!(action, "delete" | "remove") && name != "删除" {
            return Err(bad("请输入“删除”确认"));
        }
        if matches!(action, "path" | "clear_path" | "segments") {
            let (slot, item) = clip
                .elems()
                .enumerate()
                .filter(|(_, e)| e.name == "item")
                .nth(op.index.ok_or_else(|| bad("缺少帧索引"))?)
                .ok_or_else(|| bad("找不到关键帧"))?;
            if item.attr("type") != Some("XY")
                || item.attr("tween") != Some("true")
                || item.elems().next().is_some()
            {
                return Err(bad("请使用 XY 补间"));
            }
            let mut next = checked_item(root, item.clone(), &BTreeMap::new())?;
            if action == "clear_path" {
                if name != "解除" || item.attr("path").is_none() {
                    return Err(bad("请输入解除确认移除路径"));
                }
                next.remove_attr("path");
            } else {
                let start = item.attr("startValue").unwrap_or("");
                let end = item.attr("endValue").unwrap_or("");
                let value = if action == "segments" {
                    if let Some(raw) = item.attr("path") {
                        crate::motion_path::Segments::open(raw)
                            .map_err(Error::Invalid)?
                            .check_ends(start, end)
                            .map_err(Error::Invalid)?;
                    }
                    let curve = crate::motion_path::Segments::open(name).map_err(Error::Invalid)?;
                    curve.check_ends(start, end).map_err(Error::Invalid)?;
                    name.to_string()
                } else {
                    crate::motion_path::edit_controls(start, end, item.attr("path"), name)
                        .map_err(Error::Invalid)?
                };
                next.set_attr("path", &value);
            }
            *root
                .children_mut()
                .nth(pos)
                .unwrap()
                .children_mut()
                .nth(slot)
                .unwrap() = next;
            return Ok(());
        }
        if action == "bezier" {
            let (slot, item) = clip
                .elems()
                .enumerate()
                .filter(|(_, e)| e.name == "item")
                .nth(op.index.ok_or_else(|| bad("缺少补间索引"))?)
                .ok_or_else(|| bad("补间不存在"))?;
            // Validate the target and editability before replacing the original span.
            checked_item(root, item.clone(), &BTreeMap::new())?;
            let parts = bezier_segments(clip, item, name)?;
            let clip = root.children_mut().nth(pos).unwrap();
            *clip.children_mut().nth(slot).unwrap() = parts[0].clone();
            for (offset, segment) in parts.into_iter().enumerate().skip(1) {
                insert_element_at(clip, slot + offset, segment, 1, &style);
            }
            return Ok(());
        }
        if action == "splice" {
            return splice(root, pos, op, &style);
        }
        let index = op.index.unwrap_or(0);
        let item = clip
            .elems()
            .enumerate()
            .filter(|(_, e)| e.name == "item")
            .nth(index);
        let replacement =
            if matches!(action, "add" | "update") {
                let attrs = op.attrs.as_ref().ok_or_else(|| bad("缺少关键帧属性"))?;
                let node = if action == "add" {
                    build_element("item", &BTreeMap::new())
                } else {
                    let old = item.ok_or_else(|| bad("关键帧不存在"))?.1;
                    if attrs.contains_key("type") || attrs.contains_key("target") {
                        return Err(bad("不能更改原轨道类型和目标"));
                    }
                    old.clone()
                };
                let next = checked_item(root, node, attrs)?;
                if attrs.contains_key("label") || attrs.contains_key("endLabel") {
                    for k in ["label", "endLabel"] {
                        let Some(label) = next.attr(k).filter(|v| !v.is_empty()) else {
                            continue;
                        };
                        if next.attr("label") == next.attr("endLabel")
                            || clip.elems().filter(|e| e.name == "item").enumerate().any(
                                |(i, e)| {
                                    (action == "add" || i != index)
                                        && (e.attr("label") == Some(label)
                                            || e.attr("endLabel") == Some(label))
                                },
                            )
                        {
                            return Err(bad("同一动效中的标签不能重复"));
                        }
                    }
                }
                Some(next)
            } else {
                None
            };
        let slot = item.map(|(i, _)| i);
        let clip = root.children_mut().nth(pos).unwrap();
        match action {
            "rename" => clip.set_attr("name", name),
            "delete" => remove_element_from(root, pos),
            "add" => {
                let n = clip.elems().count();
                insert_element_at(clip, n, replacement.unwrap(), 1, &style);
            }
            "remove" => remove_element_from(clip, slot.ok_or_else(|| bad("关键帧不存在"))?),
            "update" => *clip.children_mut().nth(slot.unwrap()).unwrap() = replacement.unwrap(),
            _ => return Err(bad("无效动效命令")),
        }
        Ok(())
    }
}

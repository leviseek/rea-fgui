//! 组件 XML → rawData `ComponentDef` 解析器（from-xml 的入口）。
//!
//! 只覆盖当前 writer 已支持的类型：image/text/graph/group/component/list，
//! controller、gear、relation、扩展块与扩展实例。

use crate::rawdata::*;
use fgui_xml::{parse, Element};

pub fn parse_component(src: &str, version: i32) -> Result<ComponentDef, String> {
    let doc = parse(src).map_err(|e| format!("{e:?}"))?;
    let root = &doc.root;
    let (width, height) = pair_i32(root.attr("size")).unwrap_or((0, 0));
    let mut def = ComponentDef {
        width,
        height,
        version,
        opaque: bool_attr(root, "opaque", true),
        ..Default::default()
    };
    if let Some(r) = quad_i32(root.attr("restrictSize")) {
        def.min_width = r[0];
        def.max_width = r[1];
        def.min_height = r[2];
        def.max_height = r[3];
    }
    if let Some(p) = pair_f32(root.attr("pivot")) {
        def.pivot_x = p.0;
        def.pivot_y = p.1;
        def.pivot_as_anchor = bool_attr(root, "anchor", false);
    }
    if let Some(m) = quad_i32(root.attr("margin")) {
        def.margin = Some(m);
    }
    def.overflow = overflow_code(root.attr("overflow"));
    def.scroll.scroll_type = match root.attr("scroll") {
        Some("horizontal") => 0,
        Some("vertical") => 1,
        Some("both") => 2,
        _ => 1,
    };
    def.scroll.scroll_bar_display = match root.attr("scrollBar") {
        Some("visible") => 1,
        Some("auto") => 2,
        Some("hidden") => 3,
        _ => 0,
    };
    def.scroll.scroll_bar_flags = int_attr(root, "scrollBarFlags", 0);
    def.scroll.vt_scroll_bar_res = attr(root, "vtScrollBarRes").map(str::to_string);
    def.scroll.hz_scroll_bar_res = attr(root, "hzScrollBarRes").map(str::to_string);
    def.scroll.header_res = attr(root, "headerRes").map(str::to_string);
    def.scroll.footer_res = attr(root, "footerRes").map(str::to_string);

    if let Some(hit) = attr(root, "hitTest") {
        let target = ordered_all(root)
            .into_iter()
            .find(|e| e.attr("id") == Some(hit) || e.attr("name") == Some(hit));
        if let Some(img) = target.filter(|e| e.name == "image") {
            if let Some(src) = img.attr("src") {
                let id = match src.strip_prefix("ui://") {
                    Some(rest) if rest.len() >= 8 => rest[8..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric())
                        .collect::<String>(),
                    _ => src.to_string(),
                };
                let (x, y) = pair_i32(img.attr("xy")).unwrap_or((0, 0));
                def.hit_test = Some(HitTestDef { image: id, x, y });
            }
        }
    }

    let dl = root.elems().find(|e| e.name == "displayList");
    // 普通 group 只是编辑器布局辅助，不发布；只有 advanced="true" 的 group 才是真实子节点
    let ordered: Vec<&Element> = dl
        .map(|dl| {
            dl.elems()
                .filter(|e| e.name != "group" || bool_attr(e, "advanced", false))
                .collect()
        })
        .unwrap_or_default();
    let ids: Vec<String> = ordered
        .iter()
        .map(|e| attr(e, "id").unwrap_or("").to_string())
        .collect();
    // 普通 group 不发布，但它的子节点可能通过 group 链继承到 advanced 祖先组
    let mut group_parent: std::collections::HashMap<String, Option<String>> = Default::default();
    if let Some(dl) = dl {
        for e in dl.elems().filter(|x| x.name == "group") {
            if let Some(id) = attr(e, "id") {
                group_parent.insert(
                    id.to_string(),
                    attr(e, "group")
                        .filter(|s| !s.is_empty())
                        .map(str::to_string),
                );
            }
        }
    }

    for e in root.elems() {
        match e.name.as_str() {
            "controller" => def.controllers.push(parse_controller(e)),
            "relation" => def.relations.extend(parse_relation_elem(e)),
            "transition" => def.transitions.push(parse_transition(e)?),
            "displayList" => {}
            other => {
                if let Some(ext) = extension_from_name(other, e) {
                    def.extension = Some(ext);
                }
            }
        }
    }
    // extention 属性存在但 XML 没写扩展子元素时（如 Label），仍要写出 block6 偏移
    if def.extension.is_none() {
        if let Some(name) = root.attr("extention") {
            def.extension = extension_from_name(name, root);
        }
    }

    for e in ordered {
        if let Some(child) = parse_child(e, &ids, &group_parent) {
            if let Some(name) = child.page_controller.as_deref() {
                if !matches!(child.obj_type, 9 | 10 | 17)
                    || def.controllers.iter().filter(|c| c.name == name).count() != 1
                {
                    return Err(format!("分页控制器不存在或不唯一：{name}"));
                }
            }
            def.children.push(child);
        }
    }
    Ok(def)
}

fn parse_child(
    e: &Element,
    ids: &[String],
    group_parent: &std::collections::HashMap<String, Option<String>>,
) -> Option<ChildDef> {
    let (x, y) = pair_i32(attr(e, "xy")).unwrap_or((0, 0));
    let (w, h) = pair_i32(attr(e, "size")).unwrap_or((0, 0));
    let mut c = ChildDef {
        id: attr(e, "id").unwrap_or_default().to_string(),
        name: attr(e, "name").unwrap_or_default().to_string(),
        x,
        y,
        width: w,
        height: h,
        tooltips: attr(e, "tooltips").map(str::to_string),
        file_name: attr(e, "fileName").map(str::to_string),
        ..Default::default()
    };
    if let Some(g) = attr(e, "group").filter(|s| !s.is_empty()) {
        let mut cur = g.to_string();
        c.group_index = -1;
        for _ in 0..32 {
            if let Some(pos) = ids.iter().position(|id| id == &cur) {
                c.group_index = pos as i16;
                break;
            }
            match group_parent.get(&cur).and_then(|p| p.clone()) {
                Some(parent) => cur = parent,
                None => break,
            }
        }
    }
    if let Some(r) = quad_i32(attr(e, "restrictSize")) {
        c.min_width = r[0];
        c.max_width = r[1];
        c.min_height = r[2];
        c.max_height = r[3];
    }
    if let Some(p) = pair_f32(attr(e, "pivot")) {
        c.pivot_x = p.0;
        c.pivot_y = p.1;
        c.pivot_as_anchor = bool_attr(e, "anchor", false);
    }
    if let Some(v) = pair_f32(attr(e, "scale")) {
        c.scale_x = v.0;
        c.scale_y = v.1;
    }
    if let Some(v) = pair_f32(attr(e, "skew")) {
        c.skew_x = v.0;
        c.skew_y = v.1;
    }
    c.alpha = float_attr(e, "alpha", 1.0);
    c.rotation = float_attr(e, "rotation", 0.0);
    c.visible = bool_attr(e, "visible", true);
    c.touchable = bool_attr(e, "touchable", true);
    c.grayed = bool_attr(e, "grayed", false);
    c.custom_data = attr(e, "customData").map(str::to_string);
    c.gears = parse_gears(e);
    c.relations = parse_relations(e);
    c.page_controller = attr(e, "pageController")
        .filter(|v| !v.is_empty())
        .map(str::to_owned);
    match e.name.as_str() {
        "image" => {
            c.obj_type = 0;
            c.src = attr(e, "src").map(str::to_string);
            c.pkg_id = attr(e, "pkg").map(str::to_string);
            let color = attr(e, "color").unwrap_or("#ffffff");
            let has_color =
                !color.eq_ignore_ascii_case("#ffffff") && !color.eq_ignore_ascii_case("#ffffffff");
            c.kind = ChildKind::Image {
                has_color,
                color: parse_color_argb(color),
                flip: flip_code(attr(e, "flip")),
                fill_method: fill_code(attr(e, "fillMethod")),
                fill_origin: int_attr(e, "fillOrigin", 0) as u8,
                fill_clockwise: bool_attr(e, "fillClockwise", true),
                fill_amount: float_attr(e, "fillAmount", 1.0),
            };
        }
        "richtext" => {
            c.obj_type = 7;
            c.kind = parse_text(e);
        }
        "text" => {
            c.obj_type = if bool_attr(e, "input", false) { 8 } else { 6 };
            c.kind = parse_text(e);
            if c.obj_type == 8 {
                c.block4 = true;
                c.text_input = Some(TextInputDef {
                    prompt: attr(e, "prompt").map(str::to_string),
                    restrict: attr(e, "restrict").map(str::to_string),
                    max_length: int_attr(e, "maxLength", 0),
                    keyboard_type: int_attr(e, "keyboardType", 0),
                    password: bool_attr(e, "password", false),
                });
            }
        }
        "graph" => {
            c.obj_type = 3;
            c.kind = parse_graph(e);
        }
        "group" => {
            c.obj_type = 5;
            let layout = match attr(e, "layout") {
                Some("hz") | Some("horizontal") => 1,
                Some("vt") | Some("vertical") => 2,
                Some(v) => v.parse().unwrap_or(0),
                None => 0,
            };
            c.kind = ChildKind::Group {
                layout,
                line_gap: int_attr(e, "lineGap", 0),
                column_gap: int_attr(e, "colGap", int_attr(e, "columnGap", 0)),
                exclude_invisibles: bool_attr(e, "excludeInvisibles", false),
                auto_size_disabled: bool_attr(e, "autoSizeDisabled", false),
                main_grid_index: int_attr(e, "mainGridIndex", -1) as i16,
            };
        }
        "component" => {
            c.obj_type = 9;
            c.src = attr(e, "src").map(str::to_string);
            c.pkg_id = attr(e, "pkg").map(str::to_string);
            c.block4 = true;
            c.ext_instance = parse_instance(e);
            if let Some(ctrl) = attr(e, "controller") {
                let parts: Vec<&str> = ctrl.split(',').collect();
                for pair in parts.chunks(2) {
                    let name = pair.first().copied().unwrap_or("");
                    if !name.is_empty() {
                        c.controller_overrides.push((
                            name.to_string(),
                            pair.get(1).copied().unwrap_or("").to_string(),
                        ));
                    }
                }
            }
        }
        "loader" => {
            c.obj_type = 4;
            let color = attr(e, "color");
            let has_color = color
                .map(|c| !c.eq_ignore_ascii_case("#ffffff") && !c.eq_ignore_ascii_case("#ffffffff"))
                .unwrap_or(false);
            c.kind = ChildKind::Loader {
                url: if bool_attr(e, "clearOnPublish", false) {
                    None
                } else {
                    attr(e, "url").map(str::to_string)
                },
                align: align_code(attr(e, "align")),
                valign: valign_code(attr(e, "vAlign")),
                fill: loader_fill_code(attr(e, "fill")),
                shrink_only: bool_attr(e, "shrinkOnly", false),
                auto_size: bool_attr(e, "autoSize", false),
                playing: bool_attr(e, "playing", true),
                frame: int_attr(e, "frame", 0),
                color: if has_color {
                    Some(parse_color_argb(color.unwrap()))
                } else {
                    None
                },
                fill_method: fill_code(attr(e, "fillMethod")),
                fill_origin: int_attr(e, "fillOrigin", 0) as u8,
                fill_clockwise: bool_attr(e, "fillClockwise", true),
                fill_amount: float_attr(e, "fillAmount", 0.0),
                use_resize: bool_attr(e, "useResize", false),
            };
        }
        "list" | "tree" => {
            let is_tree = e.name == "tree" || bool_attr(e, "treeView", false);
            c.obj_type = if is_tree { 17 } else { 10 };
            c.is_list_like = true;
            c.is_tree = is_tree;
            c.block4 = true;
            c.list = Some(parse_list(e));
        }
        _ => return None,
    }
    Some(c)
}

fn parse_text(e: &Element) -> ChildKind {
    let shadow = match (attr(e, "shadowColor"), attr(e, "shadowOffset")) {
        (Some(color), offset) => {
            let (dx, dy) = pair_f32(offset).unwrap_or((1.0, 1.0));
            Some((parse_color_argb(color), dx, dy))
        }
        _ => None,
    };
    ChildKind::Text {
        font: attr(e, "font").map(str::to_string),
        // PublishHandler encodes an omitted text size as 0 (inherit), not 12.
        font_size: int_attr(e, "fontSize", 0) as i16,
        color: parse_color_argb(attr(e, "color").unwrap_or("#000000")),
        align: align_code(attr(e, "align")),
        valign: valign_code(attr(e, "vAlign")),
        leading: int_attr(e, "leading", 3) as i16,
        letter_spacing: int_attr(e, "letterSpacing", 0) as i16,
        ubb: bool_attr(e, "ubb", false),
        auto_size: auto_size_code(attr(e, "autoSize")),
        underline: bool_attr(e, "underline", false),
        italic: bool_attr(e, "italic", false),
        bold: bool_attr(e, "bold", false),
        single_line: bool_attr(e, "singleLine", false),
        stroke: attr(e, "strokeColor")
            .map(|color| (parse_color_argb(color), float_attr(e, "strokeSize", 1.0))),
        shadow,
        strikethrough: bool_attr(e, "strikethrough", false),
        face_dilate: float_attr(e, "faceDilate", 0.0),
        outline_softness: float_attr(e, "outlineSoftness", 0.0),
        underlay_softness: float_attr(e, "underlaySoftness", 0.0),
        vars: bool_attr(e, "vars", false),
        text: if bool_attr(e, "autoClearText", false) {
            None
        } else {
            attr(e, "text").map(str::to_string)
        },
    }
}

fn parse_graph(e: &Element) -> ChildKind {
    let corner = attr(e, "corner").map(|s| {
        let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        match v.len() {
            0 => [0.0; 4],
            1 => [v[0]; 4],
            _ => [
                v[0],
                v.get(1).copied().unwrap_or(v[0]),
                v.get(2).copied().unwrap_or(v[0]),
                v.get(3).copied().unwrap_or(v[0]),
            ],
        }
    });
    ChildKind::Graph {
        graph_type: match attr(e, "type") {
            None => 0,
            Some("rect") => 1,
            Some("ellipse") | Some("eclipse") => 2,
            Some("polygon") => 3,
            Some("regular") | Some("regular_polygon") => 4,
            Some(_) => 1,
        },
        line_size: int_attr(e, "lineSize", 1),
        line_color: parse_color_argb(attr(e, "lineColor").unwrap_or("#000000")),
        fill_color: parse_color_argb(attr(e, "fillColor").unwrap_or("#ffffff")),
        corner,
        points: attr(e, "points")
            .map(|v| {
                v.split(',')
                    .filter_map(|x| x.trim().parse::<f32>().ok())
                    .collect()
            })
            .unwrap_or_default(),
        sides: int_attr(e, "sides", 3) as i16,
        start_angle: float_attr(e, "startAngle", 0.0),
        // 正多边形每个顶点的半径倍率（0..1）；XML 缺省表示全 1。
        distances: attr(e, "distances")
            .map(|v| {
                v.split(',')
                    .filter_map(|x| x.trim().parse::<f32>().ok())
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn parse_list(e: &Element) -> ListDef {
    let layout = match attr(e, "layout").unwrap_or("column") {
        "row" | "single_row" => 1,
        "flow_hz" | "flow_horizontal" => 2,
        "flow_vt" | "flow_vertical" => 3,
        "pagination" => 4,
        _ => 0,
    };
    let mut list = ListDef {
        layout,
        selection_mode: match attr(e, "selectionMode").unwrap_or("single") {
            "multiple" => 1,
            "multiple_singleclick" | "multipleSingleClick" => 2,
            "none" => 3,
            _ => 0,
        },
        margin: quad_i32(attr(e, "margin")),
        overflow: overflow_code(attr(e, "overflow")),
        // flow 布局默认不自动拉伸，column/row 默认拉伸（实测）；autoItemSize 是别名
        auto_resize_item: bool_attr(
            e,
            "autoItemSize",
            bool_attr(e, "autoResizeItem", layout != 2 && layout != 3),
        ),
        children_render_order: int_attr(e, "renderOrder", 0) as u8,
        apex_index: int_attr(e, "apexIndex", 0) as i16,
        scroll_item_to_view_on_click: bool_attr(e, "scrollItemToViewOnClick", true),
        fold_invisible_items: bool_attr(e, "foldInvisibleItems", false),
        default_item: attr(e, "defaultItem").map(str::to_string),
        selection_controller: attr(e, "selectionController").map(str::to_string),
        indent: int_attr(e, "indent", 0),
        click_to_expand: int_attr(e, "clickToExpand", 0) as u8,
        ..Default::default()
    };
    list.scroll.scroll_bar_flags = int_attr(e, "scrollBarFlags", 0);
    if let Some(res) = attr(e, "scrollBarRes") {
        let parts: Vec<&str> = res.split(',').collect();
        let vt = parts.first().copied().filter(|s| !s.is_empty());
        let hz = parts.get(1).copied().filter(|s| !s.is_empty());
        list.scroll.vt_scroll_bar_res = vt.map(str::to_string);
        list.scroll.hz_scroll_bar_res = hz.map(str::to_string);
    }
    list.scroll.margin = quad_i32(attr(e, "scrollBarMargin"));
    list.scroll.header_res = attr(e, "headerRes").map(str::to_string);
    list.scroll.footer_res = attr(e, "footerRes").map(str::to_string);
    list.scroll.scroll_type = match attr(e, "scroll") {
        Some("horizontal") => 0,
        Some("vertical") => 1,
        Some("both") => 2,
        _ => int_attr(e, "scrollType", 1) as u8,
    };
    list.scroll.scroll_bar_display = match attr(e, "scrollBar") {
        Some("visible") => 1,
        Some("auto") => 2,
        Some("hidden") => 3,
        _ => int_attr(e, "scrollBarDisplay", 0) as u8,
    };
    list.line_gap = int_attr(e, "lineGap", 0) as i16;
    let item_count = int_attr(e, "lineItemCount", 0);
    if layout == 2 {
        list.column_count = item_count as i16;
    } else if layout == 3 {
        list.line_count = item_count as i16;
    }
    list.column_gap = int_attr(e, "colGap", int_attr(e, "columnGap", 0)) as i16;
    // autoClearItems / clearOnPublish=true 时官方发布 0 个 item
    // （XML 里只是编辑器占位；后者是 ListItemsEditDialog 的“发布时自动清空”）。
    if !bool_attr(e, "autoClearItems", false) && !bool_attr(e, "clearOnPublish", false) {
        for it in e.elems().filter(|x| x.name == "item") {
            list.items.push(ListItemDef {
                url: attr(it, "url").map(str::to_string),
                title: attr(it, "title").map(str::to_string),
                selected_title: attr(it, "selectedTitle").map(str::to_string),
                icon: attr(it, "icon").map(str::to_string),
                selected_icon: attr(it, "selectedIcon").map(str::to_string),
                name: attr(it, "name").map(str::to_string),
                controllers: attr(it, "controllers").unwrap_or("").to_string(),
                level: int_attr(it, "level", 0) as u8,
            });
        }
    }
    list
}

fn parse_transition(e: &Element) -> Result<TransitionDef, String> {
    let mut items = Vec::new();
    for it in e.elems().filter(|x| x.name == "item") {
        let action_type = match attr(it, "type").unwrap_or("XY") {
            "XY" => 0,
            "Size" => 1,
            "Scale" => 2,
            "Pivot" => 3,
            "Alpha" => 4,
            "Rotation" => 5,
            "Color" => 6,
            "Animation" => 7,
            "Visible" => 8,
            "Sound" => 9,
            "Transition" => 10,
            "Shake" => 11,
            "ColorFilter" => 12,
            "Skew" => 13,
            "Text" => 14,
            "Icon" => 15,
            _ => 0,
        };
        let tween = bool_attr(it, "tween", false);
        let start = if tween {
            attr(it, "startValue").map(str::to_string)
        } else {
            attr(it, "value")
                .map(str::to_string)
                .or_else(|| attr(it, "startValue").map(str::to_string))
        };
        items.push(TransitionItemDef {
            action_type,
            time: int_attr(it, "time", 0),
            target: attr(it, "target")
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            label: attr(it, "label").map(str::to_string),
            tween,
            duration: int_attr(it, "duration", 0),
            ease: ease_code(attr(it, "ease")),
            repeat: int_attr(it, "repeat", 0),
            yoyo: bool_attr(it, "yoyo", false),
            end_label: attr(it, "endLabel").map(str::to_string),
            path: match attr(it, "path") {
                None | Some("") => vec![],
                Some(raw) if action_type == 0 && tween => fgui_model::motion_path::parse_path(raw)?,
                Some(_) => return Err("路径只支持 XY 补间".into()),
            },
            start_value: start,
            end_value: attr(it, "endValue").map(str::to_string),
        });
    }
    let transition = TransitionDef {
        name: attr(e, "name").unwrap_or("").to_string(),
        options: int_attr(e, "options", 0),
        auto_play: bool_attr(e, "autoPlay", false),
        auto_play_times: int_attr(e, "autoPlayTimes", int_attr(e, "autoPlayRepeat", 1)),
        auto_play_delay: float_attr(e, "autoPlayDelay", 0.0),
        fps: fgui_model::transition_frame_rate(attr(e, "frameRate")),
        items,
    };
    if transition.items.iter().any(|i| !i.path.is_empty()) {
        crate::rawdata::validate_transition_size(&transition)?;
    }
    Ok(transition)
}

fn ease_code(v: Option<&str>) -> u8 {
    match v.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("linear") => 0,
        Some("sinein") => 1,
        Some("sineout") => 2,
        Some("sineinout") => 3,
        Some("quadin") => 4,
        Some("quadout") => 5,
        Some("quadinout") => 6,
        Some("cubicin") => 7,
        Some("cubicout") => 8,
        Some("cubicinout") => 9,
        Some("quartin") => 10,
        Some("quartout") => 11,
        Some("quartinout") => 12,
        Some("quintin") => 13,
        Some("quintout") => 14,
        Some("quintinout") => 15,
        Some("expoin") => 16,
        Some("expoout") => 17,
        Some("expoinout") => 18,
        Some("circin") => 19,
        Some("circout") => 20,
        Some("circinout") => 21,
        Some("elasticin") => 22,
        Some("elasticout") => 23,
        Some("elasticinout") => 24,
        Some("backin") => 25,
        Some("backout") => 26,
        Some("backinout") => 27,
        Some("bouncein") => 28,
        Some("bounceout") => 29,
        Some("bounceinout") => 30,
        Some("custom") => 31,
        _ => 5,
    }
}

fn parse_controller(e: &Element) -> ControllerDef {
    let mut pages = Vec::new();
    if let Some(s) = attr(e, "pages") {
        let parts: Vec<&str> = s.split(',').collect();
        for pair in parts.chunks(2) {
            let id = pair.first().copied().unwrap_or("");
            let name = pair.get(1).copied().unwrap_or("");
            pages.push((id.to_string(), name.to_string()));
        }
    }
    let actions = e
        .elems()
        .filter(|x| x.name == "action")
        .map(|a| ActionDef {
            action_type: match attr(a, "type") {
                Some("change_page") => 1,
                _ => 0,
            },
            from_page: split_pages(attr(a, "fromPage")),
            to_page: split_pages(attr(a, "toPage")),
            object_id: attr(a, "objectId").map(str::to_string),
            controller_name: attr(a, "controller").map(str::to_string),
            target_page: attr(a, "targetPage").map(str::to_string),
            transition_name: attr(a, "transitionName").map(str::to_string),
            play_times: int_attr(a, "playTimes", 1),
            delay: float_attr(a, "delay", 0.0),
            stop_on_exit: bool_attr(a, "stopOnExit", false),
        })
        .collect();
    ControllerDef {
        name: attr(e, "name").unwrap_or("").to_string(),
        auto_radio_group_depth: bool_attr(e, "autoRadioGroupDepth", false),
        pages,
        actions,
    }
}

fn split_pages(v: Option<&str>) -> Vec<String> {
    match v {
        None | Some("") => Vec::new(),
        Some(s) => s.split(',').map(|x| x.to_string()).collect(),
    }
}

fn parse_gears(e: &Element) -> Vec<GearDef> {
    let mut gears = Vec::new();
    for g in e.elems() {
        let t = match g.name.as_str() {
            "gearDisplay" => 0,
            "gearXY" => 1,
            "gearSize" => 2,
            "gearLook" => 3,
            "gearColor" => 4,
            "gearAnimation" => 5,
            "gearText" => 6,
            "gearIcon" => 7,
            "gearDisplay2" => 8,
            "gearFontSize" => 9,
            _ => continue,
        };
        gears.push(GearDef {
            gear_type: t,
            controller: attr(g, "controller").map(str::to_string),
            pages: attr(g, "pages").unwrap_or("").to_string(),
            values: attr(g, "values").unwrap_or("").to_string(),
            default_value: attr(g, "default").unwrap_or("").to_string(),
            tween: bool_attr(g, "tween", false),
            ease_type: int_attr(g, "ease", 5) as u8,
            tween_duration: float_attr(g, "duration", 0.3),
            tween_delay: float_attr(g, "delay", 0.0),
            positions_in_percent: bool_attr(g, "positionsInPercent", false),
            condition: int_attr(g, "condition", 0) as u8,
        });
    }
    gears
}

fn parse_relations(e: &Element) -> Vec<RelationDef> {
    let mut out = Vec::new();
    for rel in e.elems().filter(|x| x.name == "relation") {
        out.extend(parse_relation_elem(rel));
    }
    out
}

fn parse_relation_elem(rel: &Element) -> Vec<RelationDef> {
    let mut out = Vec::new();
    let target = attr(rel, "target")
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let Some(sp) = attr(rel, "sidePair") else {
        return out;
    };
    for part in sp.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (name, pct) = match part.strip_suffix('%') {
            Some(n) => (n, true),
            None => (part, false),
        };
        if let Some(code) = relation_code(name) {
            out.push(RelationDef {
                target: target.clone(),
                rtype: code,
                use_percent: pct,
            });
        }
    }
    out
}

fn parse_instance(e: &Element) -> Option<ExtensionInstanceDef> {
    for c in e.elems() {
        match c.name.as_str() {
            "Button" => {
                return Some(ExtensionInstanceDef::Button {
                    title: attr(c, "title").map(str::to_string),
                    selected_title: attr(c, "selectedTitle").map(str::to_string),
                    icon: attr(c, "icon").map(str::to_string),
                    selected_icon: attr(c, "selectedIcon").map(str::to_string),
                    title_color: attr(c, "titleColor").map(str::to_string),
                    title_font_size: int_attr(c, "titleFontSize", 0),
                    controller: attr(c, "controller").map(str::to_string),
                    page: attr(c, "page").map(str::to_string),
                    sound: attr(c, "sound").map(str::to_string),
                    sound_volume: float_attr(c, "soundVolume", 1.0),
                    checked: bool_attr(c, "checked", false),
                });
            }
            "ComboBox" => {
                let items = c
                    .elems()
                    .filter(|x| x.name == "item")
                    .map(|it| ComboBoxItemDef {
                        title: attr(it, "title").map(str::to_string),
                        value: attr(it, "value").map(str::to_string),
                        icon: attr(it, "icon").map(str::to_string),
                    })
                    .collect();
                return Some(ExtensionInstanceDef::ComboBox {
                    title: attr(c, "title").map(str::to_string),
                    icon: attr(c, "icon").map(str::to_string),
                    title_color: attr(c, "titleColor").map(str::to_string),
                    visible_item_count: int_attr(c, "visibleItemCount", 10),
                    popup_direction: int_attr(c, "popupDirection", 0) as u8,
                    selection_controller: attr(c, "selectionController").map(str::to_string),
                    sound: attr(c, "sound").map(str::to_string),
                    sound_volume: float_attr(c, "soundVolume", 1.0),
                    items,
                });
            }
            "Slider" => {
                return Some(ExtensionInstanceDef::Slider {
                    value: int_attr(c, "value", 0),
                    max: int_attr(c, "max", 100),
                    min: int_attr(c, "min", 0),
                });
            }
            "ProgressBar" => {
                return Some(ExtensionInstanceDef::ProgressBar {
                    value: int_attr(c, "value", 0),
                    max: int_attr(c, "max", 100),
                    min: int_attr(c, "min", 0),
                    sound: attr(c, "sound").map(str::to_string),
                    sound_volume: float_attr(c, "soundVolume", 1.0),
                });
            }
            "Label" => {
                return Some(ExtensionInstanceDef::Label {
                    title: attr(c, "title").map(str::to_string),
                    icon: attr(c, "icon").map(str::to_string),
                    title_color: attr(c, "titleColor").map(str::to_string),
                    title_font_size: int_attr(c, "titleFontSize", 0),
                    prompt: attr(c, "prompt").map(str::to_string),
                    restrict: attr(c, "restrict").map(str::to_string),
                    max_length: int_attr(c, "maxLength", 0),
                    keyboard_type: int_attr(c, "keyboardType", 0),
                    password: bool_attr(c, "password", false),
                    sound: attr(c, "sound").map(str::to_string),
                    sound_volume: float_attr(c, "soundVolume", 1.0),
                });
            }
            _ => {}
        }
    }
    None
}

fn extension_from_name(name: &str, e: &Element) -> Option<ExtensionDef> {
    Some(match name {
        "Button" => ExtensionDef::Button {
            mode: match attr(e, "mode").map(|m| m.to_ascii_lowercase()) {
                Some(m) if m == "check" => 1,
                Some(m) if m == "radio" => 2,
                Some(m) => m.parse().unwrap_or(0),
                None => 0,
            },
            sound: attr(e, "sound").map(str::to_string),
            volume: float_attr(e, "soundVolume", 1.0),
            down_effect: match attr(e, "downEffect").map(|m| m.to_ascii_lowercase()) {
                Some(m) if m == "dark" => 1,
                Some(m) if m == "scale" => 2,
                Some(m) if m == "light" => 3,
                Some(m) => m.parse().unwrap_or(0),
                None => 0,
            },
            down_effect_value: float_attr(e, "downEffectValue", 0.8),
        },
        "Label" => ExtensionDef::Label,
        "ComboBox" => ExtensionDef::ComboBox {
            dropdown: attr(e, "dropdown").map(str::to_string),
        },
        "ProgressBar" => ExtensionDef::ProgressBar {
            title_type: int_attr(e, "titleType", 0) as u8,
            reverse: bool_attr(e, "reverse", false),
        },
        "Slider" => ExtensionDef::Slider {
            title_type: int_attr(e, "titleType", 0) as u8,
            reverse: bool_attr(e, "reverse", false),
            whole_numbers: bool_attr(e, "wholeNumbers", false),
            change_on_click: bool_attr(e, "changeOnClick", true),
        },
        "ScrollBar" => ExtensionDef::ScrollBar {
            fixed_grip_size: bool_attr(e, "fixedGripSize", false),
        },
        _ => return None,
    })
}

fn relation_code(name: &str) -> Option<u8> {
    Some(match name {
        "left-left" => 0,
        "left-center" => 1,
        "left-right" => 2,
        "center-center" => 3,
        "right-left" => 4,
        "right-center" => 5,
        "right-right" => 6,
        "top-top" => 7,
        "top-middle" => 8,
        "top-bottom" => 9,
        "middle-middle" => 10,
        "bottom-top" => 11,
        "bottom-middle" => 12,
        "bottom-bottom" => 13,
        "width" | "width-width" => 14,
        "height" | "height-height" => 15,
        "leftext-left" => 16,
        "leftext-right" => 17,
        "rightext-left" => 18,
        "rightext-right" => 19,
        "topext-top" => 20,
        "topext-bottom" => 21,
        "bottomext-top" => 22,
        "bottomext-bottom" => 23,
        _ => return None,
    })
}

fn overflow_code(v: Option<&str>) -> u8 {
    match v {
        Some("hidden") => 1,
        Some("scroll") => 2,
        _ => 0,
    }
}

fn flip_code(v: Option<&str>) -> u8 {
    match v {
        Some("horizontal") | Some("hz") => 1,
        Some("vertical") | Some("vt") => 2,
        Some("both") => 3,
        _ => 0,
    }
}

fn loader_fill_code(v: Option<&str>) -> u8 {
    match v {
        Some("scale") => 1,
        Some("scaleMatchHeight") => 2,
        Some("scaleMatchWidth") => 3,
        Some("scaleFree") => 4,
        Some("scaleNoBorder") => 5,
        _ => 0,
    }
}

fn fill_code(v: Option<&str>) -> u8 {
    match v {
        Some("horizontal") => 1,
        Some("vertical") => 2,
        Some("radial90") => 3,
        Some("radial180") => 4,
        Some("radial360") => 5,
        _ => 0,
    }
}

fn align_code(v: Option<&str>) -> u8 {
    match v {
        Some("center") => 1,
        Some("right") => 2,
        _ => 0,
    }
}

fn valign_code(v: Option<&str>) -> u8 {
    match v {
        Some("middle") => 1,
        Some("bottom") => 2,
        _ => 0,
    }
}

fn auto_size_code(v: Option<&str>) -> u8 {
    match v {
        Some("none") => 0,
        Some("height") => 2,
        Some("shrink") => 3,
        _ => 1,
    }
}

fn attr<'a>(e: &'a Element, name: &str) -> Option<&'a str> {
    e.attr(name)
}

fn int_attr(e: &Element, name: &str, default: i32) -> i32 {
    attr(e, name)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(default)
}

fn float_attr(e: &Element, name: &str, default: f32) -> f32 {
    attr(e, name)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(default)
}

fn ordered_all(root: &Element) -> Vec<&Element> {
    let mut out = Vec::new();
    let mut stack: Vec<&Element> = root.elems().collect();
    while let Some(e) = stack.pop() {
        out.push(e);
        stack.extend(e.elems());
    }
    out
}

fn bool_attr(e: &Element, name: &str, default: bool) -> bool {
    match attr(e, name) {
        Some("true") | Some("1") => true,
        Some("false") | Some("0") => false,
        _ => default,
    }
}

fn pair_i32(v: Option<&str>) -> Option<(i32, i32)> {
    let s = v?;
    let mut it = s.split(',').map(|x| x.trim().parse::<i32>().ok());
    Some((it.next()??, it.next()??))
}

fn pair_f32(v: Option<&str>) -> Option<(f32, f32)> {
    let s = v?;
    let mut it = s.split(',').map(|x| x.trim().parse::<f32>().ok());
    Some((it.next()??, it.next()??))
}

fn quad_i32(v: Option<&str>) -> Option<[i32; 4]> {
    let s = v?;
    let vals: Vec<i32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if vals.len() == 4 {
        Some([vals[0], vals[1], vals[2], vals[3]])
    } else {
        None
    }
}
/// 解析组件子节点的扩展实例 `controller` 在**子组件自己的控制器列表**中的索引，
/// 结果写成 `#N` 供 writer 直接使用（避免改结构体）。跨包用 assets/*/package.xml 的 id 映射。
pub fn resolve_instance_controllers(
    def: &mut ComponentDef,
    assets_root: &std::path::Path,
    package_dir: &std::path::Path,
) {
    use std::collections::HashMap;
    let mut pkg_map: HashMap<String, std::path::PathBuf> = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(assets_root) {
        for ent in rd.flatten() {
            let dir = ent.path();
            let pkg_xml = dir.join("package.xml");
            if let Ok(txt) = std::fs::read_to_string(&pkg_xml) {
                if let Ok(doc) = parse(&txt) {
                    if let Some(id) = doc.root.attr("id") {
                        pkg_map.insert(id.to_string(), dir.clone());
                    }
                }
            }
        }
    }
    let mut cache: HashMap<std::path::PathBuf, Vec<String>> = HashMap::new();
    for child in &mut def.children {
        let controller = match &child.ext_instance {
            Some(ExtensionInstanceDef::Button { controller, .. }) => controller.clone(),
            Some(ExtensionInstanceDef::ComboBox {
                selection_controller,
                ..
            }) => selection_controller.clone(),
            _ => None,
        };
        let Some(name) = controller else { continue };
        if name.starts_with('#') {
            continue;
        }
        let Some(file) = &child.file_name else {
            continue;
        };
        let dir = child
            .pkg_id
            .as_ref()
            .and_then(|p| pkg_map.get(p))
            .cloned()
            .unwrap_or_else(|| package_dir.to_path_buf());
        let path = dir.join(file);
        let names = cache.entry(path.clone()).or_insert_with(|| {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|t| parse(&t).ok())
                .map(|doc| {
                    doc.root
                        .elems()
                        .filter(|e| e.name == "controller")
                        .filter_map(|e| e.attr("name").map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        });
        if let Some(i) = names.iter().position(|n| n == &name) {
            match &mut child.ext_instance {
                Some(ExtensionInstanceDef::Button { controller, .. }) => {
                    *controller = Some(format!("#{i}"));
                }
                Some(ExtensionInstanceDef::ComboBox {
                    selection_controller,
                    ..
                }) => {
                    *selection_controller = Some(format!("#{i}"));
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(pkg_path: &str, name: &str, xml_path: &str, zero_idx: Option<u16>) {
        let Ok(bytes) = std::fs::read(pkg_path) else {
            eprintln!("SKIP: 找不到 {pkg_path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("{name} not in package"));
        let xml = std::fs::read_to_string(xml_path).unwrap_or_else(|e| panic!("{xml_path}: {e}"));
        let def = parse_component(&xml, pkg.version).expect("parse");
        let mut table = WriteBuffer::new();
        table.preload_strings(&pkg.strings);
        if let Some(i) = zero_idx {
            table.set_string_index("0", i);
        }
        let out = encode_component(&def, &mut table);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            panic!(
                "{name} rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(200)]),
                hex(&item.raw_data[..n.min(200)])
            );
        }
    }

    const BASIC: &str = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
    const BUILDER: &str = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
    const A: &str = "C:/Temp/fgui-baseline2/assets";

    #[test]
    fn xml_graph_regular_distances() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<component size="100,100">
  <displayList>
    <graph id="n1" name="g" xy="0,0" size="100,100" type="regular" sides="5" startAngle="18" distances="0.5,1,0.75,1,1"/>
  </displayList>
</component>"#;
        let def = parse_component(xml, 0).expect("parse");
        match &def.children[0].kind {
            ChildKind::Graph {
                graph_type,
                sides,
                start_angle,
                distances,
                ..
            } => {
                assert_eq!(*graph_type, 4);
                assert_eq!(*sides, 5);
                assert!((*start_angle - 18.0).abs() < 1e-6);
                assert_eq!(distances.as_slice(), &[0.5f32, 1.0, 0.75, 1.0, 1.0]);
            }
            other => panic!("expected graph, got {other:?}"),
        }
        let alias = parse_component(
            &xml.replace("type=\"regular\"", "type=\"regular_polygon\""),
            0,
        )
        .expect("parse regular_polygon alias");
        match &alias.children[0].kind {
            ChildKind::Graph { graph_type, .. } => assert_eq!(*graph_type, 4),
            other => panic!("expected alias graph, got {other:?}"),
        }
    }

    #[test]
    fn xml_list_clear_on_publish_drops_items() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<component size="100,100">
  <displayList>
    <list id="n1" name="l" xy="0,0" size="100,50" defaultItem="ui://abcdefghn1">
      <item title="A"/>
      <item title="B" level="1"/>
    </list>
    <list id="n2" name="l2" xy="0,60" size="100,40" defaultItem="ui://abcdefghn1" clearOnPublish="true">
      <item title="C"/>
    </list>
  </displayList>
</component>"#;
        let def = parse_component(xml, 0).expect("parse");
        let items = def.children[0].list.as_ref().expect("list").items.len();
        assert_eq!(items, 2);
        let cleared = def.children[1].list.as_ref().expect("list").items.len();
        assert_eq!(cleared, 0, "clearOnPublish 应清空列表项");
    }

    #[test]
    fn xml_menu_seperator() {
        check(
            BASIC,
            "MenuSeperator",
            &format!("{A}/Basic/Menu/MenuSeperator.xml"),
            None,
        );
    }

    #[test]
    fn xml_link_button() {
        check(
            BASIC,
            "LinkButton",
            &format!("{A}/Basic/Button/LinkButton.xml"),
            None,
        );
    }

    #[test]
    fn xml_group_path_bar() {
        check(
            BUILDER,
            "GroupPathBar",
            &format!("{A}/Builder/GroupPathBar.xml"),
            None,
        );
    }

    #[test]
    fn xml_console_view() {
        check(
            BUILDER,
            "ConsoleView",
            &format!("{A}/Builder/ConsoleView.xml"),
            None,
        );
    }

    #[test]
    fn xml_controller_page_input() {
        check(
            BUILDER,
            "ControllerPageInput",
            &format!("{A}/Builder/basic/ControllerPageInput.xml"),
            None,
        );
    }

    #[test]
    fn xml_scroll_bar_props_panel2() {
        check(
            BUILDER,
            "ScrollBarPropsPanel2",
            &format!("{A}/Builder/inspectors/extention/ScrollBarPropsPanel2.xml"),
            None,
        );
    }

    #[test]
    fn xml_custom_props_panel() {
        let f = format!("{A}/Builder/CustomPropsPanel.xml");
        if !std::path::Path::new(&f).is_file() {
            // 组件可能在子目录
            let alt = format!("{A}/Builder/basic/CustomPropsPanel.xml");
            if std::path::Path::new(&alt).is_file() {
                check(BUILDER, "CustomPropsPanel", &alt, Some(31));
            } else {
                eprintln!("SKIP: CustomPropsPanel.xml 不在预期路径");
            }
            return;
        }
        check(BUILDER, "CustomPropsPanel", &f, Some(31));
    }
}

#[cfg(test)]
mod table_prefix_tests {
    use super::*;

    /// 按官方顺序（包 id/name → 每项 id/name/path/file → rawData 字符串）建表，
    /// 前 8 个 Basic 组件应逐串匹配官方表前缀（71 条）。
    #[test]
    fn basic_first_eight_components_build_official_table_prefix() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Basic");
        let root = "C:/Temp/fgui-baseline2/assets/Basic";
        let mut buf = WriteBuffer::new();
        buf.write_s(Some(&pkg.strings[0]));
        buf.write_s(Some(&pkg.strings[1]));
        for (i, it) in pkg.items.iter().take(8).enumerate() {
            assert_eq!(it.type_id, 3, "item{i} 应是组件");
            let id = it.id.as_deref().unwrap_or("");
            let name = it.name.as_deref().unwrap_or("");
            let path = it.path.as_deref().unwrap_or("");
            buf.write_s(Some(id));
            buf.write_s(Some(name));
            buf.write_s(Some(path));
            buf.write_s(it.file.as_deref());
            let xml_path = format!("{root}{path}{name}.xml");
            let xml =
                std::fs::read_to_string(&xml_path).unwrap_or_else(|e| panic!("{xml_path}: {e}"));
            let def = parse_component(&xml, pkg.version).expect("parse");
            encode_component(&def, &mut buf);
        }
        let ours = buf.strings();
        assert_eq!(ours.len(), 71, "前 8 个组件应产生 71 条字符串");
        assert_eq!(ours, &pkg.strings[..ours.len()], "字符串表前缀不一致");
    }
}

#[cfg(test)]
mod builder_package_tests {
    use super::*;

    use std::collections::HashSet;
    use std::path::Path;

    /// Builder 整包：从 XML 生成全部组件 rawData + 字符串表（资源→精灵块→atlas 项），
    /// 仅借用官方图集布局/movieclip rawData，拼装出的 337,755 字节应与官方一致。
    #[test]
    fn builder_package_from_xml_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let official = crate::decode::decode(&bytes).expect("decode Builder");
        let layout = crate::xmlpkg::Layout::from_package(&official);
        let constructs = crate::xmlpkg::Constructs::from_package(&official);
        let exclude = HashSet::new();
        let opts = crate::xmlpkg::Options {
            project: Path::new("C:/Temp/fgui-baseline2"),
            package: "Builder",
            layout: Some(&layout),
            atlas_page: None,
            atlas_order: None,
            atlas_png: None,
            atlas_auto: false,
            generate_raw: false,
            constructs: Some(&constructs),
            exclude: &exclude,
            branches: None,
        };
        let mut built = crate::xmlpkg::build(&opts).expect("build");
        let root = "C:/Temp/fgui-baseline2/assets/Builder";
        let assets = Path::new("C:/Temp/fgui-baseline2/assets");
        let pkgdir = Path::new(root);
        let mut buf = WriteBuffer::new();
        buf.strict_order = true;
        buf.write_s(Some(&official.strings[0]));
        buf.write_s(Some(&official.strings[1]));
        for i in 0..built.items.len() {
            if built.items[i].type_id == 4 {
                continue;
            }
            let (id, name, path, file, high, branch, branches, type_id) = {
                let it = &built.items[i];
                (
                    it.id.clone().unwrap_or_default(),
                    it.name.clone().unwrap_or_default(),
                    it.path.clone().unwrap_or_default(),
                    it.file.clone(),
                    it.high_res.clone(),
                    it.branch.clone(),
                    it.branches.clone(),
                    it.type_id,
                )
            };
            buf.write_s(Some(&id));
            buf.write_s(Some(&name));
            buf.write_s(Some(&path));
            buf.write_s(file.as_deref());
            for h in &high {
                buf.write_s(h.as_deref());
            }
            if let Some(b) = &branch {
                buf.write_s(Some(b));
            }
            for b in &branches {
                buf.write_s(b.as_deref());
            }
            if type_id == 3 {
                let xml_path = format!("{root}{path}{name}.xml");
                let xml = std::fs::read_to_string(&xml_path)
                    .unwrap_or_else(|e| panic!("item{i} {name}: {xml_path}: {e}"));
                let mut def = parse_component(&xml, official.version)
                    .unwrap_or_else(|e| panic!("item{i} {name}: {e}"));
                resolve_instance_controllers(&mut def, assets, pkgdir);
                built.items[i].raw_data = encode_component(&def, &mut buf);
            }
        }
        let mut sprite_ids: Vec<Option<String>> =
            built.sprites.iter().map(|s| s.sprite_id.clone()).collect();
        sprite_ids.sort();
        for id in &sprite_ids {
            buf.write_s(id.as_deref());
        }
        for i in 0..built.items.len() {
            if built.items[i].type_id != 4 {
                continue;
            }
            let it = &built.items[i];
            buf.write_s(Some(it.id.as_deref().unwrap_or("")));
            buf.write_s(it.name.as_deref());
            buf.write_s(it.path.as_deref());
            buf.write_s(it.file.as_deref());
            for h in &it.high_res {
                buf.write_s(h.as_deref());
            }
        }
        built.strings = buf.strings().to_vec();
        let re = crate::encode::encode_preserving(&built).expect("encode");
        assert_eq!(re.len(), bytes.len());
        if let Some(i) = re.iter().zip(&bytes).position(|(a, b)| a != b) {
            panic!(
                "Builder 整包在 {i} 处不一致（ours {} / official {}）",
                re.len(),
                bytes.len()
            );
        }
    }
}

#[cfg(test)]
mod builder_table_tests {
    use super::*;

    use std::collections::HashSet;
    use std::path::Path;

    /// Builder 字符串表：资源项 → 精灵块（sprite_id）→ atlas 项字段，应从 4715 推到 4721。
    #[test]
    fn builder_string_table_with_sprite_block() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let official = crate::decode::decode(&bytes).expect("decode Builder");
        let layout = crate::xmlpkg::Layout::from_package(&official);
        let constructs = crate::xmlpkg::Constructs::from_package(&official);
        let exclude = HashSet::new();
        let opts = crate::xmlpkg::Options {
            project: Path::new("C:/Temp/fgui-baseline2"),
            package: "Builder",
            layout: Some(&layout),
            atlas_page: None,
            atlas_order: None,
            atlas_png: None,
            atlas_auto: false,
            generate_raw: false,
            constructs: Some(&constructs),
            exclude: &exclude,
            branches: None,
        };
        let built = crate::xmlpkg::build(&opts).expect("build");
        let root = "C:/Temp/fgui-baseline2/assets/Builder";
        let mut buf = WriteBuffer::new();
        buf.strict_order = true;
        buf.write_s(Some(&official.strings[0]));
        buf.write_s(Some(&official.strings[1]));

        fn add_items(
            buf: &mut WriteBuffer,
            items: &[crate::decode::Item],
            version: i32,
            root: &str,
            atlas: bool,
        ) {
            for (i, it) in items.iter().enumerate() {
                if (it.type_id == 4) != atlas {
                    continue;
                }
                let id = it.id.as_deref().unwrap_or("");
                let name = it.name.as_deref().unwrap_or("");
                let path = it.path.as_deref().unwrap_or("");
                buf.write_s(Some(id));
                buf.write_s(Some(name));
                buf.write_s(Some(path));
                buf.write_s(it.file.as_deref());
                for h in &it.high_res {
                    buf.write_s(h.as_deref());
                }
                if let Some(b) = &it.branch {
                    buf.write_s(Some(b));
                }
                for b in &it.branches {
                    buf.write_s(b.as_deref());
                }
                if it.type_id == 3 {
                    let xml_path = format!("{root}{path}{name}.xml");
                    let xml = std::fs::read_to_string(&xml_path)
                        .unwrap_or_else(|e| panic!("item{i} {name}: {xml_path}: {e}"));
                    let def = parse_component(&xml, version)
                        .unwrap_or_else(|e| panic!("item{i} {name}: {e}"));
                    encode_component(&def, buf);
                }
            }
        }
        add_items(&mut buf, &built.items, official.version, root, false);
        let mut sprite_ids: Vec<Option<String>> =
            built.sprites.iter().map(|s| s.sprite_id.clone()).collect();
        sprite_ids.sort();
        for id in &sprite_ids {
            buf.write_s(id.as_deref());
        }
        add_items(&mut buf, &built.items, official.version, root, true);

        let ours = buf.strings();
        if ours != official.strings {
            let i = ours
                .iter()
                .zip(&official.strings)
                .position(|(a, b)| a != b)
                .unwrap_or(ours.len().min(official.strings.len()));
            for j in i.saturating_sub(4)..(i + 8).min(ours.len()) {
                eprintln!(
                    "[{j}] ours={:?} off={:?}",
                    ours.get(j),
                    official.strings.get(j)
                );
            }
            panic!(
                "Builder 字符串表在 {i} 处不一致（ours {} / official {}）",
                ours.len(),
                official.strings.len()
            );
        }
    }
}

#[cfg(test)]
mod package_tests {
    use super::*;

    use std::collections::HashSet;
    use std::path::Path;

    /// Basic 整包：从 XML 建表 + 生成所有组件 rawData，借用官方图集布局，
    /// 拼装出的 52,516 字节应与官方 `Basic_fui.bytes` 完全一致。
    #[test]
    fn basic_package_from_xml_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let official = crate::decode::decode(&bytes).expect("decode Basic");
        let project = Path::new("C:/Temp/fgui-baseline2");
        let layout = crate::xmlpkg::Layout::from_package(&official);
        let constructs = crate::xmlpkg::Constructs::from_package(&official);
        let exclude = HashSet::new();
        let opts = crate::xmlpkg::Options {
            project,
            package: "Basic",
            layout: Some(&layout),
            atlas_page: None,
            atlas_order: None,
            atlas_png: None,
            atlas_auto: false,
            generate_raw: false,
            constructs: Some(&constructs),
            exclude: &exclude,
            branches: None,
        };
        let mut built = crate::xmlpkg::build(&opts).expect("build");
        let root = "C:/Temp/fgui-baseline2/assets/Basic";
        let mut buf = WriteBuffer::new();
        buf.strict_order = true;
        buf.write_s(Some(&official.strings[0]));
        buf.write_s(Some(&official.strings[1]));
        for i in 0..built.items.len() {
            let (id, name, path, file, high, branch, branches, type_id) = {
                let it = &built.items[i];
                (
                    it.id.clone().unwrap_or_default(),
                    it.name.clone().unwrap_or_default(),
                    it.path.clone().unwrap_or_default(),
                    it.file.clone(),
                    it.high_res.clone(),
                    it.branch.clone(),
                    it.branches.clone(),
                    it.type_id,
                )
            };
            buf.write_s(Some(&id));
            buf.write_s(Some(&name));
            buf.write_s(Some(&path));
            buf.write_s(file.as_deref());
            for h in &high {
                buf.write_s(h.as_deref());
            }
            if let Some(b) = &branch {
                buf.write_s(Some(b));
            }
            for b in &branches {
                buf.write_s(b.as_deref());
            }
            if type_id == 3 {
                let xml_path = format!("{root}{path}{name}.xml");
                let xml = std::fs::read_to_string(&xml_path)
                    .unwrap_or_else(|e| panic!("item{i} {name} {xml_path}: {e}"));
                let def = parse_component(&xml, official.version)
                    .unwrap_or_else(|e| panic!("item{i} {name}: {e}"));
                built.items[i].raw_data = encode_component(&def, &mut buf);
            }
        }
        built.strings = buf.strings().to_vec();
        let re = crate::encode::encode_preserving(&built).expect("encode");
        assert_eq!(re.len(), bytes.len());
        if let Some(i) = re.iter().zip(&bytes).position(|(a, b)| a != b) {
            panic!(
                "Basic 整包在 {i} 处不一致（ours {} / official {}）",
                re.len(),
                bytes.len()
            );
        }
    }
}

#[cfg(test)]
mod table_full_tests {
    use super::*;

    /// 按官方顺序建整张 Basic 字符串表（164 项，588 条），应与官方完全一致。
    #[test]
    fn basic_full_string_table_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Basic");
        let root = "C:/Temp/fgui-baseline2/assets/Basic";
        let mut buf = WriteBuffer::new();
        buf.strict_order = true;
        buf.write_s(Some(&pkg.strings[0]));
        buf.write_s(Some(&pkg.strings[1]));
        for (i, it) in pkg.items.iter().enumerate() {
            let id = it.id.as_deref().unwrap_or("");
            let name = it.name.as_deref().unwrap_or("");
            let path = it.path.as_deref().unwrap_or("");
            buf.write_s(Some(id));
            buf.write_s(Some(name));
            buf.write_s(Some(path));
            buf.write_s(it.file.as_deref());
            for h in &it.high_res {
                buf.write_s(h.as_deref());
            }
            if let Some(b) = &it.branch {
                buf.write_s(Some(b));
            }
            for b in &it.branches {
                buf.write_s(b.as_deref());
            }
            if it.type_id == 3 {
                let xml_path = format!("{root}{path}{name}.xml");
                let xml = std::fs::read_to_string(&xml_path)
                    .unwrap_or_else(|e| panic!("item{i} {name}: {xml_path}: {e}"));
                let def = parse_component(&xml, pkg.version)
                    .unwrap_or_else(|e| panic!("item{i} {name}: parse: {e}"));
                encode_component(&def, &mut buf);
            }
        }
        let ours = buf.strings();
        assert_eq!(ours.len(), pkg.strings.len(), "字符串表长度不一致");
        assert_eq!(buf.strings(), &pkg.strings[..], "字符串表不一致");
    }

    /// 同样顺序下，164 个组件的 rawData 应全部与官方逐字节一致。
    #[test]
    fn basic_full_rawdata_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Basic");
        let root = "C:/Temp/fgui-baseline2/assets/Basic";
        let mut buf = WriteBuffer::new();
        buf.strict_order = true;
        buf.write_s(Some(&pkg.strings[0]));
        buf.write_s(Some(&pkg.strings[1]));
        let mut bad = Vec::new();
        for (i, it) in pkg.items.iter().enumerate() {
            let id = it.id.as_deref().unwrap_or("");
            let name = it.name.as_deref().unwrap_or("");
            let path = it.path.as_deref().unwrap_or("");
            buf.write_s(Some(id));
            buf.write_s(Some(name));
            buf.write_s(Some(path));
            buf.write_s(it.file.as_deref());
            for h in &it.high_res {
                buf.write_s(h.as_deref());
            }
            if let Some(b) = &it.branch {
                buf.write_s(Some(b));
            }
            for b in &it.branches {
                buf.write_s(b.as_deref());
            }
            if it.type_id == 3 {
                let xml_path = format!("{root}{path}{name}.xml");
                let xml = std::fs::read_to_string(&xml_path)
                    .unwrap_or_else(|e| panic!("item{i} {name}: {xml_path}: {e}"));
                let def = parse_component(&xml, pkg.version)
                    .unwrap_or_else(|e| panic!("item{i} {name}: parse: {e}"));
                let out = encode_component(&def, &mut buf);
                if out != it.raw_data {
                    bad.push((i, name.to_string(), out.len(), it.raw_data.len()));
                }
            }
        }
        assert_eq!(buf.strings(), &pkg.strings[..], "字符串表不一致");
        assert!(bad.is_empty(), "rawData 不一致: {bad:?}");
    }
}

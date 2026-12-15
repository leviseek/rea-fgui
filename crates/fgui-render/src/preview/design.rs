use super::*;
// 同 viewer/render/atlas.ts 的 19×9 设计态 List 标记；只在设计态绘制。
const LIST_ALPHA: [u8; 171] = [
    255, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 180, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 255, 0, 255, 0, 0, 0, 0, 0, 0, 255, 0, 0, 26, 245, 239, 157, 15, 0, 255,
    255, 255, 255, 0, 0, 0, 0, 0, 0, 255, 0, 0, 245, 43, 0, 28, 188, 0, 0, 255, 0, 255, 0, 0, 0, 0,
    0, 0, 255, 0, 0, 136, 117, 18, 0, 0, 0, 0, 255, 0, 255, 0, 0, 0, 0, 0, 0, 255, 0, 0, 2, 146,
    243, 233, 10, 0, 0, 255, 0, 255, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 39, 209, 0, 0, 255, 0,
    255, 0, 0, 0, 0, 0, 0, 255, 0, 0, 178, 29, 0, 26, 245, 0, 0, 245, 2, 255, 255, 255, 255, 255,
    255, 0, 255, 0, 0, 12, 170, 247, 245, 26, 0, 0, 111, 235,
];
fn four(raw: Option<&str>) -> [i32; 4] {
    let mut v = raw.unwrap_or_default().split(',');
    std::array::from_fn(|_| num(v.next(), 0))
}
// 与 Stage.dentedPoly 一致：每角三段，第二个采样点内收 6%。
fn contour(b: Box2, radius: i32) -> Vec<(f64, f64)> {
    let [x, y, w, h] = [b.x, b.y, b.w, b.h].map(f64::from);
    let r = f64::from(radius.max(0)).min(w / 2.).min(h / 2.);
    let mut points = Vec::with_capacity(16);
    for (cx, cy, start) in [
        (x + w - r, y + r, -1.),
        (x + w - r, y + h - r, 0.),
        (x + r, y + h - r, 1.),
        (x + r, y + r, 2.),
    ] {
        for i in 0..=3 {
            let angle = std::f64::consts::FRAC_PI_2 * (start + i as f64 / 3.);
            let length = if i == 2 { r * 0.94 } else { r };
            points.push((cx + length * angle.cos(), cy + length * angle.sin()));
        }
    }
    points
}
fn contains(points: &[(f64, f64)], x: i32, y: i32) -> bool {
    let x = f64::from(x) + 0.5;
    let y = f64::from(y) + 0.5;
    let mut inside = false;
    let mut prev = points[points.len() - 1];
    for &(ax, ay) in points {
        let (bx, by) = prev;
        if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
            inside = !inside;
        }
        prev = (ax, ay);
    }
    inside
}
impl Frame {
    fn round_box(&mut self, b: Box2, clip: Box2, radius: i32, c: [u8; 4]) {
        let area = b.clip(clip);
        let r = radius.min(b.w / 2).min(b.h / 2);
        if r <= 0 {
            self.rect(area, c);
            return;
        }
        for y in area.y..area.y + area.h {
            for x in area.x..area.x + area.w {
                let dx = (r - (x - b.x).min(b.x + b.w - 1 - x)) as f64 - 0.5;
                let dy = (r - (y - b.y).min(b.y + b.h - 1 - y)) as f64 - 0.5;
                if dx <= 0. || dy <= 0. || dx * dx + dy * dy <= (r as f64).powi(2) {
                    self.blend(x, y, c);
                }
            }
        }
    }
    pub(super) fn graph(&mut self, el: &Element, b: Box2, clip: Box2, alpha: u8) {
        let kind = el.attr("type").unwrap_or_default();
        if kind.is_empty() && el.attr("fillColor").is_none() && el.attr("lineColor").is_none() {
            return;
        }
        let mut fill = color(el.attr("fillColor").unwrap_or(if kind.is_empty() {
            "#00000000"
        } else {
            "#ffffff"
        }));
        fill[3] = mul(fill[3], alpha);
        let mut edge = color(el.attr("lineColor").unwrap_or("#000000"));
        edge[3] = mul(edge[3], alpha);
        let ls = num(el.attr("lineSize"), 1).max(0);
        let radius = num(el.attr("corner"), 0);
        let Box2 { x, y, w, h } = b;
        if w <= 0 || h <= 0 {
            return;
        }
        if matches!(kind, "ellipse" | "eclipse") {
            let a = b.clip(clip);
            for py in a.y..a.y + a.h {
                for px in a.x..a.x + a.w {
                    let inside = |pad: i32| {
                        // 外沿与空心环保留 0.1px 的笔触偏移。实心图形的填充覆盖内沿，避免留下描边色的细缝。
                        let inset = if pad > 0 && w.max(h) <= 16 { 0.0 } else { 0.2 };
                        let (rx, ry) = ((w - 2 * pad) as f64 - inset, (h - 2 * pad) as f64 - inset);
                        rx > 0.
                            && ry > 0.
                            && (((px - x) * 2 + 1 - w) as f64 / rx).powi(2)
                                + (((py - y) * 2 + 1 - h) as f64 / ry).powi(2)
                                <= 1.
                    };
                    if inside(0) {
                        self.blend(px, py, if inside(ls) { fill } else { edge });
                    }
                }
            }
            return;
        }
        if !matches!(kind, "rect" | "") {
            self.warnings.insert(format!("graph {kind}"));
            return;
        }
        let inner = Box2 {
            x: x + ls,
            y: y + ls,
            w: w - 2 * ls,
            h: h - 2 * ls,
        };
        if radius > 0 {
            let area = b.clip(clip);
            let outer = contour(b, radius);
            let inner = (ls > 0 && inner.w > 0 && inner.h > 0).then(|| contour(inner, radius - ls));
            for py in area.y..area.y + area.h {
                for px in area.x..area.x + area.w {
                    if contains(&outer, px, py) {
                        let in_fill =
                            ls == 0 || inner.as_ref().is_some_and(|p| contains(p, px, py));
                        self.blend(px, py, if in_fill { fill } else { edge });
                    }
                }
            }
            return;
        }
        self.round_box(inner, clip, radius, fill);
        if ls > 0 {
            for side in [
                Box2 { x, y, w, h: ls },
                Box2 {
                    x,
                    y: y + h - ls,
                    w,
                    h: ls,
                },
                Box2 {
                    x,
                    y: y + ls,
                    w: ls,
                    h: h - 2 * ls,
                },
                Box2 {
                    x: x + w - ls,
                    y: y + ls,
                    w: ls,
                    h: h - 2 * ls,
                },
            ] {
                self.rect(side.clip(clip), edge);
            }
        }
    }
    pub(super) fn scroll(&mut self, el: &Element, b: Box2, clip: Box2, content: i32) {
        if el.attr("overflow") != Some("scroll")
            || el.attr("scrollBar") == Some("hidden")
            || num(el.attr("scrollBarFlags"), 0) & 4 != 0
        {
            return;
        }
        let root = el.name == "component";
        if root && el.attr("scrollBar") == Some("auto") && content <= b.h {
            return;
        }
        let both = el.attr("scroll") == Some("both");
        let track = [63, 63, 63, 255];
        let x = b.x + b.w - 12;
        let h = b.h - if both { 12 } else { 0 };
        if !root || el.attr("scroll") != Some("horizontal") {
            self.rect(
                clip.clip(Box2 {
                    x,
                    y: b.y,
                    w: 12,
                    h,
                }),
                track,
            );
            if content > h && h > 0 {
                let grip = ((h as f64 * h as f64 / content as f64).round() as i32).max(20);
                self.round_box(
                    Box2 {
                        x: x + 1,
                        y: b.y + 1,
                        w: 10,
                        h: grip - 2,
                    },
                    clip,
                    5,
                    [80, 80, 80, 255],
                );
            }
        }
        if both {
            let [_, _, left, right] = four(el.attr("scrollBarMargin"));
            self.rect(
                clip.clip(Box2 {
                    x: b.x + left,
                    y: b.y + h,
                    w: b.w - left - right - 12,
                    h: 12,
                }),
                track,
            );
        }
    }
}
impl Scene<'_> {
    pub(super) fn list(&mut self, el: &Element, b: Box2, clip: Box2, alpha: u8) {
        let [mt, mb, ml, mr] = four(el.attr("margin"));
        let scroll = el.attr("overflow") == Some("scroll");
        let horizontal = self.renderer.live_lists.is_some()
            && scroll
            && matches!(el.attr("scroll"), Some("horizontal" | "hz"));
        let bars = scroll
            && el.attr("scrollBar") != Some("hidden")
            && num(el.attr("scrollBarFlags"), 0) & 4 == 0;
        let width = b.w - ml - mr - if scroll && !horizontal { 12 } else { 0 };
        let both = bars && el.attr("scroll") == Some("both");
        let height = b.h - mt - mb - if both || (horizontal && bars) { 12 } else { 0 };
        let content_clip = clip.clip(Box2 {
            x: b.x + ml,
            y: b.y + mt,
            w: b.w - ml - mr - if both { 12 } else { 0 },
            h: height,
        });
        let interactive = self.renderer.live_lists.is_some()
            && !self.local_layer
            && self.stack.len() == self.path.len()
            && alpha > 0
            && !matches!(el.attr("touchable"), Some("false" | "0"));
        let mut state = if interactive {
            self.renderer
                .live_lists
                .as_mut()
                .and_then(|l| l.states.remove(&self.path))
                .unwrap_or_default()
        } else {
            Default::default()
        };
        state.horizontal = horizontal;
        state.mode = match el.attr("selectionMode") {
            Some("multiple") => super::SelectionMode::Multiple,
            Some("multipleSingleClick" | "multiple_singleclick") => super::SelectionMode::Toggle,
            Some("none") => super::SelectionMode::None,
            _ => super::SelectionMode::Single,
        };
        state.order.clear();
        if interactive {
            self.renderer.add_row_hit(
                content_clip,
                super::RowHit {
                    path: self.path.clone(),
                    item: None,
                    expanded: None,
                },
            );
        }
        let mut hidden_below = None;
        let row = el.attr("layout") == Some("row");
        let flow = el.attr("layout") == Some("flow_hz");
        let vertical = el.attr("layout") == Some("flow_vt");
        let mut column_w = 0;
        let preview = self
            .renderer
            .list_selection
            .as_ref()
            .filter(|(id, _)| self.stack.len() == 1 && el.attr("id") == Some(id.as_str()))
            .map(|(_, index)| *index);
        let automatic = el.attr("autoItemSize") != Some("false");
        let lines = num(el.attr("lineGap"), 0);
        let cols = num(el.attr("colGap"), if flow || vertical { 0 } else { lines });
        let mut x = 0i32;
        let mut y = 0i32;
        let mut line_h = 0;
        let mut bottom = 0;
        let mut right = 0;
        let tree = el.name == "tree" || matches!(el.attr("treeView"), Some("true" | "1"));
        let mut index = 0;
        let mut items = el.elems().filter(|e| e.name == "item").peekable();
        while let Some(item) = items.next() {
            let item_index = index;
            index += 1;
            let depth = num(item.attr("level"), 0);
            let branch = tree
                && items
                    .peek()
                    .is_some_and(|next| num(next.attr("level"), 0) > depth);
            let expanded = branch
                && (!interactive
                    || state
                        .expanded
                        .get(&item_index)
                        .copied()
                        .unwrap_or(!matches!(item.attr("expanded"), Some("false" | "0"))));
            if interactive && tree {
                if hidden_below.is_some_and(|level| depth > level) {
                    continue;
                }
                hidden_below = (branch && !expanded).then_some(depth);
            }
            if self.remaining == 0 {
                self.frame.warnings.insert("node limit".into());
                break;
            }
            self.remaining -= 1;
            let url = item
                .attr("url")
                .filter(|x| !x.is_empty())
                .or_else(|| el.attr("defaultItem"))
                .unwrap_or_default();
            let child = url
                .strip_prefix("ui://")
                .and_then(|u| u.split_at_checked(8))
                .and_then(|(pkg, id)| {
                    let pkg = self.project.package_by_id(pkg)?;
                    Some((pkg, self.project.load_component(pkg, id).ok()?))
                });
            let Some((pkg, c)) = child else {
                self.frame.warnings.insert(format!("list item {url}"));
                continue;
            };
            if interactive {
                state.order.push(item_index);
            }
            let [mut w, mut h] = pair(c.doc.root.attr("size"));
            let natural = natural_size(&mut self.renderer.fonts, &c, [w, h], item.attr("title"));
            w = w.max(natural[0]);
            h = h.max(natural[1]);
            // 列表按实例控制器页计算满宽占位层的高度，再推进下一项。
            if let Some(raw) = item.attr("controllers") {
                let parts = raw.split(',').collect::<Vec<_>>();
                for gear in c
                    .doc
                    .root
                    .elems()
                    .filter(|e| e.name == "displayList")
                    .flat_map(Element::elems)
                    .flat_map(Element::elems)
                    .filter(|e| e.name == "gearSize")
                {
                    let Some(page) = parts
                        .chunks_exact(2)
                        .find(|p| Some(p[0]) == gear.attr("controller"))
                        .map(|p| p[1])
                    else {
                        continue;
                    };
                    let value = gear
                        .attr("pages")
                        .and_then(|s| s.split(',').position(|v| v == page))
                        .and_then(|i| gear.attr("values")?.split('|').nth(i))
                        .filter(|s| !s.is_empty())
                        .or_else(|| gear.attr("default"));
                    let [gw, gh] = pair(value);
                    if gw == w && gh > h {
                        h = gh;
                    }
                }
            }
            if automatic && !row && !flow && !vertical {
                w = width;
            }
            if automatic && row {
                h = height;
            }
            if vertical && y > 0 && y + h > height {
                y = 0;
                x = (x + column_w + cols).clamp(-1_000_000, 1_000_000);
                column_w = 0;
            }
            if vertical {
                column_w = column_w.max(w);
            }
            if flow && x > 0 && x + w > width {
                x = 0;
                y += line_h + lines;
                line_h = 0;
            }
            let area = Box2 {
                x: b.x + ml + x - state.offset[0],
                y: b.y + mt + y - state.offset[1],
                w,
                h,
            };
            if area.clip(content_clip).h > 0 && area.clip(content_clip).w > 0 {
                let row_key = if interactive {
                    self.renderer.add_row_hit(
                        area.clip(content_clip),
                        super::RowHit {
                            path: self.path.clone(),
                            item: Some(item_index),
                            expanded: branch.then_some(expanded),
                        },
                    )
                } else {
                    None
                };
                let first = x == 0 && y == 0;
                let mut row_pages = std::collections::BTreeMap::new();
                let mut instance;
                let host = if tree {
                    instance = item.clone();
                    let level = item.attr("level").unwrap_or("0").parse::<i32>().ok();
                    if let Some(lv) = level {
                        let shift = lv.saturating_mul(num(el.attr("indent"), 0)).clamp(0, 65536);
                        instance.set_attr("indent", &shift.to_string());
                    }
                    let parent = level
                        .zip(items.peek().map(|e| num(e.attr("level"), 0)))
                        .is_some_and(|(a, b)| b > a);
                    let mut controllers = item.attr("controllers").unwrap_or_default().to_owned();
                    for name in c
                        .doc
                        .root
                        .elems()
                        .filter(|e| e.name == "controller")
                        .filter_map(|e| e.attr("name"))
                    {
                        let on = match name {
                            "leaf" => !parent,
                            "expanded" | "expaned" => {
                                if interactive {
                                    expanded
                                } else {
                                    parent
                                }
                            }
                            _ => continue,
                        };
                        if !controllers.is_empty() {
                            controllers.push(',');
                        }
                        controllers.push_str(name);
                        if interactive {
                            row_pages
                                .insert(name.to_owned(), if on { "1" } else { "0" }.to_owned());
                        }
                        controllers.push_str(if on { ",1" } else { ",0" });
                    }
                    instance.set_attr("controllers", &controllers);
                    &instance
                } else {
                    item
                };
                let mut selected;
                let active = if state.anchor.is_some() {
                    state.selected.contains(&item_index)
                } else {
                    preview.map_or_else(
                        || {
                            first
                                && el
                                    .attr("selectionController")
                                    .is_some_and(|s| !s.is_empty())
                        },
                        |i| i == item_index,
                    )
                };
                let host = if active {
                    selected = host.clone();
                    for ctrl in c.doc.root.elems().filter(|e| e.name == "controller") {
                        let pages = ctrl
                            .attr("pages")
                            .unwrap_or_default()
                            .split(',')
                            .collect::<Vec<_>>();
                        if let Some(page) = pages.chunks_exact(2).find(|p| p[1] == "down") {
                            let mut values =
                                host.attr("controllers").unwrap_or_default().to_owned();
                            if !values.is_empty() {
                                values.push(',');
                            }
                            values.push_str(ctrl.attr("name").unwrap_or_default());
                            values.push(',');
                            values.push_str(page[0]);
                            selected.set_attr("controllers", &values);
                            if interactive {
                                row_pages.insert(
                                    ctrl.attr("name").unwrap_or_default().to_owned(),
                                    page[0].to_owned(),
                                );
                            }
                            break;
                        }
                    }
                    &selected
                } else {
                    host
                };
                if let Some(key) = row_key {
                    self.rows.push(super::RowContext {
                        key,
                        clip: area.clip(content_clip),
                        depth: self.path.len() + 1,
                        pages: row_pages,
                    });
                    self.path.push(item_index);
                    if let Some(motions) = self.local_motions.get(&self.path) {
                        let sample = crate::Transition::sample_many(&c, motions);
                        self.motion = motions.clone();
                        self.component(pkg, &sample, area, content_clip, Some(host), alpha);
                    } else {
                        self.component(pkg, &c, area, content_clip, Some(host), alpha);
                    }
                    self.path.pop();
                    self.rows.pop();
                } else {
                    let list_index = self.path.pop();
                    self.component(pkg, &c, area, content_clip, Some(host), alpha);
                    if let Some(index) = list_index {
                        self.path.push(index);
                    }
                }
            }
            right = right.max(x + w);
            bottom = bottom.max(y + h);
            if row || flow {
                x = (x + w + cols).clamp(-1_000_000, 1_000_000);
                line_h = line_h.max(h);
            } else {
                y = (y + h + lines).clamp(-1_000_000, 1_000_000);
            }
        }
        if interactive {
            let x_scroll = horizontal || el.attr("scroll") == Some("both");
            let viewport = [
                (b.w - ml - mr - if both { 12 } else { 0 }).max(0),
                height.max(0),
            ];
            let extent = [right, bottom];
            state.limit = [
                if scroll && x_scroll {
                    (right - viewport[0]).max(0)
                } else {
                    0
                },
                if scroll && !horizontal {
                    (bottom - viewport[1]).max(0)
                } else {
                    0
                },
            ];
            let previous = state.offset;
            for axis in 0..2 {
                let limit = state.limit[axis];
                let span = viewport[axis];
                state.offset[axis] = state.offset[axis].min(limit);
                if !bars || span <= 0 || limit == 0 {
                    continue;
                }
                let thumb = ((i64::from(span) * i64::from(span) / i64::from(extent[axis])) as i32)
                    .clamp(8.min(span), span);
                let pos = (i64::from(span - thumb) * i64::from(state.offset[axis])
                    / i64::from(limit)) as i32;
                let rect = |start, length| {
                    if axis == 0 {
                        Box2 {
                            x: b.x + ml + start,
                            y: b.y + b.h - mb - 10,
                            w: length,
                            h: 8,
                        }
                    } else {
                        Box2 {
                            x: b.x + b.w - mr - 10,
                            y: b.y + mt + start,
                            w: 8,
                            h: length,
                        }
                    }
                };
                self.frame
                    .rect(rect(0, span).clip(clip), [42, 51, 64, alpha]);
                self.frame
                    .rect(rect(pos, thumb).clip(clip), [131, 153, 176, alpha]);
                if let Some(key) = self.renderer.add_row_hit(
                    rect(pos, thumb).clip(clip),
                    super::RowHit {
                        path: self.path.clone(),
                        item: None,
                        expanded: None,
                    },
                ) {
                    if let Some(lists) = &mut self.renderer.live_lists {
                        lists.thumbs.insert(
                            key,
                            super::drag::Thumb {
                                axis,
                                travel: span - thumb,
                            },
                        );
                    }
                }
            }
            if previous != state.offset {
                self.renderer.lists_changed = true;
            }
            if let Some(lists) = &mut self.renderer.live_lists {
                lists.states.insert(self.path.clone(), state);
            }
            return;
        }
        for (i, a) in LIST_ALPHA.iter().enumerate() {
            let x = b.x + (b.w - 18).div_euclid(2) + (i % 19) as i32;
            let y = b.y + 5 + (i / 19) as i32;
            if x >= clip.x && x < clip.x + clip.w && y >= clip.y && y < clip.y + clip.h {
                self.frame.blend(x, y, [0, 0, 0, mul(*a, alpha)]);
            }
        }
        self.frame.scroll(el, b, clip, mt + bottom + mb);
    }
}

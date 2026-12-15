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
                        let (rx, ry) = ((w - 2 * pad) as f64, (h - 2 * pad) as f64);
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
            let radius = radius.min(w / 2).min(h / 2);
            for py in area.y..area.y + area.h {
                for px in area.x..area.x + area.w {
                    let dx = (px - x).min(x + w - 1 - px);
                    let dy = (py - y).min(y + h - 1 - py);
                    let inside = |inset: i32| {
                        if dx < inset || dy < inset {
                            return false;
                        }
                        let r = (radius - inset).max(0) as f64;
                        let u = (radius - dx).max(0) as f64;
                        let v = (radius - dy).max(0) as f64;
                        u * u + v * v <= r * r
                    };
                    if inside(0) {
                        self.blend(px, py, if inside(ls) { fill } else { edge });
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
        let width = b.w - ml - mr - if scroll { 12 } else { 0 };
        let height = b.h - mt - mb;
        let content_clip = clip.clip(Box2 {
            x: b.x + ml,
            y: b.y + mt,
            w: b.w - ml - mr,
            h: height,
        });
        let row = el.attr("layout") == Some("row");
        let flow = el.attr("layout") == Some("flow_hz");
        let automatic = el.attr("autoItemSize") != Some("false");
        let lines = num(el.attr("lineGap"), 0);
        let cols = num(el.attr("colGap"), if flow { 0 } else { lines });
        let mut x = 0i32;
        let mut y = 0i32;
        let mut line_h = 0;
        let mut bottom = 0;
        for item in el.elems().filter(|e| e.name == "item") {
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
            let [mut w, mut h] = pair(c.doc.root.attr("size"));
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
            if automatic && !row && !flow {
                w = width;
            }
            if automatic && row {
                h = height;
            }
            if flow && x > 0 && x + w > width {
                x = 0;
                y += line_h + lines;
                line_h = 0;
            }
            let area = Box2 {
                x: b.x + ml + x,
                y: b.y + mt + y,
                w,
                h,
            };
            if area.clip(content_clip).h > 0 && area.clip(content_clip).w > 0 {
                self.component(pkg, &c, area, content_clip, Some(item), alpha);
            }
            bottom = bottom.max(y + h);
            if row || flow {
                x = (x + w + cols).clamp(-1_000_000, 1_000_000);
                line_h = line_h.max(h);
            } else {
                y = (y + h + lines).clamp(-1_000_000, 1_000_000);
            }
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

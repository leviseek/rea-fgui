mod affine;
mod design;
mod drag;
pub(crate) mod movieclip;
mod scroll;
mod skeleton;
use crate::{nine_slice, text::Fonts};
use fgui_model::{Component, Package, Project, ResourceInfo};
use fgui_xml::Element;
use image::{Rgba, RgbaImage};
use resvg::{tiny_skia, usvg};
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::Arc,
};

/// 顶层 displayList 的命中区域，按绘制顺序排列。嵌套内容属于它的实例。
#[derive(Default)]
pub struct HitMap(Vec<(usize, Box2)>);
impl HitMap {
    pub fn hit_test(&self, x: f32, y: f32) -> Option<usize> {
        self.hits_at(x, y).next()
    }
    /// Front to back, so editing policy can pass through locked layers.
    pub fn hits_at(&self, x: f32, y: f32) -> impl Iterator<Item = usize> + '_ {
        self.0
            .iter()
            .rev()
            .filter(move |(_, b)| {
                x >= b.x as f32
                    && y >= b.y as f32
                    && x < (b.x + b.w) as f32
                    && y < (b.y + b.h) as f32
            })
            .map(|(i, _)| *i)
    }
    pub fn rects(&self) -> impl Iterator<Item = (usize, [i32; 4])> + '_ {
        self.0.iter().map(|(i, b)| (*i, [b.x, b.y, b.w, b.h]))
    }
    pub fn rect(&self, index: usize) -> Option<[i32; 4]> {
        self.0
            .iter()
            .find(|(i, _)| *i == index)
            .map(|(_, b)| [b.x, b.y, b.w, b.h])
    }
}
pub struct Frame {
    pub hits: HitMap,
    pub pixels: RgbaImage,
    pub warnings: BTreeSet<String>,
}
#[derive(Default)]
struct ListState {
    selected: BTreeSet<usize>,
    anchor: Option<usize>,
    // Includes off-screen rows but excludes collapsed descendants and missing templates.
    order: Vec<usize>,
    mode: SelectionMode,
    expanded: HashMap<usize, bool>,
    offset: [i32; 2],
    limit: [i32; 2],
    horizontal: bool,
    space: affine::Space,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum SelectionMode {
    #[default]
    Single,
    Multiple,
    Toggle,
    None,
}
impl ListState {
    fn select(&mut self, index: usize, ctrl: bool, shift: bool) {
        if self.mode == SelectionMode::None {
            return;
        }
        if self.mode != SelectionMode::Single {
            if shift {
                if let Some(anchor) = self.anchor.filter(|i| self.order.binary_search(i).is_ok()) {
                    if !ctrl {
                        self.selected.clear();
                    }
                    let range = anchor.min(index)..=anchor.max(index);
                    self.selected
                        .extend(self.order.iter().copied().filter(|i| range.contains(i)));
                    return;
                }
            }
            if ctrl || self.mode == SelectionMode::Toggle {
                if !self.selected.remove(&index) {
                    self.selected.insert(index);
                }
                self.anchor = Some(index);
                return;
            }
        }
        self.selected.clear();
        self.selected.insert(index);
        self.anchor = Some(index);
    }
}
#[derive(Clone)]
struct RowHit {
    path: Vec<usize>,
    item: Option<usize>,
    expanded: Option<bool>,
}
#[derive(Clone)]
struct PageBinding {
    controller: String,
    ids: Vec<String>,
    index: usize,
    axis: usize,
    span: i32,
}
impl PageBinding {
    fn read(
        root: &Element,
        pages: &std::collections::BTreeMap<String, String>,
        el: &Element,
        view: &Element,
        area: Box2,
    ) -> Option<Self> {
        if view.attr("overflow") != Some("scroll") || num(view.attr("scrollBarFlags"), 0) & 8 == 0 {
            return None;
        }
        let name = el.attr("pageController")?;
        let selected = pages.get(name)?;
        let ctl = root
            .elems()
            .find(|v| v.name == "controller" && v.attr("name") == Some(name))?;
        let ids: Vec<String> = ctl
            .attr("pages")?
            .split(',')
            .step_by(2)
            .map(str::to_owned)
            .collect();
        let index = ids.iter().position(|id| id == selected)?;
        let axis = usize::from(!matches!(view.attr("scroll"), Some("horizontal" | "hz")));
        let mut span = [area.w, area.h][axis].max(1);
        if matches!(el.name.as_str(), "list" | "tree") {
            let [mt, mb, ml, mr] = design::four(el.attr("margin"));
            span = (span - if axis == 0 { ml + mr } else { mt + mb }).max(1);
        }
        Some(Self {
            controller: name.into(),
            ids,
            index,
            axis,
            span,
        })
    }
    fn offset(&self) -> i32 {
        self.span.saturating_mul(self.index as i32)
    }
}
impl LiveLists {
    fn bind_page(&mut self, path: &[usize], binding: Option<PageBinding>) {
        let Some(binding) = binding else {
            self.bindings.remove(path);
            return;
        };
        let changed = self.bindings.get(path).is_none_or(|b| {
            b.index != binding.index
                || b.controller != binding.controller
                || b.ids != binding.ids
                || b.span != binding.span
                || b.axis != binding.axis
        });
        if changed {
            self.states.entry(path.to_vec()).or_default().offset[binding.axis] = binding.offset();
        }
        self.bindings.insert(path.to_vec(), binding);
    }
    fn turn_page(&mut self, path: &[usize], delta: Option<f32>) -> bool {
        let Some(b) = self.bindings.get_mut(path) else {
            return false;
        };
        let Some(state) = self.states.get_mut(path) else {
            return false;
        };
        let limit = state.limit[b.axis];
        let max = ((limit as i64 + b.span as i64 - 1) / b.span as i64) as usize;
        let max = max.min(b.ids.len() - 1);
        let target = match delta {
            Some(n) if n > 0. => b.index + 1,
            Some(n) if n < 0. => b.index.saturating_sub(1),
            Some(_) => return false,
            None => ((state.offset[b.axis] as f64 / b.span as f64).round() as usize).max(
                if state.offset[b.axis] == limit {
                    max
                } else {
                    0
                },
            ),
        }
        .min(max);
        state.offset[b.axis] = b.span.saturating_mul(target as i32).min(limit);
        if target == b.index {
            return false;
        }
        b.index = target;
        let mut parent = path.to_vec();
        parent.pop();
        self.page_events
            .push((parent, b.controller.clone(), b.ids[target].clone()));
        true
    }
}
/// Only enabled by the runtime preview. Paths are instance indices, not resource IDs.
#[derive(Default)]
struct LiveLists {
    visible: BTreeSet<Vec<usize>>,
    gestures: drag::Gestures,
    thumbs: HashMap<usize, drag::Thumb>,
    states: HashMap<Vec<usize>, ListState>,
    bindings: HashMap<Vec<usize>, PageBinding>,
    page_events: Vec<(Vec<usize>, String, String)>,
    hits: HashMap<usize, RowHit>,
    pressed: Option<(Vec<usize>, usize)>,
}
impl Renderer {
    pub fn draw_dropdown(
        &mut self,
        frame: &mut Frame,
        combo: &Element,
        rect: [i32; 4],
        first: usize,
        selected: usize,
        row: i32,
    ) {
        if row <= 0 {
            return;
        }
        let [x, y, w, h] = rect;
        let bounds = Box2 {
            x: 0,
            y: 0,
            w: frame.pixels.width() as i32,
            h: frame.pixels.height() as i32,
        };
        for (n, item) in combo
            .elems()
            .filter(|e| e.name == "item")
            .skip(first)
            .take((h / row).max(0) as usize)
            .enumerate()
        {
            let area = Box2 {
                x,
                y: y + n as i32 * row,
                w,
                h: row,
            };
            let clip = bounds.clip(area);
            let active = n + first == selected;
            frame.rect(
                clip,
                if active {
                    [34, 100, 82, 255]
                } else {
                    [38, 56, 77, 255]
                },
            );
            let mut style = item.clone();
            style.set_attr("fontSize", "12");
            style.set_attr("vAlign", "middle");
            style.set_attr("singleLine", "true");
            self.fonts.draw(
                frame,
                &style,
                item.attr("title").unwrap_or_default(),
                Box2 {
                    x: x + 6,
                    w: (w - 10).max(0),
                    ..area
                },
                clip,
                [238, 244, 255, 255],
            );
        }
    }
    pub fn enable_runtime_lists(&mut self) {
        self.live_lists = Some(LiveLists::default());
    }
    pub fn take_page_events(&mut self) -> Vec<(Vec<usize>, String, String)> {
        self.live_lists
            .as_mut()
            .map(|l| std::mem::take(&mut l.page_events))
            .unwrap_or_default()
    }
    pub fn scroll_list(&mut self, point: [f32; 2], pixels: f32) -> bool {
        self.scroll_list_delta(point, [0., pixels])
    }
    pub fn scroll_list_delta(&mut self, point: [f32; 2], delta: [f32; 2]) -> bool {
        let Some(lists) = &mut self.live_lists else {
            return false;
        };
        let Some(hit) = self
            .runtime_hits
            .hit_test(point[0], point[1])
            .and_then(|k| lists.hits.get(&k))
        else {
            return false;
        };
        let chain = lists.chain(&hit.path);
        lists.gestures = drag::Gestures::default();
        for path in chain {
            if let Some(binding) = lists.bindings.get(&path) {
                let delta = if binding.axis == 0 && delta[0] == 0. {
                    delta[1]
                } else {
                    delta[binding.axis]
                };
                if lists.turn_page(&path, Some(delta)) {
                    lists.pressed = None;
                    return true;
                }
                continue;
            }
            let state = lists.states.get_mut(&path).unwrap();
            let mut delta = delta;
            if state.horizontal && delta[0] == 0. {
                delta = [delta[1], 0.];
            }
            let previous = state.offset;
            for (axis, d) in delta.into_iter().enumerate() {
                state.offset[axis] = previous[axis]
                    .saturating_add(d.round() as i32)
                    .clamp(0, state.limit[axis]);
            }
            if previous != state.offset {
                lists.pressed = None;
                return true;
            }
        }
        false
    }
    pub fn list_pointer(&mut self, point: Option<[f32; 2]>, event: &str) -> bool {
        self.list_pointer_modified(point, event, false, false)
    }
    pub fn list_pointer_modified(
        &mut self,
        point: Option<[f32; 2]>,
        event: &str,
        ctrl: bool,
        shift: bool,
    ) -> bool {
        let Some(lists) = &mut self.live_lists else {
            return false;
        };
        let row = point
            .and_then(|[x, y]| self.runtime_hits.hit_test(x, y))
            .and_then(|k| lists.hits.get(&k));
        match event {
            "down" => lists.pressed = row.and_then(|r| Some((r.path.clone(), r.item?))),
            "cancel" => lists.pressed = None,
            "up" => {
                let Some((path, index)) = lists.pressed.take() else {
                    return false;
                };
                let Some(hit) = row.filter(|r| r.path == path && r.item == Some(index)) else {
                    return false;
                };
                let state = lists.states.entry(path).or_default();
                state.select(index, ctrl, shift);
                if let Some(expanded) = hit.expanded {
                    state.expanded.insert(index, !expanded);
                }
                return state.mode != SelectionMode::None || hit.expanded.is_some();
            }
            _ => {}
        }
        false
    }
    fn add_row_hit(&mut self, area: Box2, hit: RowHit) -> Option<usize> {
        if area.w <= 0 || area.h <= 0 {
            return None;
        }
        if let Some(lists) = &mut self.live_lists {
            // Button keys are display indices or descending from usize::MAX.
            let key = usize::MAX / 2 + lists.hits.len();
            lists.hits.insert(key, hit);
            self.runtime_hits.push(key, area);
            return Some(key);
        }
        None
    }
}
/// Overlay geometry is in root component coordinates. The full instance path disambiguates reused templates.
pub struct PreviewField {
    pub path: Vec<usize>,
    pub rect: [i32; 4],
    pub prompt: String,
    pub text: String,
    pub password: bool,
    pub limit: usize,
    pub restrict: String,
    pub multiline: bool,
}
#[derive(Default)]
pub struct Renderer {
    /// Root display indices retained by the editor and opacity for the rest.
    /// Appended drag-preview objects remain visible. Runtime renderers leave this unset.
    pub editor_isolation: Option<(Vec<bool>, u8)>,
    /// Opaque TestView backdrop. Design previews use the default dark canvas.
    pub backdrop: Option<[u8; 3]>,
    pub preview_fields: Vec<PreviewField>,
    /// Read-only localized child snapshots owned by a single runtime preview.
    pub preview_components: HashMap<PathBuf, Element>,
    live_lists: Option<LiveLists>,
    lists_changed: bool,
    /// Runtime-only instance paths use display-list indices at each nesting level.
    pub button_states: HashMap<Vec<usize>, (usize, &'static str)>,
    pub panel_pages: HashMap<Vec<usize>, std::collections::BTreeMap<String, String>>,
    pub runtime_hits: affine::RuntimeHits,
    pub widget_paths: HashMap<Vec<usize>, usize>,
    pub widget_values: HashMap<Vec<usize>, Element>,
    /// Transient editor selection in a root list; nested components keep their design state.
    pub list_selection: Option<(String, usize)>,
    images: HashMap<PathBuf, Arc<RgbaImage>>,
    movies: HashMap<PathBuf, Result<movieclip::MovieClip, String>>,
    rigs: HashMap<PathBuf, Result<skeleton::Rig, String>>,
    movie_time: Option<u64>,
    next_movieclip: Option<u64>,
    fonts: Fonts,
}
#[derive(Clone, Copy)]
pub(crate) struct Box2 {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Box2 {
    pub fn clip(self, b: Self) -> Self {
        let x = self.x.max(b.x);
        let y = self.y.max(b.y);
        Self {
            x,
            y,
            w: ((self.x + self.w).min(b.x + b.w) - x).max(0),
            h: ((self.y + self.h).min(b.y + b.h) - y).max(0),
        }
    }
}
/// Unscaled pixel-space rays: a quarter turn stays 90 degrees on non-square images.
#[derive(Clone, Copy)]
struct RadialFill {
    origin: [f64; 2],
    start: f64,
    sweep: f64,
    clockwise: bool,
}
impl RadialFill {
    fn new(b: Box2, method: &str, origin: u8, clockwise: bool, amount: f64) -> Option<Self> {
        use std::f64::consts::FRAC_PI_2 as q;
        let id = usize::from(origin.min(3));
        // Clockwise positive in screen coordinates. For 90/180 degrees the
        // opposite direction starts at the other boundary of the same sector.
        let (pivot, start, turns) = match method {
            "radial90" => (
                [[0., 0.], [1., 0.], [0., 1.], [1., 1.]][id],
                [0., 1., 3., 2.][id],
                1.,
            ),
            "radial180" => (
                [[0.5, 0.], [0.5, 1.], [0., 0.5], [1., 0.5]][id],
                [0., 2., 3., 1.][id],
                2.,
            ),
            "radial360" => ([0.5, 0.5], [3., 1., 2., 0.][id], 4.),
            _ => return None,
        };
        if !amount.is_finite() || amount >= 1. {
            return None;
        }
        let start = (start + if clockwise || turns == 4. { 0. } else { turns }) * q;
        Some(Self {
            origin: [
                b.x as f64 + pivot[0] * b.w as f64,
                b.y as f64 + pivot[1] * b.h as f64,
            ],
            start,
            sweep: turns * q * amount.max(0.),
            clockwise,
        })
    }
    fn contains(self, x: f64, y: f64) -> bool {
        if self.sweep <= 0. {
            return false;
        }
        let dx = x - self.origin[0];
        let dy = y - self.origin[1];
        if dx == 0. && dy == 0. {
            return true;
        }
        let a = dy.atan2(dx) - self.start;
        let directed = if self.clockwise { a } else { -a };
        directed.rem_euclid(std::f64::consts::TAU) <= self.sweep + 1e-12
    }
}
#[cfg(test)]
#[test]
fn radial_corners_edges_and_direction() {
    let b = Box2 {
        x: 10,
        y: 20,
        w: 80,
        h: 40,
    };
    let mask = |method, origin, cw, f| RadialFill::new(b, method, origin, cw, f).unwrap();
    let full = mask("radial360", 0, true, 0.25);
    assert!(full.contains(60., 30.) && !full.contains(40., 30.) && !full.contains(60., 50.));
    let back = mask("radial360", 0, false, 0.25);
    assert!(back.contains(40., 30.) && !back.contains(60., 30.));
    let corner = mask("radial90", 0, true, 0.5);
    assert!(corner.contains(40., 30.) && !corner.contains(20., 50.));
    let edge = mask("radial180", 0, false, 0.5);
    assert!(edge.contains(20., 33.) && !edge.contains(70., 33.));
    for kind in ["radial90", "radial180", "radial360"] {
        for origin in 0..4 {
            assert!(!mask(kind, origin, false, 0.).contains(50., 40.));
            assert!(RadialFill::new(b, kind, origin, true, 1.).is_none());
        }
    }
}
/// Crop destination pixels, retaining the complete source UV range for the sprite.
fn linear_fill(bounds: Box2, clip: Box2, method: &str, amount: f64, reverse: bool) -> Box2 {
    let mut area = bounds;
    let fraction = if amount.is_finite() {
        amount.clamp(0., 1.)
    } else {
        1.
    };
    match method {
        "horizontal" => {
            area.w = (bounds.w as f64 * fraction).round() as i32;
            if reverse {
                area.x += bounds.w - area.w;
            }
        }
        "vertical" => {
            area.h = (bounds.h as f64 * fraction).round() as i32;
            if reverse {
                area.y += bounds.h - area.h;
            }
        }
        _ => return clip,
    }
    clip.clip(area)
}
#[cfg(test)]
#[test]
fn linear_fill_keeps_origin_and_parent_clip() {
    let bounds = Box2 {
        x: 8,
        y: 4,
        w: 40,
        h: 20,
    };
    let clip = Box2 {
        x: 10,
        y: 6,
        w: 35,
        h: 18,
    };
    let right = linear_fill(bounds, clip, "horizontal", 0.25, true);
    assert_eq!((right.x, right.y, right.w, right.h), (38, 6, 7, 18));
    let top = linear_fill(bounds, clip, "vertical", 0.5, false);
    assert_eq!((top.x, top.y, top.w, top.h), (10, 6, 35, 8));
    assert_eq!(linear_fill(bounds, clip, "horizontal", 0., false).w, 0);
}
pub(crate) fn num(s: Option<&str>, default: i32) -> i32 {
    s.and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .map(|n| n.round_ties_even().clamp(-65536., 65536.) as i32)
        .unwrap_or(default)
}
fn template_defaults(mut text: &str) -> String {
    let mut out = String::new();
    while let Some((prefix, rest)) = text.split_once('{') {
        let Some((var, tail)) = rest.split_once('}') else {
            break;
        };
        out.push_str(prefix);
        if let Some((_, value)) = var.split_once('=') {
            out.push_str(value);
        }
        text = tail;
    }
    out.push_str(text);
    out
}
// Designer 6.1.4: only four-field percent pages use the parent dimensions.
fn page_xy(gear: &Element, raw: &str, parent: [i32; 2]) -> [i32; 2] {
    if matches!(gear.attr("positionsInPercent"), Some("true" | "1")) {
        if let Some([x, y]) = percent_position(raw, parent.map(f64::from)) {
            return [x as i32, y as i32];
        }
    }
    pair(Some(raw))
}

pub fn percent_position(raw: &str, parent: [f64; 2]) -> Option<[f64; 2]> {
    let mut parts = raw.split(',').map(str::trim);
    parts.next()?.parse::<i32>().ok()?;
    parts.next()?.parse::<i32>().ok()?;
    let mut xy = parent;
    for v in &mut xy {
        *v = (*v * parts.next()?.parse::<f64>().ok()?).round_ties_even();
        if !v.is_finite() || v.abs() > 65536. {
            return None;
        }
    }
    parts.next().is_none().then_some(xy)
}

fn pair(s: Option<&str>) -> [i32; 2] {
    let mut v = s.unwrap_or("").split(',');
    [num(v.next(), 0), num(v.next(), 0)]
}
pub(crate) fn color(raw: &str) -> [u8; 4] {
    let s = raw.trim_start_matches('#');
    let [a, r, g, b] = u32::from_str_radix(s, 16).unwrap_or(0).to_be_bytes();
    [r, g, b, if s.len() == 8 { a } else { 255 }]
}
pub(crate) fn mul(a: u8, b: u8) -> u8 {
    ((a as u32 * b as u32 + 127) / 255) as u8
}
impl Frame {
    pub(crate) fn blend(&mut self, x: i32, y: i32, [r, g, b, a]: [u8; 4]) {
        let p = &mut self.pixels[(x as u32, y as u32)].0;
        if a == 255 {
            *p = [r, g, b, 255];
            return;
        }
        if p[3] != 255 {
            let dst = u32::from(p[3]) * (255 - u32::from(a));
            let src = u32::from(a) * 255;
            let total = src + dst;
            // With a transparent destination, both contributions can be zero.
            for (ch, value) in p.iter_mut().zip([r, g, b]) {
                let channel = u32::from(value) * src + u32::from(*ch) * dst + total / 2;
                *ch = channel.checked_div(total).unwrap_or(0) as u8;
            }
            p[3] = ((total + 127) / 255) as u8;
            return;
        }
        for (ch, src) in p.iter_mut().zip([r, g, b]) {
            // 目标画布不透明；先合成再舍入，避免两项各自量化造成边缘偏差。
            *ch = ((src as u32 * a as u32 + *ch as u32 * (255 - a) as u32) / 255) as u8;
        }
    }
    fn rect(&mut self, b: Box2, rgba: [u8; 4]) {
        for y in b.y..b.y + b.h {
            for x in b.x..b.x + b.w {
                self.blend(x, y, rgba);
            }
        }
    }
    fn sprite(
        &mut self,
        img: &RgbaImage,
        b: Box2,
        clip: Box2,
        res: &ResourceInfo,
        tint: [u8; 4],
        flip: [bool; 2],
        radial: Option<RadialFill>,
    ) {
        let (iw, ih) = (img.width() as i32, img.height() as i32);
        if iw == 0 || ih == 0 {
            return;
        }
        let grid = res.scale9.unwrap_or_default().map(f64::from);
        let tile = res.scale.as_deref() == Some("tile");
        for slice in nine_slice([iw as f64, ih as f64], [b.w as f64, b.h as f64], grid) {
            let [sx, sy, sw, sh] = slice.source.map(|n| n as i32);
            let [dx, dy, w, h] = slice.target.map(|n| n as i32);
            if w <= 0 || h <= 0 {
                continue;
            }
            let [flip_x, flip_y] = flip;
            let dst = Box2 {
                x: b.x + if flip_x { b.w - dx - w } else { dx },
                y: b.y + if flip_y { b.h - dy - h } else { dy },
                w,
                h,
            };
            let area = clip.clip(dst);
            let coord = |i: i32, start: i32, span: i32, len: i32| {
                if tile {
                    i % span
                } else {
                    start + (((i as i64 * 2 + 1) * span as i64) / (len as i64 * 2)) as i32
                }
            };
            for y in area.y..area.y + area.h {
                let iy = coord(
                    if flip_y {
                        h - 1 - (y - dst.y)
                    } else {
                        y - dst.y
                    },
                    sy,
                    sh,
                    h,
                );
                for x in area.x..area.x + area.w {
                    if radial.is_some_and(|mask| !mask.contains(x as f64 + 0.5, y as f64 + 0.5)) {
                        continue;
                    }
                    let ix = coord(
                        if flip_x {
                            w - 1 - (x - dst.x)
                        } else {
                            x - dst.x
                        },
                        sx,
                        sw,
                        w,
                    );
                    if let Some(p) = img.get_pixel_checked(ix as u32, iy as u32) {
                        let mut rgba = p.0;
                        for (c, k) in rgba.iter_mut().zip(tint) {
                            *c = mul(*c, k);
                        }
                        self.blend(x, y, rgba);
                    }
                }
            }
        }
    }
}
/// Decode a raster image or rasterize SVG at the requested logical dimensions.
pub fn decode(path: &Path, dimensions: [Option<i32>; 2]) -> Option<RgbaImage> {
    if path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("svg"))
    {
        let data = std::fs::read(path).ok()?;
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).ok()?;
        let size = tree.size().to_int_size();
        if size.width().max(size.height()) > 4096 {
            return None;
        }
        // 在目标分辨率上放大采样，再对预乘颜色做面积平均，避免窄边失真。
        let [w, h] = dimensions.map(|d| d.filter(|v| *v > 0).map(|v| v as u32));
        let w = w.unwrap_or(size.width());
        let h = h.unwrap_or(size.height());
        if w.max(h) > 4096 {
            return None;
        }
        let factor = match w.max(h) {
            0..=32 => 24,
            33..=96 => 8,
            97..=512 => 2,
            _ => 1,
        };
        let mut pix = tiny_skia::Pixmap::new(w * factor, h * factor)?;
        let transform = tiny_skia::Transform::from_scale(
            (w * factor) as f32 / tree.size().width(),
            (h * factor) as f32 / tree.size().height(),
        );
        resvg::render(&tree, transform, &mut pix.as_mut());
        let img = RgbaImage::from_fn(w, h, |x, y| {
            let mut sum = [0u32; 4];
            for dy in 0..factor {
                let row = ((y * factor + dy) * w + x) * factor * 4;
                for px in pix.data()[row as usize..(row + factor * 4) as usize].chunks_exact(4) {
                    for (s, c) in sum.iter_mut().zip(px) {
                        *s += *c as u32;
                    }
                }
            }
            let n = factor * factor;
            let alpha = sum[3];
            if alpha == 0 {
                return Rgba([0; 4]);
            }
            // Unpremultiply before quantization so low-coverage SVG edges keep the source hue.
            let straight = |c: usize| ((sum[c] * 255 + alpha / 2) / alpha).min(255) as u8;
            Rgba([
                straight(0),
                straight(1),
                straight(2),
                ((alpha + n / 2) / n) as u8,
            ])
        });
        Some(img)
    } else {
        let reader = image::ImageReader::open(path)
            .ok()?
            .with_guessed_format()
            .ok()?;
        let (w, h) = reader.into_dimensions().ok()?;
        if w.max(h) > 8192 {
            return None;
        }
        Some(image::open(path).ok()?.into_rgba8())
    }
}
type Motions<'a> = HashMap<Vec<usize>, Vec<(&'a crate::Transition, f64)>>;
struct RowContext {
    space: affine::Space,
    key: usize,
    clip: Box2,
    depth: usize,
    pages: std::collections::BTreeMap<String, String>,
}
struct Scene<'a> {
    owners: Vec<(usize, usize)>,
    // One extra path segment per list template. Descendant graphics fall back
    // to this row; only a registered button may claim a separate click.
    rows: Vec<RowContext>,
    selected: &'a std::collections::BTreeMap<String, String>,
    project: &'a Project,
    renderer: &'a mut Renderer,
    frame: Frame,
    motion: Vec<(&'a crate::Transition, f64)>,
    local_motions: &'a Motions<'a>,
    stack: Vec<PathBuf>,
    path: Vec<usize>,

    disabled_depth: usize,
    remaining: usize,
}
impl Renderer {
    pub fn render(&mut self, project: &Project, package: &str, key: &str) -> Result<Frame, String> {
        self.render_preview(project, package, key, &[])
    }
    /// 在本次读取的组件副本上应用几何属性，预览不经过写入事务。
    pub fn render_preview(
        &mut self,
        project: &Project,
        package: &str,
        key: &str,
        changes: &[fgui_model::SetOp],
    ) -> Result<Frame, String> {
        self.render_pages(project, package, key, changes, &Default::default())
    }
    /// 页面覆盖只应用于本次预览的根，嵌套实例保留自己的控制器。
    pub fn render_pages(
        &mut self,
        project: &Project,
        package: &str,
        key: &str,
        changes: &[fgui_model::SetOp],
        selected: &std::collections::BTreeMap<String, String>,
    ) -> Result<Frame, String> {
        let pkg = project.package(package).map_err(|e| e.to_string())?;
        let mut comp = project
            .load_component(pkg, key)
            .map_err(|e| e.to_string())?;
        if !changes.is_empty() {
            let list = comp
                .doc
                .root
                .children_mut()
                .find(|e| e.name == "displayList")
                .ok_or("缺少显示列表")?;
            for change in changes {
                let el = list
                    .children_mut()
                    .find(|e| e.attr("id") == Some(change.element.as_str()))
                    .ok_or("预览元素不存在")?;
                for (name, value) in &change.attrs {
                    if matches!(
                        name.as_str(),
                        "xy" | "size" | "color" | "fillColor" | "lineColor"
                    ) {
                        // 在组件副本上预览几何和颜色，保留原始 XML 和颜色控制器。
                        if name == "xy" {
                            el.children.retain(
                                |n| !matches!(n,fgui_xml::Node::Elem(e) if e.name=="gearXY"),
                            );
                        }
                        el.set_attr(name, value);
                    }
                }
            }
        }
        self.render_component(project, pkg, &comp, selected)
    }
    pub fn render_component(
        &mut self,
        project: &Project,
        pkg: &Package,
        comp: &Component,
        selected: &std::collections::BTreeMap<String, String>,
    ) -> Result<Frame, String> {
        self.render_motions(project, pkg, comp, selected, &HashMap::new())
    }
    pub fn render_transition(
        &mut self,
        project: &Project,
        pkg: &Package,
        base: &Component,
        selected: &std::collections::BTreeMap<String, String>,
        clip: &crate::Transition,
        frame: f64,
    ) -> Result<Frame, String> {
        let motions = HashMap::from([(Vec::new(), vec![(clip, frame)])]);
        self.render_at(
            project,
            pkg,
            base,
            selected,
            &motions,
            (frame * 1000. / clip.fps) as u64,
        )
    }
    /// Time is supplied by the caller, never read from the system clock during drawing.
    pub fn render_at(
        &mut self,
        project: &Project,
        pkg: &Package,
        base: &Component,
        selected: &std::collections::BTreeMap<String, String>,
        local_motions: &Motions<'_>,
        elapsed_ms: u64,
    ) -> Result<Frame, String> {
        self.movie_time = Some(elapsed_ms);
        let result = self.render_motions(project, pkg, base, selected, local_motions);
        self.movie_time = None;
        result
    }
    /// Sample controller-triggered transitions by display-list instance path.
    /// Parent timeline triggers are composed first, then local actions in trigger order.
    pub fn render_motions(
        &mut self,
        project: &Project,
        pkg: &Package,
        base: &Component,
        selected: &std::collections::BTreeMap<String, String>,
        local_motions: &Motions<'_>,
    ) -> Result<Frame, String> {
        self.next_movieclip = None;
        let motion = local_motions.get(&Vec::new()).cloned().unwrap_or_default();
        let sampled;
        let comp = if motion.is_empty() {
            base
        } else {
            sampled = crate::Transition::sample_many(base, &motion);
            &sampled
        };
        let [w, mut h] = pair(comp.doc.root.attr("size"));
        // 底部扩展关系会随控制器首页的目标组位移改变根画布高度。
        let root = &comp.doc.root;
        for rel in root
            .elems()
            .filter(|e| e.name == "relation" && e.attr("sidePair") == Some("bottomext-bottom"))
        {
            if let Some(target) = root
                .elems()
                .find(|e| e.name == "displayList")
                .and_then(|dl| dl.elems().find(|e| e.attr("id") == rel.attr("target")))
            {
                if let Some(gear) = target.elems().find(|g| g.name == "gearXY") {
                    let page = root
                        .elems()
                        .find(|c| {
                            c.name == "controller" && c.attr("name") == gear.attr("controller")
                        })
                        .and_then(|c| c.attr("pages"))
                        .and_then(|p| p.split(',').next());
                    let page = gear
                        .attr("controller")
                        .and_then(|c| selected.get(c))
                        .map(String::as_str)
                        .or(page);
                    let xy = gear
                        .attr("pages")
                        .and_then(|v| v.split(',').position(|x| Some(x) == page))
                        .and_then(|i| gear.attr("values")?.split('|').nth(i))
                        .or_else(|| gear.attr("default"));
                    if let Some(raw) = xy {
                        h += page_xy(gear, raw, [w, h])[1] - pair(target.attr("xy"))[1];
                    }
                }
            }
        }
        if w <= 0 || h <= 0 || w.max(h) > 8192 || w as u64 * h as u64 > 16_777_216 {
            return Err(format!("无效画布尺寸 {w} × {h}"));
        }
        let [r, g, b] = self.backdrop.unwrap_or([32; 3]);
        let backdrop = Rgba([r, g, b, 255]);
        let frame = Frame {
            pixels: RgbaImage::from_pixel(w as u32, h as u32, backdrop),
            warnings: BTreeSet::new(),
            hits: HitMap::default(),
        };
        self.lists_changed = false;
        self.runtime_hits.clear();
        self.preview_fields.clear();
        if let Some(lists) = &mut self.live_lists {
            lists.hits.clear();
            lists.thumbs.clear();
            lists.visible.clear();
        }
        let mut scene = Scene {
            owners: Vec::new(),
            rows: Vec::new(),
            path: vec![],

            disabled_depth: 0,
            selected,
            project,
            renderer: self,
            frame,
            motion: motion.clone(),
            local_motions,
            stack: vec![],
            remaining: 20000,
        };
        let bounds = Box2 { x: 0, y: 0, w, h };
        scene.component(pkg, comp, bounds, bounds, None, 255);
        if scene.renderer.lists_changed {
            // Repaint once with clamped offsets before publishing pixels or hit regions.
            scene.renderer.lists_changed = false;
            scene.renderer.runtime_hits.clear();
            scene.renderer.preview_fields.clear();
            if let Some(lists) = &mut scene.renderer.live_lists {
                lists.hits.clear();
                lists.thumbs.clear();
                lists.visible.clear();
            }
            scene.frame.hits = HitMap::default();
            for pixel in scene.frame.pixels.pixels_mut() {
                *pixel = backdrop;
            }
            scene.motion = motion;
            scene.remaining = 20000;
            scene.component(pkg, comp, bounds, bounds, None, 255);
        }
        Ok(scene.frame)
    }
}

/// Measure the horizontal root relation of a button with a plain title override.
pub fn button_title_width(comp: &Component, title: &str) -> Option<f64> {
    let root = &comp.doc.root;
    if root.attr("extention") != Some("Button") {
        return None;
    }
    let mut relations = root.elems().filter(|n| {
        n.name == "relation" && matches!(n.attr("sidePair"), Some("width-width" | "rightext-right"))
    });
    let target = relations.next()?.attr("target")?;
    if relations.next().is_some() {
        return None;
    }
    let mut elements = comp.display_elements();
    let label = elements
        .iter_mut()
        .find(|n| n.depth == 1 && n.id == target && n.name == "title" && n.kind == "text")?;
    if !matches!(
        label.attrs.get("autoSize").map(String::as_str),
        None | Some("both")
    ) {
        return None;
    }
    let declared = pair(Some(label.attrs.get("size")?));
    let base = pair(root.attr("size"));
    if base[0] <= 0 {
        return None;
    }
    let original = crate::plain_text_size(label, declared.map(f64::from));
    label.attrs.insert("text".into(), title.into());
    let measured = crate::plain_text_size(label, declared.map(f64::from))?;
    // A same-width title replacement does not trigger the root relation.
    if original.is_some_and(|old| old[0] == measured[0]) {
        return None;
    }
    Some((f64::from(base[0]) - f64::from(declared[0]) + measured[0]).max(0.))
}

// 只重算根关系触及的轴，保留实例在另一轴上的尺寸。
fn natural_size(
    fonts: &mut Fonts,
    comp: &Component,
    instance: [i32; 2],
    title: Option<&str>,
) -> [i32; 2] {
    let root = &comp.doc.root;
    let Some(dl) = root.elems().find(|e| e.name == "displayList") else {
        return instance;
    };
    let base = pair(root.attr("size"));
    let mut result = instance;
    for rel in root.elems().filter(|e| e.name == "relation") {
        let Some(id) = rel.attr("target") else {
            continue;
        };
        let Some(el) = dl
            .elems()
            .find(|e| e.attr("id") == Some(id) && matches!(e.name.as_str(), "text" | "richtext"))
        else {
            continue;
        };
        let label = if el.attr("name") == Some("title")
            || dl
                .elems()
                .filter(|e| matches!(e.name.as_str(), "text" | "richtext"))
                .count()
                == 1
        {
            title
        } else {
            None
        };
        let Some(text) = label.or_else(|| el.attr("text")).filter(|s| !s.is_empty()) else {
            continue;
        };
        let Some(size) = fonts.measure(el, text) else {
            continue;
        };
        let declared = pair(el.attr("size"));
        let auto = el.attr("autoSize").unwrap_or_default();
        for side in rel.attr("sidePair").unwrap_or_default().split(',') {
            match side.trim_end_matches('%') {
                "width-width" | "rightext-right" if auto.is_empty() || auto.contains("width") => {
                    result[0] = (base[0] + size[0] - declared[0]).max(0)
                }
                "height-height" | "bottomext-bottom" if auto.contains("height") => {
                    result[1] = (base[1] + size[1] - declared[1]).max(0)
                }
                _ => {}
            }
        }
    }
    result
}
impl<'a> Scene<'a> {
    // A hit below a button belongs to the button. Other visible siblings block
    // controls behind them, following the same paint order as the design canvas.
    fn runtime_hit(&mut self, index: usize, area: Box2) {
        if (self.renderer.button_states.is_empty() && self.renderer.live_lists.is_none())
            || self.path.len() + 1 != self.stack.len() + self.rows.len()
            || area.w <= 0
            || area.h <= 0
        {
            return;
        }
        self.path.push(index);
        let key = if let Some(&key) =
            (1..=self.path.len()).find_map(|n| self.renderer.widget_paths.get(&self.path[..n]))
        {
            Some(key)
        } else {
            self.renderer
                .button_states
                .get(&self.path)
                .map(|s| s.0)
                .or_else(|| {
                    self.renderer
                        .button_states
                        .get(&self.path[..self.path.len() - 1])
                        .map(|s| s.0)
                })
        };
        let mut area = area;
        let mut fallback = usize::MAX;
        if let Some(row) = self.rows.last() {
            if row.space.same(&self.renderer.runtime_hits.space) {
                area = area.clip(row.clip);
            }
            fallback = row.key;
        }
        if let Some(&(owner, depth)) = self.owners.last() {
            if self.rows.last().is_none_or(|r| r.depth <= depth) {
                fallback = owner;
            }
        }
        if let (Some(button), Some(lists)) = (key, self.renderer.live_lists.as_mut()) {
            if let Some(mut owner) = lists.hits.get(&fallback).cloned() {
                owner.item = None;
                lists.hits.insert(button, owner);
            }
        }
        if area.w > 0 && area.h > 0 {
            self.renderer
                .runtime_hits
                .push(key.unwrap_or(fallback), area);
        }
        self.path.pop();
    }
    fn component(
        &mut self,
        pkg: &'a Package,
        comp: &Component,
        bounds: Box2,
        clip: Box2,
        host: Option<&Element>,
        opacity: u8,
    ) {
        // Consume the incoming clock so list templates and unrelated siblings stay static.
        let motion = std::mem::take(&mut self.motion);
        if self.stack.len() >= 32 || self.stack.contains(&comp.path) {
            self.frame.warnings.insert("cycle".into());
            return;
        }
        let root = &comp.doc.root;
        let Some(dl) = root.elems().find(|e| e.name == "displayList") else {
            return;
        };
        let [cw, ch] = pair(root.attr("size"));
        let clip = if matches!(root.attr("overflow"), Some("hidden" | "scroll")) {
            clip.clip(bounds)
        } else {
            clip
        };
        if clip.w == 0 || clip.h == 0 {
            return;
        }
        let mut pages = comp.controller_pages();
        // 设计视图以首页为准；组件实例及列表项可以独立覆盖。
        for ctl in root.elems().filter(|e| e.name == "controller") {
            let key = ctl.attr("name").unwrap_or_default();
            let first = ctl
                .attr("pages")
                .unwrap_or("0")
                .split(',')
                .next()
                .unwrap_or("0");
            let page = match host.and_then(|h| h.attr(key)) {
                Some("true") => "1",
                Some("false") => "0",
                _ => first,
            };
            pages.insert(key.into(), page.into());
        }
        if let Some(raw) = host.and_then(|h| h.attr("controllers").or_else(|| h.attr("controller")))
        {
            let mut parts = raw.split(',');
            while let (Some(k), Some(v)) = (parts.next(), parts.next()) {
                pages.insert(k.into(), v.into());
            }
        }
        if let Some(checked) = host.and_then(|e| e.attr("checked")) {
            for ctl in root.elems().filter(|e| e.name == "controller") {
                let parts = ctl
                    .attr("pages")
                    .unwrap_or("")
                    .split(',')
                    .collect::<Vec<_>>();
                let find = |name: &str| parts.chunks_exact(2).find(|p| p[1] == name).map(|p| p[0]);
                if let Some(down) = find("down") {
                    let page = if checked == "true" {
                        find("selectedOver")
                    } else {
                        find("up")
                    };
                    pages.insert(
                        ctl.attr("name").unwrap_or_default().into(),
                        page.unwrap_or(down).into(),
                    );
                    break;
                }
            }
        }
        if !self.path.is_empty() && self.path.len() == self.stack.len() + self.rows.len() {
            if let Some(overrides) = self.renderer.panel_pages.get(&self.path) {
                pages.extend(overrides.clone());
            }
            // Row selection and tree expansion belong to the list, not the child controller snapshot.
            if let Some(row) = self.rows.last().filter(|row| row.depth == self.path.len()) {
                pages.extend(row.pages.clone());
            }
            if let Some(&(_, state)) = self.renderer.button_states.get(&self.path) {
                for ctl in root.elems().filter(|e| e.name == "controller") {
                    let parts = ctl
                        .attr("pages")
                        .unwrap_or_default()
                        .split(',')
                        .collect::<Vec<_>>();
                    let find =
                        |name: &str| parts.chunks_exact(2).find(|p| p[1] == name).map(|p| p[0]);
                    if find("up").is_some() && find("down").is_some() {
                        let fallback = if matches!(state, "selectedOver" | "selectedDisabled") {
                            "down"
                        } else {
                            "up"
                        };
                        if let Some(id) = find(state).or_else(|| find(fallback)) {
                            pages.insert(ctl.attr("name").unwrap_or_default().into(), id.into());
                        }
                        break;
                    }
                }
            }
        }
        if self.stack.is_empty() {
            pages.extend(self.selected.clone());
        }
        let mut hidden = comp.gear_hidden_with(&pages);
        loop {
            let n = hidden.len();
            for g in dl.elems().filter(|e| e.name == "group") {
                if ["id", "group"]
                    .iter()
                    .any(|k| g.attr(k).is_some_and(|id| hidden.contains(id)))
                {
                    for k in ["id", "name"] {
                        if let Some(id) = g.attr(k) {
                            hidden.insert(id.to_owned());
                        }
                    }
                }
            }
            if n == hidden.len() {
                break;
            }
        }
        let ext = host.and_then(|e| {
            if e.name == "item" {
                return Some(e);
            }
            e.elems().find(|n| {
                matches!(
                    n.name.as_str(),
                    "Button" | "Label" | "ComboBox" | "ProgressBar"
                )
            })
        });
        let tree_shift = host
            .filter(|h| h.name == "item")
            .and_then(|h| h.attr("indent"))
            .map(|raw| {
                let base = dl
                    .elems()
                    .find(|e| e.attr("name") == Some("indent"))
                    .map(|e| pair(e.attr("size"))[0])
                    .unwrap_or(16);
                (base, num(Some(raw), base) - base)
            });
        // 预先测量被引用的实例，避免依赖 XML 中的声明顺序。
        let mut deltas = HashMap::new();
        // Slider 在实例有值域时才改变 bar。滑柄通过 right-right 或 bottom-bottom 跟随。
        if let Some(slider) = host.and_then(|e| {
            e.elems().find(|n| {
                (n.name == "Slider"
                    || (self.renderer.live_lists.is_some() && n.name == "ProgressBar"))
                    && (n.attr("value").is_some() || n.attr("max").is_some())
            })
        }) {
            let value = |name: &str, default: f64| {
                slider
                    .attr(name)
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|v| v.is_finite())
                    .unwrap_or(default)
            };
            let min = value("min", 0.);
            let max = value("max", 100.);
            let ratio = if max > min {
                ((value("value", 0.) - min) / (max - min)).clamp(0., 1.)
            } else {
                0.
            };
            for bar in dl
                .elems()
                .filter(|e| matches!(e.attr("name"), Some("bar" | "bar_v")))
            {
                let Some(id) = bar.attr("id") else {
                    continue;
                };
                let [w, h] = pair(bar.attr("size"));
                let vertical = bar.attr("name") == Some("bar_v");
                let mut change = [0, 0];
                let len = if vertical {
                    h + bounds.h - ch
                } else {
                    w + bounds.w - cw
                };
                change[usize::from(vertical)] =
                    (len as f64 * ratio).round() as i32 - if vertical { h } else { w };
                deltas.insert(id, change);
            }
        }
        for rel in dl
            .elems()
            .flat_map(Element::elems)
            .filter(|n| n.name == "relation")
        {
            let Some(id) = rel.attr("target").filter(|s| !s.is_empty()) else {
                continue;
            };
            if deltas.contains_key(id) {
                continue;
            }
            let Some(target) = dl
                .elems()
                .find(|e| e.name == "component" && e.attr("id") == Some(id))
            else {
                continue;
            };
            let package = target
                .attr("pkg")
                .and_then(|id| self.project.package_by_id(id))
                .unwrap_or(pkg);
            let Some(key) = target.attr("src") else {
                continue;
            };
            let Ok(child) = self.project.load_component(package, key) else {
                continue;
            };
            let title = ext
                .filter(|_| target.attr("name") == Some("title"))
                .and_then(|e| e.attr("title"))
                .or_else(|| target.elems().find_map(|e| e.attr("title")));
            let declared = pair(target.attr("size").or_else(|| child.doc.root.attr("size")));
            let measured = natural_size(&mut self.renderer.fonts, &child, declared, title);
            deltas.insert(id, [measured[0] - declared[0], measured[1] - declared[1]]);
        }
        let mut content_h = 0;
        let disabled = host.is_some_and(|h| {
            matches!(h.attr("touchable"), Some("false" | "0"))
                || matches!(h.attr("grayed"), Some("true" | "1"))
        });
        self.disabled_depth += usize::from(disabled);
        let scroll_panel = self.renderer.live_lists.is_some()
            && root.attr("overflow") == Some("scroll")
            && self.disabled_depth == 0
            && opacity > 0
            && self.path.len() == self.stack.len() + self.rows.len()
            && !self.renderer.button_states.contains_key(&self.path);
        let mut content_w = 0;
        let mut offset = [0, 0];
        if scroll_panel {
            if let Some(state) = self
                .renderer
                .live_lists
                .as_ref()
                .and_then(|l| l.states.get(&self.path))
            {
                offset = state.offset;
            }
            if let Some(key) = self.renderer.add_row_hit(
                clip,
                RowHit {
                    path: self.path.clone(),
                    item: None,
                    expanded: None,
                },
            ) {
                self.owners.push((key, self.path.len()));
            }
        }
        self.stack.push(comp.path.clone());
        for (index, el) in dl.elems().enumerate() {
            if self.remaining == 0 {
                self.frame.warnings.insert("node limit".into());
                break;
            }
            self.remaining -= 1;
            let outside_opacity =
                self.renderer
                    .editor_isolation
                    .as_ref()
                    .and_then(|(mask, opacity)| {
                        (self.stack.len() == 1 && mask.get(index) == Some(&false))
                            .then_some(*opacity)
                    });
            if el.name == "group"
                || el.attr("visible") == Some("false")
                || outside_opacity == Some(0)
                || ["id", "group"]
                    .iter()
                    .any(|k| el.attr(k).is_some_and(|v| hidden.contains(v)))
            {
                continue;
            }
            let gear = |kind: &str| {
                let g = el.elems().find(|e| e.name == kind)?;
                let page = pages.get(g.attr("controller")?)?;
                g.attr("pages")
                    .and_then(|v| v.split(',').position(|x| x == page))
                    .and_then(|i| g.attr("values")?.split('|').nth(i))
                    .filter(|s| !s.is_empty())
                    .or_else(|| g.attr("default"))
            };
            // Overlay the active page for the ordinary text, colour and transform paths.
            let mut styled;
            let el = if gear("gearLook").is_some() || gear("gearFontSize").is_some() {
                styled = el.clone();
                if let Some(look) = gear("gearLook") {
                    for (key, value) in ["alpha", "rotation", "grayed", "touchable"]
                        .into_iter()
                        .zip(look.split(','))
                    {
                        let value = if matches!(key, "grayed" | "touchable") {
                            if matches!(value, "true" | "1") {
                                "true"
                            } else {
                                "false"
                            }
                        } else {
                            value
                        };
                        styled.set_attr(key, value);
                    }
                }
                if let Some(size) = gear("gearFontSize") {
                    styled.set_attr("fontSize", size);
                }
                &styled
            } else {
                el
            };
            let [x, y] = gear("gearXY")
                .and_then(|raw| {
                    let g = el.elems().find(|e| e.name == "gearXY")?;
                    Some(page_xy(g, raw, [bounds.w, bounds.h]))
                })
                .unwrap_or_else(|| pair(el.attr("xy")));
            let [w, h] = pair(gear("gearSize").or_else(|| el.attr("size")));
            let mut b = Box2 {
                x: bounds.x + x,
                y: bounds.y + y,
                w,
                h,
            };
            let alpha = el
                .attr("alpha")
                .and_then(|a| a.parse::<f32>().ok())
                .unwrap_or(1.);
            let mut alpha = mul(opacity, (alpha.clamp(0., 1.) * 255.).round() as u8);
            if let Some(factor) = outside_opacity {
                alpha = mul(alpha, factor);
            }
            if el.name != "component" && el.attr("grayed") == Some("true") {
                alpha /= 2;
            }
            let affine = affine::Affine::read(el);
            let ext = ext.filter(|_| matches!(el.attr("name"), Some("title" | "icon")));
            let mut target = pkg;
            let mut id = el.attr("src");
            let mut pid = el.attr("pkg");
            if matches!(el.name.as_str(), "loader" | "loader3D") {
                let url = host
                    .filter(|_| el.attr("name") == Some("icon"))
                    .and_then(|e| e.attr("icon"))
                    .or_else(|| ext.and_then(|e| e.attr("icon")))
                    .or_else(|| gear("gearIcon"))
                    .or_else(|| el.attr("url"))
                    .unwrap_or("");
                if url.is_empty() {
                    continue;
                }
                if let Some((p, i)) = url
                    .strip_prefix("ui://")
                    .and_then(|s| s.split_at_checked(8))
                {
                    pid = Some(p);
                    id = Some(i);
                }
            }
            if let Some(p) = pid {
                let Some(other) = self.project.package_by_id(p) else {
                    self.frame.warnings.insert(format!("package {p}"));
                    continue;
                };
                target = other;
            }
            let res = id.and_then(|i| target.resource_by_id(i));
            let mut image = None;
            let mut child = None;
            if matches!(
                el.name.as_str(),
                "image" | "loader" | "loader3D" | "component" | "movieclip"
            ) {
                let Some(r) = res else {
                    self.frame
                        .warnings
                        .insert(format!("missing {}", id.unwrap_or("url")));
                    continue;
                };
                let natural = if r.kind == "component" {
                    match self.project.load_component(target, &r.id) {
                        Ok(mut c) => {
                            if let Some(root) = self.renderer.preview_components.get(&c.path) {
                                c.doc.root = root.clone();
                            }
                            let s = pair(c.doc.root.attr("size"));
                            child = Some(c);
                            s
                        }
                        Err(_) => {
                            self.frame.warnings.insert(format!("component {}", r.name));
                            continue;
                        }
                    }
                } else if el.name == "loader3D"
                    && matches!(r.kind.as_str(), "spine" | "dragonbones")
                {
                    match self.renderer.skeleton_image(target, r, el) {
                        Ok(img) => {
                            let size = [img.width() as i32, img.height() as i32];
                            image = Some((img, r));
                            size
                        }
                        Err(e) => {
                            self.frame
                                .warnings
                                .insert(format!("loader3D {}: {e}", r.name));
                            continue;
                        }
                    }
                } else if r.kind == "movieclip" {
                    match self.renderer.movie_image(
                        target.resource_file(r),
                        el,
                        gear("gearAnimation"),
                    ) {
                        Ok(img) => {
                            let size = [img.width() as i32, img.height() as i32];
                            image = Some((img, r));
                            size
                        }
                        Err(e) => {
                            self.frame
                                .warnings
                                .insert(format!("movieclip {}: {e}", r.name));
                            continue;
                        }
                    }
                } else {
                    let path = target.resource_file(r);
                    let cache = &mut self.renderer.images;
                    if !cache.contains_key(&path) {
                        let Some(img) = decode(&path, [r.width, r.height]) else {
                            self.frame.warnings.insert(format!("image {}", r.name));
                            continue;
                        };
                        if cache.len() >= 512 {
                            cache.clear();
                        }
                        cache.insert(path.clone(), Arc::new(img));
                    }
                    let img = cache[&path].clone();
                    let size = [
                        r.width.unwrap_or(img.width() as i32),
                        r.height.unwrap_or(img.height() as i32),
                    ];
                    image = Some((img, r));
                    size
                };
                if el.attr("size").is_none() && gear("gearSize").is_none() {
                    [b.w, b.h] = natural;
                }
            }
            for rel in el
                .elems()
                .filter(|e| e.name == "relation" && e.attr("target").unwrap_or("").is_empty())
            {
                for side in rel.attr("sidePair").unwrap_or("").split(',') {
                    match side.trim_end_matches('%') {
                        "width-width" | "width" => b.w += bounds.w - cw,
                        "height-height" | "height" => b.h += bounds.h - ch,
                        "left-right" | "right-right" | "right" => b.x += bounds.w - cw,
                        "bottom-bottom" | "bottom" => b.y += bounds.h - ch,
                        "center-center" | "center" if bounds.w != cw => {
                            b.x = bounds.x + (bounds.w - b.w + 1) / 2
                        }
                        "middle-middle" | "middle" if bounds.h != ch || el.name == "text" => {
                            let text_auto = matches!(el.name.as_str(), "text" | "richtext")
                                && el.attr("autoSize").is_none();
                            let oh = if text_auto {
                                (num(el.attr("fontSize"), 12) as f64 * 1.25).round_ties_even()
                                    as i32
                                    + 4
                            } else {
                                b.h
                            };
                            b.y = bounds.y + (bounds.h - oh + 1).div_euclid(2)
                        }
                        _ => {}
                    }
                }
            }
            if let Some([dw, dh]) = el
                .attr("id")
                .filter(|_| el.name == "component")
                .and_then(|id| deltas.get(id))
            {
                b.w += dw;
                b.h += dh;
            }
            for rel in el.elems().filter(|e| e.name == "relation") {
                let Some([dw, dh]) = rel.attr("target").and_then(|id| deltas.get(id)) else {
                    continue;
                };
                for side in rel.attr("sidePair").unwrap_or_default().split(',') {
                    match side.trim_end_matches('%') {
                        "width-width" => b.w += dw,
                        "height-height" => b.h += dh,
                        "left-right" | "right-right" => b.x += dw,
                        "top-bottom" | "bottom-bottom" => b.y += dh,
                        _ => {}
                    }
                }
            }
            if matches!(el.attr("name"), Some("bar" | "bar_v")) {
                if let Some([dw, dh]) = el.attr("id").and_then(|id| deltas.get(id)) {
                    if el.attr("name") == Some("bar") {
                        b.w = w + dw;
                    } else {
                        b.h = h + dh;
                    }
                }
            }
            if let Some((base, delta)) = tree_shift {
                if x >= base - 1 && el.attr("name") != Some("indent") {
                    b.x += delta;
                }
            }
            if el.attr("anchor") == Some("true") {
                if let Some((px, py)) = el.attr("pivot").and_then(|s| s.split_once(',')) {
                    let offset = |s: &str, n: i32| {
                        (s.parse::<f64>().unwrap_or_default().clamp(-10., 10.) * n as f64).round()
                            as i32
                    };
                    b.x -= offset(px, b.w);
                    b.y -= offset(py, b.h);
                }
            }
            content_w = content_w.max(b.x.saturating_sub(bounds.x).saturating_add(b.w));
            content_h = content_h.max(b.y.saturating_sub(bounds.y).saturating_add(b.h));
            b.x = b.x.saturating_sub(offset[0]);
            b.y = b.y.saturating_sub(offset[1]);
            if affine.is_none() && alpha > 0 && !matches!(el.attr("touchable"), Some("false" | "0"))
            {
                self.runtime_hit(index, b.clip(clip));
            }
            if affine.is_none() && self.stack.len() == 1 && alpha > 0 && outside_opacity.is_none() {
                let area = b.clip(clip);
                if area.w > 0 && area.h > 0 {
                    self.frame.hits.0.push((index, area));
                }
            }

            if self.renderer.live_lists.is_some()
                && (el.name == "inputtext"
                    || el.name == "text" && matches!(el.attr("input"), Some("true" | "1")))
            {
                let area = b.clip(clip);
                let label = host
                    .filter(|_| el.attr("name") == Some("title"))
                    .and_then(|h| h.elems().find(|e| e.name == "Label"));
                let attr = |name: &str| label.and_then(|l| l.attr(name)).or_else(|| el.attr(name));
                let password = matches!(attr("password"), Some("true" | "1"));
                let readonly = ["editable", "touchable"]
                    .iter()
                    .any(|k| matches!(attr(k), Some("false" | "0")))
                    || matches!(attr("grayed"), Some("true" | "1"));
                let supported = self.renderer.runtime_hits.space.is_root()
                    && affine.is_none()
                    && self.path.len() + 1 == self.stack.len()
                    && self.disabled_depth == 0;
                if supported && !readonly && area.w > 0 && area.h > 0 && alpha > 0 {
                    let mut path = self.path.clone();
                    path.push(index);
                    self.renderer.preview_fields.push(PreviewField {
                        path,
                        rect: [area.x, area.y, area.w, area.h],
                        prompt: attr("prompt").unwrap_or_default().to_owned(),
                        text: label
                            .and_then(|e| e.attr("title"))
                            .or_else(|| gear("gearText"))
                            .or_else(|| el.attr("text"))
                            .unwrap_or_default()
                            .to_owned(),
                        password,
                        limit: attr("maxLength").and_then(|v| v.parse().ok()).unwrap_or(0),
                        restrict: attr("restrict").unwrap_or_default().into(),
                        multiline: matches!(attr("singleLine"), Some("false" | "0")),
                    });
                    continue;
                }
                if password {
                    let value = label
                        .and_then(|e| e.attr("title"))
                        .or_else(|| el.attr("text"))
                        .unwrap_or_default();
                    let mask = "•".repeat(value.chars().count());
                    self.renderer.fonts.draw(
                        &mut self.frame,
                        el,
                        &mask,
                        b,
                        clip,
                        [238, 244, 255, alpha],
                    );
                    continue;
                }
            }
            // During interactive preview a graph's GearColor controls its fill and optional stroke.
            let mut colored;
            let el = if el.name == "graph"
                && (self.renderer.live_lists.is_some() || !self.renderer.button_states.is_empty())
            {
                if let Some(value) = gear("gearColor") {
                    let mut colors = value.split(',');
                    colored = el.clone();
                    if let Some(fill) = colors.next().filter(|s| s.starts_with('#')) {
                        colored.set_attr("fillColor", fill);
                    }
                    if let Some(line) = colors.next().filter(|s| s.starts_with('#')) {
                        colored.set_attr("lineColor", line);
                    }
                    &colored
                } else {
                    el
                }
            } else {
                el
            };
            // A texture is sampled before blending; a flattened component is already composited.
            let svg_texture = image
                .as_ref()
                .is_some_and(|(_, r)| r.name.to_ascii_lowercase().ends_with(".svg"))
                && matches!(el.name.as_str(), "image" | "loader");
            let draw = |scene: &mut Self, mut b: Box2, clip: Box2| {
                if let Some(c) = child {
                    let mut instance = el.clone();
                    scene.path.push(index);
                    let live = scene.renderer.widget_values.get(&scene.path);
                    scene.path.pop();
                    if let Some(value) = live {
                        if let Some(ext) = instance.children_mut().find(|e| e.name == value.name) {
                            *ext = value.clone();
                        }
                    }
                    if let Some(combo) = live
                        .filter(|n| n.name == "ComboBox")
                        .or_else(|| el.elems().find(|n| n.name == "ComboBox"))
                    {
                        let titles = combo
                            .elems()
                            .filter(|n| n.name == "item")
                            .map(|n| n.attr("title").unwrap_or_default())
                            .collect::<Vec<_>>();
                        if !titles.is_empty() {
                            let index = if let Some(ctrl) = combo.attr("selectionController") {
                                if scene.renderer.live_lists.is_some() {
                                    root.elems()
                                        .find(|e| {
                                            e.name == "controller" && e.attr("name") == Some(ctrl)
                                        })
                                        .and_then(|e| e.attr("pages"))
                                        .and_then(|s| {
                                            s.split(',').step_by(2).position(|id| {
                                                Some(id) == pages.get(ctrl).map(String::as_str)
                                            })
                                        })
                                        .unwrap_or_default()
                                } else {
                                    pages
                                        .get(ctrl)
                                        .and_then(|s| s.parse::<usize>().ok())
                                        .unwrap_or_default()
                                }
                            } else {
                                titles
                                    .iter()
                                    .position(|t| Some(*t) == combo.attr("title"))
                                    .unwrap_or(0)
                            };
                            instance.set_attr("title", titles[index.min(titles.len() - 1)]);
                        }
                    }
                    if let Some(button) = el.elems().find(|e| e.name == "Button") {
                        let checked = match (button.attr("controller"), button.attr("page")) {
                            (Some(name), Some(page)) => {
                                Some(if pages.get(name).is_some_and(|v| v == page) {
                                    "true"
                                } else {
                                    "false"
                                })
                            }
                            _ => button.attr("checked"),
                        };
                        if let Some(v) = checked {
                            instance.set_attr("checked", v);
                        }
                    }
                    if let Some(ext) = ext {
                        for name in ["title", "icon", "titleColor", "titleFontSize"] {
                            if let Some(v) = ext.attr(name) {
                                instance.set_attr(name, v);
                            }
                        }
                    }
                    scene.path.push(index);
                    if let Some(lists) = scene.renderer.live_lists.as_mut() {
                        lists.bind_page(
                            &scene.path,
                            PageBinding::read(root, &pages, el, &c.doc.root, b),
                        );
                    }
                    let mut nested = Vec::new();
                    if let Some(id) = el.attr("id") {
                        nested.extend(
                            motion
                                .iter()
                                .filter_map(|(parent, f)| parent.child_at(id, *f)),
                        );
                    }
                    if let Some(local) = scene.local_motions.get(&scene.path) {
                        nested.extend_from_slice(local);
                    }
                    if nested.is_empty() {
                        scene.component(target, &c, b, clip, Some(&instance), alpha);
                    } else {
                        let sampled = crate::Transition::sample_many(&c, &nested);
                        scene.motion = nested;
                        scene.component(target, &sampled, b, clip, Some(&instance), alpha);
                    }
                    scene.path.pop();
                    return;
                }
                let tint = gear("gearColor")
                    .and_then(|s| s.split(',').next())
                    .or_else(|| el.attr("color"));
                if let Some((img, r)) = image {
                    if matches!(el.name.as_str(), "loader" | "loader3D") {
                        let mut dw = r.width.unwrap_or(img.width() as i32);
                        let mut dh = r.height.unwrap_or(img.height() as i32);
                        if dw <= 0 || dh <= 0 {
                            return;
                        }
                        let sx = b.w as f64 / dw as f64;
                        let sy = b.h as f64 / dh as f64;
                        let (mut kx, mut ky) = match el.attr("fill") {
                            Some("scale") => (sx.min(sy), sx.min(sy)),
                            Some("scaleFree") => (sx, sy),
                            Some("scaleMatchWidth") => (sx, sx),
                            Some("scaleMatchHeight") => (sy, sy),
                            Some("scaleNoBorder") => (sx.max(sy), sx.max(sy)),
                            _ => (1., 1.),
                        };
                        if matches!(el.attr("shrinkOnly"), Some("true" | "1")) {
                            kx = kx.min(1.);
                            ky = ky.min(1.);
                        }
                        dw = (dw as f64 * kx).round().clamp(1., 65536.) as i32;
                        dh = (dh as f64 * ky).round().clamp(1., 65536.) as i32;
                        b.x += match el.attr("align") {
                            Some("center") => (b.w - dw) / 2,
                            Some("right") => b.w - dw,
                            _ => 0,
                        };
                        b.y += match el.attr("vAlign") {
                            Some("middle") => (b.h - dh) / 2,
                            Some("bottom") => b.h - dh,
                            _ => 0,
                        };
                        b.w = dw;
                        b.h = dh;
                    }
                    let mut t = color(tint.unwrap_or("#ffffff"));
                    t[3] = mul(t[3], alpha);
                    let clip = if el.name == "image" {
                        linear_fill(
                            b,
                            clip,
                            el.attr("fillMethod").unwrap_or_default(),
                            el.attr("fillAmount")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(1.),
                            el.attr("fillOrigin") == Some("1"),
                        )
                    } else {
                        clip
                    };
                    let flip = el.attr("flip").unwrap_or_default();
                    let horizontal =
                        flip.contains("hz") || matches!(flip, "h" | "horizontal" | "both");
                    let vertical = flip.contains("vt") || matches!(flip, "v" | "vertical" | "both");

                    let radial = if el.name == "image" {
                        RadialFill::new(
                            b,
                            el.attr("fillMethod").unwrap_or_default(),
                            el.attr("fillOrigin")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(0),
                            !matches!(el.attr("fillClockwise"), Some("false" | "0")),
                            el.attr("fillAmount")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(1.),
                        )
                    } else {
                        None
                    };
                    scene
                        .frame
                        .sprite(&img, b, clip, r, t, [horizontal, vertical], radial);
                    return;
                }
                match el.name.as_str() {
                    "text" | "richtext" => {
                        let expanded;
                        let text = host
                            .filter(|_| el.attr("name") == Some("title"))
                            .and_then(|e| e.attr("title"))
                            .or_else(|| {
                                ext.and_then(|e| {
                                    if host.and_then(|h| h.attr("checked")) == Some("true") {
                                        e.attr("selectedTitle").or_else(|| e.attr("title"))
                                    } else {
                                        e.attr("title")
                                    }
                                })
                            })
                            .filter(|s| !s.is_empty())
                            .or_else(|| gear("gearText"))
                            .or_else(|| el.attr("text"))
                            .unwrap_or("");
                        let text = if el.attr("vars") == Some("true") {
                            expanded = template_defaults(text);
                            expanded.as_str()
                        } else {
                            text
                        };
                        let mut c = color(
                            ext.and_then(|e| e.attr("titleColor"))
                                .or(tint)
                                .unwrap_or("#000000"),
                        );
                        c[3] = mul(c[3], alpha);
                        scene
                            .renderer
                            .fonts
                            .draw(&mut scene.frame, el, text, b, clip, c);
                    }
                    "graph" => scene.frame.graph(el, b, clip, alpha),
                    "list" | "tree" => {
                        scene.path.push(index);
                        if let Some(lists) = scene.renderer.live_lists.as_mut() {
                            lists
                                .bind_page(&scene.path, PageBinding::read(root, &pages, el, el, b));
                        }
                        scene.list(el, b, clip, alpha);
                        scene.path.pop();
                    }
                    kind => {
                        scene.frame.warnings.insert(kind.into());
                    }
                }
            };
            if let Some(transform) = affine {
                if b.w <= 0 || b.h <= 0 || transform.singular() {
                    continue;
                }
                if i64::from(b.w) * i64::from(b.h) > 16_777_216 {
                    self.frame.warnings.insert("transform size limit".into());
                    continue;
                }
                let local = Box2 {
                    x: 0,
                    y: 0,
                    w: b.w,
                    h: b.h,
                };
                let target = RgbaImage::new(b.w as u32, b.h as u32);
                let parent = std::mem::replace(&mut self.frame.pixels, target);
                let parent_space = self.renderer.runtime_hits.space.clone();
                let mut input_clip = clip;
                if let Some(row) = self.rows.last().filter(|r| r.space.same(&parent_space)) {
                    input_clip = input_clip.clip(row.clip);
                }
                if alpha == 0 || matches!(el.attr("touchable"), Some("false" | "0")) {
                    input_clip.w = 0;
                }
                self.renderer.runtime_hits.space = parent_space.child(transform, b, input_clip);
                // Register the transformed parent before its children, in local coordinates.
                self.runtime_hit(index, local);
                draw(self, local, local);
                self.renderer.runtime_hits.space = parent_space;
                let layer = std::mem::replace(&mut self.frame.pixels, parent);
                let area = transform.paint(&mut self.frame, &layer, b, clip, svg_texture);
                if self.stack.len() == 1
                    && outside_opacity.is_none()
                    && alpha > 0
                    && area.w > 0
                    && area.h > 0
                {
                    self.frame.hits.0.push((index, area));
                }
            } else {
                draw(self, b, clip);
            }
        }
        if scroll_panel {
            self.owners.pop();
            self.finish_panel(root, bounds, clip, [content_w, content_h], opacity);
        } else if host.is_some() {
            self.frame.scroll(root, bounds, clip, content_h);
        }
        self.stack.pop();
        self.disabled_depth -= usize::from(disabled);
    }
}

use super::{button, workbench, Editor, Preview};
use crate::workspace::Insert;
use crate::workspace::{MoveStart, Workspace};
use gpui::{
    canvas, div, outline, point, prelude::*, px, rgb, size, Bounds, Context, Div, MouseButton,
    Pixels, Point, ScrollStrategy, UniformListScrollHandle,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
struct View {
    zoom: f32,
    actual_size: bool,
    pan: [f32; 2],
}
impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.,
            actual_size: false,
            pan: [0.; 2],
        }
    }
}
#[derive(Clone, Copy)]
struct Transform {
    origin: [f32; 2],
    scale: f32,
    size: [f32; 2],
}
impl View {
    fn transform(self, b: Bounds<Pixels>, [w, h]: [f32; 2]) -> Transform {
        let width = f32::from(b.size.width);
        let height = f32::from(b.size.height);
        let scale = if self.actual_size {
            self.zoom
        } else {
            (width / w).min(height / h).max(0.0001) * self.zoom
        };
        Transform {
            size: [w * scale, h * scale],
            origin: [
                f32::from(b.origin.x) + (width - w * scale) / 2. + self.pan[0],
                f32::from(b.origin.y) + (height - h * scale) / 2. + self.pan[1],
            ],
            scale,
        }
    }
    fn zoom_at(&mut self, mouse: [f32; 2], factor: f32, transform: Transform) {
        let old = self.zoom;
        self.zoom = (old * factor).clamp(0.125, 16.);
        // 缩放前后的光标锚点必须落在同一设计坐标。
        for (i, p) in mouse.into_iter().enumerate() {
            self.pan[i] +=
                (p - transform.origin[i] - transform.size[i] / 2.) * (1. - self.zoom / old);
        }
    }
}
impl Transform {
    fn local(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            (x - self.origin[0]) / self.scale,
            (y - self.origin[1]) / self.scale,
        ]
    }
    fn delta(self, [x, y]: [f32; 2], end: [f32; 2]) -> [i32; 2] {
        let dx = end[0] - x;
        let dy = end[1] - y;
        if dx.hypot(dy) < 3. {
            return [0, 0];
        }
        [
            (dx / self.scale).round() as i32,
            (dy / self.scale).round() as i32,
        ]
    }
    fn rect(self, [x, y, w, h]: [f32; 4]) -> Bounds<Pixels> {
        Bounds::new(
            point(
                px(self.origin[0] + x * self.scale),
                px(self.origin[1] + y * self.scale),
            ),
            size(px(w * self.scale), px(h * self.scale)),
        )
    }
}
fn coords(p: Point<Pixels>) -> [f32; 2] {
    [p.x.into(), p.y.into()]
}

// Use screen-space hit tolerance so editing feels the same at any zoom.
fn edit_polygon(
    raw: &str,
    points: &[[f32; 2]],
    t: Transform,
    pos: [f32; 2],
    remove: bool,
) -> Result<String, String> {
    let mut fields: Vec<_> = raw.split(',').map(str::to_owned).collect();
    let [x, y] = t.local(pos);
    let dist = |[u, v]: [f32; 2]| (x - u).hypot(y - v) * t.scale;
    if remove {
        if points.len() <= 3 {
            return Err("多边形至少保留三个顶点".into());
        }
        let (i, _) = points
            .iter()
            .enumerate()
            .map(|(i, &p)| (i, dist(p)))
            .filter(|(_, d)| *d <= 7.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("请按住 Alt 点击顶点")?;
        fields.drain(2 * i..2 * i + 2);
    } else {
        if points.len() >= 1024 {
            return Err("多边形最多 1024 个顶点".into());
        }
        let (i, f, _) = points
            .iter()
            .enumerate()
            .filter_map(|(i, &[u, v])| {
                let [a, b] = points[(i + 1) % points.len()];
                let (dx, dy) = (a - u, b - v);
                let f = ((x - u) * dx + (y - v) * dy) / (dx * dx + dy * dy);
                let d = dist([u + f * dx, v + f * dy]);
                (f > 0. && f < 1. && d <= 7. && dist([u, v]) > 7. && dist([a, b]) > 7.)
                    .then_some((i, f, d))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .ok_or("请按住 Shift 点击边的中段，必要时放大画布")?;
        let pair = [0, 1].map(|axis| {
            let at = |k: usize| {
                fields[k * 2 + axis]
                    .trim()
                    .parse::<f32>()
                    .expect("validated polygon")
            };
            let start = at(i);
            (start + (at((i + 1) % points.len()) - start) * f).to_string()
        });
        let slot = 2 * (i + 1);
        fields.splice(slot..slot, pair);
    }
    Ok(fields.join(","))
}

#[derive(Default)]
struct Guides {
    axes: [Vec<i32>; 2],
}
fn anchors(r: [i32; 4], i: usize) -> [i32; 3] {
    [r[i], r[i] + r[i + 2] / 2, r[i] + r[i + 2]]
}
impl Guides {
    fn new(hits: &fgui_render::HitMap, selection: &[usize], image: [f32; 2]) -> Self {
        let mut guides = Self::default();
        let canvas = [0, 0, image[0] as i32, image[1] as i32];
        for rect in std::iter::once(canvas).chain(
            hits.rects()
                .filter(|(i, _)| !selection.contains(i))
                .map(|(_, r)| r),
        ) {
            for i in 0..2 {
                guides.axes[i].extend(anchors(rect, i));
            }
        }
        guides
    }
    fn snap(
        &self,
        rect: [i32; 4],
        mut delta: [i32; 2],
        edge: [i32; 2],
        scale: f32,
    ) -> ([i32; 2], [Option<i32>; 2]) {
        let mut lines = [None, None];
        for i in 0..2 {
            if edge != [0, 0] && edge[i] == 0 {
                delta[i] = 0;
            }
            if delta[i] == 0 {
                continue;
            }
            let mut nearest = 5.;
            let mut offset = 0;
            for (k, a) in anchors(rect, i).into_iter().enumerate() {
                if edge != [0, 0] && k as i32 != edge[i] + 1 {
                    continue;
                }
                for &guide in &self.axes[i] {
                    let d = guide - a - delta[i];
                    let dist = d.abs() as f32 * scale;
                    if dist < nearest {
                        nearest = dist;
                        offset = d;
                        lines[i] = Some(guide);
                    }
                }
            }
            delta[i] += offset;
        }
        (delta, lines)
    }
}
const HANDLES: [[i32; 2]; 8] = [
    [-1, -1],
    [1, -1],
    [-1, 1],
    [1, 1],
    [0, -1],
    [0, 1],
    [-1, 0],
    [1, 0],
];
// Small selections can put several hit regions under the pointer.
fn nearest_handle(rect: [i32; 4], t: Transform, pos: [f32; 2]) -> Option<[i32; 2]> {
    HANDLES
        .into_iter()
        .filter_map(|edge| {
            let [x, y] = handle(rect, edge, t);
            let (dx, dy) = ((x - pos[0]).abs(), (y - pos[1]).abs());
            (dx <= 5. && dy <= 5.).then_some((dx * dx + dy * dy, edge))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, edge)| edge)
}
fn resize_cursor([x, y]: [i32; 2]) -> gpui::CursorStyle {
    use gpui::CursorStyle::*;
    match (x, y) {
        (0, 0) => Arrow,
        (0, _) => ResizeUpDown,
        (_, 0) => ResizeLeftRight,
        _ if x == y => ResizeUpLeftDownRight,
        _ => ResizeUpRightDownLeft,
    }
}
fn handle(rect: [i32; 4], edge: [i32; 2], t: Transform) -> [f32; 2] {
    std::array::from_fn(|i| {
        t.origin[i] + (rect[i] as f32 + rect[i + 2] as f32 * (edge[i] + 1) as f32 / 2.) * t.scale
    })
}
struct Drag {
    start: [f32; 2],
    target: MoveStart,
    delta: [i32; 2],
    edge: [i32; 2],
    rect: [i32; 4],
    guides: Guides,
    lines: [Option<i32>; 2],
}
impl Drag {
    fn update(&mut self, t: Transform, pos: [f32; 2], free: bool) {
        let delta = t.delta(self.start, pos);
        (self.delta, self.lines) = if free {
            (delta, [None, None])
        } else {
            self.guides.snap(self.rect, delta, self.edge, t.scale)
        };
    }
}
struct Rotation {
    center: [f32; 2],
    start: f32,
    initial: f32,
    degrees: i32,
    op: fgui_model::SetOp,
    entry: usize,
    row: usize,
    revision: u64,
}
impl Rotation {
    fn angle([x, y]: [f32; 2], [cx, cy]: [f32; 2]) -> f32 {
        (y - cy).atan2(x - cx).to_degrees()
    }
    fn update(&mut self, pos: [f32; 2]) {
        let delta = (Self::angle(pos, self.center) - self.start + 180.).rem_euclid(360.) - 180.;
        self.degrees = delta.round() as i32;
        self.op.attrs.insert(
            "rotation".into(),
            (self.initial + self.degrees as f32).to_string(),
        );
    }
}
struct PivotDrag {
    rect: [i32; 4],
    entry: usize,
    row: usize,
    revision: u64,
    value: [f32; 2],
}
impl PivotDrag {
    fn update(&mut self, pt: [f32; 2]) {
        for i in 0..2 {
            self.value[i] = (((pt[i] - self.rect[i] as f32) / self.rect[i + 2].max(1) as f32)
                .clamp(0., 1.)
                * 1000.)
                .round()
                / 1000.;
        }
    }
}
fn rotation_grip(rect: [i32; 4], t: Transform) -> [f32; 2] {
    let [x, y] = handle(rect, [0, -1], t);
    [x, y - 20.]
}
fn pivot_point(rect: [i32; 4], t: Transform, pivot: [f32; 2]) -> [f32; 2] {
    std::array::from_fn(|i| {
        t.origin[i] + (rect[i] as f32 + rect[i + 2] as f32 * pivot[i]) * t.scale
    })
}
fn pivot_value(doc: &crate::workspace::Document) -> [f32; 2] {
    doc.elements
        .get(doc.node)
        .and_then(|el| el.attrs.get("pivot"))
        .and_then(|v| v.split_once(','))
        .and_then(|(x, y)| Some([x.parse::<f32>().ok()?, y.parse::<f32>().ok()?]))
        .unwrap_or([0., 0.])
}
struct VertexDrag {
    entry: usize,
    revision: u64,
    row: usize,
    vertex: usize,
    start: [f32; 2],
    delta: [i32; 2],
    original: String,
    snapped: [bool; 2],
    radius: Option<Radius>,
    op: fgui_model::SetOp,
}
struct Radius {
    center: [f32; 2],
    length: f32,
    angle: f32,
    factors: Vec<String>,
}
impl Radius {
    fn new(
        attrs: &std::collections::BTreeMap<String, String>,
        [x, y, w, h]: [i32; 4],
    ) -> Option<Self> {
        if !matches!(attrs.get("type")?.as_str(), "regular" | "regular_polygon") || w.min(h) <= 0 {
            return None;
        }
        let n = attrs
            .get("sides")
            .map_or(Some(3), |s| s.parse::<usize>().ok())
            .filter(|n| (3..=1024).contains(n))?;
        let angle = attrs
            .get("startAngle")
            .map_or(Some(0.), |s| s.parse::<f32>().ok())
            .filter(|v| v.is_finite())?
            .rem_euclid(360.)
            .to_radians();
        let factors = if let Some(raw) = attrs.get("distances").filter(|s| !s.is_empty()) {
            let values = raw.split(',').map(str::to_owned).collect::<Vec<_>>();
            if values.len() != n
                || !values.iter().all(|s| {
                    s.trim()
                        .parse::<f32>()
                        .is_ok_and(|v| (0.0..=1.0).contains(&v))
                })
            {
                return None;
            }
            values
        } else {
            vec!["1".into(); n]
        };
        Some(Self {
            center: [x as f32 + w as f32 * 0.5, y as f32 + h as f32 * 0.5],
            length: w.min(h) as f32 * 0.5,
            angle,
            factors,
        })
    }
    fn direction(&self, i: usize) -> [f32; 2] {
        let (sin, cos) =
            (self.angle + std::f32::consts::TAU * i as f32 / self.factors.len() as f32).sin_cos();
        [cos, sin]
    }
    fn handles(&self) -> Vec<[f32; 2]> {
        self.factors
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let d = self.direction(i);
                let length = self.length * v.trim().parse::<f32>().unwrap();
                std::array::from_fn(|a| self.center[a] + d[a] * length)
            })
            .collect()
    }
}
impl VertexDrag {
    fn key(&self) -> &'static str {
        if self.radius.is_some() {
            "distances"
        } else {
            "points"
        }
    }
    fn update(&mut self, t: Transform, pos: [f32; 2], free: bool) {
        self.delta = t.delta(self.start, pos);
        self.snapped = [false; 2];
        if let Some(r) = &self.radius {
            let [a, b] = r.direction(self.vertex);
            let mut fields = r.factors.clone();
            let old = fields[self.vertex].trim().parse::<f32>().unwrap();
            let change = ((pos[0] - self.start[0]) * a + (pos[1] - self.start[1]) * b)
                / (t.scale * r.length);
            let next = ((old + change).clamp(0., 1.) * 10000.).round() / 10000.;
            if self.delta != [0, 0] && (next - old).abs() > 0.00005 {
                fields[self.vertex] = next.to_string();
            } else {
                self.delta = [0, 0];
            }
            self.op.attrs.insert("distances".into(), fields.join(","));
            return;
        }
        let mut fields = self
            .original
            .split(',')
            .map(str::to_owned)
            .collect::<Vec<_>>();
        for (axis, delta) in self.delta.into_iter().enumerate() {
            if delta == 0 {
                continue;
            }
            let idx = self.vertex * 2 + axis;
            let mut value = fields[idx].trim().parse::<f64>().unwrap() + f64::from(delta);
            if !free {
                if let Some(guide) = fields
                    .iter()
                    .enumerate()
                    .skip(axis)
                    .step_by(2)
                    .filter(|(i, _)| *i != idx)
                    .filter_map(|(_, v)| v.trim().parse::<f64>().ok())
                    .filter(|g| (g - value).abs() * f64::from(t.scale) < 5.)
                    .min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs()))
                {
                    self.snapped[axis] = true;
                    value = guide;
                }
            }
            fields[idx] = value.to_string();
        }
        self.op.attrs.insert("points".into(), fields.join(","));
    }
}
fn vertices(
    ws: &Workspace,
    hits: &fgui_render::HitMap,
    drag: Option<&VertexDrag>,
) -> Option<Vec<[f32; 2]>> {
    let doc = ws.doc()?;
    let row = doc.elements.get(doc.node)?;
    if !ws.writable()
        || (doc.vertices_locked() && row.attrs.get("type")?.as_str() == "polygon")
        || !doc.pending.is_empty()
        || row.kind != "graph"
        || row.attrs.get("skew").is_some_and(|s| s != "0,0")
    {
        return None;
    }
    let rect = hits.rect(doc.resizable()?)?;
    if row.attrs.get("type")? != "polygon" {
        let mut r = Radius::new(&row.attrs, rect)?;
        if let Some(raw) = drag.and_then(|d| d.op.attrs.get("distances")) {
            r.factors = raw.split(',').map(str::to_owned).collect();
        }
        return Some(r.handles());
    }
    let raw = drag
        .and_then(|d| d.op.attrs.get("points"))
        .or_else(|| row.attrs.get("points"))?;
    let points = fgui_render::polygon_points(raw)
        .or_else(|| fgui_render::polygon_points(row.attrs.get("points")?))?;
    Some(
        points
            .into_iter()
            .map(|(x, y)| [rect[0] as f32 + x, rect[1] as f32 + y])
            .collect(),
    )
}
enum Gesture {
    Vertex(Box<VertexDrag>),
    Pivot(PivotDrag),
    Rotate(Box<Rotation>),
    BoxSelect {
        start: [f32; 2],
        end: [f32; 2],
        add: bool,
    },
    Pan {
        start: [f32; 2],
        origin: [f32; 2],
    },
    Move(Box<Drag>),
}
#[derive(Default)]
pub(super) struct Stage {
    // Keep the source so an outgoing hover event cannot erase a newer one.
    hover: Option<Hover>,

    pub(super) hand_tool: bool,
    pub(super) transform_tool: bool,
    view: View,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    gesture: Option<Gesture>,
    pub(super) hits: fgui_render::HitMap,
    pub(super) image: [f32; 2],
    pub(super) scroll: UniformListScrollHandle,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hover {
    Resize([i32; 2]),
    Canvas(usize),
    Layer(usize),
}
#[cfg(test)]
thread_local! { static HOVER_PAINT: Cell<Option<Bounds<Pixels>>> = const {Cell::new(None)}; }
#[cfg(test)]
thread_local! { static HANDLE_PAINT: Cell<Option<([i32;2],gpui::CursorStyle)>> = const {Cell::new(None)}; }
impl Stage {
    fn resize_hit(&self, ws: &Workspace, pos: [f32; 2]) -> Option<(usize, [i32; 2])> {
        if !ws.writable() || self.hand_tool {
            return None;
        }
        let doc = ws.doc()?;
        let (index, rect) = doc.resize_box(&self.hits)?;
        let t = self.transform();
        if self.transform_tool && doc.resizable().is_some() {
            if vertices(ws, &self.hits, None).is_some() {
                return None;
            }
            if [
                pivot_point(rect, t, pivot_value(doc)),
                rotation_grip(rect, t),
            ]
            .into_iter()
            .any(|[x, y]| (x - pos[0]).hypot(y - pos[1]) <= 7.)
            {
                return None;
            }
        }
        nearest_handle(rect, t, pos).map(|edge| (index, edge))
    }
    fn hit_row(&self, ws: &Workspace, position: Point<Pixels>) -> Option<usize> {
        let [x, y] = self.transform().local(coords(position));
        let index = self.hits.hit_test(x, y)?;
        let doc = ws.doc()?;
        doc.row(doc.group_index(index).unwrap_or(index))
    }
    pub(super) fn hover_row(&self) -> Option<usize> {
        if self.hand_tool || self.gesture.is_some() {
            return None;
        }
        match self.hover {
            Some(Hover::Canvas(row) | Hover::Layer(row)) => Some(row),
            _ => None,
        }
    }
    pub(super) fn open(&mut self, official: bool) {
        *self = Self::default();
        self.view.actual_size = official;
    }
    pub(super) fn percent(&self) -> String {
        if self.view.actual_size || self.bounds.get().size.width <= px(0.) {
            format!("{:.0}%", self.view.zoom * 100.)
        } else {
            format!("{:.0}%", self.transform().scale * 100.)
        }
    }
    fn transform(&self) -> Transform {
        self.view.transform(self.bounds.get(), self.image)
    }
    pub(super) fn cancel(&mut self) -> bool {
        self.hover = None;
        self.gesture.take().is_some()
    }
    pub(super) fn changes(&self) -> Result<Vec<fgui_model::SetOp>, String> {
        match &self.gesture {
            Some(Gesture::Vertex(v)) => Ok(vec![v.op.clone()]),
            Some(Gesture::Rotate(r)) => Ok(vec![r.op.clone()]),
            Some(Gesture::Move(d)) => d.target.changes(d.delta, d.edge),
            _ => Ok(vec![]),
        }
    }
    pub(super) fn offset(&self) -> Option<[i32; 2]> {
        match &self.gesture {
            Some(Gesture::Vertex(v)) if v.delta != [0, 0] => Some(v.delta),
            Some(Gesture::Rotate(r)) if r.degrees != 0 => Some([r.degrees, i32::MIN]),
            Some(Gesture::Move(d)) if d.delta != [0, 0] => Some(d.delta),
            _ => None,
        }
    }
    fn update(&mut self, button: Option<MouseButton>, pos: [f32; 2], free: bool) {
        let transform = self.transform();
        match (&mut self.gesture, button) {
            (Some(Gesture::Pan { start, origin }), Some(button))
                if button == MouseButton::Middle
                    || (self.hand_tool && button == MouseButton::Left) =>
            {
                self.view.pan = [origin[0] + pos[0] - start[0], origin[1] + pos[1] - start[1]]
            }
            (Some(Gesture::Vertex(d)), Some(MouseButton::Left)) => d.update(transform, pos, free),
            (Some(Gesture::Pivot(d)), Some(MouseButton::Left)) => d.update(transform.local(pos)),
            (Some(Gesture::BoxSelect { end, .. }), Some(MouseButton::Left)) => *end = pos,
            (Some(Gesture::Rotate(r)), Some(MouseButton::Left)) => r.update(transform.local(pos)),
            (Some(Gesture::Move(d)), Some(MouseButton::Left)) => d.update(transform, pos, free),
            _ => self.gesture = None,
        }
    }
}
#[derive(Clone, Copy)]
pub(super) enum Tool {
    Insert(Insert),
    Layer(bool),
    Delete,
}
impl Editor {
    pub(super) fn toggle_transform(&mut self, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        stage.hand_tool = false;
        stage.transform_tool = !stage.transform_tool;
        self.status = if stage.transform_tool && vertices(&self.ws, &stage.hits, None).is_some() {
            if self
                .ws
                .doc()
                .is_some_and(|d| d.elements[d.node].attrs["type"] != "polygon")
            {
                "沿半径拖动顶点 · Esc 取消 · R 退出"
            } else {
                "双击输入坐标 · 拖动吸附，按 Alt 暂停 · Shift 点边加点 · Alt 点顶点删除"
            }
        } else if stage.transform_tool {
            "变换 · 绿色旋转，橙色轴心，R 退出"
        } else {
            "选择工具"
        }
        .into();
        cx.notify();
    }
    pub(super) fn fit_stage(&mut self, cx: &mut Context<Self>) {
        self.preview.stage.view = View::default();
        self.preview.stage.cancel();
        cx.notify();
    }
    pub(super) fn structure(
        &mut self,
        tool: Tool,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if !self.leave(cx) {
            return;
        }
        window.focus(&self.canvas_focus);
        let result = match tool {
            Tool::Insert(item) => {
                let image = self.preview.stage.image;
                let [w, h] = if matches!(item, Insert::Text | Insert::RichText | Insert::InputText)
                {
                    [80., 22.]
                } else {
                    [64., 40.]
                };
                self.ws.insert(
                    item,
                    [
                        ((image[0] - w) / 2.).max(0.) as i32,
                        ((image[1] - h) / 2.).max(0.) as i32,
                    ],
                )
            }
            Tool::Layer(forward) => self.ws.layer(forward),
            Tool::Delete => self.ws.remove_selected(),
        };
        self.status = result
            .map(|_| "已应用结构更改".to_string())
            .unwrap_or_else(|e| e);
    }
    fn drop_resource(
        &mut self,
        index: usize,
        position: [f32; 2],
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if !self.leave(cx) {
            return;
        }
        let stage = &self.preview.stage;
        let at = stage.transform().local(position);
        if !(0..2).all(|i| (0.0..stage.image[i]).contains(&at[i])) {
            self.status = "请拖到组件范围内".into();
            return;
        }
        window.focus(&self.canvas_focus);
        self.status = self
            .ws
            .insert(Insert::Resource(index), at.map(|n| n.floor() as i32))
            .map(|_| "已插入资源".to_string())
            .unwrap_or_else(|e| e);
    }

    fn canvas_down(
        &mut self,
        e: &gpui::MouseDownEvent,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.hand_tool && self.skin.is_some() {
            self.cancel_drag(cx);
            if self.editing.is_none() {
                window.focus(&self.canvas_focus);
            }
            let stage = &mut self.preview.stage;
            stage.gesture = Some(Gesture::Pan {
                start: coords(e.position),
                origin: stage.view.pan,
            });
            cx.notify();
            return;
        }
        if self.preview.stage.transform_tool
            && self.ws.doc().is_some_and(|doc| {
                doc.vertices_locked()
                    && doc.elements[doc.node]
                        .attrs
                        .get("type")
                        .is_some_and(|t| t == "polygon")
            })
        {
            self.status = "顶点已锁定，可在图形检查器解锁".into();
            cx.notify();
            return;
        }
        if self.preview.stage.transform_tool
            && !e.modifiers.control
            && (e.modifiers.alt ^ e.modifiers.shift)
            && self.preview.stage.gesture.is_none()
        {
            let stage = &self.preview.stage;
            if let Some(points) = vertices(&self.ws, &stage.hits, None) {
                let doc = self.ws.doc().expect("editable polygon");
                if doc.elements[doc.node].attrs["type"] != "polygon" {
                    return;
                }
                let raw = &doc.elements[doc.node].attrs["points"];
                let remove = e.modifiers.alt;
                let edited =
                    edit_polygon(raw, &points, stage.transform(), coords(e.position), remove);
                if self.leave(cx) {
                    window.focus(&self.canvas_focus);
                    self.status = edited
                        .and_then(|value| self.ws.save("points", &value))
                        .map(|_| {
                            if remove {
                                "已删除顶点".into()
                            } else {
                                "已沿边插入顶点".into()
                            }
                        })
                        .unwrap_or_else(|e| e);
                    cx.notify();
                }
                return;
            }
        }
        if self.preview.stage.transform_tool
            && !e.modifiers.alt
            && !e.modifiers.control
            && !e.modifiers.shift
            && self.ws.writable()
        {
            if let Some(doc) = self.ws.doc() {
                let stage = &self.preview.stage;
                if let Some(rect) = doc.resizable().and_then(|i| stage.hits.rect(i)) {
                    let t = stage.transform();
                    let pos = coords(e.position);
                    let near = |[x, y]: [f32; 2]| (x - pos[0]).hypot(y - pos[1]) <= 7.;
                    if let Some(points) = vertices(&self.ws, &stage.hits, None) {
                        let hit = points
                            .iter()
                            .position(|&[x, y]| near(coords(t.rect([x, y, 0., 0.]).origin)));
                        if let Some(vertex) = hit {
                            let attrs = &doc.elements[doc.node].attrs;
                            let radius = Radius::new(attrs, rect);
                            let (key, original) = if let Some(r) = &radius {
                                ("distances", r.factors.join(","))
                            } else {
                                ("points", attrs["points"].clone())
                            };
                            if radius.is_none() && e.click_count == 2 {
                                let xy = original
                                    .split(',')
                                    .skip(vertex * 2)
                                    .take(2)
                                    .collect::<Vec<_>>()
                                    .join(",");
                                let id = doc.elements[doc.node].id.clone();
                                self.ws.tabs[self.ws.active].vertex_focus = Some((id, vertex));
                                self.edit_attribute(
                                    &format!("顶点坐标:{}", vertex + 1),
                                    &xy,
                                    window,
                                    cx,
                                );
                                return;
                            }
                            let entry = &self.ws.entries[doc.entry];
                            let drag = VertexDrag {
                                entry: doc.entry,
                                row: doc.node,
                                revision: doc.revision,
                                vertex,
                                start: pos,
                                delta: [0, 0],
                                op: fgui_model::SetOp {
                                    package: self.ws.project.packages[entry.package]
                                        .info
                                        .dir
                                        .clone(),
                                    component: entry.id.clone(),
                                    element: doc.elements[doc.node].id.clone(),
                                    attrs: std::collections::BTreeMap::from([(
                                        key.into(),
                                        original.clone(),
                                    )]),
                                    remove: vec![],
                                },
                                original,
                                snapped: [false; 2],
                                radius,
                            };
                            if self.leave(cx) {
                                window.focus(&self.canvas_focus);
                                self.ws.tabs[self.ws.active].vertex_focus =
                                    Some((drag.op.element.clone(), vertex));
                                self.preview.stage.gesture = Some(Gesture::Vertex(Box::new(drag)));
                                cx.notify();
                            }
                        }
                        return;
                    }
                    let pivot = pivot_value(doc);
                    if near(rotation_grip(rect, t)) {
                        if self.leave(cx) {
                            window.focus(&self.canvas_focus);
                            if let Err(err) = self.start_rotation(pos) {
                                self.status = err;
                            }
                        }
                        return;
                    }
                    if near(pivot_point(rect, t, pivot)) {
                        let drag = PivotDrag {
                            rect,
                            entry: doc.entry,
                            row: doc.node,
                            revision: doc.revision,
                            value: pivot,
                        };
                        if self.leave(cx) {
                            window.focus(&self.canvas_focus);
                            self.preview.stage.gesture = Some(Gesture::Pivot(drag));
                            cx.notify();
                        }
                        return;
                    }
                }
            }
        }
        if e.modifiers.alt && e.modifiers.shift && !e.modifiers.control {
            if self.leave(cx) {
                window.focus(&self.canvas_focus);
                if let Err(e) = self.start_rotation(coords(e.position)) {
                    self.status = e;
                }
            }
            return;
        }
        self.start_move(
            coords(e.position),
            e.modifiers.shift,
            e.modifiers.control,
            cx,
        );
        // leave 在属性值未变化时结束编辑；有未保存输入时保留输入框焦点。
        if self.editing.is_none() {
            window.focus(&self.canvas_focus);
        }
    }
    pub(super) fn layer_hover(&mut self, row: usize, over: bool, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        if over && self.popup.is_none() && stage.gesture.is_none() {
            stage.hover = Some(Hover::Layer(row));
        } else if stage.hover == Some(Hover::Layer(row)) {
            stage.hover = None;
        } else {
            return;
        }
        cx.notify();
    }
    fn canvas_move(&mut self, e: &gpui::MouseMoveEvent, cx: &mut Context<Self>) {
        let s = &mut self.preview.stage;
        if s.gesture.is_some() {
            s.hover = None;
            s.update(e.pressed_button, coords(e.position), e.modifiers.alt);
            cx.notify();
        } else if self.popup.is_none() {
            let next = if s.hand_tool || e.pressed_button.is_some() {
                None
            } else {
                let grip = if e.modifiers.shift
                    || e.modifiers.control
                    || self.ws.doc().is_some_and(|doc| !doc.pending.is_empty())
                {
                    None
                } else {
                    s.resize_hit(&self.ws, coords(e.position))
                };
                grip.map(|(_, edge)| Hover::Resize(edge))
                    .or_else(|| s.hit_row(&self.ws, e.position).map(Hover::Canvas))
            };
            if s.hover != next {
                s.hover = next;
                cx.notify();
            }
        }
    }
    fn canvas_key(&mut self, e: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        let key = &e.keystroke;
        let m = key.modifiers;
        if key.key == "escape" {
            self.cancel_drag(cx);
            return;
        }
        if self.preview.stage.gesture.is_some() || self.editing.is_some() || m.alt || m.platform {
            return;
        }
        if key.key == "r" && !m.control && !m.shift && !e.is_held {
            self.toggle_transform(cx);
            return;
        }
        let amount = if m.shift { 10 } else { 1 };
        let result = match (m.control, key.key.as_str()) {
            (false, "delete") if !e.is_held => self.ws.remove_selected().map(|_| "已删除选区"),
            (true, "g") if !e.is_held && m.shift => self.ws.ungroup().map(|_| "已解组"),
            (true, "g") if !e.is_held => self.ws.group_selection().map(|_| "已成组"),
            (true, "a") if !m.shift && !e.is_held => {
                self.ws.marquee(
                    &self.preview.stage.hits,
                    [f32::MIN; 2],
                    [f32::MAX; 2],
                    false,
                );
                Ok("已全选画布可见对象")
            }
            (true, "c") => self.ws.copy_selection().map(|_| "已复制选区"),
            (true, "v") => self.ws.paste().map(|_| "已粘贴"),
            (false, "left" | "right" | "up" | "down") => {
                let delta = match key.key.as_str() {
                    "left" => [-amount, 0],
                    "right" => [amount, 0],
                    "up" => [0, -amount],
                    _ => [0, amount],
                };
                self.ws.nudge(delta).map(|_| "已微调")
            }
            _ => return,
        };
        self.status = result.map(String::from).unwrap_or_else(|e| e);
        cx.stop_propagation();
        cx.notify();
    }
    fn start_rotation(&mut self, pos: [f32; 2]) -> Result<(), String> {
        let doc = self.ws.doc().ok_or("请先打开文档")?;
        if !doc.pending.is_empty() {
            return Err("请先保存或放弃暂存属性".into());
        }
        let [index] = doc.selection()[..] else {
            return Err("请单选要旋转的对象".into());
        };
        let stage = &mut self.preview.stage;
        let pos = stage.transform().local(pos);
        if !stage.transform_tool && stage.hits.hit_test(pos[0], pos[1]) != Some(index) {
            return Err("请在选中对象内按住 Alt+Shift 拖动".into());
        }
        let [x, y, w, h] = stage.hits.rect(index).ok_or("对象不可见")?;
        let center = [x as f32 + w as f32 / 2., y as f32 + h as f32 / 2.];
        if (pos[0] - center[0]).hypot(pos[1] - center[1]) < 1. {
            return Err("请从远离中心的位置开始拖动".into());
        }
        let initial = doc.elements[doc.node]
            .attrs
            .get("rotation")
            .map_or(Ok(0.), |v| v.parse::<f32>())
            .map_err(|_| "无效旋转值")?;
        if !initial.is_finite() || !self.ws.writable() {
            return Err("该对象无法旋转".into());
        }
        let next = if initial == 0. { "1" } else { "0" };
        let changes = self.ws.attribute_changes("rotation", next)?;
        let op = self
            .ws
            .preview_changes(&changes)?
            .pop()
            .ok_or("未找到旋转属性")?;
        stage.gesture = Some(Gesture::Rotate(Box::new(Rotation {
            entry: doc.entry,
            row: doc.node,
            revision: doc.revision,
            center,
            start: Rotation::angle(pos, center),
            initial,
            degrees: 0,
            op,
        })));
        Ok(())
    }
    fn start_move(&mut self, pos: [f32; 2], shift: bool, force: bool, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        let t = stage.transform();
        let [x, y] = t.local(pos);
        if force || stage.hits.hit_test(x, y).is_none() && shift {
            stage.gesture = Some(Gesture::BoxSelect {
                start: pos,
                end: pos,
                add: shift,
            });
            return;
        }
        if shift {
            if let Some(i) = stage.hits.hit_test(x, y) {
                self.ws.toggle_selection(i);
            }
            return;
        }
        let grip = stage.resize_hit(&self.ws, pos);
        let Some((index, edge)) = grip.or_else(|| stage.hits.hit_test(x, y).map(|i| (i, [0, 0])))
        else {
            stage.gesture = Some(Gesture::BoxSelect {
                start: pos,
                end: pos,
                add: false,
            });
            return;
        };
        if self.ws.doc().is_some_and(|d| !d.pending.is_empty()) {
            if let Some(row) = self.ws.doc().and_then(|d| {
                d.elements
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.depth == 1)
                    .nth(index)
                    .map(|(row, _)| row)
            }) {
                self.ws.select_only(row);
            }
            self.status = "已切换选区，移动前请先保存或放弃草稿".into();
            return;
        }
        let result = self.ws.begin_move(index);
        let Some(doc) = self.ws.doc() else {
            return;
        };
        let query = if self.skin.is_some() {
            self.layer_search.read(cx).content.trim()
        } else {
            ""
        };
        let visible_row = if query.is_empty() {
            Some(
                doc.elements
                    .iter()
                    .take(doc.node)
                    .filter(|e| e.depth == 1)
                    .count(),
            )
        } else {
            doc.layer_rows(query)
                .iter()
                .position(|&(_, row)| row == doc.node)
        };
        if let Some(row) = visible_row {
            stage.scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
        let selection = doc.visual_selection();
        let Some(mut rect) = stage.hits.rect(index) else {
            return;
        };
        for i in &selection {
            let Some(r) = stage.hits.rect(*i) else {
                self.status = "选区含不可见元素".into();
                return;
            };
            for a in 0..2 {
                let end = (rect[a] + rect[a + 2]).max(r[a] + r[a + 2]);
                rect[a] = rect[a].min(r[a]);
                rect[a + 2] = end - rect[a];
            }
        }
        match result {
            Ok(target) => {
                stage.gesture = Some(Gesture::Move(Box::new(Drag {
                    start: pos,
                    target,
                    edge,
                    delta: [0, 0],
                    rect,
                    guides: Guides::new(&stage.hits, &selection, stage.image),
                    lines: [None, None],
                })));
                self.status = format!(
                    "已选 {} 项 · Alt 暂停吸附 · 移出画布松开取消",
                    selection.len()
                );
            }
            Err(err) => self.status = err,
        }
    }
    fn release(&mut self, pos: [f32; 2], free: bool, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        if matches!(stage.gesture, Some(Gesture::Vertex(_))) {
            let Some(Gesture::Vertex(mut drag)) = stage.gesture.take() else {
                unreachable!()
            };
            drag.update(stage.transform(), pos, free);
            if drag.delta != [0, 0]
                && self.ws.doc().is_some_and(|doc| {
                    doc.entry == drag.entry
                        && doc.node == drag.row
                        && doc.revision == drag.revision
                        && doc.selection().len() == 1
                })
            {
                self.status = self
                    .ws
                    .save(drag.key(), &drag.op.attrs[drag.key()])
                    .map(|_| format!("已移动顶点 {}", drag.vertex + 1))
                    .unwrap_or_else(|err| err);
            }
            cx.notify();
            return;
        }
        if matches!(stage.gesture, Some(Gesture::Pivot(_))) {
            let Some(Gesture::Pivot(mut drag)) = stage.gesture.take() else {
                unreachable!()
            };
            drag.update(stage.transform().local(pos));
            if self.ws.doc().is_some_and(|d| {
                d.entry == drag.entry
                    && d.node == drag.row
                    && d.revision == drag.revision
                    && d.selection().len() == 1
                    && pivot_value(d) != drag.value
            }) {
                let [x, y] = drag.value;
                self.status = self
                    .ws
                    .save("pivot", &format!("{x},{y}"))
                    .map(|_| format!("轴心 {x}, {y}"))
                    .unwrap_or_else(|err| err);
            }
            cx.notify();
            return;
        }
        if let Some(Gesture::Rotate(r)) = &mut stage.gesture {
            let local = stage
                .view
                .transform(stage.bounds.get(), stage.image)
                .local(pos);
            r.update(local);
            let unchanged = self.ws.doc().is_some_and(|d| {
                d.entry == r.entry
                    && d.node == r.row
                    && d.revision == r.revision
                    && d.selection().len() == 1
            });
            self.status = if !unchanged {
                "选区已变化，已取消旋转".into()
            } else if r.degrees == 0 {
                String::new()
            } else {
                self.ws
                    .save("rotation", &r.op.attrs["rotation"])
                    .map(|_| format!("已旋转至 {}°", r.op.attrs["rotation"]))
                    .unwrap_or_else(|e| e)
            };
            stage.cancel();
            cx.notify();
            return;
        }
        if let Some(Gesture::BoxSelect { start, add, .. }) = stage.gesture {
            let t = stage.transform();
            self.ws
                .marquee(&stage.hits, t.local(start), t.local(pos), add);
            stage.cancel();
            cx.notify();
            return;
        }
        if let Some(Gesture::Move(mut drag)) = stage.gesture.take() {
            drag.update(stage.transform(), pos, free);
            self.status = match self
                .ws
                .finish_transform(&drag.target, drag.delta, drag.edge)
            {
                Ok(true) => "已应用画布更改".into(),
                Ok(false) => String::new(),
                Err(e) => e,
            };
            cx.notify();
        }
    }
    pub(super) fn cancel_drag(&mut self, cx: &mut Context<Self>) {
        if self.preview.stage.cancel() {
            self.status = "已取消拖动".into();
            cx.notify();
        }
    }
}
impl Editor {
    pub(super) fn arrangement(&self, cx: &mut Context<Self>) -> Div {
        if !self.ws.writable() {
            return div();
        }
        let count = self.ws.doc().unwrap().selection().len();
        use crate::workspace::Layout::{Align, Distribute, Grid, SameSize};
        let actions = [
            ("左齐", Align(0, 0)),
            ("水平居中", Align(0, 1)),
            ("右齐", Align(0, 2)),
            ("顶齐", Align(1, 0)),
            ("垂直居中", Align(1, 1)),
            ("底齐", Align(1, 2)),
            ("横向等距", Distribute(0)),
            ("纵向等距", Distribute(1)),
            ("同宽", SameSize(0)),
            ("同高", SameSize(1)),
            ("表格排列", Grid),
        ];
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .p_3()
            .child(workbench::section("对齐与分布"))
            .children(
                actions
                    .into_iter()
                    .filter(|(_, action)| {
                        count >= action.minimum()
                            && self.ws.layout_available(&self.preview.stage.hits, *action)
                    })
                    .map(|(label, action)| {
                        button(label)
                            .px_1()
                            .text_size(px(12.))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.leave(cx) {
                                    window.focus(&this.canvas_focus);
                                    this.status = this
                                        .ws
                                        .arrange(&this.preview.stage.hits, action)
                                        .map(|_| "已应用排版".to_string())
                                        .unwrap_or_else(|e| e);
                                }
                            }))
                    }),
            )
    }
}
impl Preview {
    pub(super) fn surface(
        &self,
        ws: &Workspace,
        focus: &gpui::FocusHandle,
        skin: Option<&super::official::Skin>,
        cx: &mut Context<Editor>,
    ) -> Div {
        let official = skin.is_some();
        let stage = &self.stage;
        let title = div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .flex_none()
            .bg(rgb(workbench::RAISED))
            .text_color(rgb(workbench::MUTED))
            .text_size(px(13.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(self.label.clone()),
            )
            .when(ws.writable() && !official, |d| {
                d.child(button("组件尺寸").on_click(cx.listener(|this, _, w, cx| {
                    if this.leave(cx) {
                        this.zen = false;
                        this.start_size(w, cx);
                    }
                })))
            })
            .child(format!("{:.0}%", stage.view.zoom * 100.))
            .child(button("适应").on_click(cx.listener(|this, _, _, cx| {
                this.preview.stage.view = View::default();
                this.preview.stage.cancel();
                cx.notify();
            })));
        let pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(rgb(if official { 0x666666 } else { workbench::STAGE }))
            .when(!official, |d| d.child(title));
        let Some(frame) = self
            .live
            .as_ref()
            .map(|l| l.frame.clone())
            .or_else(|| self.frame.clone())
        else {
            return pane.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .child(if ws.doc().is_some() {
                        "无法预览组件"
                    } else {
                        "打开组件开始编辑"
                    })
                    .child(
                        div()
                            .text_color(rgb(workbench::MUTED))
                            .child(if ws.doc().is_some() {
                                self.label.clone()
                            } else {
                                "在资源库中搜索或选择组件".into()
                            }),
                    ),
            );
        };
        let hits = self.live.as_ref().map(|l| &l.hits).unwrap_or(&stage.hits);
        let selected: Vec<_> = ws
            .doc()
            .into_iter()
            .flat_map(|doc| doc.visual_selection())
            .filter_map(|i| hits.rect(i))
            .collect();
        let resize = ws
            .doc()
            .filter(|_| ws.writable())
            .and_then(|d| d.resize_box(hits))
            .map(|(_, rect)| rect);
        let transform = stage.transform_tool && ws.doc().is_some_and(|d| d.resizable().is_some());
        let vertex_handles = if transform {
            vertices(
                ws,
                hits,
                match &stage.gesture {
                    Some(Gesture::Vertex(v)) => Some(v.as_ref()),
                    _ => None,
                },
            )
        } else {
            None
        };
        let pivot = match &stage.gesture {
            Some(Gesture::Pivot(d)) => d.value,
            _ => ws.doc().map_or([0., 0.], pivot_value),
        };
        let multiple = selected.len() > 1;
        let moving = self.live.is_some();
        let active = match &stage.gesture {
            Some(Gesture::Vertex(d)) => vertex_handles
                .as_ref()
                .and_then(|points| points.get(d.vertex))
                .map(|&pt| (d.as_ref(), pt)),
            _ => None,
        };
        let hint = active.map(|(drag, pt)| {
            let raw = &drag.op.attrs[drag.key()];
            let value = if drag.radius.is_some() {
                format!("半径 × {}", raw.split(',').nth(drag.vertex).unwrap_or("1"))
            } else {
                raw.split(',')
                    .skip(drag.vertex * 2)
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let t = stage.transform();
            let b = stage.bounds.get();
            let p = t.rect([pt[0], pt[1], 0., 0.]).origin;
            let left = (f32::from(p.x - b.origin.x) + 13.)
                .clamp(0., (f32::from(b.size.width) - 172.).max(0.));
            let top = (f32::from(p.y - b.origin.y) - 30.)
                .clamp(0., (f32::from(b.size.height) - 25.).max(0.));
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .max_w(px(170.))
                .truncate()
                .bg(rgb(0x202020))
                .text_color(rgb(0xffdfa5))
                .text_xs()
                .px_2()
                .py_1()
                .child(format!("点 {} · {value}", drag.vertex + 1))
        });
        let lines = match &stage.gesture {
            Some(Gesture::Move(d)) => d.lines.map(|line| line.map(|v| v as f32)),
            Some(Gesture::Vertex(_)) => active.map_or([None, None], |(drag, pt)| {
                std::array::from_fn(|i| drag.snapped[i].then_some(pt[i]))
            }),
            _ => [None, None],
        };
        let marquee = match stage.gesture {
            Some(Gesture::BoxSelect {
                start: [x, y],
                end: [u, v],
                ..
            }) => Some(Bounds::new(
                point(px(x.min(u)), px(y.min(v))),
                size(px((u - x).abs()), px((v - y).abs())),
            )),
            _ => None,
        };
        let hot = match (&stage.gesture, stage.hover) {
            (Some(Gesture::Move(d)), _) if d.edge != [0, 0] => Some(d.edge),
            (None, Some(Hover::Resize(edge))) if resize.is_some() && !stage.hand_tool => Some(edge),
            _ => None,
        };
        let cursor = if matches!(stage.gesture, Some(Gesture::Pan { .. })) {
            gpui::CursorStyle::ClosedHand
        } else if stage.hand_tool {
            gpui::CursorStyle::OpenHand
        } else {
            hot.map_or(gpui::CursorStyle::Arrow, resize_cursor)
        };
        let view = stage.view;
        let image = stage.image;
        let bounds = stage.bounds.clone();
        let hovered = stage.hover_row().and_then(|row| {
            let doc = ws.doc()?;
            if doc.selected(row) {
                return None;
            }
            let display = doc
                .layer_rows("")
                .into_iter()
                .find_map(|(display, i)| (i == row).then_some(display))?;
            hits.rect(display)
        });
        let layer = canvas(
            move |b, _, _| bounds.set(b),
            move |b, _, window, _| {
                let t = view.transform(b, image);
                let board = t.rect([0., 0., image[0], image[1]]);
                if official {
                    // Anchor the 8-on/4-off pattern to the document, even when panned.
                    let phase =
                        |delta: Pixels| (f32::from(delta).round() as i32).rem_euclid(12) - 8;
                    let first_y = phase(board.origin.y - b.origin.y);
                    let first_x = phase(board.origin.x - b.origin.x);
                    for x in [board.origin.x, board.right() - px(1.)] {
                        for y in (first_y..f32::from(b.size.height) as i32).step_by(12) {
                            window.paint_quad(gpui::fill(
                                Bounds::new(
                                    point(x, b.origin.y + px(y as f32)),
                                    size(px(1.), px(8.)),
                                ),
                                rgb(0),
                            ));
                        }
                    }
                    for y in [board.origin.y, board.bottom() - px(1.)] {
                        for x in (first_x..f32::from(b.size.width) as i32).step_by(12) {
                            window.paint_quad(gpui::fill(
                                Bounds::new(
                                    point(b.origin.x + px(x as f32), y),
                                    size(px(8.), px(1.)),
                                ),
                                rgb(0),
                            ));
                        }
                    }
                } else {
                    window.paint_quad(outline(board, rgb(workbench::LINE), Default::default()));
                }
                if let Err(e) = window.paint_image(
                    t.rect([0., 0., image[0], image[1]]),
                    Default::default(),
                    frame,
                    0,
                    false,
                ) {
                    eprintln!("画布绘制失败: {e}");
                    return;
                }
                if let Some(rect) = hovered {
                    let bounds = t.rect(rect.map(|n| n as f32));
                    window.paint_quad(outline(bounds, rgb(0x76caff), Default::default()));
                    #[cfg(test)]
                    HOVER_PAINT.with(|p| p.set(Some(bounds)));
                }
                if let Some(r) = marquee {
                    window.paint_quad(gpui::fill(r, gpui::rgba(0x58c9ff33)));
                    window.paint_quad(outline(r, rgb(0x58c9ff), Default::default()));
                }
                for rect in selected {
                    let mut r = t.rect(rect.map(|v| v as f32));
                    if official {
                        r.origin.x -= px(1.);
                        r.origin.y -= px(1.);
                        r.size.width += px(2.);
                        r.size.height += px(2.);
                    }
                    window.paint_quad(outline(
                        r,
                        rgb(if moving {
                            0x65e3bc
                        } else if official {
                            0x1f66d1
                        } else {
                            0x58c9ff
                        }),
                        Default::default(),
                    ));
                }
                if let Some(points) = vertex_handles {
                    for [x, y] in points {
                        let p = t.rect([x, y, 0., 0.]).origin;
                        let handle =
                            Bounds::new(point(p.x - px(4.), p.y - px(4.)), size(px(8.), px(8.)));
                        window.paint_quad(gpui::fill(handle, rgb(0xffbb54)));
                        window.paint_quad(outline(handle, rgb(0x242424), Default::default()));
                    }
                } else if let Some(rect) = resize {
                    if multiple {
                        window.paint_quad(outline(
                            t.rect(rect.map(|v| v as f32)),
                            rgb(0x83bfff),
                            Default::default(),
                        ));
                    }
                    if transform {
                        for ([x, y], color) in [
                            (rotation_grip(rect, t), 0x65e3bc),
                            (pivot_point(rect, t, pivot), 0xffbb54),
                        ] {
                            let bounds =
                                Bounds::new(point(px(x - 5.), px(y - 5.)), size(px(10.), px(10.)));
                            window.paint_quad(gpui::fill(bounds, rgb(color)));
                            window.paint_quad(outline(bounds, rgb(0x242424), Default::default()));
                        }
                    }
                    for e in HANDLES {
                        let [x, y] = handle(rect, e, t);
                        if hot == Some(e) {
                            window.paint_quad(gpui::fill(
                                Bounds::new(point(px(x - 5.), px(y - 5.)), size(px(10.), px(10.))),
                                rgb(0xf5faff),
                            ));
                            #[cfg(test)]
                            HANDLE_PAINT.with(|p| p.set(Some((e, cursor))));
                        }
                        if official {
                            for (radius, color) in [(3., 0x0052cc), (2., 0x0066ff)] {
                                window.paint_quad(gpui::fill(
                                    Bounds::new(
                                        point(px(x - radius), px(y - radius)),
                                        size(px(radius * 2.), px(radius * 2.)),
                                    ),
                                    rgb(color),
                                ));
                            }
                            continue;
                        }
                        window.paint_quad(gpui::fill(
                            Bounds::new(point(px(x - 3.5), px(y - 3.5)), size(px(7.), px(7.))),
                            rgb(0xbceaff),
                        ));
                    }
                }
                for (i, line) in lines.into_iter().enumerate() {
                    if let Some(v) = line {
                        let pos = px(t.origin[i] + v * t.scale);
                        let r = if i == 0 {
                            Bounds::new(point(pos, b.origin.y), size(px(1.), b.size.height))
                        } else {
                            Bounds::new(point(b.origin.x, pos), size(b.size.width, px(1.)))
                        };
                        window.paint_quad(gpui::fill(r, rgb(0xffb55f)));
                    }
                }
            },
        )
        .size_full();
        let tools = div()
            .flex()
            .flex_none()
            .gap_1()
            .px_1()
            .py_1()
            .text_xs()
            .children(
                [
                    ("文本", Tool::Insert(Insert::Text)),
                    ("矩形", Tool::Insert(Insert::Graph)),
                    ("上移", Tool::Layer(true)),
                    ("下移", Tool::Layer(false)),
                    ("删除", Tool::Delete),
                ]
                .into_iter()
                .filter(|(_, tool)| !official || !matches!(tool, Tool::Insert(_)))
                .map(|(label, tool)| {
                    button(label).px_2().on_click(
                        cx.listener(move |this, _, window, cx| this.structure(tool, window, cx)),
                    )
                }),
            );
        let area = div()
            .track_focus(focus)
            .id("stage-hover-area")
            .cursor(cursor)
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                let stage = &mut this.preview.stage;
                if !*over && matches!(stage.hover, Some(Hover::Canvas(_) | Hover::Resize(_))) {
                    stage.hover = None;
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(|this, drag: &super::ResourceDrag, window, cx| {
                this.drop_resource(drag.entry, coords(window.mouse_position()), window, cx);
            }))
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| this.canvas_key(e, cx)))
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .relative()
            .child(layer)
            .children(hint)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, window, cx| {
                    this.canvas_down(e, window, cx)
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, e: &gpui::MouseDownEvent, w, cx| {
                    let stage = &this.preview.stage;
                    if stage.gesture.is_some() {
                        return;
                    }
                    let row = stage.hit_row(&this.ws, e.position);
                    use super::pointer::Target;
                    this.show_context(row.map_or(Target::Empty, Target::Object), e, w, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, _| {
                    let s = &mut this.preview.stage;
                    s.gesture = Some(Gesture::Pan {
                        start: coords(e.position),
                        origin: s.view.pan,
                    });
                }),
            )
            .on_mouse_move(
                cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| this.canvas_move(e, cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    this.release(coords(e.position), e.modifiers.alt, cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.cancel_drag(cx)),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|this, _, _, _| {
                    this.preview.stage.cancel();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Middle,
                cx.listener(|this, _, _, cx| this.cancel_drag(cx)),
            )
            .on_scroll_wheel(cx.listener(|this, e: &gpui::ScrollWheelEvent, _, cx| {
                let s = &mut this.preview.stage;
                if s.gesture.is_none() {
                    let amount = f32::from(e.delta.pixel_delta(px(24.)).y);
                    let t = s.transform();
                    s.view
                        .zoom_at(coords(e.position), (amount * 0.006).exp(), t);
                    cx.notify();
                }
                cx.stop_propagation();
            }));
        if official {
            // The editor scrolls over a virtual work surface with room around the document.
            let indicators = canvas(
                |_, _, _| (),
                move |b, _, window, _| {
                    let w = (f32::from(b.size.width) - 12.).max(0.);
                    let h = (f32::from(b.size.height) - 12.).max(0.);
                    if w < 16. || h < 16. {
                        return;
                    }
                    let viewport = Bounds::new(b.origin, size(px(w), px(h)));
                    let t = view.transform(viewport, image);
                    for (i, extent) in [w, h].into_iter().enumerate() {
                        let length = (extent * (extent - 4.) / (t.size[i] + 800.).max(extent))
                            .floor()
                            .clamp(12., extent);
                        let start = ((extent - length) / 2. - view.pan[i] * length / extent)
                            .round()
                            .clamp(0., extent - length);
                        let (x, y, sw, sh) = if i == 0 {
                            (start, h + 1., length, 10.)
                        } else {
                            (w + 1., start, 10., length)
                        };
                        window.paint_quad(
                            gpui::fill(
                                Bounds::new(
                                    point(b.origin.x + px(x), b.origin.y + px(y)),
                                    size(px(sw), px(sh)),
                                ),
                                rgb(0x505050),
                            )
                            .corner_radii(px(5.)),
                        );
                    }
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full();
            return pane
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .h(px(33.))
                        .relative()
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom(px(1.))
                                .h(px(1.))
                                .bg(rgb(0x292828)),
                        )
                        .bg(rgb(0x383838))
                        .child(
                            div()
                                .id("create-controller")
                                .h(px(23.))
                                .px_1()
                                .text_xs()
                                .text_color(rgb(0xbdbdbd))
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .hover(|d| d.bg(rgb(0x454545)))
                                .when_some(skin, |d, skin| d.child(skin.add_controller_label()))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if this.ws.writable() {
                                        this.control_action("", "新建控制器", window, cx)
                                    }
                                })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .pr(px(12.))
                        .pb(px(12.))
                        .border_b_1()
                        .border_color(rgb(0x292828))
                        .bg(rgb(0x3f3f3f))
                        .relative()
                        .child(area.bg(rgb(0x666666)))
                        .child(indicators),
                );
        }
        pane.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .px_1()
                .bg(rgb(workbench::PANEL))
                .when(ws.writable(), |d| d.child(tools)),
        )
        .child(area)
        .child(
            div()
                .px_2()
                .py_1()
                .text_xs()
                .text_color(rgb(0xacbfd4))
                .truncate()
                .child("Ctrl 框选 · Shift 多选 · Alt 暂停吸附 · 方向键微调"),
        )
    }
}

#[cfg(test)]
mod window_tests;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn in_process_marquee_update_cancel_and_reverse_drag() {
        let mut stage = Stage {
            image: [200., 100.],
            ..Default::default()
        };
        stage.bounds.set(Bounds::new(
            point(px(10.), px(15.)),
            size(px(400.), px(200.)),
        ));
        let start = [210., 135.];
        stage.gesture = Some(Gesture::BoxSelect {
            start,
            end: start,
            add: true,
        });
        stage.update(Some(MouseButton::Left), [30., 35.], false);
        let Some(Gesture::BoxSelect { start, end, add }) = stage.gesture else {
            panic!("lost marquee")
        };
        assert!(add);
        assert_eq!(stage.transform().local(start), [100., 60.]);
        assert_eq!(stage.transform().local(end), [10., 10.]);
        assert!(stage.cancel());
        assert!(stage.gesture.is_none());
        stage.gesture = Some(Gesture::BoxSelect {
            start,
            end,
            add: false,
        });
        stage.update(None, end, false);
        assert!(stage.gesture.is_none());
    }
    #[test]
    fn snap_uses_screen_distance_and_preserves_stationary_axis() {
        let guides = Guides {
            axes: [vec![40, 80], vec![30]],
        };
        let rect = [10, 10, 20, 20];
        assert_eq!(guides.snap(rect, [8, 0], [0, 0], 2.).0, [10, 0]);
        assert_eq!(guides.snap(rect, [8, 0], [0, 0], 4.).0, [8, 0]);
        assert_eq!(guides.snap(rect, [0, 0], [0, 0], 1.).0, [0, 0]);
        assert_eq!(guides.snap(rect, [8, 2], [1, 0], 1.).0, [10, 0]);
    }
    #[test]
    fn official_view_preserves_pixels_and_pointer_anchor() {
        let mut stage = Stage::default();
        stage.open(true);
        stage.image = [320., 180.];
        stage.bounds.set(Bounds::new(
            point(px(496.), px(115.)),
            size(px(368.), px(650.)),
        ));
        let t = stage.transform();
        assert_eq!(t.origin, [520., 350.]);
        assert_eq!(t.scale, 1.);
        let pointer = [548., 374.];
        stage.view.zoom_at(pointer, 2., t);
        assert_eq!(stage.transform().local(pointer), [28., 24.]);
    }
    #[test]
    fn fit_zoom_and_pointer_drag_use_same_logical_coordinates() {
        let mut view = View::default();
        let bounds = Bounds::new(point(px(15.), px(30.)), size(px(400.), px(300.)));
        let image = [200., 100.];
        let m = view.transform(bounds, image);
        assert_eq!(m.local([15., 80.]), [0., 0.]);
        let mouse = [115., 130.];
        view.zoom_at(mouse, 2., m);
        let after = view.transform(bounds, image);
        assert_eq!(after.local(mouse), [50., 25.]);
        assert_eq!(after.delta(mouse, [116., 131.]), [0, 0]);
        assert_eq!(after.delta(mouse, [127., 122.]), [3, -2]);
        view.pan[0] += 40.;
        assert_eq!(
            view.transform(bounds, image).local([155., 130.]),
            [50., 25.]
        );
    }
}

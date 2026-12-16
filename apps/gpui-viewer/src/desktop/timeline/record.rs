//! Drag in component space; only a completed gesture writes a transition item.
use super::*;
use fgui_model::{Component, StructOp};
use fgui_render::{HitMap, Transition};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Recorder {
    mode: Option<&'static str>,
    drag: Option<Gesture>,
    hits: HitMap,
    pub(super) size: [f32; 2],
    bounds: Rc<Cell<Bounds<gpui::Pixels>>>,
}
struct Gesture {
    start: [f32; 2],
    origin: [f64; 2],
    field: &'static str,
    op: StructOp,
    before: Option<(Component, Transition)>,
    stamp: (usize, u64),
    frame: f64,
    last: Option<String>,
}
fn pair(raw: &str) -> Option<[f64; 2]> {
    let (x, y) = raw.split_once(',')?;
    let num = |s: &str| s.trim().parse::<f64>().ok().filter(|v| v.abs() <= 65536.);
    Some([num(x)?, num(y)?])
}
impl Recorder {
    pub(super) fn enabled(&self) -> bool {
        self.mode.is_some()
    }
    pub(super) fn update(&mut self, hits: HitMap, size: [u32; 2]) {
        self.hits = hits;
        self.size = size.map(|v| v as f32);
    }
    fn local(&self, pos: gpui::Point<gpui::Pixels>) -> Option<[f32; 2]> {
        let bounds = self.bounds.get();
        let [w, h] = self.size;
        let (vw, vh) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let k = (vw / w).min(vh / h);
        if !k.is_finite() || k <= 0. {
            return None;
        }
        Some([
            (f32::from(pos.x - bounds.origin.x) - (vw - w * k) * 0.5) / k,
            (f32::from(pos.y - bounds.origin.y) - (vh - h * k) * 0.5) / k,
        ])
    }
}
impl Player {
    pub(super) fn extent(&self) -> f64 {
        if self.record.enabled() {
            self.clip
                .duration
                .max(self.clip.fps * 2.)
                .max(self.frame.ceil())
        } else {
            self.clip.duration
        }
    }
    fn gesture(
        &self,
        ws: &Workspace,
        pt: [f32; 2],
        mode: &'static str,
    ) -> Result<(usize, Gesture), String> {
        let doc = ws.doc().ok_or("未打开文档")?;
        let index = self
            .record
            .hits
            .hit_test(pt[0], pt[1])
            .ok_or("请拖动画面中的可见元素")?;
        let (row, target) = doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .nth(index)
            .ok_or("目标已改变")?;
        let id = target.id.as_str();
        if id.is_empty()
            || target.attrs.contains_key("group")
            || matches!(
                target.attrs.get("locked").map(String::as_str),
                Some("true" | "1")
            )
        {
            return Err("请选择未锁定且未分组的元素".into());
        }
        let frame = self.frame.floor();
        if !(0.0..=1_000_000.).contains(&frame) {
            return Err("播放头超出录制范围".into());
        }
        let at = frame as u32;
        let sample = self.clip.sample(&self.base, frame);
        let el = sample
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .and_then(|list| list.elems().nth(index))
            .ok_or("找不到目标")?;
        let (attr, gear, default) = match mode {
            "XY" => ("xy", "gearXY", "0,0"),
            "Size" => ("size", "gearSize", ""),
            "Rotation" => ("rotation", "gearLook", "0"),
            "Scale" => ("scale", "gearSize", "1,1"),
            "Alpha" => ("alpha", "gearLook", "1"),
            _ => return Err("无效录制模式".into()),
        };
        if doc.elements[row + 1..]
            .iter()
            .take_while(|e| e.depth > 1)
            .any(|e| e.kind == gear)
        {
            return Err("该属性由 Gear 控制，无法自动录制".into());
        }
        let raw = el.attr(attr).unwrap_or(default);
        let origin = if mode == "Rotation" {
            [
                raw.parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite())
                    .ok_or("旋转角度无效")?,
                0.,
            ]
        } else if mode == "Alpha" {
            [
                raw.parse::<f64>()
                    .ok()
                    .filter(|v| (0.0..=1.0).contains(v))
                    .ok_or("透明度无效")?,
                0.,
            ]
        } else {
            pair(raw).ok_or("录制尺寸需要明确的宽高")?
        };
        let mut previous = 0;
        let mut segments = Vec::new();
        for (index, item) in self
            .items()
            .enumerate()
            .filter(|(_, e)| e.attr("target") == Some(id) && e.attr("type") == Some(mode))
        {
            let parse = |key: &str| {
                item.attr(key)
                    .unwrap_or("0")
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n <= 1_000_000)
                    .ok_or("已有关键帧时间无效")
            };
            let start = parse("time")?;
            if start > at {
                continue;
            }
            if item.attr("repeat").is_some_and(|v| v != "0")
                || item.attr("yoyo") == Some("true")
                || item.attr("path").is_some()
            {
                return Err("循环或路径轨道请用关键帧表单编辑".into());
            }
            let end = start
                + if item.attr("tween") == Some("true") {
                    parse("duration")?
                } else {
                    0
                };
            if end >= at {
                segments.push((index, start, end));
            } else {
                previous = previous.max(end);
            }
        }
        segments.sort_by_key(|s| s.1);
        let (mut op, field) = if let Some(&(index, start, end)) = segments.first() {
            if segments.len() == 1 && (start == at || end == at) {
                let key = if start == end {
                    "value"
                } else if start == at {
                    "startValue"
                } else {
                    "endValue"
                };
                (ws.motion_op("update", &self.clip.name, index, "")?, key)
            } else {
                let shared = segments.len() == 2
                    && start < at
                    && end == at
                    && segments[1].1 == at
                    && segments[1].2 > at;
                if segments.len() != 1 && !shared {
                    return Err("同一帧存在重叠轨道，请用表单编辑".into());
                }
                let mut op = ws.motion_op("splice", &self.clip.name, index, "")?;
                op.attrs = Some(BTreeMap::from([("frame".into(), at.to_string())]));
                (op, "value")
            }
        } else {
            let mut op = ws.motion_op("add", &self.clip.name, 0, "")?;
            let mut attrs = BTreeMap::from([
                ("type".into(), mode.into()),
                ("target".into(), id.into()),
                ("time".into(), previous.to_string()),
            ]);
            if at > previous {
                attrs.insert("duration".into(), (at - previous).to_string());
                attrs.insert("ease".into(), "Linear".into());
                attrs.insert("startValue".into(), raw.into());
            }
            op.attrs = Some(attrs);
            (op, if at == previous { "value" } else { "endValue" })
        };
        op.attrs.get_or_insert_with(BTreeMap::new);
        Ok((
            row,
            Gesture {
                start: pt,
                origin,
                field,
                op,
                before: None,
                stamp: (doc.entry, doc.revision),
                frame,
                last: None,
            },
        ))
    }
    pub(super) fn record_view(&self, image: Arc<RenderImage>, cx: &mut Context<Editor>) -> Div {
        let bounds = self.record.bounds.clone();
        let [w, h] = self.record.size;
        let area = canvas(
            move |b, _, _| bounds.set(b),
            move |b, _, window, _| {
                let vw = f32::from(b.size.width);
                let vh = f32::from(b.size.height);
                let k = (vw / w).min(vh / h);
                let dest = Bounds::new(
                    point(
                        b.origin.x + px((vw - w * k) / 2.),
                        b.origin.y + px((vh - h * k) / 2.),
                    ),
                    gpui::size(px(w * k), px(h * k)),
                );
                if let Err(e) = window.paint_image(dest, Default::default(), image, 0, false) {
                    eprintln!("动效画布绘制失败: {e}");
                }
            },
        )
        .size_full();
        div()
            .size_full()
            .cursor_pointer()
            .child(area)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                    if let Some(pt) = this
                        .motion
                        .as_ref()
                        .and_then(|p| p.record.local(e.position))
                    {
                        this.record_start(pt, cx);
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) {
                    if let Some(pt) = this
                        .motion
                        .as_ref()
                        .and_then(|p| p.record.local(e.position))
                    {
                        this.record_move(pt, cx);
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    let pt = this.motion.as_ref().and_then(|p| {
                        p.record
                            .local(e.position)
                            .filter(|pt| (0..2).all(|i| pt[i] >= 0. && pt[i] < p.record.size[i]))
                    });
                    if let Some(pt) = pt {
                        this.record_move(pt, cx);
                    }
                    this.record_end(pt.is_some(), cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.record_end(false, cx)),
            )
    }
    pub(super) fn record_buttons(&self, mut bar: Div, cx: &mut Context<Editor>) -> Div {
        for (kind, label) in [
            ("XY", "录位置"),
            ("Size", "录尺寸"),
            ("Alpha", "录透明度"),
            ("Rotation", "录旋转"),
            ("Scale", "录缩放"),
        ] {
            bar = bar.child(
                button(label)
                    .px_2()
                    .when(self.record.mode == Some(kind), |b| b.bg(rgb(0xaf4335)))
                    .on_click(cx.listener(move |this, _, _, cx| this.arm_record(kind, cx))),
            );
        }
        if self.record.enabled() {
            bar = bar.child(
                button("停止录制").on_click(cx.listener(|this, _, _, cx| this.arm_record("", cx))),
            );
        }
        bar
    }
}
impl Editor {
    pub(in crate::desktop) fn arm_record(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        if !self.ws.writable() || self.motion_form.is_some() {
            return;
        }
        self.record_end(false, cx);
        if let Some(p) = &mut self.motion {
            p.started = None;
            p.audio.stop();
            p.frame = p.frame.floor();
            p.record.mode = (!kind.is_empty()).then_some(kind);
            if kind.is_empty() {
                p.frame = p.frame.min(p.clip.duration);
            }
            self.status = match kind {
                "Rotation" => "录旋转 · 横向拖动，每单位 1°",
                "Scale" => "录缩放 · 横纵拖动分别调整宽高比例，每单位 1%",
                "XY" => "录位置 · 拖动元素，松开保存",
                "Size" => "录尺寸 · 向右增宽，向下增高",
                "Alpha" => "录透明度 · 向上增加，向下减少，每单位 1%",
                _ => "已停止录制",
            }
            .into();
            cx.notify();
        }
    }
    pub(in crate::desktop) fn record_start(&mut self, pt: [f32; 2], cx: &mut Context<Self>) {
        if self.motion_form.is_some() {
            return;
        }
        let Some(p) = &mut self.motion else {
            return;
        };
        let Some(mode) = p.record.mode else {
            return;
        };
        if p.record.drag.is_some() {
            return;
        }
        p.started = None;
        p.audio.stop();
        p.frame = p.frame.floor();
        // Another pointer-down may arrive before GPUI paints the preceding edit.
        if p.last_frame != Some(p.frame) {
            let Some(doc) = self.ws.doc() else {
                return;
            };
            let pkg = &self.ws.project.packages[self.ws.entries[doc.entry].package];
            match self.preview.renderer.render_transition(
                &self.ws.project,
                pkg,
                &p.base,
                &doc.pages,
                &p.clip,
                p.frame,
            ) {
                Ok(frame) => p
                    .record
                    .update(frame.hits, [frame.pixels.width(), frame.pixels.height()]),
                Err(e) => {
                    self.status = e;
                    cx.notify();
                    return;
                }
            }
        }
        match p.gesture(&self.ws, pt, mode) {
            Ok((row, drag)) => {
                self.ws.select_only(row);
                p.record.drag = Some(drag);
                self.status = "录制中 · 移出画布松手取消".into();
            }
            Err(e) => self.status = e,
        }
        cx.notify();
    }
    pub(in crate::desktop) fn record_move(&mut self, pt: [f32; 2], cx: &mut Context<Self>) {
        let Some(p) = &mut self.motion else {
            return;
        };
        let Some(d) = &mut p.record.drag else {
            return;
        };
        let mode = p.record.mode.unwrap();
        let [dx, dy] = [0, 1].map(|i| f64::from((pt[i] - d.start[i]).round()));
        let mut value = [d.origin[0] + dx, d.origin[1] + dy];
        if mode == "Rotation" {
            value = [d.origin[0] + dx, 0.];
        } else if mode == "Scale" {
            value = [d.origin[0] + dx / 100., d.origin[1] + dy / 100.];
        } else if mode == "Size" {
            value = value.map(|n| n.clamp(1., 65536.));
        } else if mode == "Alpha" {
            value = [(d.origin[0] - dy / 100.).clamp(0., 1.), 0.];
        }
        let encoded = if matches!(mode, "Alpha" | "Rotation") {
            value[0].to_string()
        } else {
            format!("{},{}", value[0], value[1])
        };
        if d.last.as_ref() == Some(&encoded) {
            return;
        }
        d.last = Some(encoded.clone());
        if let Some((base, clip)) = d.before.take() {
            p.base = base;
            p.clip = clip;
        }
        p.last_frame = None;
        cx.notify();
        if value == d.origin {
            self.status = "数值未变化".into();
            return;
        }
        d.op.attrs
            .as_mut()
            .unwrap()
            .insert(d.field.into(), encoded.clone());
        let result = self.ws.motion_draft(&d.op).and_then(|base| {
            let clip = linked_clips(&self.ws, &base)
                .into_iter()
                .find(|c| c.name == p.clip.name)
                .ok_or("动效不存在")?;
            Ok((base, clip))
        });
        match result {
            Ok((base, clip)) => {
                d.before = Some((
                    std::mem::replace(&mut p.base, base),
                    std::mem::replace(&mut p.clip, clip),
                ));
                self.status = format!("{mode}  {encoded} · 松开保存，移出画布取消");
            }
            Err(e) => self.status = e,
        }
    }
    pub(in crate::desktop) fn record_end(&mut self, commit: bool, cx: &mut Context<Self>) {
        let Some(p) = &mut self.motion else {
            return;
        };
        let Some(d) = p.record.drag.take() else {
            return;
        };
        cx.notify();
        let Some((base, clip)) = d.before else {
            if self.status.starts_with("录制中") {
                self.status = "未录制变更".into();
            }
            return;
        };
        if commit
            && self
                .ws
                .doc()
                .is_some_and(|doc| (doc.entry, doc.revision) == d.stamp)
            && p.frame == d.frame
        {
            match self.ws.save_motion(d.op) {
                Ok(()) => {
                    self.status = format!("已录制第 {} 帧", d.frame);
                    return;
                }
                Err(e) => self.status = e,
            }
        } else {
            self.status = "录制已取消".into();
        }
        p.base = base;
        p.clip = clip;
        p.last_frame = None;
    }
}

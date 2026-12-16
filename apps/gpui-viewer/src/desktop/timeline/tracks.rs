//! Timeline coordinates are in frames. XML item indices never depend on visual lane order.
use super::*;
use std::collections::BTreeMap;

pub(super) struct Tracks {
    scale: f32,
    selected: Option<usize>,
    extra: std::collections::BTreeSet<usize>,
    copied: Vec<fgui_xml::Element>,
    drag: Option<Drag>,
}
impl Default for Tracks {
    fn default() -> Self {
        Self {
            scale: 8.,
            selected: None,
            extra: Default::default(),
            copied: vec![],
            drag: None,
        }
    }
}
struct Drag {
    index: usize,
    x: f32,
    time: i32,
    duration: i32,
    resize: bool,
    revision: u64,
    entry: usize,
    before: Option<(fgui_model::Component, fgui_render::Transition)>,
    pending: Option<Vec<fgui_model::StructOp>>,
    indices: std::collections::BTreeSet<usize>,
    last: i32,
    original_frame: f64,
}
impl Drag {
    fn initial(&self) -> i32 {
        if self.resize {
            self.duration
        } else {
            self.time
        }
    }
    fn snapped(&self, x: f32, scale: f32) -> i32 {
        let delta = ((x - self.x) / scale).round() as i32;
        self.initial()
            .saturating_add(delta)
            .clamp(i32::from(self.resize), 1_000_000)
    }
}
fn frames(item: &fgui_xml::Element) -> (i32, i32) {
    let n = |k: &str| {
        item.attr(k)
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or_default()
            .clamp(0, 1_000_000)
    };
    (
        n("time"),
        if item.attr("tween") == Some("true") {
            n("duration")
        } else {
            0
        },
    )
}
#[derive(Clone, Copy)]
struct Span {
    index: usize,
    time: i32,
    duration: i32,
}
// Split colliding spans onto subrows so even coincident keys remain selectable.
fn pack(mut spans: Vec<Span>, scale: f32) -> Vec<Vec<Span>> {
    spans.sort_by_key(|s| (s.time, s.index));
    let mut lines: Vec<Vec<Span>> = vec![];
    for span in spans {
        let available = lines.iter_mut().find(|line| {
            line.last().is_none_or(|prev| {
                ((span.time - prev.time) as f32) * scale >= width(*prev, scale) + 2.
            })
        });
        match available {
            Some(line) => line.push(span),
            None => lines.push(vec![span]),
        }
    }
    lines
}
fn width(s: Span, scale: f32) -> f32 {
    if s.duration > 0 {
        (s.duration as f32 * scale).max(18.)
    } else {
        10.
    }
}
impl Editor {
    #[cfg(test)]
    pub(in crate::desktop) fn probe_group_drag(&mut self, cx: &mut Context<Self>) {
        let p = self.motion.as_mut().unwrap();
        p.tracks.selected = Some(0);
        p.tracks.extra.insert(1);
        let before = self.ws.doc().unwrap().undo.len();
        for commit in [false, true] {
            self.track_begin(0, false, 40., cx);
            self.track_drag(56., cx);
            let p = self.motion.as_ref().unwrap();
            assert_eq!(p.items().map(|e| frames(e).0).collect::<Vec<_>>(), [2, 32]);
            assert_eq!(self.ws.doc().unwrap().undo.len(), before);
            self.track_finish(commit, cx);
            assert_eq!(
                self.ws.doc().unwrap().undo.len(),
                before + usize::from(commit)
            );
        }
    }
    pub(in crate::desktop) fn track_begin(
        &mut self,
        index: usize,
        resize: bool,
        x: f32,
        cx: &mut Context<Self>,
    ) {
        if self.motion_form.is_some() {
            return;
        }
        let Some(p) = &mut self.motion else {
            return;
        };
        if p.tracks.drag.is_some() {
            return;
        }
        let Some((id, (time, duration))) = p
            .items()
            .nth(index)
            .map(|e| (e.attr("target").unwrap_or_default().to_owned(), frames(e)))
        else {
            return;
        };
        if resize && duration == 0 {
            return;
        }
        p.started = None;
        p.audio.stop();
        let mut indices = p.tracks.extra.clone();
        indices.extend(p.tracks.selected);
        if !indices.contains(&index) {
            indices.clear();
            indices.insert(index);
        }
        p.tracks.extra = indices.iter().copied().filter(|i| *i != index).collect();
        p.tracks.selected = Some(index);
        p.frame = f64::from(if resize { time + duration } else { time });
        let Some(doc) = self.ws.doc() else {
            return;
        };
        let (revision, entry) = (doc.revision, doc.entry);
        if let Some(row) = doc
            .elements
            .iter()
            .position(|e| e.depth == 1 && !id.is_empty() && e.id == id)
        {
            self.ws.select_only(row);
        }
        self.status.clear();
        if self.ws.writable() {
            p.tracks.drag = Some(Drag {
                index,
                x,
                time,
                duration,
                resize,
                revision,
                entry,
                before: None,
                pending: None,
                indices,
                last: if resize { duration } else { time },
                original_frame: p.frame,
            });
        }
        cx.notify();
    }
    pub(in crate::desktop) fn track_drag(&mut self, x: f32, cx: &mut Context<Self>) {
        let Some(p) = &mut self.motion else {
            return;
        };
        let Some(d) = &mut p.tracks.drag else {
            return;
        };
        let n = d.snapped(x, p.tracks.scale);
        if d.last == n {
            return;
        }
        d.last = n;
        d.pending = None;
        if let Some((base, clip)) = d.before.take() {
            p.base = base;
            p.clip = clip;
        }
        p.frame = d.original_frame;
        p.last_frame = None;
        cx.notify();
        self.status.clear();
        if n == d.initial() {
            return;
        }
        if !self
            .ws
            .doc()
            .is_some_and(|doc| doc.entry == d.entry && doc.revision == d.revision)
        {
            self.status = "文档已改变，已取消拖动".into();
            return;
        }
        let field = if d.resize { "duration" } else { "time" };
        let draft = if d.indices.len() > 1 {
            let (delta, scale) = if d.resize {
                (0, f64::from(n) / f64::from(d.duration))
            } else {
                (n - d.time, 1.)
            };
            self.ws
                .key_batch(&p.clip.name, &d.indices, delta, scale, None)
        } else {
            self.ws
                .motion_op("update", &p.clip.name, d.index, "")
                .and_then(|mut op| {
                    op.attrs = Some(BTreeMap::from([(field.into(), n.to_string())]));
                    Ok((self.ws.motion_draft(&op)?, vec![op]))
                })
        }
        .and_then(|(base, ops)| {
            let clip = linked_clips(&self.ws, &base)
                .into_iter()
                .find(|c| c.name == p.clip.name)
                .ok_or("找不到动效")?;
            Ok::<_, String>((base, clip, ops))
        });
        match draft {
            Ok((base, clip, op)) => {
                d.before = Some((
                    std::mem::replace(&mut p.base, base),
                    std::mem::replace(&mut p.clip, clip),
                ));
                d.pending = Some(op);
                let focus = p
                    .base
                    .doc
                    .root
                    .elems()
                    .find(|e| e.name == "transition" && e.attr("name") == Some(&p.clip.name))
                    .and_then(|e| e.elems().filter(|e| e.name == "item").nth(d.index))
                    .map(frames)
                    .unwrap_or_default();
                p.frame = f64::from(if d.resize { focus.0 + focus.1 } else { focus.0 });
                self.status = format!(
                    "{} {n} 帧 · 松开应用，移出轨道区取消",
                    if d.resize { "持续" } else { "起始" }
                );
            }
            Err(e) => self.status = e,
        }
    }
    pub(in crate::desktop) fn track_finish(&mut self, commit: bool, cx: &mut Context<Self>) {
        let Some(p) = &mut self.motion else {
            return;
        };
        let Some(d) = p.tracks.drag.take() else {
            return;
        };
        cx.notify();
        let Some((base, clip)) = d.before else {
            return;
        };
        if commit
            && self
                .ws
                .doc()
                .is_some_and(|doc| doc.entry == d.entry && doc.revision == d.revision)
        {
            if let Some(op) = d.pending {
                match self.ws.apply_key_batch(op) {
                    Ok(()) => {
                        self.status = "已调整关键帧，请保存文档".into();
                        return;
                    }
                    Err(e) => self.status = e,
                }
            }
        } else {
            self.status = "拖动已取消".into();
        }
        p.base = base;
        p.clip = clip;
        p.frame = d.original_frame;
        p.last_frame = None;
    }
    fn adjust_keys(&mut self, scale: f64, ease: Option<&str>, cx: &mut Context<Self>) {
        let Some(p) = &mut self.motion else { return };
        if p.started.is_some() || p.tracks.drag.is_some() || self.motion_form.is_some() {
            return;
        }
        let mut keys = p.tracks.extra.clone();
        keys.extend(p.tracks.selected);
        let name = p.clip.name.clone();
        let result = self
            .ws
            .key_batch(&name, &keys, 0, scale, ease)
            .and_then(|(base, ops)| {
                let clip = linked_clips(&self.ws, &base)
                    .into_iter()
                    .find(|c| c.name == name)
                    .ok_or("动效已改变")?;
                self.ws.apply_key_batch(ops)?;
                Ok((base, clip))
            });
        match result {
            Ok((base, clip)) => {
                p.base = base;
                p.clip = clip;
                p.last_frame = None;
                p.frame = p.frame.min(p.clip.duration);
                self.status = format!("已调整 {} 个关键帧，可一次撤销", keys.len());
            }
            Err(e) => self.status = e,
        }
        cx.notify();
    }
    pub(super) fn track_panel(&self, cx: &mut Context<Self>) -> Div {
        let p = self.motion.as_ref().unwrap();
        let scale = p.tracks.scale;
        let selected = p.tracks.selected;
        let mut lanes = BTreeMap::<(&str, &str), Vec<Span>>::new();
        let mut end = 0;
        for (index, item) in p.items().enumerate() {
            let (time, duration) = frames(item);
            end = end.max(time + duration);
            let key = (
                item.attr("target").unwrap_or("自身"),
                item.attr("type").unwrap_or("未知"),
            );
            lanes.entry(key).or_default().push(Span {
                index,
                time,
                duration,
            });
        }
        let mut bar = div().flex().items_center().gap_2().flex_wrap().text_xs();
        if !p.tracks.extra.is_empty()
            && p.started.is_none()
            && self.ws.writable()
            && p.tracks.drag.is_none()
        {
            let tweens = p
                .items()
                .enumerate()
                .filter(|(i, _)| selected == Some(*i) || p.tracks.extra.contains(i))
                .all(|(_, e)| e.attr("tween") == Some("true"));
            for (label, factor, ease) in [
                ("时长减半", 0.5, None),
                ("时长加倍", 2., None),
                ("线性", 1., Some("Linear")),
                ("缓入", 1., Some("QuadIn")),
                ("缓出", 1., Some("QuadOut")),
                ("缓入缓出", 1., Some("SineInOut")),
            ] {
                if ease.is_some() && !tweens {
                    continue;
                }
                bar = bar.child(button(label).on_click(
                    cx.listener(move |this, _, _, cx| this.adjust_keys(factor, ease, cx)),
                ));
            }
            bar = bar.child(button("取消多选").on_click(cx.listener(|this, _, _, cx| {
                if let Some(p) = &mut this.motion {
                    p.tracks.extra.clear();
                    cx.notify();
                }
            })));
        }
        for (label, factor) in [("缩小", 0.5), ("放大", 2.)] {
            bar = bar.child(
                button(label)
                    .px_2()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = &mut this.motion {
                            if p.tracks.drag.is_none() {
                                p.tracks.scale = (p.tracks.scale * factor).clamp(1., 32.);
                                cx.notify();
                            }
                        }
                    })),
            );
        }
        if p.started.is_none()
            && self.ws.writable()
            && self.motion_form.is_none()
            && p.tracks.drag.is_none()
        {
            for (label, delta) in [("后续 −1 帧", -1), ("后续 +1 帧", 1)] {
                bar = bar.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                    let Some(p) = this.motion.as_ref() else {
                        return;
                    };
                    let name = p.clip.name.clone();
                    if p.started.is_some() || p.tracks.drag.is_some() {
                        return;
                    }
                    let scale = p.tracks.scale;
                    let selected = p.tracks.selected;
                    let copied = p.tracks.copied.clone();
                    let extra = p.tracks.extra.clone();
                    let frame = p.frame.round() as u32;
                    let Some(index) = this
                        .ws
                        .doc()
                        .and_then(|d| d.motion_names.iter().position(|v| v == &name))
                    else {
                        return;
                    };
                    match this.ws.shift_keys(&name, frame, delta) {
                        Ok(()) => {
                            this.open_motion(index, cx);
                            if let Some(p) = &mut this.motion {
                                p.frame = f64::from(frame.saturating_add_signed(delta));
                                p.tracks.scale = scale;
                                p.tracks.selected = selected;
                                p.tracks.copied = copied;
                                p.tracks.extra = extra;
                            }
                            this.status = "已整体移动播放头及之后的关键帧".into();
                        }
                        Err(e) => this.status = e,
                    }
                    cx.notify();
                })));
            }
        }
        bar = bar.child(format!("{scale} px / 帧 · 拖动条身移帧，右端调时长"));
        if let Some(item) = selected
            .and_then(|i| p.items().nth(i))
            .filter(|e| e.attr("type") == Some("Transition"))
        {
            let raw = item
                .attr("value")
                .or_else(|| item.attr("startValue"))
                .unwrap_or_default();
            let (name, count) = raw.split_once(',').unwrap_or((raw, "1"));
            let action = match count {
                "-1" => "循环".to_owned(),
                "0" => "停止".to_owned(),
                _ => format!("播放 {count} 次"),
            };
            bar = bar.child(format!("{name} · {action}"));
        }
        if let Some(item) = selected
            .and_then(|i| p.items().nth(i))
            .filter(|e| e.attr("type") == Some("Sound"))
        {
            let value = item
                .attr("value")
                .or_else(|| item.attr("startValue"))
                .unwrap_or_default();
            let (url, vol) = value.split_once(',').unwrap_or((value, "100"));
            let name = self
                .ws
                .sounds()
                .into_iter()
                .find(|s| s.0 == url)
                .map(|s| s.1)
                .unwrap_or_else(|| "资源缺失".into());
            bar = bar.child(format!("{name} · {vol}%"));
        }
        if p.started.is_none() && p.tracks.drag.is_none() && self.motion_form.is_none() {
            if selected.is_some() {
                bar = bar
                    .child(button("复制帧").on_click(cx.listener(|this, _, _, cx| {
                        let Some(p) = &mut this.motion else { return };
                        let keys = p
                            .items()
                            .enumerate()
                            .filter(|(i, _)| {
                                p.tracks.selected == Some(*i) || p.tracks.extra.contains(i)
                            })
                            .map(|(_, e)| e.clone())
                            .collect::<Vec<_>>();
                        this.status = format!("已复制 {} 帧，请定位播放头后粘贴", keys.len());
                        p.tracks.copied = keys;
                        cx.notify();
                    })))
                    .child(format!("{} 帧 · Shift 多选", p.tracks.extra.len() + 1));
            }
            if self.ws.writable() && !p.tracks.copied.is_empty() {
                bar = bar.child(
                    button("粘贴到播放头").on_click(cx.listener(|this, _, _, cx| {
                        let Some(p) = this.motion.as_ref() else {
                            return;
                        };
                        let frame = p.frame.round() as u32;
                        let name = p.clip.name.clone();
                        let Some(index) = this
                            .ws
                            .doc()
                            .and_then(|doc| doc.motion_names.iter().position(|v| v == &name))
                        else {
                            return;
                        };
                        let scale = p.tracks.scale;
                        let keys = p.tracks.copied.clone();
                        match this.ws.paste_keys(&name, frame, &keys) {
                            Ok(()) => {
                                this.open_motion(index, cx);
                                if let Some(p) = &mut this.motion {
                                    p.frame = frame as f64;
                                    p.tracks.scale = scale;
                                    p.tracks.copied = keys;
                                }
                                this.status = "已粘贴，可一次撤销".into();
                            }
                            Err(e) => this.status = e,
                        }
                        cx.notify();
                    })),
                );
            }
        }
        if let Some(i) = selected.filter(|_| self.ws.writable() && p.tracks.extra.is_empty()) {
            if let Some(item) = p
                .items()
                .nth(i)
                .filter(|e| e.attr("type") == Some("XY") && e.attr("tween") == Some("true"))
            {
                let raw = item.attr("path");
                let a = item.attr("startValue").unwrap_or("");
                let z = item.attr("endValue").unwrap_or("");
                if fgui_model::motion_path::point(a).is_ok()
                    && fgui_model::motion_path::point(z).is_ok()
                    && raw.is_none_or(|v| {
                        fgui_model::motion_path::Segments::open(v)
                            .and_then(|p| p.check_ends(a, z))
                            .is_ok()
                    })
                {
                    bar =
                        bar.child(
                            button(if raw.is_some() {
                                "编辑路径"
                            } else {
                                "添加路径"
                            })
                            .on_click(cx.listener(
                                move |this, _, w, cx| this.motion_form("path", i, "", w, cx),
                            )),
                        );
                }
                if raw.is_some() {
                    bar = bar.child(button("解除路径").on_click(cx.listener(
                        move |this, _, w, cx| this.motion_form("clear_path", i, "", w, cx),
                    )));
                }
            }
            if p.items().nth(i).is_some_and(|e| {
                e.attr("type") == Some("XY")
                    && e.attr("tween") == Some("true")
                    && e.attr("path").is_none()
                    && e.attr("repeat").is_none()
                    && e.attr("yoyo").is_none()
                    && e.attr("label").is_none()
                    && e.attr("endLabel").is_none()
                    && e.attr("duration")
                        .and_then(|s| s.parse::<u32>().ok())
                        .is_some_and(|n| (2..=240).contains(&n))
            }) {
                bar = bar.child(button("贝塞尔转帧").on_click(
                    cx.listener(move |this, _, w, cx| this.motion_form("bezier", i, "", w, cx)),
                ));
            }
            for (label, action) in [
                ("循环与标签", "timing"),
                ("编辑选中帧", "update"),
                ("删除选中帧", "remove"),
            ] {
                bar = bar.child(
                    button(label).on_click(cx.listener(move |this, _, window, cx| {
                        this.motion_form(action, i, "", window, cx)
                    })),
                );
            }
        }
        if lanes.is_empty() {
            return div().child("暂无关键帧，选择下方属性添加");
        }
        let span = (end as f32 * scale + 220.).max(1100.);
        let label_w = self.skin.as_ref().map_or(162., |s| s.track_origin());
        let total = label_w + span;
        let mut grid = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(total))
            .bg(rgb(0x101923))
            .relative()
            .child(official::surface("timeline", false));
        let step = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 5000, 10000]
            .into_iter()
            .find(|n| *n as f32 * scale >= 48. && span / (scale * *n as f32) < 300.)
            .unwrap_or(10000);
        let mut ruler = div()
            .relative()
            .flex_none()
            .h(px(23.))
            .w_full()
            .text_color(rgb(0x96b0c7))
            .child("  元素 / 属性");
        for tick in (0..=(span / scale) as usize).step_by(step) {
            ruler = ruler.child(
                div()
                    .absolute()
                    .left(px(label_w + tick as f32 * scale))
                    .border_l_1()
                    .border_color(rgb(0x43617d))
                    .pl_1()
                    .child(tick.to_string()),
            );
        }
        grid = grid.child(ruler);
        let mut count = 0;
        for ((id, kind), spans) in lanes {
            let name = self
                .ws
                .doc()
                .unwrap()
                .elements
                .iter()
                .find(|e| e.depth == 1 && e.id == id && !e.name.is_empty())
                .map_or(id, |e| e.name.as_str());
            for line in pack(spans, scale) {
                count += 1;
                let mut row = div()
                    .relative()
                    .flex_none()
                    .h(px(28.))
                    .w_full()
                    .bg(rgb(if count % 2 == 1 { 0x182739 } else { 0x142132 }))
                    .when_some(self.skin.as_ref(), |d, s| {
                        d.bg(rgb(s.background)).child(
                            div()
                                .absolute()
                                .top_0()
                                .left(px(label_w))
                                .w(px(span))
                                .h_full()
                                .child(s.part("track", false).fill()),
                        )
                    })
                    .child(
                        div()
                            .w(px(label_w - 5.))
                            .px_2()
                            .py_1()
                            .truncate()
                            .child(format!("{name} · {kind}")),
                    );
                for item in line {
                    let index = item.index;
                    let active = selected == Some(index) || p.tracks.extra.contains(&index);
                    let w = width(item, scale);
                    let mut block = div()
                        .absolute()
                        .top(px(3.))
                        .left(px(label_w + item.time as f32 * scale))
                        .w(px(w))
                        .h(px(22.))
                        .rounded_sm()
                        .flex()
                        .items_center()
                        .bg(rgb(if active { 0x18775f } else { 0x275a88 }));
                    let mut body = div()
                        .id(("move-frame", index))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                                if this.motion_form.is_some()
                                    || this
                                        .motion
                                        .as_ref()
                                        .is_some_and(|p| p.tracks.drag.is_some())
                                {
                                    return;
                                }
                                if e.modifiers.shift {
                                    if let Some(p) = &mut this.motion {
                                        p.started = None;
                                        p.audio.stop();
                                        if p.tracks.selected.is_none() {
                                            p.tracks.selected = Some(index);
                                        } else if p.tracks.selected != Some(index)
                                            && !p.tracks.extra.insert(index)
                                        {
                                            p.tracks.extra.remove(&index);
                                        }
                                        cx.notify();
                                    }
                                    return;
                                }
                                this.track_begin(index, false, e.position.x.into(), cx)
                            }),
                        );
                    if w > 76. {
                        body = body
                            .pl_1()
                            .truncate()
                            .child(format!("{} · {} 帧", item.time, item.duration));
                    }
                    block = block.child(body);
                    if item.duration > 0 {
                        block = block.child(
                            div()
                                .id(("end-frame", index))
                                .flex_none()
                                .w(px(8.))
                                .h_full()
                                .bg(rgb(if active { 0x65e3bc } else { 0x86b6d9 }))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                                        this.track_begin(index, true, e.position.x.into(), cx)
                                    }),
                                ),
                        );
                    }
                    row = row.child(block);
                }
                grid = grid.child(row);
            }
        }
        let frame = if p.clip.looping {
            p.frame.rem_euclid(p.clip.duration.max(1.))
        } else {
            p.frame
        };
        if frame as f32 * scale <= span {
            grid = grid.child(
                div()
                    .absolute()
                    .left(px(label_w + frame as f32 * scale))
                    .top_0()
                    .bottom_0()
                    .w(px(1.))
                    .bg(rgb(0xffbb75))
                    .when_some(self.skin.as_ref(), |d, s| {
                        let head = s.part("head", false);
                        d.child(
                            head.layer()
                                .absolute()
                                .left(px(-0.5 * head.size[0] as f32))
                                .top_0(),
                        )
                    }),
            );
        }
        let viewport = div()
            .id("motion-lanes")
            .h(px(26. + 28. * count.min(5) as f32))
            .overflow_scroll()
            .child(grid)
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) {
                    this.track_drag(e.position.x.into(), cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    this.track_drag(e.position.x.into(), cx);
                    this.track_finish(true, cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.track_finish(false, cx)),
            );
        div().flex().flex_col().gap_1().child(bar).child(viewport)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_rows_preserve_xml_indices_and_collisions() {
        let spans = [(10, 2), (0, 15), (10, 0), (25, 10)]
            .into_iter()
            .enumerate()
            .map(|(index, (time, duration))| Span {
                index,
                time,
                duration,
            })
            .collect();
        let rows = pack(spans, 8.);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].iter().map(|s| s.index).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(rows[1][0].index, 0);
        assert_eq!(rows[2][0].index, 2);
    }
}

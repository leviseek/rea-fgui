use super::*;
use fgui_model::StructOp;
use std::collections::BTreeMap;

pub(in crate::desktop) struct Form {
    op: StructOp,
    choices: Vec<(String, String)>,
    choice: usize,
    pub(super) fields: Vec<(&'static str, &'static str, Entity<TextInput>)>,
    pub(super) curve: curve::Curve,
    pub(super) last: Option<Vec<String>>,
    pub(super) error: Option<String>,
}
impl Form {
    fn values(&self, cx: &App) -> Vec<String> {
        self.fields
            .iter()
            .map(|(_, _, f)| f.read(cx).content.to_string())
            .collect()
    }
    fn command(&self, cx: &App) -> StructOp {
        let mut op = self.op.clone();
        if self.curve.path.is_some() {
            op.kind = Some("segments".into());
            op.name = Some(self.edited_path(cx).map(|v| v.encode()).unwrap_or_default());
            return op;
        }
        for (key, _, input) in &self.fields {
            let value = input.read(cx).content.to_string();
            if *key == "volume" {
                let attrs = op.attrs.get_or_insert_with(BTreeMap::new);
                if op.kind.as_deref() == Some("add") {
                    attrs.insert("type".into(), "Sound".into());
                }
                attrs.insert(
                    "value".into(),
                    format!("{},{}", self.choices[self.choice].0, value.trim()),
                );
            } else if *key == "times" {
                let (id, name) = &self.choices[self.choice];
                let attrs = op.attrs.get_or_insert_with(BTreeMap::new);
                if op.kind.as_deref() == Some("add") {
                    attrs.insert("type".into(), "Transition".into());
                    attrs.insert("target".into(), id.clone());
                }
                attrs.insert("value".into(), format!("{name},{}", value.trim()));
            } else if *key == "name" {
                op.name = Some(value);
            } else {
                op.attrs
                    .get_or_insert_with(BTreeMap::new)
                    .insert(key.to_string(), value);
            }
        }
        op
    }
}
impl Editor {
    pub(in crate::desktop) fn motion_form(
        &mut self,
        action: &str,
        index: usize,
        kind: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.motion_form.is_some() || !self.leave(cx) {
            return;
        }
        let name = self
            .motion
            .as_ref()
            .map(|p| p.clip.name.as_str())
            .unwrap_or_default();
        let mut op = match self.ws.motion_op(action, name, index, "") {
            Ok(op) => op,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        let mut values = vec![];
        let mut choices = vec![];
        let mut choice = 0;
        let mut curve = curve::Curve::default();
        match action {
            "clear_path" => values.push(("name", "输入解除，恢复直线补间", String::new())),
            "bezier" | "path" => {
                let Some(item) = self.motion.as_ref().and_then(|p| p.items().nth(index)) else {
                    return;
                };
                let (Some(a), Some(b)) = (item.attr("startValue"), item.attr("endValue")) else {
                    return;
                };
                let read = |k| {
                    item.attr(k)
                        .and_then(|n| n.parse::<f64>().ok())
                        .unwrap_or(0.)
                };
                let midpoint = read("time") + (read("duration") / 2.).floor();
                curve.ends = curve::pair(a).zip(curve::pair(b)).map(|(a, b)| [a, b]);
                let handles = if action == "path" {
                    let result = (|| -> Result<_, String> {
                        let raw = match item.attr("path") {
                            Some(raw) => raw.to_owned(),
                            None => fgui_model::motion_path::cubic(a, b, &format!("{a};{b}"))?,
                        };
                        let path = fgui_model::motion_path::Segments::open(&raw)?;
                        path.check_ends(a, b)?;
                        curve.origin = fgui_model::motion_path::point(a)?;
                        curve.path = Some(path);
                        Ok(curve.select_segment(0))
                    })();
                    match result {
                        Ok(v) => v,
                        Err(e) => {
                            self.status = e;
                            cx.notify();
                            return;
                        }
                    }
                } else {
                    format!("{a};{b}")
                };
                values.push((
                    "name",
                    if action == "path" {
                        "当前段 · 控制点（画布坐标）"
                    } else {
                        "控制点 x1,y1;x2,y2 · 应用后转为逐帧线性段"
                    },
                    handles,
                ));
                if let Some(player) = &mut self.motion {
                    player.frame = midpoint;
                }
            }
            "timing" => {
                let Some(item) = self.motion.as_ref().and_then(|p| p.items().nth(index)) else {
                    return;
                };
                op.kind = Some("update".into());
                values.push((
                    "label",
                    "开始标签",
                    item.attr("label").unwrap_or("").to_string(),
                ));
                if item.attr("tween") == Some("true") {
                    for (k, label, default) in [
                        ("repeat", "重复次数 · -1 循环", "0"),
                        ("yoyo", "往返 true / false", "false"),
                        ("endLabel", "结束标签", ""),
                    ] {
                        values.push((k, label, item.attr(k).unwrap_or(default).to_owned()));
                    }
                }
            }
            "create" => values.push(("name", "新动效名称", String::new())),
            "rename" => values.push(("name", "重命名", name.to_owned())),
            "delete" | "remove" => values.push((
                "name",
                if action == "delete" {
                    "删除动效，输入“删除”确认"
                } else {
                    "删除关键帧，输入“删除”确认"
                },
                String::new(),
            )),
            "add" | "update"
                if kind == "Sound"
                    || (action == "update"
                        && self.motion.as_ref().is_some_and(|p| {
                            p.items()
                                .nth(index)
                                .is_some_and(|e| e.attr("type") == Some("Sound"))
                        })) =>
            {
                let Some(player) = &self.motion else {
                    return;
                };
                choices = self.ws.sounds();
                if choices.is_empty() {
                    self.status = "请先在工程资源包中登记音效".into();
                    cx.notify();
                    return;
                }
                let old = if action == "update" {
                    player.items().nth(index)
                } else {
                    None
                };
                let raw = old
                    .and_then(|e| e.attr("value").or_else(|| e.attr("startValue")))
                    .unwrap_or_default();
                let (url, vol) = raw.split_once(',').unwrap_or((raw, "100"));
                if let Some(i) = choices.iter().position(|c| c.0 == url) {
                    choice = i;
                } else if old.is_some() {
                    choices.insert(0, (url.into(), "原音效缺失，请重新选择".into()));
                }
                values.push((
                    "time",
                    "触发帧",
                    old.map(|e| e.attr("time").unwrap_or("0").to_owned())
                        .unwrap_or_else(|| player.frame.floor().to_string()),
                ));
                values.push(("volume", "音量 0–100%", vol.to_owned()));
            }
            "add" | "update"
                if kind == "Transition"
                    || (action == "update"
                        && self.motion.as_ref().is_some_and(|p| {
                            p.items()
                                .nth(index)
                                .is_some_and(|e| e.attr("type") == Some("Transition"))
                        })) =>
            {
                let Some(player) = &self.motion else {
                    return;
                };
                let doc = self.ws.doc().unwrap();
                let old = if action == "update" {
                    player.items().nth(index)
                } else {
                    None
                };
                let current = old
                    .and_then(|e| e.attr("target"))
                    .or_else(|| doc.elements.get(doc.node).map(|e| e.id.as_str()))
                    .unwrap_or_default();
                let raw = old
                    .and_then(|e| e.attr("value").or_else(|| e.attr("startValue")))
                    .unwrap_or_default();
                let (name, times) = raw.split_once(',').unwrap_or((raw, "1"));
                for el in doc.elements.iter().filter(|e| {
                    e.depth == 1
                        && e.kind == "component"
                        && !e.id.is_empty()
                        && (old.is_none() || e.id == current)
                        && !matches!(
                            e.attrs.get("locked").map(String::as_str),
                            Some("true" | "1")
                        )
                }) {
                    if let Ok(names) = self.ws.child_clips(&el.id) {
                        for child in names {
                            choices.push((el.id.clone(), child));
                        }
                    }
                }
                if choices.is_empty() {
                    self.status = "没有可用的子组件动效".into();
                    cx.notify();
                    return;
                }
                let Some(selected) = choices
                    .iter()
                    .position(|(id, n)| id == current && (old.is_none() || n == name))
                    .or_else(|| old.is_none().then_some(0))
                else {
                    self.status = "原子动效不存在，请删除失效触发点后重新添加".into();
                    cx.notify();
                    return;
                };
                choice = selected;
                values.push((
                    "time",
                    "触发帧",
                    old.map(|e| e.attr("time").unwrap_or("0").to_owned())
                        .unwrap_or_else(|| player.frame.floor().to_string()),
                ));
                values.push(("times", "次数 (-1 循环，0 停止)", times.into()));
            }
            _ => {
                let Some(player) = &mut self.motion else {
                    return;
                };
                player.started = None;
                let doc = self.ws.doc().unwrap();
                let selected = doc
                    .elements
                    .get(doc.node)
                    .filter(|e| e.depth == 1 && !e.id.is_empty() && e.kind != "group");
                if action == "add" {
                    let Some(el) = selected else {
                        self.status = "请返回画布选择一个目标元素".into();
                        cx.notify();
                        return;
                    };
                    op.attrs = Some(BTreeMap::from([
                        ("target".into(), el.id.clone()),
                        ("type".into(), kind.to_string()),
                    ]));
                    values.push(("time", "起始帧", player.frame.floor().to_string()));
                    let (key, default, end) = match kind {
                        "XY" => ("xy", "0,0", "10,10"),
                        "Scale" => ("scale", "1,1", "1.2,1.2"),
                        "Pivot" => ("pivot", "0,0", "0.5,0.5"),
                        "Size" => ("size", "10,10", "50,50"),
                        "Rotation" => ("rotation", "0", "360"),
                        "Alpha" => ("alpha", "1", "0"),
                        "Color" => (
                            if el.kind == "graph" {
                                "fillColor"
                            } else {
                                "color"
                            },
                            "#ffffff",
                            "#0099ff",
                        ),
                        _ => ("visible", "true", "false"),
                    };
                    let start = el
                        .attrs
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| default.to_string());
                    if kind == "Visible" {
                        values.push((
                            "value",
                            "显隐 true / false",
                            if start == "true" {
                                "false".into()
                            } else {
                                "true".into()
                            },
                        ));
                    } else {
                        values.extend([
                            ("duration", "持续帧数", "12".into()),
                            ("startValue", "起始值", start),
                            ("endValue", "结束值", end.into()),
                            ("ease", "缓动", "Linear".into()),
                        ]);
                    }
                } else {
                    let Some(item) = player.items().nth(index) else {
                        return;
                    };
                    values.push((
                        "time",
                        "起始帧",
                        item.attr("time").unwrap_or("0").to_string(),
                    ));
                    if item.attr("tween") == Some("true") {
                        for (key, label, default) in [
                            ("duration", "持续帧数", "1"),
                            ("startValue", "起始值", ""),
                            ("endValue", "结束值", ""),
                            ("ease", "缓动", "QuadOut"),
                        ] {
                            values.push((
                                key,
                                label,
                                item.attr(key).unwrap_or(default).to_string(),
                            ));
                        }
                    } else {
                        values.push((
                            "value",
                            "数值",
                            item.attr("value").unwrap_or_default().to_string(),
                        ));
                    }
                }
            }
        }
        if let Some(p) = &mut self.motion {
            p.started = None;
            p.audio.stop();
        }
        if curve.path.is_some() {
            values.push(("join", "中间点 x,y", curve.join_value()));
        }
        let mut fields = vec![];
        for (key, label, initial) in values {
            let input = cx.new(|cx| {
                let mut input = TextInput::new(label, cx);
                input.set(initial, cx);
                input
            });
            cx.observe(&input, |_, _, cx| cx.notify()).detach();
            fields.push((key, label, input));
        }
        window.focus(&fields[0].2.focus_handle(cx));
        self.motion_form = Some(Form {
            curve,
            choices,
            choice,
            op,
            fields,
            last: None,
            error: None,
        });
        cx.notify();
    }
    pub(in crate::desktop) fn motion_repeat(&mut self, times: &str, cx: &mut Context<Self>) {
        if let Some((_, _, field)) = self
            .motion_form
            .as_ref()
            .and_then(|f| f.fields.iter().find(|(k, _, _)| *k == "times"))
        {
            field.update(cx, |input, cx| input.set(times.into(), cx));
            cx.notify();
        }
    }
    pub(super) fn update_draft(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.motion_form.as_mut() else {
            return;
        };
        let values = form.values(cx);
        if form.last.as_ref() == Some(&values) {
            return;
        }
        form.last = Some(values);
        form.error = None;
        if form.curve.path.is_some() {
            if let Err(e) = form.edited_path(cx) {
                form.error = Some(e);
                return;
            }
        }
        let op = form.command(cx);
        if !matches!(
            op.kind.as_deref(),
            Some("add" | "update" | "bezier" | "path" | "segments")
        ) {
            return;
        }
        let Some(p) = &mut self.motion else {
            return;
        };
        let result = self.ws.motion_draft(&op).and_then(|base| {
            let clip = linked_clips(&self.ws, &base)
                .into_iter()
                .find(|c| c.name == op.element)
                .ok_or("找不到动效")?;
            Ok((base, clip))
        });
        match result {
            Ok((base, clip)) => {
                p.base = base;
                p.clip = clip;
                p.last_frame = None;
                p.started = None;
                p.audio.stop();
                let field = |k: &str| {
                    op.attrs
                        .as_ref()
                        .and_then(|a| a.get(k))
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or(0.)
                };
                if !matches!(op.kind.as_deref(), Some("bezier" | "path" | "segments")) {
                    p.frame = field("time") + (field("duration") / 2.).floor();
                }
            }
            Err(e) => form.error = Some(e),
        }
    }
    pub(in crate::desktop) fn finish_motion_form(&mut self, save: bool, cx: &mut Context<Self>) {
        let Some(form) = self.motion_form.as_ref() else {
            return;
        };
        if save && form.curve.path.is_some() {
            if let Err(e) = form.edited_path(cx) {
                self.motion_form.as_mut().unwrap().error = Some(e);
                cx.notify();
                return;
            }
        }
        let op = form.command(cx);
        let action = op.kind.clone().unwrap_or_default();
        let mut name = op.element.clone();
        let position = self.motion.as_ref().map_or(0., |p| p.frame);
        if save {
            if let Err(e) = self.ws.save_motion(op.clone()) {
                self.motion_form.as_mut().unwrap().error = Some(e);
                cx.notify();
                return;
            }
            if matches!(action.as_str(), "create" | "rename") {
                name = op.name.unwrap_or_default().trim().to_string();
            }
        }
        self.motion_form = None;
        self.motion = None;
        if let Some(doc) = self.ws.doc().filter(|d| !d.motion_names.is_empty()) {
            let i = doc
                .motion_names
                .iter()
                .position(|n| n == &name)
                .unwrap_or(0);
            self.open_motion(i, cx);
            if let Some(p) = &mut self.motion {
                if p.clip.name == name && action != "create" {
                    p.frame = position.min(p.clip.duration);
                }
            }
        }
        cx.notify();
    }
    pub(in crate::desktop) fn motion_fields(&self, cx: &mut Context<Self>) -> Div {
        let form = self.motion_form.as_ref().unwrap();
        let mut row = div().flex().flex_wrap().gap_2().items_center().text_xs();
        for (key, label, input) in &form.fields {
            if *key == "join"
                && form
                    .curve
                    .path
                    .as_ref()
                    .is_none_or(|p| form.curve.active + 1 >= p.count())
            {
                continue;
            }
            if *key == "name"
                && form
                    .curve
                    .path
                    .as_ref()
                    .is_some_and(|p| matches!(p.knots()[form.curve.active].kind, 0 | 3))
            {
                continue;
            }
            let width = if *key == "name" { 275. } else { 145. };
            row = row.child(div().w(px(width)).child(*label).child(input.clone()));
        }
        row = row
            .child(
                button("保存动效")
                    .bg(rgb(0x226452))
                    .on_click(cx.listener(|this, _, _, cx| this.finish_motion_form(true, cx))),
            )
            .child(
                button("取消草稿")
                    .on_click(cx.listener(|this, _, _, cx| this.finish_motion_form(false, cx))),
            );
        let mut box_ = div()
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .bg(rgb(0x182435))
            .text_color(rgb(0xd7e1ed))
            .child(row);
        if let Some((_, _, f)) = form.fields.iter().find(|(k, _, _)| *k == "yoyo") {
            let mut row = div().flex().gap_1();
            for (label, val) in [("往返", "true"), ("单向", "false")] {
                let field = f.clone();
                row =
                    row.child(button(label).on_click(cx.listener(move |_, _, _, cx| {
                        field.update(cx, |f, cx| f.set(val.into(), cx))
                    })));
            }
            box_ = box_.child(row);
        }
        if let Some(path) = form.curve.path.as_ref() {
            let i = form.curve.active;
            let count = path.count();
            let kind = path.knots()[i].kind;
            let mut bar = div()
                .id("curve-tools")
                .flex()
                .items_center()
                .gap_1()
                .overflow_x_scroll()
                .text_xs()
                .child(format!("第 {} / {} 段", i + 1, count));
            for (label, available, active) in [
                ("上一段", i > 0, false),
                ("下一段", i + 1 < count, false),
                ("插入节点", count < 511, false),
                (
                    "平滑节点",
                    i + 1 < count && kind == 2 && path.knots()[i + 1].kind == 2,
                    path.knots()[i + 1].smooth,
                ),
                (
                    "尖角节点",
                    i + 1 < count && kind == 2 && path.knots()[i + 1].kind == 2,
                    !path.knots()[i + 1].smooth,
                ),
                ("移除中间点", i + 1 < count, false),
                ("样条", true, kind == 0),
                ("直线", true, kind == 3),
                ("二次", true, kind == 1),
                ("三次", true, kind == 2),
                ("镜像手柄", kind == 2 && count > 1, form.curve.linked),
            ] {
                if available {
                    bar = bar.child(
                        button(label)
                            .when(active, |x| x.bg(rgb(0x226452)))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.path_action(label, cx)),
                            ),
                    );
                }
            }
            box_ = box_.child(bar).child(
                div()
                    .text_xs()
                    .child("拖动绿色节点或输入画布坐标。橙、蓝手柄控制贝塞尔曲线。"),
            );
        } else if form.curve.ends.is_some() {
            box_ =
                box_.child(div().text_xs().child(
                    "拖动橙色起点手柄和蓝色终点手柄调整曲线，或输入坐标。取消可恢复原补间。",
                ));
        }
        if let Some((_, _, input)) = form.fields.iter().find(|(k, _, _)| *k == "ease") {
            let mut bar = div()
                .id("motion-easing")
                .flex()
                .gap_1()
                .overflow_x_scroll()
                .text_xs();
            for ease in [
                "Linear",
                "QuadIn",
                "QuadOut",
                "QuadInOut",
                "SineIn",
                "SineOut",
                "SineInOut",
                "CubicIn",
                "CubicOut",
                "QuartIn",
                "QuartOut",
                "QuartInOut",
                "QuintIn",
                "QuintOut",
                "QuintInOut",
                "CubicInOut",
            ] {
                let input = input.clone();
                bar = bar.child(button(ease).on_click(cx.listener(move |_, _, _, cx| {
                    input.update(cx, |field, cx| field.set(ease.into(), cx))
                })));
            }
            box_ = box_.child(bar);
        }
        if !form.choices.is_empty() {
            let mut bar = div()
                .id("child-clip-options")
                .flex()
                .items_center()
                .gap_1()
                .overflow_x_scroll()
                .text_xs();
            for (i, (id, name)) in form.choices.iter().enumerate() {
                bar = bar.child(
                    div()
                        .id(("child-motion", i))
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(0x26384d))
                        .hover(|s| s.bg(rgb(0x31516b)))
                        .child(format!("{id} · {name}"))
                        .flex_none()
                        .when(i == form.choice, |b| b.bg(rgb(0x226452)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(f) = &mut this.motion_form {
                                f.choice = i;
                                f.last = None;
                                cx.notify();
                            }
                        })),
                );
            }
            box_ = box_.child(bar);
            if form.fields.iter().any(|(k, _, _)| *k == "times") {
                let mut presets = div().flex().items_center().gap_1().text_xs();
                for (label, times) in [("播放一次", "1"), ("循环", "-1"), ("停止", "0")] {
                    presets = presets.child(button(label).on_click(
                        cx.listener(move |this, _, _, cx| this.motion_repeat(times, cx)),
                    ));
                }
                box_ = box_.child(presets);
            }
        }
        if let Some(e) = &form.error {
            box_ = box_.child(div().text_color(rgb(0xffbb91)).child(e.clone()));
        }
        box_
    }
    pub(super) fn motion_tools(&self, cx: &mut Context<Self>) -> Div {
        if self.motion_form.is_some() {
            return self.motion_fields(cx);
        }
        let mut tools = div().flex().flex_col().gap_1().text_xs();
        let doc = self.ws.doc().unwrap();
        let writable = self.ws.writable();
        let mut row = div().flex().items_center().flex_wrap().gap_1();
        if writable {
            for (label, action) in [
                ("新建动效", "create"),
                ("重命名", "rename"),
                ("删除动效", "delete"),
            ] {
                row = row.child(
                    button(label).on_click(cx.listener(move |this, _, window, cx| {
                        this.motion_form(action, 0, "", window, cx)
                    })),
                );
            }
            if doc
                .elements
                .iter()
                .any(|e| e.depth == 1 && e.kind == "component")
            {
                row = row.child(button("子动效触发").on_click(cx.listener(
                    |this, _, window, cx| this.motion_form("add", 0, "Transition", window, cx),
                )));
            }
            row = row.child(button("添加音效").on_click(
                cx.listener(|this, _, window, cx| this.motion_form("add", 0, "Sound", window, cx)),
            ));
            for (label, redo) in [("撤销", false), ("重做", true)] {
                row = row.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                    let name = this.motion.as_ref().unwrap().clip.name.clone();
                    match this.ws.history(redo) {
                        Ok(()) => {
                            this.motion = None;
                            let doc = this.ws.doc().unwrap();
                            if !doc.motion_names.is_empty() {
                                let i = doc
                                    .motion_names
                                    .iter()
                                    .position(|n| n == &name)
                                    .unwrap_or(0);
                                this.open_motion(i, cx);
                            }
                        }
                        Err(e) => this.status = e,
                    }
                    cx.notify();
                })));
            }
            if let Some(e) = doc
                .elements
                .get(doc.node)
                .filter(|e| e.depth == 1 && !e.id.is_empty() && e.kind != "group")
            {
                row = row.child(format!("  为 {} {} 添加", e.name, e.id));
                for kind in [
                    "XY", "Alpha", "Rotation", "Scale", "Size", "Pivot", "Color", "Visible",
                ] {
                    row = row.child(button(kind).px_2().on_click(cx.listener(
                        move |this, _, window, cx| this.motion_form("add", 0, kind, window, cx),
                    )));
                }
            } else {
                row = row.child("返回画布选中目标后可添加关键帧");
            }
        }
        tools = tools.child(self.track_panel(cx)).child(row);
        if !self.status.is_empty() {
            tools = tools.child(self.status.clone());
        }
        tools
    }
}
impl Player {
    pub(super) fn items(&self) -> impl Iterator<Item = &fgui_xml::Element> {
        self.base
            .doc
            .root
            .elems()
            .filter(|e| e.name == "transition" && e.attr("name") == Some(self.clip.name.as_str()))
            .flat_map(|e| e.elems())
            .filter(|e| e.name == "item")
    }
}

use super::*;
use fgui_model::{Component, StructOp};
impl Workspace {
    pub fn sounds(&self) -> Vec<(String, String)> {
        let mut out = vec![];
        for pkg in &self.project.packages {
            for res in &pkg.info.resources {
                if res.kind == "sound" {
                    out.push((format!("ui://{}{}", pkg.info.id, res.id), res.name.clone()));
                }
            }
        }
        out
    }
    pub fn sound_path(&self, url: &str) -> Result<std::path::PathBuf, String> {
        for pkg in &self.project.packages {
            let Some(id) = url
                .strip_prefix("ui://")
                .and_then(|s| s.strip_prefix(&pkg.info.id))
            else {
                continue;
            };
            if let Some(res) = pkg.resource_by_id(id).filter(|r| r.kind == "sound") {
                let path = pkg.resource_file(res);
                let canonical = path.canonicalize().map_err(|_| "找不到音频文件")?;
                if !canonical.is_file()
                    || !canonical
                        .starts_with(pkg.dir().canonicalize().map_err(|_| "资源包路径无效")?)
                {
                    return Err("音效文件必须位于资源包内".into());
                }
                return Ok(canonical);
            }
        }
        Err("音效资源不存在".into())
    }

    pub fn child_clips(&self, id: &str) -> Result<Vec<String>, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let el = doc
            .elements
            .iter()
            .find(|e| e.depth == 1 && e.kind == "component" && e.id == id)
            .ok_or("目标不是子组件")?;
        let pkg = match el.attrs.get("pkg").filter(|s| !s.is_empty()) {
            Some(pid) => self.project.package_by_id(pid).ok_or("找不到子组件包")?,
            None => &self.project.packages[self.entries[doc.entry].package],
        };
        let child = self
            .project
            .load_component(pkg, el.attrs.get("src").ok_or("缺少子组件资源")?)
            .map_err(|e| e.to_string())?;
        let names = child
            .doc
            .root
            .elems()
            .filter(|e| e.name == "transition")
            .filter_map(|e| e.attr("name"))
            .filter(|s| !s.trim().is_empty() && !s.contains(','))
            .map(str::to_owned)
            .collect();
        Ok(names)
    }
    // Check only the edited instance; unrelated legacy tracks must remain editable.
    fn check_triggers(
        &self,
        base: &Component,
        clip: &str,
        id: &str,
        removed: bool,
    ) -> Result<(), String> {
        let mut events = vec![];
        for item in base
            .doc
            .root
            .elems()
            .filter(|e| e.name == "transition" && e.attr("name") == Some(clip))
            .flat_map(|e| e.elems())
            .filter(|e| {
                e.name == "item"
                    && e.attr("type") == Some("Transition")
                    && e.attr("target") == Some(id)
            })
        {
            let time = item
                .attr("time")
                .unwrap_or("0")
                .parse::<u32>()
                .map_err(|_| "无效触发帧")?;
            let raw = item
                .attr("value")
                .or_else(|| item.attr("startValue"))
                .unwrap_or_default();
            let (name, count) = raw.split_once(',').unwrap_or((raw, "1"));
            events.push((time, name, count == "0"));
        }
        events.sort_by_key(|e| e.0);
        let names = if removed {
            vec![]
        } else {
            self.child_clips(id)?
        };
        let mut playing = None;
        let mut last = None;
        for (time, name, stop) in events {
            if last == Some(time) {
                return Err("同一实例同帧只能有一个触发点".into());
            }
            last = Some(time);
            if !removed && names.iter().filter(|s| s.as_str() == name).count() != 1 {
                return Err("子动效不存在或重名，请重新选择".into());
            }
            if stop {
                if playing != Some(name) {
                    return Err("停止点前需要有同一子动效的开始点".into());
                }
                playing = None;
            } else {
                playing = Some(name);
            }
        }
        Ok(())
    }

    pub fn motion_op(
        &self,
        action: &str,
        name: &str,
        index: usize,
        value: &str,
    ) -> Result<StructOp, String> {
        let mut op = self.structural_op("motion")?;
        op.kind = Some(action.into());
        op.element = name.into();
        op.index = Some(index);
        op.name = Some(value.into());
        Ok(op)
    }
    pub fn motion_draft(&self, op: &StructOp) -> Result<Component, String> {
        let mut base = self.doc().ok_or("未打开组件")?.motion_snapshot(self)?;
        let action = op.kind.as_deref().unwrap_or_default();
        let trigger = match action {
            "add" => op
                .attrs
                .as_ref()
                .filter(|a| a.get("type").is_some_and(|s| s == "Transition"))
                .and_then(|a| a.get("target"))
                .cloned(),
            "update" | "remove" => base
                .doc
                .root
                .elems()
                .find(|e| e.name == "transition" && e.attr("name") == Some(op.element.as_str()))
                .and_then(|e| {
                    e.elems()
                        .filter(|i| i.name == "item")
                        .nth(op.index.unwrap_or(0))
                })
                .filter(|i| i.attr("type") == Some("Transition"))
                .and_then(|i| i.attr("target"))
                .map(str::to_owned),
            _ => None,
        };
        base.edit_motion(op).map_err(|e| e.to_string())?;
        if matches!(action, "add" | "update") {
            if let Some(clip) = base
                .doc
                .root
                .elems()
                .find(|e| e.name == "transition" && e.attr("name") == Some(op.element.as_str()))
            {
                let mut items = clip.elems().filter(|e| e.name == "item");
                let edited = if action == "add" {
                    items.last()
                } else {
                    items.nth(op.index.unwrap_or_default())
                };
                if let Some(item) = edited.filter(|e| e.attr("type") == Some("Sound")) {
                    let raw = item.attr("value").unwrap_or_default();
                    self.sound_path(raw.split(',').next().unwrap_or_default())?;
                }
            }
        }
        if let Some(id) = trigger {
            self.check_triggers(&base, &op.element, &id, action == "remove")?;
        }
        Ok(base)
    }
    pub fn paste_keys(
        &mut self,
        name: &str,
        at: u32,
        keys: &[fgui_xml::Element],
    ) -> Result<(), String> {
        let base = self.doc().ok_or("没有文档")?.motion_snapshot(self)?;
        let clip = base
            .doc
            .root
            .elems()
            .find(|e| e.name == "transition" && e.attr("name") == Some(name))
            .ok_or("没有该动效")?;
        let time = |e: &fgui_xml::Element| {
            e.attr("time")
                .unwrap_or("0")
                .parse::<u32>()
                .map_err(|_| "无效帧号")
        };
        let first = keys
            .iter()
            .map(time)
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .min()
            .ok_or("请先复制关键帧")?;
        let lane = |e: &fgui_xml::Element| {
            (
                e.attr("target").unwrap_or("").to_owned(),
                e.attr("type").unwrap_or("").to_owned(),
            )
        };
        let mut taken = std::collections::BTreeSet::new();
        for e in clip.elems().filter(|e| e.name == "item") {
            taken.insert((lane(e), time(e)?));
        }
        let mut ops = vec![];
        for e in keys {
            if e.elems().next().is_some()
                || e.attr("type") == Some("Transition")
                || e.attrs.iter().any(|a| {
                    !matches!(
                        a.name.as_str(),
                        "target"
                            | "time"
                            | "type"
                            | "duration"
                            | "startValue"
                            | "endValue"
                            | "ease"
                            | "tween"
                            | "value"
                    )
                })
            {
                return Err("暂不支持复制含循环、标签、嵌套触发或扩展属性的帧".into());
            }
            let dest = at
                .checked_add(time(e)? - first)
                .filter(|n| *n <= 1_000_000)
                .ok_or("粘贴超出帧范围")?;
            if e.attr("duration")
                .and_then(|v| v.parse::<u32>().ok())
                .is_some_and(|len| len > 1_000_000 - dest)
            {
                return Err("补间结束帧超出范围".into());
            }
            if !taken.insert((lane(e), dest)) {
                return Err("同轨上已有关键帧，整批未粘贴".into());
            }
            let mut op = self.motion_op("add", name, 0, "")?;
            let mut attrs = e
                .attrs
                .iter()
                .filter(|a| a.name != "tween")
                .map(|a| (a.name.clone(), a.value.clone()))
                .collect::<BTreeMap<_, _>>();
            attrs.insert("time".into(), dest.to_string());
            op.attrs = Some(attrs);
            self.motion_draft(&op)?;
            ops.push(Command::Struct(op));
        }
        self.apply(ops, None)
    }
    /// Shift all keys at or beyond the playhead together. A tween that crosses
    /// the playhead retains both its start and duration.
    pub fn shift_keys(&mut self, name: &str, at: u32, delta: i32) -> Result<(), String> {
        let base = self.doc().ok_or("未打开组件")?.motion_snapshot(self)?;
        let clip = base
            .doc
            .root
            .elems()
            .find(|e| e.name == "transition" && e.attr("name") == Some(name))
            .ok_or("动效不存在")?;
        let mut ops = Vec::new();
        let mut times = std::collections::BTreeMap::new();
        for (i, item) in clip.elems().filter(|e| e.name == "item").enumerate() {
            let time = item
                .attr("time")
                .unwrap_or("0")
                .parse::<u32>()
                .map_err(|_| "关键帧时间无效")?;
            if time >= at && item.attr("path").is_some() {
                return Err("含路径的关键帧暂不支持批量移动".into());
            }
            let next = if time >= at {
                time.checked_add_signed(delta)
                    .filter(|n| *n <= 1_000_000)
                    .ok_or("移帧超出范围")?
            } else {
                time
            };
            let lane = (item.attr("target"), item.attr("type"), next);
            if let Some(prev) = times.insert(lane, time) {
                if prev != time {
                    return Err("目标时间已有同轨关键帧".into());
                }
            }
            if next != time {
                let mut op = self.motion_op("update", name, i, "")?;
                op.attrs = Some(BTreeMap::from([("time".to_owned(), next.to_string())]));
                self.motion_draft(&op)?;
                ops.push(Command::Struct(op));
            }
        }
        if ops.is_empty() {
            return Err("播放头之后没有可移动的关键帧".into());
        }
        self.apply(ops, None)
    }
    /// Construct against one immutable snapshot; selected keys can trade occupied
    /// times because collisions are checked against the final lane layout.
    pub fn key_batch(
        &self,
        name: &str,
        indices: &std::collections::BTreeSet<usize>,
        delta: i32,
        scale: f64,
        ease: Option<&str>,
    ) -> Result<(Component, Vec<StructOp>), String> {
        if indices.is_empty() || !scale.is_finite() || scale <= 0. {
            return Err("请选择关键帧和有效时间跨度".into());
        }
        let mut base = self.doc().ok_or("请打开组件")?.motion_snapshot(self)?;
        let items = base
            .doc
            .root
            .elems()
            .find(|e| e.name == "transition" && e.attr("name") == Some(name))
            .ok_or("动效不存在")?
            .elems()
            .filter(|e| e.name == "item")
            .collect::<Vec<_>>();
        if indices.last().is_some_and(|i| *i >= items.len()) {
            return Err("关键帧选区已变化".into());
        }
        let number = |e: &fgui_xml::Element, k: &str| {
            e.attr(k)
                .unwrap_or("0")
                .parse::<i32>()
                .ok()
                .filter(|v| (0..=1_000_000).contains(v))
                .ok_or("时间超出范围")
        };
        let start = indices
            .iter()
            .map(|i| number(items[*i], "time"))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .min()
            .unwrap();
        let map = |frame: i32| -> Result<i32, String> {
            let next =
                (f64::from(frame - start) * scale).round() + f64::from(start) + f64::from(delta);
            if !(0.0..=1_000_000.0).contains(&next) {
                return Err("选中关键帧超出时间范围".into());
            }
            Ok(next as i32)
        };
        let mut lanes = BTreeMap::new();
        let mut ops = Vec::new();
        for (i, e) in items.iter().enumerate() {
            let t = number(e, "time")?;
            let selected = indices.contains(&i);
            let next = if selected { map(t)? } else { t };
            if selected && e.attr("type") == Some("Transition") {
                return Err("嵌套动效触发请单独移帧".into());
            }
            let lane = (e.attr("target"), e.attr("type"), next);
            if let Some(old) = lanes.insert(lane, t) {
                if old != t {
                    return Err("同轨关键帧冲突，已取消整批修改".into());
                }
            }
            if !selected {
                continue;
            }
            if e.attr("path").is_some()
                || e.attr("repeat").is_some_and(|v| v != "0")
                || e.elems().next().is_some()
            {
                return Err("请单独编辑路径、循环或复合补间".into());
            }
            let tween = e.attr("tween") == Some("true");
            let mut attrs = BTreeMap::new();
            if next != t {
                attrs.insert("time".into(), next.to_string());
            }
            if tween {
                let len = number(e, "duration")?;
                let duration = map(t + len)? - next;
                if duration < 1 {
                    return Err("缩放后补间不足一帧".into());
                }
                if len != duration {
                    attrs.insert("duration".into(), duration.to_string());
                }
            }
            if let Some(value) = ease {
                if !tween {
                    return Err("批量缓动仅适用于补间，请移除瞬时帧".into());
                }
                if e.attr("ease") != Some(value) {
                    attrs.insert("ease".into(), value.into());
                }
            }
            if attrs.is_empty() {
                continue;
            }
            let mut op = self.motion_op("update", name, i, "")?;
            op.attrs = Some(attrs);
            ops.push(op);
        }
        if ops.is_empty() {
            return Err("所选关键帧没有变化".into());
        }
        for op in &ops {
            base.edit_motion(op).map_err(|e| e.to_string())?;
        }
        for op in &ops {
            let i = op.index.unwrap();
            let item = base
                .doc
                .root
                .elems()
                .find(|e| e.name == "transition" && e.attr("name") == Some(name))
                .and_then(|c| c.elems().filter(|e| e.name == "item").nth(i))
                .ok_or("帧已变化")?;
            match item.attr("type") {
                Some("Transition") => self.check_triggers(
                    &base,
                    name,
                    item.attr("target").ok_or("缺少触发目标")?,
                    false,
                )?,
                Some("Sound") => {
                    self.sound_path(
                        item.attr("value")
                            .unwrap_or("")
                            .split(',')
                            .next()
                            .unwrap_or_default(),
                    )?;
                }
                _ => {}
            }
        }
        Ok((base, ops))
    }
    pub fn apply_key_batch(&mut self, ops: Vec<StructOp>) -> Result<(), String> {
        let expected = self.structural_op("motion")?;
        if ops.is_empty()
            || ops.iter().any(|op| {
                op.op != "motion"
                    || op.kind.as_deref() != Some("update")
                    || op.package != expected.package
                    || op.component != expected.component
            })
        {
            return Err("关键帧所属文档已变化".into());
        }
        self.apply(ops.into_iter().map(Command::Struct).collect(), None)
    }
    pub fn save_motion(&mut self, op: StructOp) -> Result<(), String> {
        let expected = self.structural_op("motion")?;
        if op.op != "motion" || op.component != expected.component || op.package != expected.package
        {
            return Err("动效所属文档已改变".into());
        }
        if matches!(
            op.kind.as_deref(),
            Some("add" | "update" | "remove" | "bezier" | "path" | "clear_path" | "segments")
        ) {
            self.motion_draft(&op)?;
        }
        self.apply(vec![Command::Struct(op)], None)
    }
}

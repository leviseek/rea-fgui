//! An inspector cell edits one axis but validates and previews the complete XML value.
mod special;
pub(super) use special::Aspect;
mod controls;
mod effects;
mod instance;
use super::*;
pub(super) const BASIC: &[(&str, &str, usize)] = &[
    ("name", "name", 0),
    ("x", "xy", 0),
    ("y", "xy", 1),
    ("width", "size", 0),
    ("height", "size", 1),
    ("scaleX", "scale", 0),
    ("scaleY", "scale", 1),
    ("skewX", "skew", 0),
    ("skewY", "skew", 1),
    ("pivotX", "pivot", 0),
    ("pivotY", "pivot", 1),
    ("alpha", "alpha", 0),
    ("rotation", "rotation", 0),
];
pub(super) struct Cell {
    pub(super) slot: String,
    key: String,
    axis: Option<usize>,
    ratio: Option<[f64; 2]>,
    before: String,
    entry: usize,
    row: usize,
    id: String,
    revision: u64,
    selection: Vec<usize>,
    scrub: Option<controls::Scrub>,
    wheel: f32,
    pub(super) input: Entity<TextInput>,
}
impl Cell {
    fn current(&self, ws: &Workspace) -> bool {
        ws.writable()
            && ws.doc().is_some_and(|d| {
                d.entry == self.entry
                    && d.node == self.row
                    && d.edit_revision == self.revision
                    && d.selection() == self.selection
                    && d.elements
                        .get(self.row)
                        .is_some_and(|n| n.id == self.id && !crate::workspace::locked(n))
            })
    }
    fn value(&self, cx: &App) -> Result<String, String> {
        let text = self.input.read(cx).content.to_string();
        let Some(axis) = self.axis else {
            return Ok(text);
        };
        let num = text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or("请输入有效数字")?;
        if self.key == "size" && !(1.0..=65536.).contains(&num) {
            return Err("宽高须在 1 到 65536 之间".into());
        }
        if let Some(size) = self.ratio {
            if self.before.split(',').nth(axis) == Some(text.as_str()) {
                return Ok(self.before.clone());
            }
            return Aspect::linked(size, axis, num);
        }
        let (a, b) = self.before.split_once(',').ok_or("原始坐标不完整")?;
        Ok(if axis == 0 {
            format!("{},{b}", text.trim())
        } else {
            format!("{a},{}", text.trim())
        })
    }
}
impl Editor {
    pub(super) fn can_inline(&self, key: &str) -> bool {
        let Some(doc) = self.ws.doc() else {
            return false;
        };
        let Some(n) = doc.elements.get(doc.node) else {
            return false;
        };
        if key == "buttonTitle" {
            return self.ws.button_override("title").is_some();
        }
        let old = n.attrs.get(key).map_or("", String::as_str);
        if doc.selection().len() > 1 {
            if key == "name" {
                return self.ws.can_rename_serial();
            }
            return self.ws.writable()
                && doc
                    .elements
                    .iter()
                    .enumerate()
                    .filter(|(i, e)| e.depth == 1 && doc.selected(*i))
                    .all(|(i, _)| doc.batch_value(i, key, None).is_some());
        }
        if !self.ws.writable()
            || doc.selection().len() != 1
            || n.depth != 1
            || n.id.is_empty()
            || crate::workspace::locked(n)
            || !(editable(key, old)
                || matches!(key, "lineItemCount" | "colGap" | "lineGap")
                    && doc.list_node().is_some()
                    && doc.pending.is_empty())
        {
            return false;
        }
        if key == "name" && self.ws.renameable_layer().is_none() {
            return false;
        }
        if matches!(key, "xy" | "size" | "name") && !n.attrs.contains_key(key) {
            return false;
        }
        let gear = match key {
            "xy" => "gearXY",
            "size" | "scale" => "gearSize",
            "rotation" | "alpha" => "gearLook",
            "text" | "title" => "gearText",
            "fontSize" => "gearFontSize",
            "color" | "lineColor" | "fillColor" => "gearColor",
            "strokeColor" | "strokeSize" => "gearColor",
            _ => return true,
        };
        !doc.elements[doc.node + 1..]
            .iter()
            .take_while(|el| el.depth > 1)
            .any(|el| el.kind == gear)
    }
    pub(super) fn begin_cell(
        &mut self,
        slot: &str,
        key: &str,
        default: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.has_palette() {
            return;
        }
        if !self.finish_cell(true, w, cx) || !self.leave(cx) || !self.can_inline(key) {
            return;
        }
        let d = self.ws.doc().unwrap();
        let n = &d.elements[d.node];
        let fallback = match key {
            "scale" => "1,1",
            "skew" | "pivot" => "0,0",
            "alpha" => "1",
            "rotation" => "0",
            _ => default,
        };
        let serial = key == "name" && d.selection().len() > 1;
        let before = if serial {
            String::new()
        } else if key == "buttonTitle" {
            self.ws.button_override("title").unwrap_or_default()
        } else if d.selection().len() > 1 {
            default.to_owned()
        } else {
            self.staged_value(key)
                .or_else(|| n.attrs.get(key).map(String::as_str))
                .unwrap_or(fallback)
                .to_owned()
        };
        let axis = if key == "shadowOffset" {
            Some(usize::from(slot == "shadowY"))
        } else {
            BASIC
                .iter()
                .find(|(s, k, _)| {
                    *s == slot
                        && *k == key
                        && matches!(key, "xy" | "size" | "scale" | "skew" | "pivot")
                })
                .map(|v| v.2)
        };
        let text = axis.map_or(before.as_str(), |i| {
            before.split(',').nth(i).unwrap_or_default()
        });
        let input = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.compact = true;
            input.set(text.to_owned(), cx);
            input
        });
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        w.focus(&input.focus_handle(cx));
        self.cell = Some(Cell {
            slot: slot.into(),
            key: key.into(),
            axis,
            ratio: if key == "size" && axis.is_some() && self.aspect_active() {
                self.aspect.as_ref().map(|a| a.size)
            } else {
                None
            },
            before,
            entry: d.entry,
            row: d.node,
            id: n.id.clone(),
            revision: d.edit_revision,
            selection: d.selection(),
            scrub: None,
            wheel: 0.,
            input,
        });
        self.status = if serial {
            "按选择顺序编号：a# → a0、a1、a2 · Enter 应用 · Esc 取消"
        } else {
            "Enter 应用到文档 · Esc 取消"
        }
        .into();
        cx.notify();
    }
    pub(super) fn cell_preview(&self, cx: &App) -> Option<(usize, String, String)> {
        let c = self.cell.as_ref()?;
        if (c.key == "name" && c.selection.len() > 1)
            || !c.current(&self.ws)
            || self.staged_count() != 0
        {
            return None;
        }
        if matches!(
            c.key.as_str(),
            "buttonTitle" | "lineItemCount" | "colGap" | "lineGap"
        ) {
            return None;
        }
        let value = if c.slot == "swatch" {
            self.preview.stage.picker_preview(&c.input, cx)?
        } else {
            c.value(cx).ok()?
        };
        (value != c.before).then(|| (c.row, c.key.clone(), value))
    }
    pub(super) fn finish_cell(
        &mut self,
        apply: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(c) = self.cell.take() else {
            return true;
        };
        let result = (|| -> Result<(), String> {
            self.status.clear();
            if !apply {
                return Ok(());
            }
            if !c.current(&self.ws) || !self.can_inline(&c.key) {
                return Err("属性目标已变化，请按 Esc 取消".into());
            }
            let next = c.value(cx)?;
            if next == c.before {
                return Ok(());
            }
            if c.key == "name" && c.selection.len() > 1 {
                let count = self.ws.rename_serial(&next)?;
                self.status = format!("已重命名 {count} 个对象");
                return Ok(());
            }
            if matches!(c.key.as_str(), "lineItemCount" | "colGap" | "lineGap") {
                let node = self
                    .ws
                    .doc()
                    .and_then(|d| d.list_node())
                    .ok_or("请选择列表或树")?;
                if c.key == "lineItemCount" {
                    self.ws.list_edit("lineItemCount", next.trim())?;
                } else {
                    let col = node
                        .attrs
                        .get("colGap")
                        .or_else(|| node.attrs.get("columnGap"))
                        .map_or("0", String::as_str);
                    let line = node.attrs.get("lineGap").map_or("0", String::as_str);
                    let gaps = if c.key == "lineGap" {
                        format!("{col},{}", next.trim())
                    } else {
                        format!("{},{line}", next.trim())
                    };
                    self.ws.list_edit("gaps", &gaps)?;
                }
                self.status = "已更新列表布局".into();
                return Ok(());
            }
            if c.key == "buttonTitle" {
                self.ws.change_button_override("title", &next)?;
                self.status = "已更新按钮实例标题".into();
                return Ok(());
            }
            self.editing = Some((c.key.clone(), c.before.clone()));
            self.value.update(cx, |input, cx| input.set(next, cx));
            self.stage_attribute(cx);
            if self.editing.take().is_some() {
                return Err(self.status.clone());
            }
            Ok(())
        })();
        cx.notify();
        if let Err(error) = result {
            self.status = error;
            w.focus(&c.input.focus_handle(cx));
            self.cell = Some(c);
            return false;
        }
        w.focus(&self.canvas_focus);
        true
    }
    fn cell_key(&mut self, e: &gpui::KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = &self.cell else {
            return;
        };
        let k = &e.keystroke;
        if c.input.read(cx).composing() {
            return;
        }
        if !k.modifiers.control
            && !k.modifiers.alt
            && !k.modifiers.platform
            && matches!(k.key.as_str(), "up" | "down")
            && c.nudge(k.key == "up", k.modifiers.shift, cx)
        {
            cx.stop_propagation();
            return;
        }
        let save = k.modifiers.control && k.key == "s";
        if !matches!(k.key.as_str(), "enter" | "escape" | "tab") && !save {
            return;
        }
        cx.stop_propagation();
        let slot = c.slot.clone();
        if !self.finish_cell(k.key != "escape", w, cx) {
            return;
        }
        if save {
            self.save_tabs(k.modifiers.shift, cx);
        }
        if k.key == "tab" {
            if let Some(pos) = BASIC.iter().position(|v| v.0 == slot) {
                let n = BASIC.len();
                for step in 1..=n {
                    let (slot, key, _) =
                        BASIC[(pos + if k.modifiers.shift { n - step } else { step }) % n];
                    if self.can_inline(key) {
                        self.begin_cell(slot, key, "", w, cx);
                        break;
                    }
                }
            }
        }
    }
    pub(super) fn cell_view(&self, slot: &str, cx: &mut Context<Self>) -> Option<Div> {
        let c = self.cell.as_ref().filter(|c| c.slot == slot)?;
        Some(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .items_center()
                .capture_key_down(cx.listener(Self::cell_key))
                .on_scroll_wheel(cx.listener(Self::cell_wheel))
                .when(c.scrub.is_some(), |d| d.child(self.scrub_events(cx)))
                .on_mouse_down_out(cx.listener(|s, _, w, cx| {
                    if !s.finish_cell(true, w, cx) {
                        cx.stop_propagation();
                    }
                }))
                .child(c.input.clone()),
        )
    }
    pub(super) fn set_inline_choice(
        &mut self,
        key: &str,
        default: &str,
        next: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_cell(key, key, default, w, cx);
        if let Some(c) = self.cell.as_ref().filter(|c| c.slot == key && c.key == key) {
            c.input.update(cx, |v, cx| v.set(next.to_owned(), cx));
            self.finish_cell(true, w, cx);
        }
    }
}

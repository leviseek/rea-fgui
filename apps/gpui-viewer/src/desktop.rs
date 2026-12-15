mod stage;
use crate::{
    input::{self, TextInput},
    workspace::{editable, Workspace},
};
use fgui_model::Project;
use gpui::{
    div, prelude::*, px, rgb, size, uniform_list, App, Application, Bounds, Context, Div, Entity,
    Focusable, Stateful, Window, WindowBounds, WindowOptions,
};

use gpui::RenderImage;
use std::sync::Arc;
#[derive(Default)]
struct Preview {
    renderer: fgui_render::Renderer,
    stage: stage::Stage,
    key: Option<(usize, u64)>,
    frame: Option<Arc<RenderImage>>,
    live: Option<Live>,
    label: String,
}
struct Live {
    delta: [i32; 2],
    hits: fgui_render::HitMap,
    frame: Arc<RenderImage>,
}
fn render_image(mut pixels: image::RgbaImage) -> Arc<RenderImage> {
    // RenderImage 接收 BGRA 像素。
    for p in pixels.pixels_mut() {
        p.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([image::Frame::new(pixels)]))
}
impl Preview {
    fn pane(
        &mut self,
        ws: &Workspace,
        focus: &gpui::FocusHandle,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Div {
        let key = ws.doc().map(|d| (d.entry, d.revision));
        if key != self.key {
            if key.map(|k| k.0) != self.key.map(|k| k.0) {
                self.stage = stage::Stage::default();
            }
            self.key = key;
            self.stage.cancel();
            if let Some(old) = self.frame.take() {
                cx.drop_image(old, Some(window));
            }
            self.label = "画布".into();
            if let Some((entry, _)) = key {
                let e = &ws.entries[entry];
                let pkg = &ws.project.packages[e.package];
                match self.renderer.render_pages(
                    &ws.project,
                    &pkg.info.dir,
                    &e.id,
                    &[],
                    &ws.doc().unwrap().pages,
                ) {
                    Ok(frame) => {
                        let (w, h) = frame.pixels.dimensions();
                        self.stage.image = [w as f32, h as f32];
                        self.stage.hits = frame.hits;
                        self.label = format!("画布    {w} × {h}");
                        if !frame.warnings.is_empty() {
                            self.label
                                .push_str(&format!("   ·   部分预览 ({})", frame.warnings.len()));
                        }
                        self.frame = Some(render_image(frame.pixels));
                    }
                    Err(err) => self.label = err,
                }
            }
        }
        let offset = self.stage.offset();
        if self.live.as_ref().map(|l| l.delta) != offset {
            if let Some(old) = self.live.take() {
                cx.drop_image(old.frame, Some(window));
            }
            if let (Some(delta), Some(doc)) = (offset, ws.doc()) {
                let e = &ws.entries[doc.entry];
                let pkg = &ws.project.packages[e.package];
                let result = self.stage.changes().and_then(|edits| {
                    self.renderer.render_pages(
                        &ws.project,
                        &pkg.info.dir,
                        &e.id,
                        &edits,
                        &doc.pages,
                    )
                });
                match result {
                    Ok(frame) => {
                        self.live = Some(Live {
                            delta,
                            hits: frame.hits,
                            frame: render_image(frame.pixels),
                        })
                    }
                    Err(err) => {
                        self.stage.cancel();
                        self.label = err;
                    }
                }
            }
        }
        self.surface(ws, focus, cx)
    }
}
#[derive(Clone)]
struct ResourceDrag {
    entry: usize,
    label: String,
}
impl Render for ResourceDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .bg(rgb(0x234c70))
            .text_color(rgb(0xeff4ff))
            .px_3()
            .py_1()
            .child(self.label.clone())
    }
}
struct Editor {
    canvas_focus: gpui::FocusHandle,
    preview: Preview,
    ws: Workspace,
    search: Entity<TextInput>,
    value: Entity<TextInput>,
    editing: Option<(String, String)>,
    status: String,
}
fn button(label: &'static str) -> Stateful<Div> {
    div()
        .id(label)
        .flex_none()
        .px_3()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(0x26384d))
        .hover(|s| s.bg(rgb(0x365573)))
        .child(label)
}
fn heading(label: String) -> Div {
    div()
        .flex_none()
        .px_3()
        .py_2()
        .text_color(rgb(0xacbfd4))
        .bg(rgb(0x202b3a))
        .child(label)
}
impl Editor {
    fn new(mut ws: Workspace, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.cancel_drag(cx);
            }
        })
        .detach();
        let search = cx.new(|cx| TextInput::new("搜索路径、名称或 ID", cx));
        let value = cx.new(|cx| TextInput::new("输入属性值", cx));
        cx.observe(&search, |this, field, cx| {
            this.ws.filter(field.read(cx).content.as_ref());
            cx.notify();
        })
        .detach();
        let mut status = "点击蓝色属性编辑，保存会写入工程".to_string();
        if let Some(i) = ws.entries.iter().position(|e| e.component) {
            if let Err(e) = ws.open(i) {
                status = e;
            }
        }
        Self {
            preview: Preview::default(),
            canvas_focus: cx.focus_handle(),
            ws,
            search,
            value,
            editing: None,
            status,
        }
    }
    fn leave(&mut self, cx: &mut Context<Self>) -> bool {
        self.preview.stage.cancel();
        cx.notify();
        if self
            .editing
            .as_ref()
            .is_some_and(|(_, old)| old != self.value.read(cx).content.as_ref())
        {
            self.status = "有未保存的属性，请先保存或取消".into();
            return false;
        }
        self.editing = None;
        self.status.clear();
        true
    }
    fn apply(&mut self, cx: &mut Context<Self>) {
        if let Some((key, _)) = &self.editing {
            let value = self.value.read(cx).content.as_ref();
            let result = if let Some((action, name)) = key.split_once(':') {
                use crate::workspace::ControlEdit::*;
                let op = match action {
                    "新建控制器" => Create(value.into()),
                    "改控制器名" => Rename(value.into()),
                    "新增页" => Add(value.into()),
                    "改页名" => PageName(value.into()),
                    "删除页" if value == "删除" => RemovePage,
                    "删除控制器" if value == "删除" => Remove,
                    _ => {
                        self.status = "请输入“删除”确认操作".into();
                        cx.notify();
                        return;
                    }
                };
                self.ws.change_controller(name, op)
            } else if key.starts_with("gear") {
                self.ws.save_gear(key, value)
            } else {
                self.ws.save(key, value)
            };
            match result {
                Ok(()) => {
                    self.editing = None;
                    self.status = "已保存到工程".into();
                }
                Err(e) => self.status = e,
            }
            cx.notify();
        }
    }
    fn history(&mut self, redo: bool, cx: &mut Context<Self>) {
        if self.leave(cx) {
            self.status = match self.ws.history(redo) {
                Ok(()) => if redo { "已重做" } else { "已撤销" }.into(),
                Err(e) => e,
            };
        }
    }
    fn library(&self, cx: &mut Context<Self>) -> Div {
        let mut pane = div()
            .w(px(288.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(0x141c27))
            .child(heading(format!("资源库    {}", self.ws.entries.len())))
            .child(div().p_2().child(self.search.clone()));
        if self.ws.rows.is_empty() {
            return pane.child(div().p_3().child("没有匹配资源"));
        }
        pane = pane.child(
            uniform_list(
                "resources",
                self.ws.rows.len(),
                cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                    range
                        .map(|i| {
                            let row = &this.ws.rows[i];
                            let key = row.key.clone();
                            let entry = row.entry;
                            let selected =
                                entry.is_some() && this.ws.doc().map(|d| d.entry) == entry;
                            let (prefix, color) = match entry {
                                None => (if this.ws.folded(&key) { "▸" } else { "▾" }, 0x93cfff),
                                Some(j) if this.ws.entries[j].component => ("◇", 0xeff4ff),
                                _ => ("·", 0x96a7ba),
                            };
                            div()
                                .id(("row", i))
                                .pl(px(12. + row.depth as f32 * 14.))
                                .py_1()
                                .truncate()
                                .cursor_pointer()
                                .text_color(rgb(color))
                                .when(selected, |s| s.bg(rgb(0x224766)))
                                .hover(|s| s.bg(rgb(0x304660)))
                                .child(format!("{prefix}  {}", row.label))
                                .when_some(
                                    entry.filter(|&j| {
                                        let e = &this.ws.entries[j];
                                        matches!(
                                            this.ws.project.packages[e.package].info.resources
                                                [e.resource]
                                                .kind
                                                .as_str(),
                                            "component" | "image"
                                        )
                                    }),
                                    |view, j| {
                                        view.on_drag(
                                            ResourceDrag {
                                                entry: j,
                                                label: row.label.clone(),
                                            },
                                            |drag, _, _, cx| cx.new(|_| drag.clone()),
                                        )
                                    },
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    match entry {
                                        None => this.ws.toggle(&key),
                                        Some(j) if !this.ws.entries[j].component => {
                                            let e = &this.ws.entries[j];
                                            let res = &this.ws.project.packages[e.package]
                                                .info
                                                .resources[e.resource];
                                            this.status = format!(
                                                "{}   ·   {}   ·   {}",
                                                e.path, res.kind, res.id
                                            );
                                            if let (Some([x, y, w, h]), Some(iw), Some(ih)) =
                                                (res.scale9, res.width, res.height)
                                            {
                                                let size = [iw as f64, ih as f64];
                                                let parts = fgui_render::nine_slice(
                                                    size,
                                                    size,
                                                    [x, y, w, h].map(f64::from),
                                                );
                                                this.status.push_str(&format!(
                                                    "   ·   九宫格 {} 片",
                                                    parts.len()
                                                ));
                                            }
                                        }
                                        Some(j) => {
                                            if this.leave(cx) {
                                                if let Err(e) = this.ws.open(j) {
                                                    this.status = e;
                                                }
                                            }
                                        }
                                    }
                                    cx.notify();
                                }))
                        })
                        .collect()
                }),
            )
            .flex_1(),
        );
        pane
    }
    fn control_action(
        &mut self,
        name: &str,
        action: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::workspace::ControlEdit::*;
        if !self.leave(cx) {
            return;
        }
        let operation = match action {
            "前移" => Shift(-1),
            "后移" => Shift(1),
            "设为默认" => Default,
            _ => {
                let initial = match action {
                    "改控制器名" => name.to_owned(),
                    "改页名" => self
                        .ws
                        .doc()
                        .and_then(|doc| {
                            doc.controllers
                                .iter()
                                .find(|c| c.name == name)?
                                .choices
                                .iter()
                                .find(|(id, _)| Some(id) == doc.pages.get(name))
                        })
                        .map(|(_, label)| label.clone())
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                self.editing = Some((format!("{action}:{name}"), initial.clone()));
                self.value.update(cx, |field, cx| field.set(initial, cx));
                window.focus(&self.value.focus_handle(cx));
                return;
            }
        };
        self.status = self
            .ws
            .change_controller(name, operation)
            .map(|_| "已保存控制器".to_string())
            .unwrap_or_else(|e| e);
    }
    fn controller_panel(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut panel = div()
            .id("controller-panel")
            .max_h(px(180.))
            .overflow_y_scroll()
            .bg(rgb(0x192534));
        let Some(doc) = self.ws.doc() else {
            return panel;
        };
        if self.ws.writable() {
            panel = panel.child(button("新建控制器").on_click(cx.listener(
                |this, _, window, cx| this.control_action("", "新建控制器", window, cx),
            )));
        }
        for (ci, c) in doc.controllers.iter().enumerate() {
            let mut row = div()
                .flex()
                .flex_wrap()
                .items_center()
                .p_1()
                .gap_1()
                .child(div().px_2().text_color(rgb(0xacbfd4)).child(c.name.clone()));
            for (pi, (id, label)) in c.choices.iter().enumerate() {
                let selected = doc.pages.get(&c.name) == Some(id);
                let name = c.name.clone();
                let page = id.clone();
                row = row.child(
                    div()
                        .id(gpui::SharedString::from(format!("page-{ci}-{pi}")))
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .bg(rgb(if selected { 0x226452 } else { 0x26384d }))
                        .hover(|s| s.bg(rgb(0x365573)))
                        .child(if id == &c.default {
                            format!("{label} · 默认")
                        } else {
                            label.clone()
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if this.leave(cx) {
                                this.status = this
                                    .ws
                                    .switch_page(&name, &page)
                                    .map(|_| "页面预览 · 未写入工程".to_string())
                                    .unwrap_or_else(|e| e);
                                window.focus(&this.canvas_focus);
                            }
                        })),
                );
            }
            if self.ws.writable() {
                let mut actions = div()
                    .id(("manage", ci))
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .p_1()
                    .text_xs();
                for action in [
                    "新增页",
                    "改页名",
                    "前移",
                    "后移",
                    "设为默认",
                    "删除页",
                    "改控制器名",
                    "删除控制器",
                ] {
                    let name = c.name.clone();
                    actions = actions.child(button(action).px_1().on_click(cx.listener(
                        move |this, _, window, cx| this.control_action(&name, action, window, cx),
                    )));
                }
                row = row.child(actions);
            }
            panel = panel.child(row);
        }
        panel
    }
    fn inspector(&self, cx: &mut Context<Self>) -> Div {
        let mut pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(0x141c27))
            .child(heading("元素属性".into()));
        let Some(doc) = self.ws.doc() else {
            return pane;
        };
        pane = pane.child(self.controller_panel(cx));
        if let Some((key, _)) = &self.editing {
            pane = pane.child(
                div()
                    .p_3()
                    .child(if key.starts_with("删除") {
                        format!("{key} · 将清理关联 Gear，输入“删除”确认")
                    } else {
                        format!("编辑   {key}")
                    })
                    .child(self.value.clone())
                    .child(
                        div()
                            .mt_2()
                            .flex()
                            .gap_2()
                            .child(
                                button("保存")
                                    .bg(rgb(0x176650))
                                    .on_click(cx.listener(|this, _, _, cx| this.apply(cx))),
                            )
                            .child(button("取消").on_click(cx.listener(|this, _, _, cx| {
                                this.editing = None;
                                this.status.clear();
                                cx.notify();
                            }))),
                    ),
            );
        }
        let Some(node) = doc.elements.get(doc.node) else {
            return pane;
        };
        if !self.ws.writable() {
            pane = pane.child(div().p_2().child("此组件没有分支副本，主干只读"));
        }
        if doc.selection().len() == 1 && !doc.controllers.is_empty() {
            let mut gears = div().id("gears").max_h(px(190.)).overflow_y_scroll();
            for (idx, (kind, label)) in [
                ("gearDisplay", "可见性"),
                ("gearXY", "位置"),
                ("gearSize", "尺寸"),
                ("gearColor", "颜色"),
                ("gearText", "文本"),
            ]
            .into_iter()
            .enumerate()
            {
                let mut row = div()
                    .id(("gear", idx))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .child(label);
                if let Some((controller, value)) = doc.gear_value(kind) {
                    let visible = value == "true";
                    let display = kind == "gearDisplay";
                    row = row.child(div().flex_1().truncate().child(format!(
                        "{controller} · {}",
                        if display {
                            if visible {
                                "可见"
                            } else {
                                "隐藏"
                            }
                        } else {
                            value.as_str()
                        }
                    )));
                    if self.ws.writable() {
                        row = row
                            .child(
                                button(if display {
                                    if visible {
                                        "隐藏"
                                    } else {
                                        "显示"
                                    }
                                } else {
                                    "编辑"
                                })
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        if !this.leave(cx) {
                                            return;
                                        }
                                        if display {
                                            this.status = this
                                                .ws
                                                .save_gear(
                                                    kind,
                                                    if visible { "false" } else { "true" },
                                                )
                                                .map(|_| "已保存本页可见性".to_string())
                                                .unwrap_or_else(|e| e);
                                        } else {
                                            this.editing = Some((kind.into(), value.clone()));
                                            this.value.update(cx, |field, cx| {
                                                field.set(value.clone(), cx)
                                            });
                                            window.focus(&this.value.focus_handle(cx));
                                        }
                                    },
                                )),
                            )
                            .child(button("解绑").on_click(cx.listener(move |this, _, _, cx| {
                                if this.leave(cx) {
                                    this.status = this
                                        .ws
                                        .bind_gear(kind, None)
                                        .map(|_| "已解除绑定，可撤销".to_string())
                                        .unwrap_or_else(|e| e);
                                }
                            })));
                    }
                } else if self.ws.writable() && doc.can_bind(kind) {
                    for (i, ctl) in doc.controllers.iter().enumerate() {
                        let name = ctl.name.clone();
                        row = row.child(
                            div()
                                .id(("bind", i))
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(rgb(0x26384d))
                                .cursor_pointer()
                                .hover(|s| s.bg(rgb(0x365573)))
                                .child(format!("绑定 {name}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if this.leave(cx) {
                                        this.status = this
                                            .ws
                                            .bind_gear(kind, Some(&name))
                                            .map(|_| "已绑定，可按页编辑".to_string())
                                            .unwrap_or_else(|e| e);
                                    }
                                })),
                        );
                    }
                } else {
                    continue;
                }
                gears = gears.child(row);
            }
            pane = pane.child(gears);
        }
        pane.child(
            div()
                .id(("props", doc.entry))
                .flex_1()
                .overflow_y_scroll()
                .children(node.attrs.iter().map(|(key, value)| {
                    let allowed = self.ws.writable() && !node.id.is_empty() && editable(key, value);
                    let k = key.clone();
                    let v = value.clone();
                    div()
                        .id(gpui::SharedString::from(k.clone()))
                        .px_4()
                        .py_2()
                        .border_b_1()
                        .border_color(rgb(0x2b3747))
                        .child(
                            div()
                                .text_color(rgb(if allowed { 0x8fc9fa } else { 0x92a1b4 }))
                                .child(k.clone()),
                        )
                        .child(v.clone())
                        .when(allowed, |s| {
                            s.cursor_pointer()
                                .hover(|s| s.bg(rgb(0x26384d)))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if this.leave(cx) {
                                        this.editing = Some((k.clone(), v.clone()));
                                        this.value.update(cx, |field, cx| field.set(v.clone(), cx));
                                        window.focus(&this.value.focus_handle(cx));
                                    }
                                }))
                        })
                })),
        )
    }
}
impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = div()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .py_2()
            .flex_none()
            .child(div().text_color(rgb(0x65e3bc)).child("REA    /    工作区"))
            .child(
                self.ws
                    .project
                    .branch
                    .clone()
                    .unwrap_or_else(|| "主干".into()),
            )
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .child(self.ws.project.root.display().to_string()),
            )
            .child(button("撤销").on_click(cx.listener(|this, _, _, cx| this.history(false, cx))))
            .child(button("重做").on_click(cx.listener(|this, _, _, cx| this.history(true, cx))))
            .child(button("关闭当前").on_click(cx.listener(|this, _, _, cx| {
                if this.leave(cx) {
                    this.ws.close();
                }
            })));
        let tabs = div()
            .id("tabs")
            .flex()
            .flex_wrap()
            .max_h(px(110.))
            .overflow_y_scroll()
            .gap_px()
            .children(self.ws.tabs.iter().enumerate().map(|(i, doc)| {
                div()
                    .id(("tab", i))
                    .flex_none()
                    .py_2()
                    .px_3()
                    .cursor_pointer()
                    .bg(rgb(if i == self.ws.active {
                        0x28537a
                    } else {
                        0x1d2838
                    }))
                    .hover(|s| s.bg(rgb(0x304660)))
                    .child(self.ws.entries[doc.entry].name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.leave(cx) {
                            this.ws.active = i;
                        }
                    }))
            }));
        let mut nodes = div()
            .w_1_3()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(0x17202d))
            .child(self.preview.pane(&self.ws, &self.canvas_focus, window, cx));
        if let Some(doc) = self.ws.doc() {
            nodes = nodes.child(heading(format!("显示列表    {}", doc.elements.len())));
            if doc.elements.is_empty() {
                nodes = nodes.child(div().p_3().child("无显示元素"));
            } else {
                nodes = nodes.child(
                    uniform_list(
                        ("nodes", doc.entry),
                        doc.elements.len(),
                        cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                            range
                                .map(|i| {
                                    let doc = &this.ws.tabs[this.ws.active];
                                    let e = &doc.elements[i];
                                    div()
                                        .id(("node", i))
                                        .px_3()
                                        .py_1()
                                        .truncate()
                                        .cursor_pointer()
                                        .when(doc.selected(i), |d| d.bg(rgb(0x224766)))
                                        .hover(|s| s.bg(rgb(0x304660)))
                                        .child(format!("{}    {}    {}", e.kind, e.name, e.id))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if this.leave(cx) {
                                                this.ws.select_only(i);
                                            }
                                        }))
                                })
                                .collect()
                        }),
                    )
                    .track_scroll(self.preview.stage.scroll.clone())
                    .flex_1(),
                );
            }
        } else {
            nodes = nodes.child(heading("从资源库打开组件".into()));
        }
        let path = self
            .ws
            .doc()
            .map(|doc| self.ws.entries[doc.entry].path.clone())
            .unwrap_or_default();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0d141f))
            .text_color(rgb(0xd7e1ed))
            .text_sm()
            .child(bar)
            .child(tabs)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_px()
                    .child(self.library(cx))
                    .child(nodes)
                    .child(self.inspector(cx)),
            )
            .child(
                div()
                    .flex_none()
                    .px_4()
                    .py_2()
                    .text_color(rgb(0xbcd8ed))
                    .child(format!("{path}      {}", self.status)),
            )
    }
}
pub fn show(project: Project) -> Result<(), String> {
    let workspace = Workspace::new(project);
    Application::new().run(move |cx: &mut App| {
        input::bind(cx);
        let bounds = Bounds::centered(None, size(px(1320.), px(800.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("REA · 组件工作区");
                cx.new(|cx| Editor::new(workspace, window, cx))
            },
        )
        .expect("无法打开 GPUI 窗口");
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
    Ok(())
}

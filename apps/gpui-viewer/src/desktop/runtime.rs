//! Runtime interaction is isolated from document selection, Gear state and undo history.
mod fields;
mod widgets;
use super::*;
use fgui_render::{HitMap, Renderer, Transition};
use gpui::{canvas, MouseButton, Pixels, Point};
use std::{cell::Cell, collections::BTreeMap, rc::Rc, time::Instant};
struct Control {
    path: Vec<usize>,
    mode: String,
    checked: bool,
    enabled: bool,
    link: Option<(String, String)>,
}
#[derive(Default)]
struct Instances {
    buttons: BTreeMap<usize, Control>,
    panels: BTreeMap<Vec<usize>, Panel>,
    stack: Vec<std::path::PathBuf>,
    visited: usize,
}
#[derive(Default)]
struct Panel {
    pages: BTreeMap<String, String>,
    options: BTreeMap<String, Vec<String>>,
}
impl Panel {
    fn read(root: &fgui_xml::Element, host: &fgui_xml::Element) -> Self {
        let mut panel = Self::default();
        for ctl in root.elems().filter(|e| e.name == "controller") {
            let Some(name) = ctl.attr("name") else {
                continue;
            };
            let ids: Vec<String> = ctl
                .attr("pages")
                .unwrap_or_default()
                .split(',')
                .step_by(2)
                .map(str::to_owned)
                .collect();
            if let Some(first) = ids.first() {
                let value = ctl
                    .attr("selected")
                    .filter(|s| ids.iter().any(|id| id == s))
                    .unwrap_or(first);
                panel.pages.insert(name.into(), value.into());
            }
            panel.options.insert(name.into(), ids);
        }
        if let Some(raw) = host.attr("controllers").or_else(|| host.attr("controller")) {
            let mut parts = raw.split(',');
            while let (Some(k), Some(v)) = (parts.next(), parts.next()) {
                if panel
                    .options
                    .get(k)
                    .is_some_and(|ids| ids.iter().any(|s| s == v))
                {
                    panel.pages.insert(k.into(), v.into());
                }
            }
        }
        panel
    }
}
impl Instances {
    fn scan(
        &mut self,
        ws: &Workspace,
        pkg: &fgui_model::Package,
        base: &fgui_model::Component,
        path: &mut Vec<usize>,
    ) {
        if self.stack.len() >= 32 || self.stack.contains(&base.path) {
            return;
        }
        self.stack.push(base.path.clone());
        if let Some(list) = base.doc.root.elems().find(|e| e.name == "displayList") {
            for (i, el) in list
                .elems()
                .enumerate()
                .filter(|(_, e)| e.name == "component")
            {
                if self.visited >= 4096 {
                    break;
                }
                self.visited += 1;
                let Some(src) = el.attr("src") else {
                    continue;
                };
                let Some(target) = (match el.attr("pkg") {
                    Some(id) => ws.project.package_by_id(id),
                    None => Some(pkg),
                }) else {
                    continue;
                };
                let Ok(child) = ws.project.load_component(target, src) else {
                    continue;
                };
                let root = &child.doc.root;
                let def = root.elems().find(|e| e.name == "Button");
                let instance = el.elems().find(|e| e.name == "Button");
                if def.is_none()
                    && root.attr("extention") != Some("Button")
                    && root.attr("extension") != Some("Button")
                {
                    if !matches!(el.attr("touchable"), Some("false" | "0"))
                        && !matches!(el.attr("grayed"), Some("true" | "1"))
                    {
                        path.push(i);
                        self.panels.insert(path.clone(), Panel::read(root, el));
                        self.scan(ws, target, &child, path);
                        path.pop();
                    }
                    continue;
                }
                let link = instance.and_then(|e| {
                    Some((e.attr("controller")?.to_owned(), e.attr("page")?.to_owned()))
                });
                let mode = def
                    .and_then(|e| e.attr("mode"))
                    .unwrap_or("Common")
                    .to_owned();
                let checked = instance.and_then(|e| e.attr("checked")) == Some("true");
                let enabled = !matches!(el.attr("touchable"), Some("false" | "0"))
                    && !matches!(el.attr("grayed"), Some("true" | "1"));

                let key = if path.is_empty() {
                    i
                } else {
                    usize::MAX - self.visited
                };
                let mut location = path.clone();
                location.push(i);
                self.buttons.insert(
                    key,
                    Control {
                        path: location,
                        mode,
                        checked,
                        enabled,
                        link,
                    },
                );
            }
        }
        self.stack.pop();
    }
}
struct Playback {
    index: usize,
    start: Instant,
    delay: f64,
    times: i32,
    done: bool,
}
pub(super) struct Runtime {
    pub(super) fields: Vec<Entity<TextInput>>,
    field_rects: Vec<[i32; 4]>,
    field_cache: BTreeMap<Vec<usize>, Entity<TextInput>>,
    pub(super) widgets: widgets::Widgets,
    base: fgui_model::Component,
    clips: Vec<Transition>,
    play: Option<Playback>,
    pub(super) pages: BTreeMap<String, String>,
    buttons: BTreeMap<usize, Control>,
    panels: BTreeMap<Vec<usize>, Panel>,
    pub(super) hits: HitMap,
    hover: Option<usize>,
    pressed: Option<usize>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    size: [f32; 2],
    renderer: Renderer,
    dirty: bool,
    error: Option<String>,
}
impl Runtime {
    fn new(ws: &Workspace) -> Result<Self, String> {
        let doc = ws.doc().ok_or("未打开组件")?;
        let base = doc.motion_snapshot(ws)?;
        let pkg = &ws.project.packages[ws.entries[doc.entry].package];
        let clips = Transition::read_linked(&ws.project, pkg, &base);
        let mut instances = Instances::default();
        instances.scan(ws, pkg, &base, &mut Vec::new());
        Ok(Self {
            fields: Vec::new(),
            field_rects: Vec::new(),
            field_cache: BTreeMap::new(),
            widgets: widgets::Widgets::read(ws, pkg, &base),
            base,
            clips,
            buttons: instances.buttons,
            panels: instances.panels,
            pages: doc.pages.clone(),
            play: None,
            hits: Default::default(),
            hover: None,
            pressed: None,
            bounds: Default::default(),
            size: [0.; 2],
            renderer: {
                let mut renderer = Renderer::default();
                renderer.enable_runtime_lists();
                renderer
            },
            dirty: true,
            error: None,
        })
    }
    fn selected(&self, c: &Control) -> bool {
        let parent = &c.path[..c.path.len() - 1];
        let pages = self.panels.get(parent).map_or(&self.pages, |p| &p.pages);
        c.link
            .as_ref()
            .map_or(c.checked, |(key, value)| pages.get(key) == Some(value))
    }
    pub(super) fn state(&self, i: usize) -> &'static str {
        let c = &self.buttons[&i];
        let checked = self.selected(c);
        let over = self.hover == Some(i);
        if !c.enabled {
            return if checked {
                "selectedDisabled"
            } else {
                "disabled"
            };
        }
        if over && self.pressed == Some(i) {
            "down"
        } else if checked && over {
            "selectedOver"
        } else if checked {
            "down"
        } else if over {
            "over"
        } else {
            "up"
        }
    }
    pub(super) fn active_name(&self) -> Option<&str> {
        self.play
            .as_ref()
            .map(|p| self.clips[p.index].name.as_str())
    }
    fn change(&mut self, controller: String, page: String) {
        let Some(old) = self.pages.get(&controller).cloned() else {
            return;
        };
        if old == page {
            return;
        }
        let Some(ctl) = self
            .base
            .doc
            .root
            .elems()
            .find(|e| e.name == "controller" && e.attr("name") == Some(&controller))
        else {
            return;
        };
        if !ctl
            .attr("pages")
            .unwrap_or_default()
            .split(',')
            .step_by(2)
            .any(|id| id == page)
        {
            return;
        }
        self.pages.insert(controller, page.clone());
        self.dirty = true;
        for action in ctl
            .elems()
            .filter(|e| e.name == "action" && e.attr("type") != Some("change_page"))
        {
            let accepts = |key: &str, id: &str| {
                action
                    .attr(key)
                    .is_none_or(|s| s.is_empty() || s.split(',').any(|v| v == id))
            };
            let Some(index) = self
                .clips
                .iter()
                .position(|clip| Some(clip.name.as_str()) == action.attr("transitionName"))
            else {
                continue;
            };
            if accepts("fromPage", &old) && accepts("toPage", &page) {
                let delay = action
                    .attr("delay")
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|v| v.is_finite() && *v >= 0.)
                    .unwrap_or(0.);
                let times = action
                    .attr("playTimes")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1);
                self.play = Some(Playback {
                    index,
                    start: Instant::now(),
                    delay,
                    times,
                    done: false,
                });
            } else if action.attr("stopOnExit") == Some("true")
                && self.play.as_ref().is_some_and(|v| v.index == index)
            {
                self.play = None;
            }
        }
    }
    fn click(&mut self, i: usize) {
        let c = &self.buttons[&i];
        let checked = self.selected(c);
        let check = c.mode.eq_ignore_ascii_case("Check");
        if let Some((key, mut page)) = c.link.clone() {
            if c.path.len() > 1 {
                let Some(panel) = self.panels.get_mut(&c.path[..c.path.len() - 1]) else {
                    return;
                };
                let Some(ids) = panel.options.get(&key) else {
                    return;
                };
                if check && checked {
                    let Some(other) = ids.iter().find(|id| **id != page) else {
                        return;
                    };
                    page = other.clone();
                }
                if ids.contains(&page) {
                    panel.pages.insert(key, page);
                }
                return;
            }
            if check && checked {
                let Some(other) = self
                    .base
                    .doc
                    .root
                    .elems()
                    .find(|e| e.name == "controller" && e.attr("name") == Some(&key))
                    .and_then(|e| e.attr("pages"))
                    .and_then(|s| s.split(',').step_by(2).find(|v| *v != page))
                else {
                    return;
                };
                page = other.to_owned();
            }
            self.change(key, page);
        } else if check || c.mode.eq_ignore_ascii_case("Radio") {
            self.buttons.get_mut(&i).unwrap().checked = !check || !checked;
        }
    }
    pub(super) fn scroll(&mut self, point: [f32; 2], pixels: f32) {
        if self.widgets.scroll(pixels) || self.renderer.scroll_list(point, pixels) {
            self.dirty = true;
            self.pressed = None;
        }
    }
    pub(super) fn pointer(&mut self, point: Option<[f32; 2]>, event: &str) {
        if self.widget_pointer(point, event) {
            self.hover = None;
            self.pressed = None;
            self.dirty = true;
            return;
        }
        if self.renderer.list_pointer(point, event) {
            self.dirty = true;
        }
        let hit = point
            .and_then(|[x, y]| self.renderer.runtime_hits.hit_test(x, y))
            .filter(|i| self.buttons.get(i).is_some_and(|c| c.enabled));
        if self.hover == hit && event == "move" {
            return;
        }
        self.hover = hit;
        self.dirty = true;
        match event {
            "down" => self.pressed = hit,
            "up" => {
                if let Some(i) = self.pressed.take().filter(|i| Some(*i) == hit) {
                    self.click(i);
                }
            }
            "cancel" => self.pressed = None,
            _ => {}
        }
    }
    fn local(&self, pt: Point<Pixels>) -> Option<[f32; 2]> {
        let b = self.bounds.get();
        let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
        let [x, y] = self.size;
        let k = (w / x).min(h / y);
        if !k.is_finite() || k <= 0. {
            return None;
        }
        Some([
            (f32::from(pt.x - b.origin.x) - (w - k * x) * 0.5) / k,
            (f32::from(pt.y - b.origin.y) - (h - k * y) * 0.5) / k,
        ])
    }
    pub(super) fn paint(&mut self, ws: &Workspace) -> Result<fgui_render::Frame, String> {
        self.renderer.widget_indices = self.widgets.keys().collect();
        let mut frame = self.paint_content(ws)?;
        self.paint_menu(&mut frame);
        Ok(frame)
    }
    fn paint_content(&mut self, ws: &Workspace) -> Result<fgui_render::Frame, String> {
        let doc = ws.doc().ok_or("未打开组件")?;
        let pkg = &ws.project.packages[ws.entries[doc.entry].package];
        self.renderer.button_states = self
            .buttons
            .iter()
            .map(|(&i, c)| (c.path.clone(), (i, self.state(i))))
            .collect();
        self.renderer.panel_pages = self
            .panels
            .iter()
            .map(|(path, panel)| (path.clone(), panel.pages.clone()))
            .collect();
        self.dirty = false;
        if let Some(play) = &mut self.play {
            let clip = &self.clips[play.index];
            let elapsed = play.start.elapsed().as_secs_f64() - play.delay;
            if elapsed >= 0. {
                let mut frame = elapsed * clip.fps;
                if !clip.looping {
                    if clip.duration == 0.
                        || play.times > 0 && frame >= clip.duration * f64::from(play.times)
                    {
                        frame = clip.duration;
                        play.done = true;
                    } else {
                        frame = frame.rem_euclid(clip.duration);
                    }
                }
                return self.renderer.render_transition(
                    &ws.project,
                    pkg,
                    &self.base,
                    &self.pages,
                    clip,
                    frame.floor(),
                );
            }
        }
        self.renderer
            .render_component(&ws.project, pkg, &self.base, &self.pages)
    }
}
impl Editor {
    pub(super) fn open_runtime(&mut self, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        self.stop_audition();
        self.cancel_drag(cx);
        match Runtime::new(&self.ws) {
            Ok(run) => {
                self.runtime = Some(run);
            }
            Err(e) => self.status = e,
        }
        cx.notify();
    }
    pub(super) fn exit_runtime(&mut self, cx: &mut Context<Self>) {
        self.runtime = None;
        cx.notify();
    }
    fn runtime_event(&mut self, pt: Option<Point<Pixels>>, event: &str, cx: &mut Context<Self>) {
        if let Some(run) = &mut self.runtime {
            run.pointer(pt.and_then(|p| run.local(p)), event);
            if run.dirty {
                cx.notify();
            }
        }
    }
    pub(super) fn runtime_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let run = self.runtime.as_mut().unwrap();
        if run.dirty || run.play.as_ref().is_some_and(|p| !p.done) {
            if let Some(old) = self.motion_image.take() {
                cx.drop_image(old, Some(window));
            }
            match run.paint(&self.ws) {
                Ok(frame) => {
                    run.size = [frame.pixels.width() as f32, frame.pixels.height() as f32];
                    run.hits = frame.hits;
                    run.sync_fields(cx);
                    self.motion_image = Some(render_image(frame.pixels));
                    run.error = None;
                }
                Err(e) => {
                    run.error = Some(e);
                    run.hits = Default::default();
                    run.fields.clear();
                    run.field_rects.clear();
                    run.play = None;
                }
            }
        }
        if run.play.as_ref().is_some_and(|p| !p.done) {
            window.request_animation_frame();
        }
        let bounds = run.bounds.clone();
        let mut pane = div()
            .id("runtime-canvas")
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(
                canvas(
                    move |b, window, _| {
                        if bounds.replace(b) != b {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .on_scroll_wheel(cx.listener(|this, e: &gpui::ScrollWheelEvent, _, cx| {
                if let Some(run) = &mut this.runtime {
                    if let Some(pt) = run.local(e.position) {
                        run.scroll(pt, -f32::from(e.delta.pixel_delta(px(24.)).y));
                        if run.dirty {
                            cx.notify();
                        }
                    }
                }
            }))
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                this.runtime_event(Some(e.position), "move", cx)
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                    this.runtime_event(Some(e.position), "down", cx)
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    this.runtime_event(Some(e.position), "up", cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.runtime_event(None, "cancel", cx)),
            )
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                if !over {
                    this.runtime_event(None, "move", cx);
                }
            }));
        if let Some(image) = &self.motion_image {
            pane = pane.child(
                gpui::img(image.clone())
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain),
            );
        }
        pane = run.field_layer(pane, window, cx);
        let label = run.error.clone().unwrap_or_else(|| {
            format!(
                "{} 个按钮   {}   {}",
                run.buttons.len(),
                run.pages
                    .iter()
                    .map(|(k, v)| format!("{k}: {v}"))
                    .collect::<Vec<_>>()
                    .join("  "),
                run.active_name().unwrap_or_default()
            )
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x10151d))
            .text_color(rgb(0xd7e1ed))
            .text_sm()
            .child(
                div()
                    .flex()
                    .items_center()
                    .px_4()
                    .py_2()
                    .gap_3()
                    .bg(rgb(0x182435))
                    .child("运行预览")
                    .child(div().flex_1().truncate().child(label))
                    .child(run.widgets.label.clone())
                    .when(run.widgets.can_link, |bar| {
                        bar.child(
                            button(if run.widgets.mirror {
                                "取消进度联动"
                            } else {
                                "联动进度条"
                            })
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    if let Some(run) = &mut this.runtime {
                                        run.widgets.mirror = !run.widgets.mirror;
                                        cx.notify();
                                    }
                                },
                            )),
                        )
                    })
                    .child(
                        button("重新运行")
                            .on_click(cx.listener(|this, _, _, cx| this.open_runtime(cx))),
                    )
                    .child(
                        button("返回编辑")
                            .on_click(cx.listener(|this, _, _, cx| this.exit_runtime(cx))),
                    ),
            )
            .child(pane)
    }
}

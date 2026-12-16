//! Runtime interaction is isolated from document selection, Gear state and undo history.
mod actions;
mod fields;
mod playback;
mod sound;
mod widgets;
use super::*;
use fgui_render::{HitMap, Renderer, Transition};
use gpui::{canvas, MouseButton, Pixels, Point};
use std::{cell::Cell, collections::BTreeMap, rc::Rc, time::Instant};
struct Control {
    sound: Option<sound::Click>,
    path: Vec<usize>,
    mode: String,
    checked: bool,
    enabled: bool,
    link: Option<(String, String)>,
}
#[derive(Default)]
struct Instances {
    widgets: widgets::Widgets,
    player: playback::Player,
    actions: actions::Actions,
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
    // List indices and item ordinals form two path segments. Never use a visible
    // row number: scrolling and tree expansion change it without moving the item.
    fn scan_rows(&mut self, ws: &Workspace, list: &fgui_xml::Element, path: &mut Vec<usize>) {
        if matches!(list.attr("touchable"), Some("false" | "0"))
            || matches!(list.attr("grayed"), Some("true" | "1"))
        {
            return;
        }
        let mut templates = BTreeMap::new();
        for (index, item) in list.elems().filter(|e| e.name == "item").enumerate() {
            if self.visited >= 4096 {
                break;
            }
            let Some(url) = item
                .attr("url")
                .filter(|s| !s.is_empty())
                .or_else(|| list.attr("defaultItem"))
            else {
                continue;
            };
            let Some((pkg, id)) = url
                .strip_prefix("ui://")
                .and_then(|s| s.split_at_checked(8))
            else {
                continue;
            };
            let Some(pkg) = ws.project.package_by_id(pkg) else {
                continue;
            };
            let Some(base) = templates
                .entry(url)
                .or_insert_with(|| ws.project.load_component(pkg, id).ok())
                .as_ref()
            else {
                continue;
            };
            if !base.doc.root.elems().any(|e| {
                e.name == "displayList"
                    && e.elems()
                        .any(|child| matches!(child.name.as_str(), "component" | "list" | "tree"))
            }) {
                continue;
            }
            self.visited += 1;
            path.push(index);
            self.panels
                .insert(path.clone(), Panel::read(&base.doc.root, item));
            self.scan(ws, pkg, base, path);
            path.pop();
        }
    }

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
        self.actions.register(path, &base.doc.root);
        self.player.register(ws, pkg, base, path);
        if let Some(list) = base.doc.root.elems().find(|e| e.name == "displayList") {
            for (i, el) in list
                .elems()
                .enumerate()
                .filter(|(_, e)| matches!(e.name.as_str(), "component" | "list" | "tree"))
            {
                if self.visited >= 4096 {
                    break;
                }
                if el.name != "component" {
                    path.push(i);
                    self.scan_rows(ws, el, path);
                    path.pop();
                    continue;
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
                let key = if path.is_empty() {
                    i
                } else {
                    usize::MAX - self.visited
                };
                if self.widgets.register(key, path, i, el, root) {
                    continue;
                }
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

                let mut location = path.clone();
                location.push(i);
                self.buttons.insert(
                    key,
                    Control {
                        path: location,
                        sound: sound::Click::read(instance, def),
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
pub(super) struct Runtime {
    actions: actions::Actions,
    pub(super) fields: Vec<Entity<TextInput>>,
    field_rects: Vec<[i32; 4]>,
    field_cache: BTreeMap<Vec<usize>, Entity<TextInput>>,
    pub(super) widgets: widgets::Widgets,
    base: fgui_model::Component,
    locale: Option<super::project::LocalePreview>,
    player: playback::Player,
    pub(super) pages: BTreeMap<String, String>,
    buttons: BTreeMap<usize, Control>,
    panels: BTreeMap<Vec<usize>, Panel>,
    pub(super) hits: HitMap,
    hover: Option<usize>,
    pressed: Option<usize>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    size: [f32; 2],
    renderer: Renderer,
    movie_start: Instant,
    movie_paused: Option<std::time::Duration>,
    dirty: bool,
    error: Option<String>,
}
impl Runtime {
    fn new(ws: &Workspace, locale: Option<&super::project::LocalePreview>) -> Result<Self, String> {
        let doc = ws.doc().ok_or("未打开组件")?;
        let mut base = doc.motion_snapshot(ws)?;
        let pkg = &ws.project.packages[ws.entries[doc.entry].package];
        if let Some(locale) = locale {
            locale
                .apply(&mut base.doc.root, &pkg.info.id, &ws.entries[doc.entry].id)
                .map_err(|e| format!("{}：{e}", locale.name))?;
        }

        let mut instances = Instances::default();
        instances.scan(ws, pkg, &base, &mut Vec::new());
        let mut renderer = Renderer::default();
        renderer.enable_runtime_lists();
        instances.widgets.install(&mut renderer);
        Ok(Self {
            fields: Vec::new(),
            field_rects: Vec::new(),
            field_cache: BTreeMap::new(),
            widgets: instances.widgets,
            base,
            locale: locale.cloned(),
            player: instances.player,
            actions: instances.actions,
            buttons: instances.buttons,
            panels: instances.panels,
            pages: doc.pages.clone(),

            hits: Default::default(),
            hover: None,
            pressed: None,
            bounds: Default::default(),
            size: [0.; 2],
            renderer,
            movie_start: Instant::now(),
            movie_paused: None,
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
    #[cfg(test)]
    pub(super) fn sound_muted(&self) -> bool {
        self.player.mixer.muted()
    }
    #[cfg(test)]
    pub(super) fn voice_count(&self) -> usize {
        self.player.mixer.count()
    }
    pub(super) fn toggle_sound(&mut self) {
        self.player.mixer.toggle();
    }
    pub(super) fn audio_focus(&mut self, active: bool) {
        self.player.mixer.focus(active);
    }
    #[cfg(test)]
    pub(super) fn motion_names(&self) -> Vec<&str> {
        self.player.names().collect()
    }
    fn click(&mut self, i: usize) {
        let c = &self.buttons[&i];
        if let Some(sound) = &c.sound {
            self.player.mixer.click(sound);
            self.dirty = true;
        }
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
                    let path = c.path[..c.path.len() - 1].to_vec();
                    self.change_at(&path, key, page);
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
    #[cfg(test)]
    pub(super) fn scroll(&mut self, point: [f32; 2], pixels: f32) {
        self.scroll_delta(point, [0., pixels]);
    }
    #[cfg(test)]
    pub(super) fn select_preview_page(&mut self, path: &[usize], controller: &str, page: &str) {
        self.change_at(path, controller.into(), page.into());
    }
    fn sync_page_events(&mut self) {
        for (path, controller, page) in self.renderer.take_page_events() {
            self.change_at(&path, controller, page);
        }
    }
    pub(super) fn scroll_delta(&mut self, point: [f32; 2], delta: [f32; 2]) {
        if self.widgets.scroll(delta[1]) || self.renderer.scroll_list_delta(point, delta) {
            self.sync_page_events();
            self.dirty = true;
            self.pressed = None;
            self.hover = None;
        }
    }
    pub(super) fn pointer(&mut self, point: Option<[f32; 2]>, event: &str) {
        self.pointer_modified(point, event, false, false);
    }
    pub(super) fn pointer_modified(
        &mut self,
        point: Option<[f32; 2]>,
        event: &str,
        ctrl: bool,
        shift: bool,
    ) {
        let now = Instant::now();
        let widget = self.widget_pointer(point, event);
        if widget {
            self.renderer.list_drag(None, "cancel", now);
        }
        if widget || self.renderer.list_drag(point, event, now) {
            self.sync_page_events();
            self.hover = None;
            self.pressed = None;
            self.dirty = true;
            return;
        }
        if self
            .renderer
            .list_pointer_modified(point, event, ctrl, shift)
        {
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
        let mut frame = self.paint_content(ws, Instant::now())?;
        self.paint_menu(&mut frame);
        Ok(frame)
    }
    fn movie_elapsed(&self, now: Instant) -> std::time::Duration {
        self.movie_paused
            .unwrap_or_else(|| now.saturating_duration_since(self.movie_start))
    }
    fn toggle_movies(&mut self, now: Instant) {
        if let Some(elapsed) = self.movie_paused.take() {
            self.movie_start = now.checked_sub(elapsed).unwrap_or(now);
        } else {
            self.movie_paused = Some(self.movie_elapsed(now));
        }
        self.dirty = true;
    }
    #[cfg(test)]
    pub(super) fn verify_movie_pause(&mut self) {
        let start = self.movie_start;
        let ms = std::time::Duration::from_millis;
        self.toggle_movies(start + ms(40));
        assert_eq!(self.movie_elapsed(start + ms(275)), ms(40));
        self.toggle_movies(start + ms(300));
        assert_eq!(self.movie_elapsed(start + ms(320)), ms(60));
        self.movie_start = start;
    }
    pub(super) fn paint_content(
        &mut self,
        ws: &Workspace,
        now: Instant,
    ) -> Result<fgui_render::Frame, String> {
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
        let elapsed = self.movie_elapsed(now).as_millis() as u64;
        let frames = self.player.frames(now, ws);
        self.renderer
            .render_at(&ws.project, pkg, &self.base, &self.pages, &frames, elapsed)
    }
}
impl Editor {
    pub(super) fn open_runtime(&mut self, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        let locale = self.runtime.as_ref().and_then(|run| run.locale.clone());
        self.start_runtime(locale, cx);
    }
    pub(super) fn run_language(
        &mut self,
        locale: super::project::LocalePreview,
        cx: &mut Context<Self>,
    ) {
        self.start_runtime(Some(locale), cx);
    }
    fn start_runtime(
        &mut self,
        locale: Option<super::project::LocalePreview>,
        cx: &mut Context<Self>,
    ) {
        self.stop_audition();
        self.cancel_drag(cx);
        let muted = self
            .runtime
            .as_ref()
            .is_some_and(|r| r.player.mixer.muted());
        match Runtime::new(&self.ws, locale.as_ref()) {
            Ok(mut run) => {
                if muted {
                    run.toggle_sound();
                }
                if locale.is_some() {
                    self.editing = None;
                    self.status.clear();
                }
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
        run.dirty |= run.renderer.advance_lists(Instant::now());
        let movie_due = run.movie_paused.is_none()
            && run
                .renderer
                .next_movieclip_ms()
                .is_some_and(|time| run.movie_start.elapsed().as_millis() >= u128::from(time));
        if run.dirty || run.player.ticking() || movie_due {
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
                    run.player.clear();
                }
            }
        }
        if run.player.ticking()
            || run.renderer.list_coasting()
            || (run.movie_paused.is_none() && run.renderer.next_movieclip_ms().is_some())
        {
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
                        let d = e.delta.pixel_delta(px(24.));
                        let (x, y) = (-f32::from(d.x), -f32::from(d.y));
                        run.scroll_delta(
                            pt,
                            if e.modifiers.shift && x == 0. {
                                [y, 0.]
                            } else {
                                [x, y]
                            },
                        );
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
                    if let Some(run) = &mut this.runtime {
                        run.pointer_modified(
                            run.local(e.position),
                            "up",
                            e.modifiers.control,
                            e.modifiers.shift,
                        );
                        if run.dirty {
                            cx.notify();
                        }
                    }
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
        let label = run
            .error
            .clone()
            .or_else(|| run.player.mixer.error())
            .unwrap_or_else(|| {
                format!(
                    "{} 个按钮   {}   {}",
                    run.buttons.len(),
                    run.pages
                        .iter()
                        .map(|(k, v)| format!("{k}: {v}"))
                        .collect::<Vec<_>>()
                        .join("  "),
                    run.player.names().collect::<Vec<_>>().join("、")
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
                    .relative()
                    .child(official::surface("runtime", false))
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
                        button(if run.player.mixer.muted() {
                            "开启声音"
                        } else {
                            "静音"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(run) = &mut this.runtime {
                                run.toggle_sound();
                                cx.notify();
                            }
                        })),
                    )
                    .when(
                        run.movie_paused.is_some() || run.renderer.next_movieclip_ms().is_some(),
                        |bar| {
                            bar.child(
                                button(if run.movie_paused.is_some() {
                                    "继续序列帧"
                                } else {
                                    "暂停序列帧"
                                })
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if let Some(run) = &mut this.runtime {
                                            run.toggle_movies(Instant::now());
                                            cx.notify();
                                        }
                                    },
                                )),
                            )
                        },
                    )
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

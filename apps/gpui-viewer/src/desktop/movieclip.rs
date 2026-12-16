/// Decode and validate all frames before registering the new resource.
pub(super) fn new_sequence(paths: Vec<std::path::PathBuf>) -> Result<Vec<u8>, String> {
    use fgui_model::movieclipedit::{create_bytes, MovieclipEdit, MovieclipFrame};
    let batch = import::Batch::read(paths, false)?;
    let (mut width, mut height) = (0, 0);
    let mut frames = Vec::new();
    let mut textures = Vec::new();
    for (bytes, w, h) in batch.images {
        width = width.max(w);
        height = height.max(h);
        frames.push(MovieclipFrame {
            delay: 0,
            x: 0,
            y: 0,
            width: w,
            height: h,
            texture: textures.len() as i32,
        });
        textures.push(Arc::try_unwrap(bytes).map_err(|_| "帧数据仍被占用")?);
    }
    create_bytes(&MovieclipEdit {
        fps: 24,
        fps_raw: 24,
        speed: 1,
        repeat_delay: 0,
        swing: false,
        width,
        height,
        frames,
        textures,
    })
    .map_err(|e| e.to_string())
}
mod align;
mod draft;
mod export;
mod import;
mod onion;
mod rail;
mod settings;
mod sheet;
mod transport;
mod trim;
use super::*;
use draft::{Change, Draft, LABELS};
pub(super) use rail::Rail;
use std::{collections::BTreeSet, time::Instant};
const RATES: [(&str, f64); 4] = [("0.5×", 0.5), ("1×", 1.), ("2×", 2.), ("4×", 4.)];

#[derive(Copy, Clone)]
enum Confirm {
    Remove,
    Discard,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MoviePage {
    Frame,
    Canvas,
    Assets,
}
pub(super) struct Player {
    page: MoviePage,
    draft: Draft,
    overlay: onion::Overlay,
    busy: bool,
    sheet: Option<sheet::Sheet>,
    settings: Option<settings::Settings>,
    refresh_rail: bool,
    path: std::path::PathBuf,
    fields: Option<[Entity<TextInput>; 11]>,
    confirm: Option<Confirm>,
    notice: String,
    label: String,
    selected: BTreeSet<usize>,
    anchor: usize,
    delay_input: Option<Entity<TextInput>>,
    layout: Option<[Entity<TextInput>; 2]>,
    trim: Option<[Entity<TextInput>; 2]>,
    rate: usize,
    timing: transport::Timing,
    focus: gpui::FocusHandle,
    dragging: bool,
    bounds: std::rc::Rc<std::cell::Cell<Bounds<gpui::Pixels>>>,
    offset: u64,
    started: Option<Instant>,
    painted: Option<usize>,
    error: Option<String>,
}
impl Player {
    pub(super) fn selected_count(&self) -> usize {
        self.selected.len()
    }
    fn reset_selection(&mut self, i: usize) {
        self.selected.clear();
        self.selected.insert(i);
        self.anchor = i;
    }
    pub(super) fn cycle_rate(&mut self, now: Instant) {
        if self.started.is_some() {
            self.offset = self.elapsed(now);
            self.started = Some(now);
        }
        self.rate = (self.rate + 1) % RATES.len();
    }
    fn change(&mut self, change: Change) {
        let now = Instant::now();
        self.pause(now);
        self.confirm = None;
        let current = self.index(now);
        let moved = match &change {
            Change::Reorder(group, _) | Change::DuplicateGroup(group) => {
                Some((group.range(..current).count(), group.len()))
            }
            _ => None,
        };
        let keep = matches!(
            change,
            Change::Delay(..) | Change::Offset(..) | Change::Layout(..) | Change::Trim { .. }
        );
        match self.draft.change(current, change) {
            Ok(i) => {
                if let Some((rank, len)) = moved {
                    let first = i - rank;
                    self.selected = (first..first + len).collect();
                    self.anchor = i;
                } else if !keep {
                    self.reset_selection(i);
                }
                self.delay_input = None;
                self.layout = None;
                self.trim = None;
                let mut timing = transport::Timing::read(&self.draft.clip);
                timing.reverse = self.timing.reverse;
                timing.once = self.timing.once;
                if keep {
                    timing.range = self.timing.range;
                }
                self.timing = timing;
                self.position(i);
                self.painted = None;
                self.refresh_rail = true;
                self.notice.clear();
                self.fields = None;
            }
            Err(e) => self.notice = e,
        }
    }
    #[cfg(test)]
    pub(super) fn edit_delay(&mut self, delay: &str, cx: &mut Context<Editor>) {
        let fields = self.fields.as_ref().unwrap();
        fields[0].update(cx, |f, cx| f.set(delay.into(), cx));
        let values = fields.each_ref().map(|f| f.read(cx).content.to_string());
        self.change(Change::Apply(values));
        assert!(self.draft.dirty());
    }
    fn elapsed(&self, now: Instant) -> u64 {
        self.offset
            + self.started.map_or(0, |since| {
                now.saturating_duration_since(since)
                    .mul_f64(RATES[self.rate].1)
                    .as_millis() as u64
            })
    }
    pub(super) fn index(&self, now: Instant) -> usize {
        self.timing.sample(self.elapsed(now)).0
    }
    pub(super) fn pause(&mut self, now: Instant) {
        self.cancel_offset();
        self.dragging = false;
        if self.started.is_some() {
            self.reset_selection(self.index(now));
        }
        self.offset = self.elapsed(now);
        self.started = None;
    }
    pub(super) fn toggle(&mut self, now: Instant) {
        if self.started.is_some() {
            self.pause(now);
        } else {
            if self.timing.sample(self.offset).1 {
                self.offset = 0;
            }
            self.reset_selection(self.index(now));
            self.cancel_offset();
            self.overlay.moving = false;
            self.started = Some(now);
        }
    }
    pub(super) fn step(&mut self, delta: isize, now: Instant) {
        let (a, b) = self.timing.limits();
        let i = (self.index(now) as isize - a as isize + delta).rem_euclid((b - a + 1) as isize);
        self.seek(a + i as usize);
    }
}
impl Editor {
    pub(super) fn open_movie(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        self.stop_audition();
        self.cancel_drag(cx);
        let entry = &self.ws.entries[index];
        let pkg = &self.ws.project.packages[entry.package];
        let path = pkg.resource_file(&pkg.info.resources[entry.resource]);
        let resource = &pkg.info.resources[entry.resource];
        let readonly = (self.ws.project.branch.is_some()
            && (!resource.branch_owned || resource.file_override.is_none()))
        .then_some("主干资源 · 当前分支只读");
        match self
            .ws
            .project
            .read_movieclip(&pkg.info.dir, &entry.id)
            .map_err(|e| e.to_string())
            .and_then(|file| Draft::new(file, readonly))
        {
            Ok(draft) => {
                self.movie = Some(Player {
                    label: entry.path.clone(),
                    timing: transport::Timing::read(&draft.clip),
                    focus: cx.focus_handle(),
                    bounds: Default::default(),
                    dragging: false,
                    offset: 0,
                    selected: BTreeSet::from([0]),
                    anchor: 0,
                    rate: 1,
                    delay_input: None,
                    layout: None,
                    trim: None,
                    started: None,
                    painted: None,
                    error: None,
                    draft,
                    page: MoviePage::Frame,
                    busy: false,
                    overlay: Default::default(),
                    sheet: None,
                    settings: None,
                    refresh_rail: true,
                    path,
                    notice: String::new(),
                    fields: None,
                    confirm: None,
                })
            }
            Err(e) => self.status = format!("{}: {e}", entry.name),
        }
        cx.notify();
    }
    pub(super) fn movie_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let p = self.movie.as_mut().unwrap();
        let now = Instant::now();
        p.pause(now);
        p.notice.clear();
        let values = p.draft.values(p.index(now));
        let fields = std::array::from_fn(|i| {
            cx.new(|cx| {
                let mut input = TextInput::new(LABELS[i], cx);
                input.set(values[i].clone(), cx);
                input
            })
        });
        window.focus(&fields[0].focus_handle(cx));
        p.fields = Some(fields);
        cx.notify();
    }
    pub(super) fn save_movie(&mut self, cx: &mut Context<Self>) {
        let p = self.movie.as_mut().unwrap();
        p.pause(Instant::now());
        match p.draft.save(&self.ws.project) {
            Ok(()) => {
                self.preview.renderer.invalidate_movieclip(&p.path);
                self.preview.key = None;
                p.notice = "动画已保存".into();
            }
            Err(e) => p.notice = e,
        }
        cx.notify();
    }
    pub(super) fn close_movie(&mut self, cx: &mut Context<Self>) {
        let p = self.movie.as_mut().unwrap();
        if p.draft.dirty() {
            p.pause(Instant::now());
            p.confirm = Some(Confirm::Discard);
        } else {
            self.movie = None;
        }
        cx.notify();
    }
    pub(super) fn movie_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if self.movie.as_ref().is_some_and(|p| p.sheet.is_some()) {
            return self.sheet_view(window, cx);
        }
        let p = self.movie.as_mut().unwrap();
        if p.rail_enabled() && !p.focus.is_focused(window) {
            window.focus(&p.focus);
        }
        let index = p.advance(Instant::now());
        if p.painted != Some(index) {
            if let Some(old) = self.motion_image.take() {
                cx.drop_image(old, Some(window));
            }
            p.error = None;
            match p.preview_pixels(index) {
                Ok(img) => self.motion_image = Some(render_image(img)),
                Err(e) => {
                    p.error = Some(e);
                    p.started = None;
                }
            }
            p.painted = Some(index);
        }
        let playing = p.started.is_some();
        if playing {
            window.request_animation_frame();
        }
        let mut bar = workbench::toolbar()
            .relative()
            .child(official::surface("menu", false))
            .child(workbench::brand("序列帧"))
            .child(workbench::rule())
            .child(div().flex_1().min_w_0().truncate().child(p.label.clone()));
        if p.draft.dirty() {
            bar = bar.child(div().text_color(rgb(0xffc58c)).child("未保存"));
        }
        let mut transport = div()
            .flex_none()
            .flex()
            .items_center()
            .gap_1()
            .h(px(42.))
            .px_3()
            .bg(rgb(workbench::PANEL))
            .relative()
            .child(official::surface("menu", false))
            .border_t_1()
            .border_color(rgb(workbench::LINE))
            .child(
                div()
                    .w(px(112.))
                    .text_color(rgb(workbench::ACCENT))
                    .child(format!(
                        "第 {} / {} 帧",
                        index + 1,
                        p.draft.clip.frame_count()
                    )),
            );
        let title = if p.settings.is_some() {
            "资源设置"
        } else if p.trim.is_some() {
            "裁透明边"
        } else if p.layout.is_some() {
            "对齐与画布"
        } else if p.fields.is_some() {
            "编辑帧"
        } else if p.delay_input.is_some() {
            "批量延迟"
        } else if p.confirm.is_some() {
            "确认操作"
        } else {
            "动画检查器"
        };
        let mut tools = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .p_3()
            .text_size(px(13.));
        if p.busy {
            if p.notice.is_empty() {
                tools = tools.child("正在选择并校验图片…");
            }
        } else if p.settings.is_some() {
            tools = p.settings_tools(tools, cx);
            bar = bar.child("资源设置单独保存 · 不写入帧草稿");
        } else if p.trim.is_some() {
            tools = p.trim_tools(tools, cx);
            bar = bar.child("按 Alpha ≥ 阈值计算边界 · 整段使用统一画布");
        } else if p.layout.is_some() {
            tools = p.layout_tools(tools, cx);
            bar = bar.child("对齐跳过空帧 · 适配画布作用于整段动画");
        } else if let Some(input) = &p.delay_input {
            tools = tools
                .child(format!(
                    "已选 {} 帧 · 附加延迟（帧，0–32767）",
                    p.selected_count()
                ))
                .child(div().w(px(100.)).child(input.clone()))
                .child(button("应用延迟").bg(rgb(0x226452)).on_click(cx.listener(
                    |this, _, _, cx| {
                        let p = this.movie.as_mut().unwrap();
                        let value = p
                            .delay_input
                            .as_ref()
                            .unwrap()
                            .read(cx)
                            .content
                            .trim()
                            .parse::<i32>();
                        match value {
                            Ok(v) => p.change(Change::Delay(p.selected.clone(), v)),
                            Err(_) => p.notice = "附加延迟须为 0 到 32767 的整数".into(),
                        }
                        cx.notify();
                    },
                )))
                .child(button("取消").on_click(cx.listener(|this, _, _, cx| {
                    let p = this.movie.as_mut().unwrap();
                    p.delay_input = None;
                    p.notice.clear();
                    cx.notify();
                })));
        } else if let Some(confirm) = p.confirm {
            let (prompt, ok) = match confirm {
                Confirm::Discard => ("放弃全部未保存的修改？", "放弃并返回"),
                Confirm::Remove => ("从草稿中移除当前帧？", "确认移除"),
            };
            tools = tools
                .child(prompt)
                .child(button("继续编辑").on_click(cx.listener(|this, _, _, cx| {
                    this.movie.as_mut().unwrap().confirm = None;
                    cx.notify();
                })))
                .child(button(ok).bg(rgb(0x803a39)).on_click(cx.listener(
                    move |this, _, _, cx| {
                        match confirm {
                            Confirm::Discard => this.movie = None,
                            Confirm::Remove => this.movie.as_mut().unwrap().change(Change::Remove),
                        }
                        cx.notify();
                    },
                )));
        } else if let Some(fields) = &p.fields {
            for (label, input) in LABELS.iter().zip(fields) {
                tools = tools.child(
                    div()
                        .w(px(136.))
                        .text_xs()
                        .child(*label)
                        .child(input.clone()),
                );
            }
            tools = tools
                .child(
                    primary("应用到预览").on_click(cx.listener(|this, _, _, cx| {
                        let p = this.movie.as_mut().unwrap();
                        let values = p
                            .fields
                            .as_ref()
                            .unwrap()
                            .each_ref()
                            .map(|f| f.read(cx).content.to_string());
                        p.change(Change::Apply(values));
                        cx.notify();
                    })),
                )
                .child(button("取消输入").on_click(cx.listener(|this, _, _, cx| {
                    let p = this.movie.as_mut().unwrap();
                    p.fields = None;
                    p.notice.clear();
                    cx.notify();
                })));
            bar = bar.child("时间单位：帧 · 纹理从 0 开始，-1 为空帧");
        } else {
            if p.draft.clip.frame_count() > 1 {
                transport = transport.child(button(RATES[p.rate].0).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.movie.as_mut().unwrap().cycle_rate(Instant::now());
                        cx.notify();
                    },
                )));
                for (label, step) in [
                    ("上一帧", -1),
                    (if playing { "暂停" } else { "播放" }, 0),
                    ("下一帧", 1),
                ] {
                    transport =
                        transport.child(official::transport(self.skin.as_deref(), label).on_click(
                            cx.listener(move |this, _, _, cx| {
                                if let Some(p) = &mut this.movie {
                                    let now = Instant::now();
                                    if step == 0 {
                                        p.toggle(now);
                                    } else {
                                        p.step(step, now);
                                    }
                                    cx.notify();
                                }
                            }),
                        ));
                }
            }
            transport = transport.child(p.controls(index, cx));
            if p.draft.readonly.is_none() {
                for (label, change) in [("撤销", Change::Undo), ("重做", Change::Redo)] {
                    bar = bar.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                        this.movie.as_mut().unwrap().change(change.clone());
                        cx.notify();
                    })));
                }
                if p.draft.dirty() {
                    bar = bar.child(
                        primary("保存动画")
                            .on_click(cx.listener(|this, _, _, cx| this.save_movie(cx))),
                    );
                }
            }
            bar = bar.child(
                button("返回编辑").on_click(cx.listener(|this, _, _, cx| this.close_movie(cx))),
            );
            let state = p.draft.clip.state();
            if let Some(reason) = p.draft.readonly {
                tools = tools.child(div().w_full().child(reason));
            }
            if p.page != MoviePage::Assets {
                let meta = p.draft.clip.state();
                let current = &meta.frames[index];
                if let Some(s) = &self.skin {
                    tools = tools.child(s.movie_values(
                        meta.fps.to_string(),
                        meta.repeat_delay.to_string(),
                        current.delay.to_string(),
                    ));
                }
                for (key, value) in [
                    ("画布", format!("{} × {}", meta.width, meta.height)),
                    ("帧率", format!("{} fps", meta.fps)),
                    ("偏移", format!("{}, {}", current.x, current.y)),
                    ("附加延迟", format!("{} 帧", current.delay)),
                    (
                        "纹理编号",
                        if current.texture < 0 {
                            "空帧".into()
                        } else {
                            current.texture.to_string()
                        },
                    ),
                    ("帧尺寸", format!("{} × {}", current.width, current.height)),
                ] {
                    if self.skin.is_some() && matches!(key, "帧率" | "附加延迟") {
                        continue;
                    }
                    tools = tools.child(
                        div()
                            .w(px(136.))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().text_color(rgb(workbench::MUTED)).child(key))
                            .child(value),
                    );
                }
            }
            if p.page == MoviePage::Canvas {
                tools = tools.child(workbench::section("画布与预览"));
                tools = p.overlay_tools(tools, cx);
                if p.draft.readonly.is_none() {
                    tools = tools.child(button("对齐与画布").on_click(cx.listener(
                        |this, _, _, cx| {
                            if let Some(p) = &mut this.movie {
                                p.layout_fields(cx);
                            }
                        },
                    )));
                    tools =
                        tools.child(button("裁透明边").on_click(cx.listener(|this, _, _, cx| {
                            if let Some(p) = &mut this.movie {
                                p.trim_fields(cx);
                            }
                        })));
                }
            } else if p.page == MoviePage::Frame && p.draft.readonly.is_none() {
                tools = tools.child(workbench::section("当前帧")).child(
                    button("编辑帧")
                        .on_click(cx.listener(|this, _, w, cx| this.movie_fields(w, cx))),
                );
                if !playing && p.selected_count() > 1 {
                    tools = tools
                        .child(format!("已选 {} 帧", p.selected_count()))
                        .child(
                            button("批量延迟").on_click(cx.listener(|this, _, window, cx| {
                                let p = this.movie.as_mut().unwrap();
                                let value = p.draft.clip.state().frames[p.index(Instant::now())]
                                    .delay
                                    .to_string();
                                let input = cx.new(|cx| {
                                    let mut field = TextInput::new("附加延迟", cx);
                                    field.set(value, cx);
                                    field
                                });
                                window.focus(&input.focus_handle(cx));
                                p.delay_input = Some(input);
                                p.notice.clear();
                                cx.notify();
                            })),
                        );
                }
                for (label, change) in [
                    if p.selected.len() > 1 {
                        ("复制选中帧", Change::DuplicateGroup(p.selected.clone()))
                    } else {
                        ("复制帧", Change::Duplicate)
                    },
                    ("前移", Change::Move(-1)),
                    ("后移", Change::Move(1)),
                    (
                        if state.swing {
                            "往返：开"
                        } else {
                            "往返：关"
                        },
                        Change::Swing,
                    ),
                ] {
                    tools =
                        tools.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                            this.movie.as_mut().unwrap().change(change.clone());
                            cx.notify();
                        })));
                }
                if state.frames.len() > 1 {
                    tools = tools.child(button("移除帧").text_color(rgb(0xffafac)).on_click(
                        cx.listener(|this, _, _, cx| {
                            let p = this.movie.as_mut().unwrap();
                            p.pause(Instant::now());
                            p.confirm = Some(Confirm::Remove);
                            cx.notify();
                        }),
                    ));
                }
                tools = tools.child(
                    button("替换图片")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_images(true, cx))),
                );
            } else if p.page == MoviePage::Assets {
                if p.draft.readonly.is_none() {
                    tools =
                        tools
                            .child(workbench::section("资源设置与导入"))
                            .child(button("资源设置").on_click(
                                cx.listener(|this, _, w, cx| this.movie_settings(w, cx)),
                            ));
                    tools = tools.child(
                        button("导入序列")
                            .on_click(cx.listener(|this, _, _, cx| this.pick_images(false, cx))),
                    );
                    tools = tools.child(
                        button("导入精灵图")
                            .on_click(cx.listener(|this, _, _, cx| this.pick_sheet(cx))),
                    );
                }
                tools = tools.child(
                    button("导出 PNG 序列")
                        .on_click(cx.listener(|this, _, _, cx| this.export_movie(cx))),
                );
            }
        }
        let mut tabs = docks::strip();
        if p.rail_enabled() {
            for (page, label) in [
                (MoviePage::Frame, "帧"),
                (MoviePage::Canvas, "画布"),
                (MoviePage::Assets, "素材"),
            ] {
                tabs = tabs.child(docks::tab(label, p.page == page).on_click(cx.listener(
                    move |this, _, _, cx| {
                        if let Some(p) = this.movie.as_mut().filter(|p| p.rail_enabled()) {
                            p.page = page;
                            cx.notify();
                        }
                    },
                )));
            }
        }
        if !p.notice.is_empty() {
            tools = tools.child(div().text_color(rgb(0xffbf82)).child(p.notice.clone()));
        }
        let mut pane = div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .p_4();
        if let Some(image) = &self.motion_image {
            pane = pane.child(p.offset_layer(image.clone(), cx));
        } else if let Some(error) = &p.error {
            pane = pane.child(error.clone());
        }
        div()
            .track_focus(&p.focus)
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, window, cx| {
                if let Some(p) = &mut this.movie {
                    let k = &e.keystroke;
                    if p.focus.is_focused(window)
                        && k.modifiers == gpui::Modifiers::default()
                        && !(e.is_held && k.key == "space")
                        && p.shortcut(&k.key)
                    {
                        cx.stop_propagation();
                        cx.notify();
                    }
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(workbench::STAGE))
            .text_color(rgb(workbench::INK))
            .text_size(px(13.))
            .child(bar)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(pane.min_w_0().overflow_hidden())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .w(px(320.))
                            .bg(rgb(workbench::PANEL))
                            .relative()
                            .child(official::surface("inspector", false))
                            .border_l_1()
                            .border_color(rgb(workbench::BASE))
                            .child(if p.rail_enabled() {
                                tabs
                            } else {
                                heading(title.into())
                            })
                            .child(
                                div()
                                    .id(title)
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .child(tools),
                            ),
                    ),
            )
            .child(transport)
            .child(self.movie_rail.view(p, index, window, cx))
    }
}

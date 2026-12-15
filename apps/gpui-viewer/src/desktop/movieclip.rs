mod draft;
mod export;
mod import;
mod rail;
mod sheet;
use super::*;
use draft::{Change, Draft, LABELS};
pub(super) use rail::Rail;
use std::time::Instant;

#[derive(Copy, Clone)]
enum Confirm {
    Remove,
    Discard,
}

pub(super) struct Player {
    draft: Draft,
    busy: bool,
    sheet: Option<sheet::Sheet>,
    refresh_rail: bool,
    path: std::path::PathBuf,
    fields: Option<[Entity<TextInput>; 11]>,
    confirm: Option<Confirm>,
    notice: String,
    label: String,
    offset: u64,
    started: Option<Instant>,
    painted: Option<usize>,
    error: Option<String>,
}
impl Player {
    fn change(&mut self, change: Change) {
        let now = Instant::now();
        self.pause(now);
        self.confirm = None;
        match self.draft.change(self.index(now), change) {
            Ok(i) => {
                self.offset = self.draft.clip.frame_start_ms(i);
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
                now.saturating_duration_since(since).as_millis() as u64
            })
    }
    pub(super) fn index(&self, now: Instant) -> usize {
        self.draft.clip.sample(self.elapsed(now)).0
    }
    pub(super) fn pause(&mut self, now: Instant) {
        self.offset = self.elapsed(now);
        self.started = None;
    }
    pub(super) fn toggle(&mut self, now: Instant) {
        if self.started.is_some() {
            self.pause(now);
        } else {
            self.started = Some(now);
        }
    }
    pub(super) fn step(&mut self, delta: isize, now: Instant) {
        let i =
            (self.index(now) as isize + delta).rem_euclid(self.draft.clip.frame_count() as isize);
        self.started = None;
        self.offset = self.draft.clip.frame_start_ms(i as usize);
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
                    offset: 0,
                    started: None,
                    painted: None,
                    error: None,
                    draft,
                    busy: false,
                    sheet: None,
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
        let index = p.index(Instant::now());
        if p.painted != Some(index) {
            if let Some(old) = self.motion_image.take() {
                cx.drop_image(old, Some(window));
            }
            p.error = None;
            match p.draft.clip.pixels(index) {
                Ok(img) => self.motion_image = Some(render_image((*img).clone())),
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
        let mut bar = div()
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .py_2()
            .bg(rgb(0x182435))
            .child(div().flex_1().min_w_0().truncate().child(p.label.clone()))
            .child(format!(
                "第 {} / {} 帧",
                index + 1,
                p.draft.clip.frame_count()
            ));
        if p.draft.dirty() {
            bar = bar.child(div().text_color(rgb(0xffbf82)).child("未保存"));
        }
        let mut tools = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .px_4()
            .py_2()
            .bg(rgb(0x141c27));
        if p.busy {
            if p.notice.is_empty() {
                tools = tools.child("正在选择并校验图片…");
            }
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
                        .w(px(86.))
                        .text_xs()
                        .child(*label)
                        .child(input.clone()),
                );
            }
            tools = tools
                .child(button("应用到预览").bg(rgb(0x226452)).on_click(cx.listener(
                    |this, _, _, cx| {
                        let p = this.movie.as_mut().unwrap();
                        let values = p
                            .fields
                            .as_ref()
                            .unwrap()
                            .each_ref()
                            .map(|f| f.read(cx).content.to_string());
                        p.change(Change::Apply(values));
                        cx.notify();
                    },
                )))
                .child(button("取消输入").on_click(cx.listener(|this, _, _, cx| {
                    let p = this.movie.as_mut().unwrap();
                    p.fields = None;
                    p.notice.clear();
                    cx.notify();
                })));
            bar = bar.child("时间单位：帧 · 纹理从 0 开始，-1 为空帧");
        } else {
            if p.draft.clip.frame_count() > 1 {
                for (label, step) in [
                    ("上一帧", -1),
                    (if playing { "暂停" } else { "播放" }, 0),
                    ("下一帧", 1),
                ] {
                    bar = bar.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = &mut this.movie {
                            let now = Instant::now();
                            if step == 0 {
                                p.toggle(now);
                            } else {
                                p.step(step, now);
                            }
                            cx.notify();
                        }
                    })));
                }
            }
            bar = bar.child(
                button("返回编辑").on_click(cx.listener(|this, _, _, cx| this.close_movie(cx))),
            );
            tools = tools.child(
                button("导出 PNG 序列")
                    .on_click(cx.listener(|this, _, _, cx| this.export_movie(cx))),
            );
            let state = p.draft.clip.state();
            let f = &state.frames[index];
            if let Some(reason) = p.draft.readonly {
                tools = tools.child(reason);
            } else {
                tools = tools.child(
                    button("编辑帧")
                        .on_click(cx.listener(|this, _, w, cx| this.movie_fields(w, cx))),
                );
                for (label, replace) in [("导入序列", false), ("替换图片", true)] {
                    tools = tools.child(button(label).on_click(
                        cx.listener(move |this, _, _, cx| this.pick_images(replace, cx)),
                    ));
                }
                tools = tools.child(
                    button("导入精灵图")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_sheet(cx))),
                );
                for (label, change) in [
                    ("复制帧", Change::Duplicate),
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
                    ("撤销", Change::Undo),
                    ("重做", Change::Redo),
                ] {
                    tools =
                        tools.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                            this.movie.as_mut().unwrap().change(change.clone());
                            cx.notify();
                        })));
                }
                if state.frames.len() > 1 {
                    tools =
                        tools.child(button("移除帧").on_click(cx.listener(|this, _, _, cx| {
                            let p = this.movie.as_mut().unwrap();
                            p.pause(Instant::now());
                            p.confirm = Some(Confirm::Remove);
                            cx.notify();
                        })));
                }
                if p.draft.dirty() {
                    tools = tools.child(
                        button("保存动画")
                            .bg(rgb(0x226452))
                            .on_click(cx.listener(|this, _, _, cx| this.save_movie(cx))),
                    );
                }
            }
            tools = tools.child(div().text_color(rgb(0xacbfd4)).child(format!(
                "{} fps · {} × {} · 延迟 {} · 纹理 {}",
                state.fps, state.width, state.height, f.delay, f.texture
            )));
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
            pane = pane.child(
                gpui::img(image.clone())
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain),
            );
        } else if let Some(error) = &p.error {
            pane = pane.child(error.clone());
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x10151d))
            .text_color(rgb(0xd7e1ed))
            .text_sm()
            .child(bar)
            .child(tools)
            .child(pane)
            .child(self.movie_rail.view(p, index, window, cx))
    }
}

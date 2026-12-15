use super::*;

#[derive(Default)]
pub(in crate::desktop) struct Rail {
    start: usize,
    cells: Vec<Option<Arc<RenderImage>>>,
}
#[derive(Clone)]
struct FrameDrag {
    source: usize,
    count: usize,
}
impl Render for FrameDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .bg(rgb(0x234c70))
            .text_color(rgb(0xeff4ff))
            .px_3()
            .py_1()
            .child(format!("移动 {} 帧", self.count))
    }
}
impl Player {
    pub(super) fn rail_enabled(&self) -> bool {
        !self.busy
            && self.confirm.is_none()
            && self.fields.is_none()
            && self.delay_input.is_none()
            && self.layout.is_none()
            && self.trim.is_none()
            && self.settings.is_none()
            && self.sheet.is_none()
    }
    pub(in crate::desktop) fn seek(&mut self, i: usize) {
        self.select_frame(i, false, false);
    }
    pub(in crate::desktop) fn select_frame(&mut self, i: usize, ctrl: bool, shift: bool) {
        if !self.rail_enabled() || i >= self.draft.clip.frame_count() {
            return;
        }
        self.cancel_offset();
        let current = self.index(Instant::now());
        if self.started.is_some() {
            self.reset_selection(current);
        }
        self.started = None;
        let mut focus = i;
        if shift {
            if !ctrl {
                self.selected.clear();
            }
            self.selected
                .extend(self.anchor.min(i)..=self.anchor.max(i));
        } else if ctrl {
            if self.selected.contains(&i) && self.selected.len() > 1 {
                self.selected.remove(&i);
                focus = if self.selected.contains(&current) {
                    current
                } else {
                    *self.selected.first().unwrap()
                };
            } else {
                self.selected.insert(i);
            }
            self.anchor = focus;
        } else {
            self.reset_selection(i);
        }
        self.position(focus);
    }
    pub(in crate::desktop) fn drop_frames(&mut self, source: usize, target: usize) {
        if !self.rail_enabled()
            || self.started.is_some()
            || self.draft.readonly.is_some()
            || source >= self.draft.clip.frame_count()
            || target >= self.draft.clip.frame_count()
        {
            return;
        }
        if !self.selected.contains(&source) {
            self.seek(source);
        }
        if self.selected.contains(&target) {
            return;
        }
        self.position(source);
        self.change(Change::Reorder(self.selected.clone(), target));
    }
}
impl Rail {
    pub(in crate::desktop) fn clear(&mut self, window: &mut Window, cx: &mut Context<Editor>) {
        for img in self.cells.drain(..).flatten() {
            cx.drop_image(img, Some(window));
        }
    }
    pub(super) fn view(
        &mut self,
        p: &mut Player,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Div {
        let count = p.draft.clip.frame_count();
        let width = f32::from(window.viewport_size().width);
        let page = (((width - 210.) / 86.) as usize).clamp(1, 12);
        let start = index / page * page;
        let end = count.min(start + page);
        if p.refresh_rail || self.start != start || self.cells.len() != end - start {
            self.clear(window, cx);
            p.refresh_rail = false;
            self.start = start;
            for i in start..end {
                let cell = p.draft.clip.pixels(i).ok().map(|img| {
                    let k = (64.0 / img.width() as f64)
                        .min(48.0 / img.height() as f64)
                        .min(1.);
                    let thumb = image::imageops::resize(
                        img.as_ref(),
                        ((img.width() as f64 * k).round() as u32).max(1),
                        ((img.height() as f64 * k).round() as u32).max(1),
                        image::imageops::FilterType::Nearest,
                    );
                    render_image(thumb)
                });
                self.cells.push(cell);
            }
        }
        let enabled = p.rail_enabled();
        let movable = enabled && p.started.is_none() && p.draft.readonly.is_none();
        let mut row = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .gap_2()
            .p_2()
            .bg(rgb(workbench::PANEL));
        let jump = |label: &'static str, i: usize| {
            button(label).on_click(cx.listener(move |this, _, window, cx| {
                if let Some(p) = &mut this.movie {
                    let m = window.modifiers();
                    p.select_frame(i, m.control, m.shift);
                    cx.notify();
                }
            }))
        };
        if start > 0 && enabled {
            row = row.child(jump("上一组", start - 1));
        }
        for (offset, img) in self.cells.iter().enumerate() {
            let i = start + offset;
            let frame = &p.draft.clip.state().frames[i];
            let selected = p.started.is_none() && p.selected.contains(&i);
            let mut cell = div()
                .id(("movie-frame", i))
                .w(px(76.))
                .flex_none()
                .flex()
                .flex_col()
                .items_center()
                .p_1()
                .rounded_md()
                .border_1()
                .border_color(rgb(if i == index {
                    workbench::ACCENT
                } else if selected {
                    0x9894cf
                } else {
                    workbench::LINE
                }))
                .relative()
                .child(official::surface("tab", i == index || selected))
                .bg(rgb(if i == index || selected {
                    workbench::SELECTED
                } else {
                    workbench::RAISED
                }));
            let mut tile = div()
                .w(px(64.))
                .bg(rgb(workbench::STAGE))
                .rounded_sm()
                .h(px(48.))
                .flex()
                .items_center()
                .justify_center();
            if let Some(img) = img {
                tile = tile.child(
                    gpui::img(img.clone())
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain),
                );
            } else {
                tile = tile.child("读取失败");
            }
            let label = if frame.texture < 0 {
                format!("{} · 空帧", i + 1)
            } else {
                format!(
                    "{} · {} ms",
                    i + 1,
                    p.draft.clip.sample(p.draft.clip.frame_start_ms(i)).1
                )
            };
            cell = cell.child(tile).child(div().text_xs().child(label));
            if enabled {
                cell = cell
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x424450)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(p) = &mut this.movie {
                            let m = window.modifiers();
                            p.select_frame(i, m.control, m.shift);
                            cx.notify();
                        }
                    }));
            }
            if movable {
                let drag = FrameDrag {
                    source: i,
                    count: if selected { p.selected.len() } else { 1 },
                };
                cell = cell
                    .on_drag(drag, |d, _, _, cx| cx.new(|_| d.clone()))
                    .drag_over::<FrameDrag>(|style, _, _, _| {
                        style.bg(rgb(0x365573)).border_color(rgb(0xffbf82))
                    })
                    .on_drop(cx.listener(move |this, drag: &FrameDrag, _, cx| {
                        if let Some(p) = &mut this.movie {
                            p.drop_frames(drag.source, i);
                            cx.notify();
                        }
                    }));
            }
            row = row.child(cell);
        }
        if end < count && enabled {
            row = row.child(jump("下一组", end));
        }
        row
    }
}

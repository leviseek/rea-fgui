use super::*;

#[derive(Default)]
pub(in crate::desktop) struct Rail {
    start: usize,
    cells: Vec<Option<Arc<RenderImage>>>,
}
impl Player {
    pub(in crate::desktop) fn seek(&mut self, i: usize) {
        if self.busy
            || self.confirm.is_some()
            || self.fields.is_some()
            || i >= self.draft.clip.frame_count()
        {
            return;
        }
        self.started = None;
        self.offset = self.draft.clip.frame_start_ms(i);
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
        let enabled = !p.busy && p.fields.is_none() && p.confirm.is_none();
        let mut row = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .gap_2()
            .p_2()
            .bg(rgb(0x141c27));
        let jump = |label: &'static str, i: usize| {
            button(label).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(p) = &mut this.movie {
                    p.seek(i);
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
                .border_color(rgb(if i == index { 0x72dbc2 } else { 0x344358 }))
                .bg(rgb(if i == index { 0x224766 } else { 0x202b3a }));
            let mut tile = div()
                .w(px(64.))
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
                    .hover(|s| s.bg(rgb(0x304660)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = &mut this.movie {
                            p.seek(i);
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

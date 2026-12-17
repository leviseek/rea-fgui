//! Shared preset picker for the image editor, batch list, and per-image adjustments.
mod manage;
pub(super) mod visual;
use super::*;
use crate::workspace::{NineLibrary, NinePreset};
pub(in crate::desktop) struct Panel {
    library: NineLibrary,
    name: Entity<TextInput>,
    source: Option<([i32; 4], Option<[i32; 2]>)>,
    relative: bool,
    message: String,
    review: Option<manage::Review>,
    busy: bool,
}
fn description(p: NinePreset) -> String {
    let px = nine::describe(p.insets);
    match p.reference {
        Some([w, h]) => format!("比例 · {px} px @ {w} × {h}"),
        None => format!("固定 · {px} px"),
    }
}
impl Editor {
    fn preset_source(&self, cx: &App) -> Option<([i32; 4], Option<[i32; 2]>)> {
        if let Some(b) = self.batch_grids.as_ref().filter(|_| !self.adjusting_grid()) {
            return b.preset_source(cx);
        }
        let size = self.pickers.image.as_ref()?.1;
        let [x, y, r, b] = valid_edges(self.value.read(cx).content.trim(), size)?;
        Some(([x, y, size[0] - r, size[1] - b], Some(size)))
    }
    pub(super) fn preset_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("预设库")
            .debug_selector(|| "nine-library".into())
            .on_click(cx.listener(|s, _, w, cx| {
                let library = match NineLibrary::load(&s.ws) {
                    Ok(v) => v,
                    Err(e) => {
                        if s.adjusting_grid() || s.batch_grids.is_none() {
                            s.status = e;
                        } else if let Some(b) = &mut s.batch_grids {
                            b.error = e;
                        }
                        cx.notify();
                        return;
                    }
                };
                let source = s.preset_source(cx);
                let name = cx.new(|cx| TextInput::new("输入预设名", cx));
                w.focus(&name.focus_handle(cx));
                s.pickers.presets = Some(Panel {
                    library,
                    name,
                    source,
                    relative: false,
                    message: String::new(),
                    review: None,
                    busy: false,
                });
                cx.notify();
            }))
    }
    fn exit_presets(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.pickers.presets = None;
        if self.grid_open() {
            w.focus(&self.value.focus_handle(cx));
        } else {
            w.focus(&self.canvas_focus);
        }
        cx.notify();
    }
    fn save_nine_preset(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.pickers.presets.as_mut() else {
            return;
        };
        let Some((insets, base)) = panel.source else {
            return;
        };
        let name = panel.name.read(cx).content.to_string();
        let preset = NinePreset {
            insets,
            reference: if panel.relative { base } else { None },
        };
        panel.message = match panel.library.save(&self.ws, &name, preset) {
            Ok(()) => format!("已保存「{name}」"),
            Err(e) => e,
        };
        cx.notify();
    }
    fn choose_nine_preset(&mut self, name: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(pr) = self
            .pickers
            .presets
            .as_ref()
            .and_then(|p| p.library.0.get(name))
            .copied()
        else {
            return;
        };
        if self.adjusting_grid() || self.batch_grids.is_none() {
            let Some((_, size)) = self.pickers.image.as_ref() else {
                return;
            };
            match pr.grid(*size) {
                Ok(g) => {
                    self.pickers.assist.symmetry = [false; 2];
                    self.value.update(cx, |v, cx| v.set(nine::describe(g), cx));
                    self.status = format!("已载入「{name}」，请检查切线");
                }
                Err(e) => {
                    self.pickers.presets.as_mut().unwrap().message = e.into();
                    cx.notify();
                    return;
                }
            }
        } else if let Some(batch) = &mut self.batch_grids {
            batch.use_preset(name.to_owned(), pr, cx);
        }
        self.exit_presets(w, cx);
    }
    pub(in crate::desktop) fn nine_presets_view(&self, cx: &mut Context<Self>) -> Div {
        let panel = self.pickers.presets.as_ref().unwrap();
        if panel.review.is_some() {
            return panel.review_view(self, cx);
        }
        let batch = self.batch_grids.is_some() && !self.adjusting_grid();
        let mut header = div().flex().items_center().gap_2().flex_wrap();
        if let Some((pad, reference)) = panel.source {
            header = header.child(div().w(px(205.)).child(panel.name.clone()));
            for (label, relative) in [("固定像素", false), ("比例边距", true)] {
                if relative && reference.is_none() {
                    continue;
                }
                header = header.child(
                    button(label)
                        .debug_selector(move || format!("nine-mode-{relative}"))
                        .when(relative == panel.relative, |s| s.bg(rgb(0x37668c)))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some(p) = &mut s.pickers.presets {
                                p.relative = relative;
                                p.message.clear();
                                cx.notify();
                            }
                        })),
                );
            }
            header = header
                .child(
                    primary("保存预设")
                        .debug_selector(|| "nine-store".into())
                        .on_click(cx.listener(|s, _, _, cx| s.save_nine_preset(cx))),
                )
                .child(format!("左,上,右,下：{} px", nine::describe(pad)));
            if let Some([w, h]) = reference {
                header = header.child(format!("比例基准 {w} × {h}"));
            }
        } else {
            header =
                header.child("可直接载入已有预设。要保存新预设，请先设置有效的九宫格或统一边距。");
        }
        let mut rows = div()
            .id("nine-preset-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        if panel.library.0.is_empty() {
            rows = rows.child("当前工程还没有九宫格预设");
        }
        let sample = visual::Sample::new(self);
        let choices = sample.choices(&panel.library);
        let best = visual::recommended(&choices);
        let mut caption = div()
            .flex()
            .items_center()
            .gap_2()
            .text_color(rgb(0xbfd4e4))
            .child(div().flex_1().min_w_0().truncate().child(sample.caption()));
        if let Some(i) = best {
            let key = choices[i].name.to_owned();
            caption = caption
                .child(
                    div()
                        .max_w(px(230.))
                        .truncate()
                        .text_color(rgb(0x87e6be))
                        .child(format!("推荐：{key}")),
                )
                .child(
                    button("载入推荐")
                        .debug_selector(|| "nine-best".into())
                        .on_click(
                            cx.listener(move |s, _, w, cx| s.choose_nine_preset(&key, w, cx)),
                        ),
                );
        }
        for (i, choice) in choices.iter().enumerate() {
            let key = choice.name.to_owned();
            let winner = best == Some(i);
            let mut actions = panel.actions(i, choice.name, cx);
            if choice.grid.is_some() || batch {
                actions = actions.child(
                    button("载入")
                        .id(("nine-load", i))
                        .debug_selector(move || format!("nine-load-{i}"))
                        .on_click(
                            cx.listener(move |s, _, w, cx| s.choose_nine_preset(&key, w, cx)),
                        ),
                );
            }
            let info = div()
                .flex_1()
                .min_w(px(285.))
                .flex()
                .flex_col()
                .gap_1()
                .child(div().truncate().child(choice.name.to_owned()))
                .child(div().text_color(rgb(0xbfd4e4)).child(choice.details()))
                .child(
                    div()
                        .text_color(rgb(if winner { 0x87e6be } else { 0xe5c894 }))
                        .child(choice.reason(winner)),
                );
            rows = rows.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .p_2()
                    .gap_3()
                    .bg(rgb(if winner { 0x213b38 } else { 0x24282e }))
                    .child(sample.pair(i, choice.grid))
                    .child(info)
                    .child(actions),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x292c32))
            .text_color(rgb(0xe2e6eb))
            .text_sm()
            .capture_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    s.exit_presets(w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(div().flex_1().child("九宫格预设库   /   当前工程与分支"))
                    .child(
                        button("导入 JSON")
                            .debug_selector(|| "nine-import".into())
                            .on_click(cx.listener(|s, _, _, cx| s.nine_file(None, cx))),
                    )
                    .child(
                        button("返回")
                            .debug_selector(|| "nine-back".into())
                            .on_click(cx.listener(|s, _, w, cx| s.exit_presets(w, cx))),
                    ),
            )
            .child(header)
            .child(caption)
            .child(div().text_color(rgb(0xbfd4e4)).child(if batch {
                "推荐依据参考图和尺寸适用数。仅统计勾选、可读且未微调的图片，载入后逐图换算。"
            } else {
                "左图为切线，右图为横向两倍拉伸。箭头后是中心区 X,Y,宽,高。推荐仅供参考。"
            }))
            .child(div().text_color(rgb(0xffc788)).child(panel.message.clone()))
            .child(rows)
    }
    #[cfg(test)]
    pub(in crate::desktop) fn nine_preset_name(&self) -> Entity<TextInput> {
        self.pickers.presets.as_ref().unwrap().name.clone()
    }
}

//! A batch owns a separate buffered workspace, including changes to referenced children.
mod difference;
mod sources;
mod viewport;
use super::super::button;
use super::{library, Scan, Theme};
use crate::{
    desktop::{pointer::Target, render_image, Editor},
    input::TextInput,
    workspace::{ThemeLibrary, Workspace},
};
use gpui::{div, prelude::*, px, rgb, Context, Div, RenderImage, Window};
use std::sync::Arc;

pub(in crate::desktop) struct Batch {
    entries: Vec<usize>,
    exceptions: crate::workspace::ThemeExceptions,
    schemes: Vec<(String, Theme)>,
    plan: Option<Plan>,
    error: String,
}
struct Plan {
    name: String,
    prepared: Workspace,
    renderer: fgui_render::Renderer,
    rows: Vec<Row>,
    targets: Vec<(usize, Option<u64>)>,
    excluded: std::collections::BTreeSet<usize>,
    before: Option<Arc<RenderImage>>,
    sources: sources::Sources,
    difference: difference::Difference,
    side_by_side: bool,
    split: f32,
    viewport: viewport::Viewport,
    probe: viewport::probe::Probe,
    image_size: [f32; 2],
    selected: Option<usize>,
    image: Option<Arc<RenderImage>>,
    warning: String,
}
struct Row {
    entry: usize,
    label: String,
    tab: Option<usize>,
}

#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn skin_comparison(&self) -> (bool, bool, f32, usize, usize) {
        let plan = self.batch_skin.as_ref().unwrap().plan.as_ref().unwrap();
        (
            plan.side_by_side,
            plan.viewport.dragging(),
            plan.split,
            plan.chosen().count(),
            plan.changes(),
        )
    }
    pub(in crate::desktop) fn skin_pixel(&self, x: usize, y: usize, width: usize) -> [u8; 4] {
        let plan = self.batch_skin.as_ref().unwrap().plan.as_ref().unwrap();
        let bytes = plan.image.as_ref().unwrap().as_bytes(0).unwrap();
        let start = 4 * (width * y + x);
        bytes[start..start + 4].try_into().unwrap()
    }
}
impl Plan {
    fn build(
        ws: &Workspace,
        entries: &[usize],
        name: &str,
        exceptions: &crate::workspace::ThemeExceptions,
        rules: &Theme,
        cx: &mut Context<Editor>,
    ) -> Result<Self, String> {
        let mut prepared = ws.theme_workspace()?;
        let input = cx.new(|cx| TextInput::new("目标色", cx));
        let mut rows = Vec::new();
        let mut sources = sources::Sources::default();
        let mut targets = Vec::new();

        for &entry in entries {
            let path = &ws.entries[entry].path;
            let old = match ws.theme_target(entry) {
                Ok(d) => d,
                Err(reason) => {
                    if ws.tabs.iter().any(|d| {
                        d.entry == entry
                            && (d.dirty
                                || !d.pending.is_empty()
                                || !d.opened_groups.is_empty()
                                || d.isolation.is_some())
                    }) {
                        rows.push(Row {
                            entry,
                            label: reason,
                            tab: None,
                        });
                        continue;
                    }
                    return Err(format!("{path}：{reason}"));
                }
            };
            if let Some(doc) = old {
                prepared.active = prepared.tabs.len();
                prepared.tabs.push(doc.clone());
            } else {
                prepared.open(entry).map_err(|e| format!("{path}：{e}"))?;
            }
            let tab = prepared.active;
            let scan = Scan::new(&prepared, input.clone())?;
            let changes = scan.changes(rules);
            if changes.is_empty() {
                let label = if prepared.writable() {
                    "无可替换项"
                } else {
                    "分支只读"
                };
                rows.push(Row {
                    entry,
                    label: label.into(),
                    tab: None,
                });
                prepared.tabs.pop();
                continue;
            }
            let active = sources.capture(&prepared, &changes, rules, exceptions, name)?;
            if !active.is_empty() {
                prepared
                    .save_changes(&active)
                    .map_err(|e| format!("{path}：{e}"))?;
            }
            targets.push((tab, old.map(|d| d.revision)));
            rows.push(Row {
                entry,
                label: if active.is_empty() {
                    "属性已全排除".into()
                } else {
                    format!("{} 处", active.len())
                },
                tab: Some(tab),
            });
        }
        Ok(Self {
            name: name.into(),
            prepared,
            renderer: Default::default(),
            rows,
            targets,
            excluded: Default::default(),
            before: None,
            sources,
            difference: Default::default(),
            side_by_side: false,
            split: 0.5,
            viewport: Default::default(),
            probe: Default::default(),
            image_size: [1.; 2],
            selected: None,
            image: None,
            warning: String::new(),
        })
    }
    fn chosen(&self) -> impl Iterator<Item = (usize, Option<u64>)> + '_ {
        self.targets
            .iter()
            .copied()
            .filter(|(tab, _)| !self.excluded.contains(tab) && self.prepared.tabs[*tab].dirty)
    }
    fn changes(&self) -> usize {
        self.chosen()
            .map(|(tab, _)| {
                self.prepared.tabs[tab]
                    .undo
                    .last()
                    .map_or(0, |step| step.commands.len())
            })
            .sum()
    }
    fn release(&mut self, w: &mut Window, cx: &mut Context<Editor>) {
        self.difference.release(w, cx);
        if let Some(old) = self.before.take() {
            cx.drop_image(old, Some(w));
        }
        if let Some(old) = self.image.take() {
            cx.drop_image(old, Some(w));
        }
    }
}
impl Editor {
    pub(in crate::desktop) fn skin_targets(&self, target: &Target) -> Vec<usize> {
        let mut entries = match target {
            Target::Folder(folder) => {
                let prefix = format!("{folder}/");
                self.ws
                    .entries
                    .iter()
                    .enumerate()
                    .filter_map(|(i, e)| (e.component && e.path.starts_with(&prefix)).then_some(i))
                    .collect()
            }
            Target::Resource(i) if self.ws.entries[*i].component => {
                if let Some(split) = self
                    .ws
                    .split_library
                    .as_ref()
                    .filter(|l| l.marked.contains(i) && l.files.contains(i))
                {
                    split
                        .files
                        .iter()
                        .copied()
                        .filter(|j| split.marked.contains(j) && self.ws.entries[*j].component)
                        .collect()
                } else {
                    vec![*i]
                }
            }
            _ => vec![],
        };
        entries.sort_by(|&a, &b| self.ws.entries[a].path.cmp(&self.ws.entries[b].path));
        entries.dedup();
        entries
    }
    pub(in crate::desktop) fn begin_skin(
        &mut self,
        entries: Vec<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if entries.is_empty() || !self.ws.buffered || !self.leave(cx) {
            return;
        }
        if entries.len() > 256 {
            self.status = "一次最多扫描 256 个组件，请选择更小的目录或拆分视图多选".into();
            return;
        }
        if self.preview.stage.scan.is_some() {
            self.status = "请先结束当前组件配色".into();
            return;
        }
        let saved = match ThemeLibrary::load(&self.ws) {
            Ok(lib) => lib,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        let schemes: Vec<_> = saved
            .entries()
            .map(|(name, rules)| (name.clone(), library::decode(rules)))
            .collect();
        if schemes.is_empty() {
            self.status = "请先用 Shift+C 在方案库保存主题".into();
            return;
        }
        let exceptions = match crate::workspace::ThemeExceptions::load(&self.ws) {
            Ok(value) => value,
            Err(err) => {
                self.status = err;
                return;
            }
        };
        self.batch_skin = Some(Batch {
            entries,
            exceptions,
            schemes,
            plan: None,
            error: String::new(),
        });
        w.focus(&self.popup_focus);
        cx.notify();
    }
    fn plan_skin(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(batch) = &mut self.batch_skin else {
            return;
        };
        if let Some(mut old) = batch.plan.take() {
            old.release(w, cx);
        }
        batch.error.clear();
        let (name, theme) = &batch.schemes[index];
        match Plan::build(&self.ws, &batch.entries, name, &batch.exceptions, theme, cx) {
            Ok(plan) => {
                let first = plan.rows.iter().position(|row| row.tab.is_some());
                batch.plan = Some(plan);
                if let Some(i) = first {
                    self.preview_skin(i, w, cx);
                }
            }
            Err(err) => batch.error = err,
        }
        cx.notify();
    }
    fn choose_skin(
        &mut self,
        tab: Option<usize>,
        include: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(batch) = self.batch_skin.as_mut() else {
            return;
        };
        let Some(plan) = batch.plan.as_mut() else {
            return;
        };
        for &(i, _) in &plan.targets {
            if tab.is_none_or(|t| t == i) {
                if include {
                    plan.excluded.remove(&i);
                } else {
                    plan.excluded.insert(i);
                }
            }
        }
        if let Some(row) = plan.selected {
            self.preview_skin(row, w, cx);
        }
        cx.notify();
    }
    fn preview_skin(&mut self, row: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(plan) = self.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) else {
            return;
        };
        let Some(tab) = plan.rows[row].tab else {
            return;
        };
        plan.release(w, cx);
        if plan.selected != Some(row) {
            plan.viewport = Default::default();
            plan.probe = Default::default();
        }
        plan.sources.invalidate();
        plan.selected = Some(row);
        plan.warning.clear();
        plan.viewport.stop();
        let ws = &mut plan.prepared;
        let doc = &ws.tabs[tab];
        let e = &ws.entries[doc.entry];
        let dir = ws.project.packages[e.package].info.dir.clone();
        let id = e.id.clone();
        let pages = doc.pages.clone();
        let renderer = &mut plan.renderer;
        let before = renderer.render_pages(&self.ws.project, &dir, &id, &[], &pages);
        let after = ws.with_theme_selection(plan.excluded.iter().copied(), |project| {
            renderer.render_pages(project, &dir, &id, &[], &pages)
        });
        match (before, after) {
            (Ok(a), Ok(b)) => {
                if a.pixels.dimensions() != b.pixels.dimensions() {
                    plan.warning = "组件尺寸已变化，请重新扫描".into();
                } else {
                    let warnings = a.warnings.len() + b.warnings.len();
                    if warnings > 0 {
                        plan.warning = format!("部分预览 · {warnings} 条提示");
                    }
                    plan.image_size = [a.pixels.width() as f32, a.pixels.height() as f32];
                    plan.difference.update(&a.pixels, &b.pixels);
                    plan.before = Some(render_image(a.pixels));
                    plan.image = Some(render_image(b.pixels));
                }
            }
            (Err(e), _) | (_, Err(e)) => plan.warning = format!("预览失败：{e}"),
        }
        cx.notify();
    }
    fn finish_skin(&mut self, apply: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(batch) = &mut self.batch_skin else {
            return;
        };
        cx.notify();
        if apply {
            let Some(plan) = batch.plan.as_ref().filter(|p| p.image.is_some()) else {
                return;
            };
            let targets: Vec<_> = plan.chosen().collect();
            if targets.is_empty() || !batch.error.is_empty() {
                return;
            }
            if let Err(e) = self.ws.accept_theme(&plan.prepared, &targets) {
                batch.error = e;
                return;
            }
            self.status = format!(
                "已换肤 {} 个组件 · {} 处，全部保存后写入磁盘",
                targets.len(),
                plan.changes()
            );
            self.preview.key = None;
        }
        if let Some(mut plan) = self.batch_skin.take().and_then(|b| b.plan) {
            plan.release(w, cx);
        }
        w.focus(&self.canvas_focus);
    }
    pub(in crate::desktop) fn batch_skin_view(&self, cx: &mut Context<Self>) -> Div {
        let b = self.batch_skin.as_ref().unwrap();
        let mut schemes = div()
            .id("skin-schemes")
            .w(px(184.))
            .overflow_y_scroll()
            .child("选择主题以扫描");
        for (i, (name, _)) in b.schemes.iter().enumerate() {
            schemes = schemes.child(
                div()
                    .id(("skin-option", i))
                    .debug_selector(move || format!("skin-scheme-{i}"))
                    .cursor_pointer()
                    .px_2()
                    .py_2()
                    .truncate()
                    .bg(rgb(if b.plan.as_ref().is_some_and(|p| &p.name == name) {
                        0x335e84
                    } else {
                        0x252d36
                    }))
                    .hover(|d| d.bg(rgb(0x40618a)))
                    .child(name.clone())
                    .on_click(cx.listener(move |this, _, w, cx| this.plan_skin(i, w, cx))),
            );
        }
        let mut rows = div().id("skin-list").w(px(332.)).overflow_y_scroll();
        let mut display = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .bg(rgb(0x151b21));
        let mut foot = div().flex().gap_2().items_center().justify_end();
        if let Some(plan) = &b.plan {
            let included = plan.chosen().count();
            if !plan.targets.is_empty() {
                rows = rows.child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .py_1()
                        .child(format!(
                            "已勾选 {}/{}",
                            plan.targets.len() - plan.excluded.len(),
                            plan.targets.len()
                        ))
                        .child(
                            button("全选")
                                .debug_selector(|| "skin-all".into())
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.choose_skin(None, true, w, cx)
                                })),
                        )
                        .child(
                            button("全不选")
                                .debug_selector(|| "skin-none".into())
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.choose_skin(None, false, w, cx)
                                })),
                        ),
                );
            }
            for (i, row) in plan.rows.iter().enumerate() {
                let active = plan.selected == Some(i);
                let mut line = div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_1()
                    .bg(rgb(if active { 0x335e84 } else { 0x252d36 }));
                if let Some(tab) = row.tab {
                    let checked = !plan.excluded.contains(&tab);
                    line = line.child(
                        div()
                            .id(("skin-check", i))
                            .debug_selector(move || format!("skin-check-{i}"))
                            .cursor_pointer()
                            .w(px(28.))
                            .h(px(32.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .w(px(18.))
                                    .h(px(18.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(rgb(0x95bad8))
                                    .bg(rgb(if checked { 0x24669f } else { 0x192633 }))
                                    .child(if checked { "✓" } else { "" }),
                            )
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.choose_skin(Some(tab), !checked, w, cx)
                            })),
                    );
                }
                rows = rows.child(
                    line.child(
                        div()
                            .id(("skin-row", i))
                            .debug_selector(move || format!("skin-row-{i}"))
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .px_1()
                            .py_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .child(self.ws.entries[row.entry].path.clone()),
                            )
                            .child(
                                div()
                                    .text_color(rgb(if row.tab.is_some() {
                                        0xa1d7ff
                                    } else {
                                        0xc0c4ca
                                    }))
                                    .child(row.label.clone()),
                            )
                            .when(row.tab.is_some(), |d| {
                                d.cursor_pointer().hover(|d| d.bg(rgb(0x40618a))).on_click(
                                    cx.listener(move |this, _, w, cx| this.preview_skin(i, w, cx)),
                                )
                            }),
                    ),
                );
            }
            if let Some(i) = plan.selected {
                let entry = &plan.rows[i];
                display = display
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .child(self.ws.entries[entry.entry].path.clone()),
                            )
                            .when(entry.tab.is_some_and(|t| plan.excluded.contains(&t)), |d| {
                                d.child("未勾选")
                            })
                            .when(!plan.difference.active(), |d| {
                                d.child(
                                    button(if plan.side_by_side {
                                        "滑动对比"
                                    } else {
                                        "并排对比"
                                    })
                                    .debug_selector(|| "skin-mode".into())
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            if let Some(p) = this
                                                .batch_skin
                                                .as_mut()
                                                .and_then(|b| b.plan.as_mut())
                                            {
                                                p.side_by_side = !p.side_by_side;
                                                p.viewport.stop();
                                                cx.notify();
                                            }
                                        },
                                    )),
                                )
                            }),
                    )
                    .when(plan.image.is_some(), |d| {
                        d.child(plan.difference.controls(cx))
                            .child(plan.inspection_bar(cx))
                    })
                    .when(!plan.difference.active(), |d| {
                        d.child(
                            div()
                                .flex()
                                .justify_between()
                                .text_color(rgb(0xbcd9ed))
                                .child("换肤前")
                                .when(!plan.side_by_side, |d| d.child("拖动分隔线"))
                                .child("勾选后"),
                        )
                    })
                    .child(plan.compare(cx))
                    .when(plan.image.is_some(), |d| d.child(plan.probe_bar(cx)))
                    .child(plan.warning.clone());
            } else {
                display = display.child("当前方案没有可替换项");
            }
            foot = foot.child(format!(
                "将修改 {included} 个组件 · {} 处 · 跳过 {} 个",
                plan.changes(),
                b.entries.len() - included
            ));
            if included > 0 && plan.image.is_some() && b.error.is_empty() {
                foot = foot.child(
                    button("应用到勾选组件")
                        .debug_selector(|| "skin-apply".into())
                        .on_click(cx.listener(|this, _, w, cx| this.finish_skin(true, w, cx))),
                );
            }
        } else {
            display = display.child("选择左侧方案，点击匹配的组件逐个预览换肤效果。");
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x20262d))
            .text_color(rgb(0xe8edf4))
            .text_sm()
            .child(format!("批量换肤 · {} 个组件", b.entries.len()))
            .child("已有草稿、暂存属性、组内编辑及隔离中的组件将跳过。应用生成草稿，可按组件撤销。")
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .min_h_0()
                            .w(px(184.))
                            .child(schemes.flex_1().min_h_0())
                            .when_some(b.plan.as_ref(), |d, plan| d.child(plan.source_panel(cx))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_h_0()
                            .w(px(332.))
                            .gap_2()
                            .child(rows.flex_1().min_h_0())
                            .when_some(b.plan.as_ref().filter(|p| p.image.is_some()), |d, plan| {
                                d.child(plan.difference.region_list(cx))
                            }),
                    )
                    .child(display),
            )
            .when(!b.error.is_empty(), |d| {
                d.child(div().text_color(rgb(0xffb590)).child(b.error.clone()))
            })
            .child(
                foot.child(
                    button("取消 Esc")
                        .debug_selector(|| "skin-cancel".into())
                        .on_click(cx.listener(|this, _, w, cx| this.finish_skin(false, w, cx))),
                ),
            )
            .child(
                div()
                    .id("skin-keys")
                    .track_focus(&self.popup_focus)
                    .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
                        if this
                            .batch_skin
                            .as_mut()
                            .and_then(|batch| batch.plan.as_mut())
                            .is_some_and(|plan| {
                                plan.jump_region(&e.keystroke) || plan.nudge_probe(&e.keystroke)
                            })
                        {
                            cx.stop_propagation();
                            cx.notify();
                        } else if e.keystroke.key == "escape" {
                            this.finish_skin(false, w, cx);
                            cx.stop_propagation();
                        }
                    })),
            )
    }
}

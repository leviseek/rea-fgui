//! Evidence for a region is a pixel change when one applied attribute is reverted.
//! Never use a hit rectangle as proof: children, overlap and clipping affect the result.
use super::super::{palette, KEYS};
use super::{button, div, rgb, Context, Div, Editor, Plan, Theme, Workspace};
use fgui_model::SetOp;
use gpui::prelude::*;
use std::time::{Duration, Instant};

struct Candidate {
    tab: usize,
    change: crate::workspace::AttributeChange,
    original: SetOp,
    scope: &'static str,
    from: String,
    identity: crate::workspace::ThemeException,
    saved: bool,
    omitted: bool,
}
#[derive(Default)]
pub(super) struct Sources {
    notice: String,
    candidates: Vec<Candidate>,
    originals: Vec<crate::workspace::Document>,
    selected: Option<usize>,
    cursor: usize,
    failures: usize,
    hits: Vec<(usize, usize)>,
}
impl Sources {
    pub(super) fn capture(
        &mut self,
        ws: &Workspace,
        changes: &[crate::workspace::AttributeChange],
        theme: &Theme,
        exceptions: &crate::workspace::ThemeExceptions,
        name: &str,
    ) -> Result<Vec<crate::workspace::AttributeChange>, String> {
        let mut active = Vec::new();
        let doc = ws.doc().ok_or("缺少换肤组件")?;
        debug_assert_eq!(self.originals.len(), ws.active);
        self.originals.push(doc.clone());
        for (c, mut op) in changes.iter().zip(ws.preview_changes(changes)?) {
            let raw = &doc.elements[c.row].attrs[&c.key];
            let from = palette::parse(raw).ok_or("原始颜色无效")?;
            let kind = KEYS
                .iter()
                .position(|(key, _)| *key == c.key)
                .ok_or("未知换肤属性")?;
            let scope = if theme.contains_key(&(from, Some(kind))) {
                KEYS[kind].1
            } else {
                "全部"
            };
            op.attrs.insert(c.key.clone(), raw.clone());
            let identity = crate::workspace::ThemeExceptions::key(ws, doc.entry, &c.id, &c.key);
            let omitted = exceptions.contains(name, &identity);
            if !omitted {
                active.push(c.clone());
            }
            self.candidates.push(Candidate {
                tab: ws.active,
                change: c.clone(),
                original: op,
                scope,
                from: palette::hex(from),
                identity,
                saved: omitted,
                omitted,
            });
        }
        Ok(active)
    }
    pub(super) fn invalidate(&mut self) {
        self.selected = None;
        self.cursor = 0;
        self.hits.clear();
        self.failures = 0;
    }
}
fn differs(a: &[u8], b: &[u8]) -> bool {
    // GPU preview bytes are BGRA; the temporary renderer returns RGBA.
    a[3] != b[3] || (b[3] != 0 && (a[0] != b[2] || a[1] != b[1] || a[2] != b[0]))
}
impl Plan {
    pub(super) fn trace_region(&mut self, more: bool) {
        let Some(region) = self.difference.current_region() else {
            return;
        };
        let Some(root) = self.selected.and_then(|i| self.rows[i].tab) else {
            return;
        };
        let Some(after) = self.image.as_ref().and_then(|im| im.as_bytes(0)) else {
            return;
        };
        let sources = &mut self.sources;
        if sources.selected != Some(region) {
            sources.invalidate();
            sources.selected = Some(region);
        } else if !more {
            return;
        }
        let doc = &self.prepared.tabs[root];
        let entry = &self.prepared.entries[doc.entry];
        let package = self.prepared.project.packages[entry.package]
            .info
            .dir
            .clone();
        let id = entry.id.clone();
        let pages = doc.pages.clone();
        let spans: Vec<_> = self.difference.region_spans(region).collect();
        let start = Instant::now();
        let renderer = &mut self.renderer;
        while sources.cursor < sources.candidates.len() {
            let idx = sources.cursor;
            sources.cursor += 1;
            let candidate = &sources.candidates[idx];
            if candidate.omitted || self.excluded.contains(&candidate.tab) {
                continue;
            }
            let check =
                self.prepared
                    .with_theme_selection(self.excluded.iter().copied(), |project| {
                        project.preview_set(&candidate.original, |trial| {
                            renderer.render_pages(trial, &package, &id, &[], &pages)
                        })
                    });
            match check {
                Ok(Ok(frame))
                    if frame.pixels.as_raw().len() == after.len()
                        && frame.pixels.width() as f32 == self.image_size[0]
                        && frame.warnings.is_empty() =>
                {
                    let trial = frame.pixels.as_raw();
                    let count = spans
                        .iter()
                        .flat_map(|s| s.clone())
                        .filter(|&i| {
                            let j = 4 * i;
                            differs(&after[j..j + 4], &trial[j..j + 4])
                        })
                        .count();
                    if count > 0 {
                        sources.hits.push((idx, count));
                    }
                }
                _ => sources.failures += 1,
            }
            if start.elapsed() >= Duration::from_millis(35) {
                break;
            }
        }
    }
    fn source_line(&self, index: usize, count: Option<usize>) -> (String, String, String) {
        let item = &self.sources.candidates[index];
        let doc = &self.prepared.tabs[item.tab];
        let el = &doc.elements[item.change.row];
        let name = if el.name.is_empty() {
            el.kind.as_str()
        } else {
            el.name.as_str()
        };
        let mut rule = format!("{}：{} → {}", item.scope, item.from, item.change.value);
        if let Some(n) = count {
            rule.push_str(&format!(" · {n} px"));
        }
        (
            self.prepared.entries[doc.entry].path.clone(),
            format!("{name} [{}] · {}", el.id, item.change.key),
            rule,
        )
    }
    fn set_omission(&mut self, index: usize, omit: bool) -> Result<(), String> {
        let state = &self.sources;
        let Some(item) = state.candidates.get(index) else {
            return Err("换肤项已变化".into());
        };
        if item.omitted == omit {
            return Ok(());
        }
        let tab = item.tab;
        let changes = state
            .candidates
            .iter()
            .enumerate()
            .filter(|(i, c)| c.tab == tab && !(if *i == index { omit } else { c.omitted }))
            .map(|(_, c)| c.change.clone())
            .collect::<Vec<_>>();
        self.prepared
            .rebuild_theme_tab(tab, &state.originals[tab], &changes)?;
        self.sources.candidates[index].omitted = omit;
        self.sources.notice.clear();
        if let Some(row) = self.rows.iter_mut().find(|row| row.tab == Some(tab)) {
            row.label = if changes.is_empty() {
                "属性已全排除".into()
            } else {
                format!("{} 处", changes.len())
            };
        }
        Ok(())
    }
    pub(super) fn source_panel(&self, cx: &mut Context<Editor>) -> Div {
        let mut panel = div()
            .flex()
            .flex_col()
            .min_h_0()
            .max_h(gpui::relative(0.56))
            .gap_1()
            .p_2()
            .bg(rgb(0x19222e))
            .text_xs();
        let state = &self.sources;
        let showing =
            state.selected.is_some() && state.selected == self.difference.current_region();
        let hidden: Vec<_> = state
            .candidates
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.omitted.then_some(i))
            .collect();
        panel = panel.child(format!("对象溯源 · 已排除 {} 项", hidden.len()));
        if state.candidates.iter().any(|c| c.omitted != c.saved) {
            panel = panel
                .child(
                    button("保存例外")
                        .debug_selector(|| "skin-save-exceptions".into())
                        .on_click(cx.listener(|v, _, _, cx| v.save_skin_exceptions(cx))),
                )
                .child("未保存 · 仅本次生效");
        }
        if !state.notice.is_empty() {
            panel = panel.child(div().text_color(rgb(0xffcf83)).child(state.notice.clone()));
        }

        if !showing {
            panel = panel.child("点击变化区域查看来源");
        } else {
            if state.cursor < state.candidates.len() {
                panel = panel
                    .child(format!(
                        "已核对 {}/{}",
                        state.cursor,
                        state.candidates.len()
                    ))
                    .child(
                        button("继续核对")
                            .debug_selector(|| "skin-trace-more".into())
                            .on_click(cx.listener(|v, _, _, cx| {
                                if let Some(plan) =
                                    v.batch_skin.as_mut().and_then(|b| b.plan.as_mut())
                                {
                                    plan.trace_region(true);
                                    cx.notify();
                                }
                            })),
                    );
            } else if state.hits.is_empty() {
                panel = panel.child("未确认单项来源");
            }
            if state.failures > 0 {
                panel = panel.child(
                    div()
                        .text_color(rgb(0xffb590))
                        .child(format!("{} 项预览不完整", state.failures)),
                );
            }
        }
        let mut list = div()
            .id(("skin-sources", state.selected.unwrap_or_default()))
            .overflow_y_scroll()
            .min_h_0();
        let hits = state
            .hits
            .iter()
            .filter(|_| showing)
            .map(|&(idx, n)| (idx, Some(n)));
        for (index, count) in hits.chain(hidden.into_iter().map(|idx| (idx, None))) {
            let (path, object, rule) = self.source_line(index, count);
            let omit = count.is_some();
            let action = if omit {
                "排除此属性"
            } else {
                "恢复此属性"
            };
            list = list.child(
                div()
                    .id(("skin-property", index))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .py_1()
                    .border_t_1()
                    .border_color(rgb(0x3c4a56))
                    .child(div().text_color(rgb(0xa1d7ff)).child(path))
                    .child(object)
                    .child(
                        div()
                            .text_color(rgb(if omit { 0xffcf83 } else { 0xc2c9d4 }))
                            .child(rule),
                    )
                    .child(
                        div()
                            .id((
                                if omit {
                                    "omit-source"
                                } else {
                                    "restore-source"
                                },
                                index,
                            ))
                            .debug_selector(move || {
                                format!("skin-{}-{index}", if omit { "omit" } else { "restore" })
                            })
                            .cursor_pointer()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(rgb(if omit { 0x544138 } else { 0x275344 }))
                            .hover(|d| d.bg(rgb(0x40618a)))
                            .child(action)
                            .on_click(cx.listener(move |v, _, w, cx| {
                                v.omit_skin_property(index, omit, w, cx)
                            })),
                    ),
            );
        }
        panel.child(list)
    }
}
impl Editor {
    fn save_skin_exceptions(&mut self, cx: &mut Context<Self>) {
        let Some(batch) = &mut self.batch_skin else {
            return;
        };
        let Some(plan) = &mut batch.plan else {
            return;
        };
        let state = &mut plan.sources;
        let updates = state
            .candidates
            .iter()
            .filter(|c| c.omitted != c.saved)
            .map(|c| (c.identity.clone(), c.omitted));
        match batch.exceptions.update(&self.ws, &plan.name, updates) {
            Ok(()) => {
                for c in &mut state.candidates {
                    c.saved = c.omitted;
                }
                state.notice = format!("已保存到「{}」", plan.name);
            }
            Err(err) => state.notice = err,
        }
        cx.notify();
    }
    fn omit_skin_property(
        &mut self,
        index: usize,
        omit: bool,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let Some(batch) = self.batch_skin.as_mut() else {
            return;
        };
        let Some(plan) = batch.plan.as_mut() else {
            return;
        };
        if let Err(err) = plan.set_omission(index, omit) {
            batch.error = err;
            cx.notify();
            return;
        }
        if let Some(row) = plan.selected {
            self.preview_skin(row, w, cx);
        }
        cx.notify();
    }
}
#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn skin_sources(&self) -> Vec<(String, String, String)> {
        let plan = self.batch_skin.as_ref().unwrap().plan.as_ref().unwrap();
        plan.sources
            .hits
            .iter()
            .map(|&(i, count)| plan.source_line(i, Some(count)))
            .collect()
    }
}

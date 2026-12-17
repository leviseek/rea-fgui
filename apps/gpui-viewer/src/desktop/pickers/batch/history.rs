//! Session-local undo. Frames are owned by Batch; only parameters and shared match results travel.
use super::*;
use std::time::{Duration, Instant};
const LIMIT: usize = 100;
#[derive(Clone, PartialEq, Eq)]
struct State {
    text: String,
    auto: bool,
    preset: Option<(String, crate::workspace::NinePreset)>,
    matches: Option<Resolved>,
    rows: Vec<(bool, Option<Grid>)>,
}
struct Step {
    label: &'static str,
    state: State,
}
#[derive(Default)]
pub(super) struct History {
    present: Option<State>,
    past: Vec<Step>,
    future: Vec<Step>,
    typing: Option<Instant>,
}
impl Batch {
    fn snapshot(&self, cx: &App) -> State {
        State {
            text: self.input.read(cx).content.to_string(),
            auto: self.auto,
            preset: self.preset.clone(),
            matches: self.matches.clone(),
            rows: self.rows.iter().map(|r| (r.checked, r.custom)).collect(),
        }
    }
    fn record_change(&mut self, label: &'static str, typing: bool, cx: &mut Context<Editor>) {
        if self.loading {
            return;
        }
        let state = self.snapshot(cx);
        let h = &mut self.history;
        if h.present.as_ref() == Some(&state) {
            return;
        }
        let Some(old) = h.present.replace(state) else {
            return;
        };
        let merge = typing
            && h.typing
                .is_some_and(|last| last.elapsed() < Duration::from_millis(800));
        h.typing = typing.then(Instant::now);
        h.future.clear();
        if !merge {
            if h.past.len() == LIMIT {
                h.past.remove(0);
            }
            h.past.push(Step { state: old, label });
        } else if h
            .past
            .last()
            .is_some_and(|s| Some(&s.state) == h.present.as_ref())
        {
            h.past.pop();
            h.typing = None;
        }
        if label != "恢复失败" {
            self.queue_auto(cx);
        }
    }
    pub(super) fn remember(&mut self, label: &'static str, cx: &mut Context<Editor>) {
        self.record_change(label, false, cx);
    }
    pub(super) fn observe_margins(&mut self, cx: &mut Context<Editor>) {
        self.record_change("统一边距", true, cx);
    }
    fn restore(&mut self, redo: bool, cx: &mut Context<Editor>) -> bool {
        if self.loading || self.matching.is_some() || self.editing.is_some() {
            return false;
        }
        let h = &mut self.history;
        let (from, to) = if redo {
            (&mut h.future, &mut h.past)
        } else {
            (&mut h.past, &mut h.future)
        };
        let Some(step) = from.pop() else {
            return false;
        };
        let state = step.state;
        let Some(previous) = h.present.replace(state.clone()) else {
            return false;
        };
        to.push(Step {
            label: step.label,
            state: previous,
        });
        h.typing = None;
        self.audit = None;
        self.review_only = false;
        self.error.clear();
        self.auto = state.auto;
        self.preset = state.preset;
        self.matches = state.matches;
        for (r, (checked, custom)) in self.rows.iter_mut().zip(state.rows) {
            r.checked = checked;
            r.custom = custom;
        }
        if self.input.read(cx).content.as_ref() != state.text {
            self.input.update(cx, |v, cx| v.set(state.text, cx));
        }
        self.queue_auto(cx);
        true
    }
}
impl Editor {
    fn replay_grids(&mut self, redo: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(b) = self.batch_grids.as_mut() else {
            return;
        };
        let in_field = b.input.focus_handle(cx).is_focused(w);
        if b.restore(redo, cx) {
            if !in_field || b.auto || b.matches.is_some() || b.preset.is_some() {
                w.focus(&self.canvas_focus);
            }
            cx.notify();
        }
    }
    pub(super) fn history_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let k = &e.keystroke;
        let m = k.modifiers;
        if !m.control || m.alt || m.platform {
            return;
        }
        let redo = match (k.key.as_str(), m.shift) {
            ("z", false) => false,
            ("y", false) | ("z", true) => true,
            _ => return,
        };
        cx.stop_propagation();
        self.replay_grids(redo, w, cx);
    }
    pub(super) fn history_bar(&self, b: &Batch, cx: &mut Context<Self>) -> Div {
        let mut bar = div().flex().items_center().gap_2();
        for (title, id, redo, step) in [
            ("撤销", "grids-undo", false, b.history.past.last()),
            ("重做", "grids-redo", true, b.history.future.last()),
        ] {
            let btn = button(title).debug_selector(move || id.into());
            bar = bar.child(if step.is_some() {
                btn.on_click(cx.listener(move |s, _, w, cx| s.replay_grids(redo, w, cx)))
            } else {
                btn.opacity(0.4)
            });
        }
        let last = b.history.past.last().map_or("—", |s| s.label);
        let next = b.history.future.last().map_or("—", |s| s.label);
        bar.child(
            div()
                .text_xs()
                .text_color(rgb(0xbfd4e4))
                .child(format!("Ctrl+Z  {last}    ·    Ctrl+Y  {next}")),
        )
    }
    #[cfg(test)]
    pub(in crate::desktop) fn grid_margin_input(&self) -> Entity<TextInput> {
        self.batch_grids.as_ref().unwrap().input.clone()
    }
}

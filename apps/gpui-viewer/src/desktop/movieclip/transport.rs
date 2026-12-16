use super::*;
use gpui::{canvas, point, MouseButton};

// Source-time prefix sums stay in ascending order even when playing backwards.
pub(super) struct Timing {
    edges: Vec<u64>,
    pub range: Option<(usize, usize)>,
    pub reverse: bool,
    pub once: bool,
    swing: bool,
    repeat: u64,
}
impl Timing {
    fn new(durations: Vec<u64>, swing: bool, repeat: u64) -> Self {
        let mut edges = vec![0];
        for d in durations {
            edges.push(edges.last().unwrap() + d);
        }
        Self {
            edges,
            range: None,
            reverse: false,
            once: false,
            swing,
            repeat,
        }
    }
    pub fn read(clip: &fgui_render::MovieClip) -> Self {
        let s = clip.state();
        let durations = (0..clip.frame_count())
            .map(|i| clip.sample(clip.frame_start_ms(i)).1)
            .collect();
        Self::new(
            durations,
            s.swing,
            (1000. / s.fps as f64 * s.repeat_delay as f64) as u64,
        )
    }
    pub fn limits(&self) -> (usize, usize) {
        self.range.unwrap_or((0, self.edges.len() - 2))
    }
    fn span(&self) -> u64 {
        let (a, b) = self.limits();
        self.edges[b + 1] - self.edges[a]
    }
    pub fn start(&self, i: usize) -> u64 {
        let (a, b) = self.limits();
        if self.reverse {
            self.edges[b + 1] - self.edges[i + 1]
        } else {
            self.edges[i] - self.edges[a]
        }
    }
    fn locate(&self, t: u64) -> usize {
        self.edges.partition_point(|&v| v <= t) - 1
    }
    fn at_fraction(&self, x: f64) -> usize {
        let (a, _) = self.limits();
        let span = self.span();
        self.locate(self.edges[a] + ((x.clamp(0., 1.) * span as f64) as u64).min(span - 1))
    }
    // The second leg of a swing excludes both endpoints. Waiting time belongs
    // to the first frame on subsequent passes only.
    pub fn sample(&self, mut t: u64) -> (usize, bool) {
        let (a, b) = self.limits();
        let span = self.span();
        let (first, last) = if self.reverse { (b, a) } else { (a, b) };
        if t >= span && self.once {
            return (last, true);
        }
        let back = if self.swing && b > a + 1 {
            self.edges[b] - self.edges[a + 1]
        } else {
            0
        };
        if t >= span + back {
            t = (t - span - back) % (span + back + self.repeat);
            if t < self.repeat {
                return (first, false);
            }
            t -= self.repeat;
        }
        let absolute = if t < span {
            if self.reverse {
                self.edges[b + 1] - 1 - t
            } else {
                self.edges[a] + t
            }
        } else if self.reverse {
            self.edges[a + 1] + (t - span)
        } else {
            self.edges[b] - 1 - (t - span)
        };
        (self.locate(absolute), false)
    }
}
impl Player {
    pub(super) fn position(&mut self, i: usize) {
        let (lo, hi) = self.timing.limits();
        if i < lo || i > hi {
            self.timing.range = None;
        }
        self.offset = self.timing.start(i);
    }
    pub(in crate::desktop) fn advance(&mut self, now: Instant) -> usize {
        let (i, done) = self.timing.sample(self.elapsed(now));
        if done && self.started.is_some() {
            self.pause(now);
        }
        i
    }
    pub(in crate::desktop) fn playback_mode(&mut self, mode: &str) {
        if !self.rail_enabled() {
            return;
        }
        let now = Instant::now();
        let running = self.started.is_some();
        self.pause(now);
        let mut i = self.index(now);
        match mode {
            "range" => {
                self.timing.range = if self.timing.range.is_some() {
                    None
                } else if self.selected.len() > 1 {
                    Some((
                        *self.selected.first().unwrap(),
                        *self.selected.last().unwrap(),
                    ))
                } else {
                    return;
                };
                let (a, b) = self.timing.limits();
                i = if self.timing.reverse { b } else { a };
            }
            "reverse" => {
                self.timing.reverse = !self.timing.reverse;
                let (a, b) = self.timing.limits();
                if !running && (i == a || i == b) {
                    i = if self.timing.reverse { b } else { a };
                }
            }
            "once" => self.timing.once = !self.timing.once,
            _ => return,
        }
        self.seek(i);
        if running {
            self.toggle(now);
        }
    }
    pub(in crate::desktop) fn scrub(&mut self, x: gpui::Pixels) {
        let b = self.bounds.get();
        let width = f32::from(b.size.width);
        if width > 0. {
            self.seek(
                self.timing
                    .at_fraction(f64::from(f32::from(x - b.origin.x) / width)),
            );
        }
    }
    pub(super) fn controls(&self, i: usize, cx: &mut Context<Editor>) -> Div {
        let mut row = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .py_1()
            .text_xs()
            .text_color(rgb(workbench::MUTED))
            .bg(rgb(workbench::PANEL));
        if !self.rail_enabled() || self.draft.clip.frame_count() < 2 {
            return div();
        }
        if self.started.is_none() && self.timing.range.is_some() {
            for (name, end) in [("区间首帧", false), ("区间末帧", true)] {
                row = row.child(button(name).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(p) = &mut this.movie {
                        if p.started.is_none() {
                            let (first, last) = p.timing.limits();
                            let target = if end { last } else { first };
                            p.position(target);
                            p.reset_selection(target);
                            cx.notify();
                        }
                    }
                })));
            }
        }
        for (mode, label) in [
            (
                "reverse",
                if self.timing.reverse {
                    "倒序"
                } else {
                    "正序"
                },
            ),
            ("once", if self.timing.once { "单次" } else { "循环" }),
            (
                "range",
                if self.timing.range.is_some() {
                    "取消区间"
                } else {
                    "设为区间"
                },
            ),
        ] {
            if mode == "range"
                && self.timing.range.is_none()
                && (self.selected.len() < 2 || self.started.is_some())
            {
                continue;
            }
            row = row.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(p) = &mut this.movie {
                    p.playback_mode(mode);
                    cx.notify();
                }
            })));
        }
        let (a, b) = self.timing.limits();
        let span = self.timing.span();
        let origin = self.timing.edges[a];
        let left = (self.timing.edges[i] - origin) as f32 / span as f32;
        let right = (self.timing.edges[i + 1] - origin) as f32 / span as f32;
        let bounds = self.bounds.clone();
        let line = canvas(
            move |b, _, _| bounds.set(b),
            move |b, _, window, _| {
                let width = f32::from(b.size.width).max(0.);
                let top = b.origin.y;
                let mut rect = |x: f32, y: f32, w: f32, h: f32, color| {
                    window.paint_quad(gpui::fill(
                        Bounds::new(point(b.origin.x + px(x), top + px(y)), size(px(w), px(h))),
                        rgb(color),
                    ))
                };
                rect(0., 11., width, 6., 0x444752);
                rect(left * width, 11., (right - left) * width, 6., 0x8277de);
                rect(
                    ((left + right) * 0.5 * width - 2.).clamp(0., (width - 4.).max(0.)),
                    2.,
                    4.,
                    24.,
                    workbench::ACCENT,
                );
            },
        )
        .size_full();
        let head = div()
            .id("movie-playhead")
            .h(px(28.))
            .flex_1()
            .min_w_0()
            .cursor_pointer()
            .child(line)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                    if let Some(p) = &mut this.movie {
                        p.dragging = true;
                        p.scrub(e.position.x);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                if let Some(p) = &mut this.movie {
                    if p.dragging && e.pressed_button == Some(MouseButton::Left) {
                        p.scrub(e.position.x);
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    if let Some(p) = &mut this.movie {
                        if p.dragging {
                            p.scrub(e.position.x);
                            p.dragging = false;
                            cx.notify();
                        }
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    if let Some(p) = &mut this.movie {
                        p.dragging = false;
                    }
                }),
            );
        row.child(head)
            .child(format!("{}–{} 帧 · {} ms", a + 1, b + 1, span))
    }
    pub(super) fn shortcut(&mut self, key: &str) -> bool {
        if self.offset_key(key) {
            return true;
        }
        if !self.rail_enabled() || self.draft.clip.frame_count() < 2 {
            return false;
        }
        let now = Instant::now();
        let (lo, hi) = self.timing.limits();
        match key {
            "space" | " " => self.toggle(now),
            "left" => self.step(-1, now),
            "right" => self.step(1, now),
            "home" => self.seek(lo),
            "end" => self.seek(hi),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sequence() -> Timing {
        Timing::new(vec![20, 60, 40, 30], true, 15)
    }
    #[test]
    fn transport_range_reverse_and_terminal_hold() {
        let mut t = sequence();
        t.range = Some((1, 3));
        t.reverse = true;
        t.once = true;
        assert_eq!(t.sample(0), (3, false));
        assert_eq!(t.sample(29), (3, false));
        assert_eq!(t.sample(30), (2, false));
        assert_eq!(t.sample(70), (1, false));
        assert_eq!(t.sample(129), (1, false));
        assert_eq!(t.sample(130), (1, true));
        t.once = false;
        assert_eq!(t.sample(130), (2, false));
        assert_eq!(t.sample(170), (3, false));
        assert_eq!(t.sample(214), (3, false));
        assert_eq!(t.sample(215), (2, false));
        assert_eq!(t.sample(215 + 185 * 1000), (2, false));
    }
    #[test]
    fn transport_scrub_uses_source_durations_and_clamps() {
        let mut t = sequence();
        t.range = Some((1, 2));
        assert_eq!(t.at_fraction(-0.5), 1);
        assert_eq!(t.at_fraction(0.59), 1);
        assert_eq!(t.at_fraction(0.60), 2);
        assert_eq!(t.at_fraction(1.5), 2);
        t.reverse = true;
        assert_eq!(t.sample(t.start(2)), (2, false));
        assert_eq!(t.sample(t.start(1)), (1, false));
        t.range = Some((2, 2));
        assert_eq!(t.sample(u64::MAX), (2, false));
    }
}

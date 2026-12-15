use super::*;
use fgui_model::MovieclipFrame;

#[derive(Clone, Copy)]
pub(super) enum Layout {
    Horizontal,
    Vertical,
    Bottom,
    Shift(i32, i32),
    Fit,
}
fn drawable(f: &MovieclipFrame) -> bool {
    f.texture >= 0 && f.width > 0 && f.height > 0
}

impl Layout {
    // Work on the candidate frame table. Draft commits it only after full validation.
    pub fn apply(
        self,
        frames: &mut [MovieclipFrame],
        selected: &BTreeSet<usize>,
        w: &mut i32,
        h: &mut i32,
    ) -> Result<(), String> {
        let fit = matches!(self, Self::Fit);
        if !fit && selected.last().is_some_and(|&i| i >= frames.len()) {
            return Err("帧号越界".into());
        }
        let action = if fit {
            // Use the full source rectangles, including pixels clipped by the old canvas.
            let mut bounds = frames
                .iter()
                .filter(|f| drawable(f))
                .map(|f| (f.x, f.y, f.x + f.width, f.y + f.height));
            let first = bounds.next().ok_or("没有可用于计算画布的非空帧")?;
            let (x, y, right, bottom) = bounds.fold(first, |(l, t, r, b), (x, y, xx, yy)| {
                (l.min(x), t.min(y), r.max(xx), b.max(yy))
            });
            *w = right - x;
            *h = bottom - y;
            Self::Shift(-x, -y)
        } else {
            self
        };
        let mut found = false;
        for (i, f) in frames.iter_mut().enumerate() {
            if !drawable(f) || (!fit && !selected.contains(&i)) {
                continue;
            }
            found = true;
            let (x, y) = match action {
                Self::Horizontal => ((*w - f.width).div_euclid(2), f.y),
                Self::Vertical => (f.x, (*h - f.height).div_euclid(2)),
                Self::Bottom => (f.x, *h - f.height),
                Self::Shift(dx, dy) => (f.x.saturating_add(dx), f.y.saturating_add(dy)),
                Self::Fit => unreachable!(),
            };
            if i16::try_from(x).is_err() || i16::try_from(y).is_err() {
                return Err(format!(
                    "第 {} 帧偏移超出 -32768 到 32767，未应用修改",
                    i + 1
                ));
            }
            f.x = x;
            f.y = y;
        }
        if !found {
            return Err("选区内没有可对齐的非空帧".into());
        }
        Ok(())
    }
}
impl Player {
    pub(in crate::desktop) fn layout_fields(&mut self, cx: &mut Context<Editor>) {
        if !self.rail_enabled() || self.draft.readonly.is_some() {
            return;
        }
        self.pause(Instant::now());
        self.notice.clear();
        self.layout = Some(["水平位移", "垂直位移"].map(|label| {
            cx.new(|cx| {
                let mut input = TextInput::new(label, cx);
                input.set("0".into(), cx);
                input
            })
        }));
        cx.notify();
    }
    fn apply_layout(&mut self, action: Layout) {
        self.change(Change::Layout(self.selected.clone(), action));
    }
    pub(in crate::desktop) fn shift_frames(&mut self, cx: &App) {
        let Some(inputs) = &self.layout else { return };
        let [dx, dy] = inputs
            .each_ref()
            .map(|v| v.read(cx).content.trim().parse::<i32>());
        match (dx, dy) {
            (Ok(dx), Ok(dy)) => self.apply_layout(Layout::Shift(dx, dy)),
            _ => self.notice = "水平和垂直位移须为整数像素".into(),
        }
    }
    pub(super) fn layout_tools(&self, mut tools: Div, cx: &mut Context<Editor>) -> Div {
        let Some(fields) = &self.layout else {
            return tools;
        };
        tools = tools.child(format!("已选 {} 帧 · 相对画布", self.selected_count()));
        for (name, action) in [
            ("水平居中", Layout::Horizontal),
            ("垂直居中", Layout::Vertical),
            ("底部对齐", Layout::Bottom),
        ] {
            tools = tools.child(button(name).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(p) = &mut this.movie {
                    p.apply_layout(action);
                    cx.notify();
                }
            })));
        }
        for (label, field) in ["水平位移 (px)", "垂直位移 (px)"].into_iter().zip(fields) {
            tools = tools.child(
                div()
                    .w(px(110.))
                    .text_xs()
                    .child(label)
                    .child(field.clone()),
            );
        }
        tools
            .child(button("平移选中帧").bg(rgb(0x226452)).on_click(cx.listener(
                |this, _, _, cx| {
                    if let Some(p) = &mut this.movie {
                        p.shift_frames(cx);
                        cx.notify();
                    }
                },
            )))
            .child(
                button("适配全部帧画布").on_click(cx.listener(|this, _, _, cx| {
                    if let Some(p) = &mut this.movie {
                        p.apply_layout(Layout::Fit);
                        cx.notify();
                    }
                })),
            )
            .child(button("返回时间轴").on_click(cx.listener(|this, _, _, cx| {
                if let Some(p) = &mut this.movie {
                    p.layout = None;
                    p.notice.clear();
                    cx.notify();
                }
            })))
    }
}

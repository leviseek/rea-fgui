//! One shared view for all candidate grids. The image and slice coordinates stay immutable.
use super::*;
pub(in crate::desktop::pickers) mod seams;
#[derive(Clone, Copy)]
enum Gesture {
    Resize(Drag),
    Pan {
        press: Point<Pixels>,
        start: Placement,
    },
}
#[derive(Default)]
pub(super) struct Comparison {
    zoom: u8,
    hide_seams: bool,
    scans: [seams::Cache; 3],
    placed: Option<(Placement, [i32; 2])>,
    gesture: Option<Gesture>,
    panes: [Rc<Cell<Option<Placement>>>; 3],
}
impl Placement {
    fn in_pane(mut self, area: Rect) -> Self {
        let delta = area.center() - self.area.center();
        self.rect.origin = self.rect.origin + delta;
        self.area = area;
        self
    }
    fn bounded(mut self) -> Self {
        let rect = &mut self.rect;
        rect.origin.x = rect.origin.x.clamp(
            self.area.left() - rect.size.width + px(10.),
            self.area.right() - px(10.),
        );
        rect.origin.y = rect.origin.y.clamp(
            self.area.top() - rect.size.height + px(10.),
            self.area.bottom() - px(10.),
        );
        self
    }
}
impl Editor {
    pub(in crate::desktop::pickers) fn toggle_comparison(
        &mut self,
        open: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let a = &mut self.pickers.assist;
        a.drag = None;
        a.comparison = open.then(|| Comparison {
            zoom: 1,
            ..Default::default()
        });
        if open {
            w.focus(&self.canvas_focus);
        } else {
            w.focus(&self.value.focus_handle(cx));
        }
        cx.notify();
    }
    fn compare_move(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let a = &mut self.pickers.assist;
        let Some(target) = a.target(cx) else {
            return;
        };
        let Some(c) = a.comparison.as_mut() else {
            return;
        };
        let (placement, next) = match c.gesture {
            None => return,
            Some(Gesture::Resize(drag)) => drag.update(pos),
            Some(Gesture::Pan { press, mut start }) => {
                start.rect.origin = start.rect.origin + (pos - press);
                (start.bounded(), target)
            }
        };
        c.placed = Some((placement, next));
        if target != next {
            a.placed = None;
            a.input
                .as_ref()
                .unwrap()
                .update(cx, |v, cx| v.set(format!("{},{}", next[0], next[1]), cx));
        }
        cx.notify();
    }
    fn candidate_pane(
        &self,
        i: usize,
        grid: [i32; 4],
        target: [i32; 2],
        cx: &mut Context<Self>,
    ) -> Div {
        let (frame, src) = self.pickers.image.as_ref().unwrap().clone();
        let state = self.pickers.assist.comparison.as_ref().unwrap();
        let placed = state.placed;
        let zoom = state.zoom;
        let marks = if state.hide_seams {
            Rc::new(Vec::new())
        } else {
            state.scans[i].marks(&frame, src, target, grid)
        };
        let hits = marks.clone();
        let last = state.panes[i].clone();
        let painted = last.clone();
        let owner = cx.weak_entity();
        div()
            .debug_selector(move || format!("compare-pane-{i}"))
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(rgb(0x171c22))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    let Some(start) = last.get() else {
                        return;
                    };
                    let Some(c) = s.pickers.assist.comparison.as_mut() else {
                        return;
                    };
                    let press = e.position;
                    if start.hit(press).is_none() {
                        if let Some(m) = hits.iter().find(|m| m.hit(start, press)) {
                            c.zoom = c.zoom.max(4);
                            c.placed = Some((m.focus(start, target, c.zoom), target));
                            c.gesture = None;
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                    }
                    c.gesture = Some(match start.hit(press) {
                        Some(corner) => Gesture::Resize(Drag {
                            start,
                            corner,
                            press,
                            target,
                        }),
                        None => Gesture::Pan { start, press },
                    });
                    cx.stop_propagation();
                }),
            )
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |area, _, w, _| {
                        let view = placed
                            .filter(|(v, sz)| {
                                *sz == target
                                    && f32::from(v.area.size.width - area.size.width).abs() < 2.
                                    && f32::from(v.area.size.height - area.size.height).abs() < 2.
                            })
                            .map(|(v, _)| v.in_pane(area))
                            .unwrap_or_else(|| {
                                let mut v = Placement::fit(area, target);
                                let k = zoom as f32;
                                v.scale *= k;
                                let span = size(v.rect.size.width * k, v.rect.size.height * k);
                                let center = area.center();
                                v.rect = Rect::new(
                                    point(
                                        center.x - span.width * 0.5,
                                        center.y - span.height * 0.5,
                                    ),
                                    span,
                                );
                                v
                            });
                        painted.set(Some(view));
                        w.with_content_mask(Some(gpui::ContentMask { bounds: area }), |w| {
                            nine::paint_slices(w, view.rect, &frame, src, target, grid);
                            for mark in marks.iter() {
                                mark.paint(w, view);
                            }
                            view.paint_corners(w);
                        });
                        if i != 0 {
                            return;
                        }
                        let movement = owner.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                            if phase.capture() {
                                let _ = movement.update(cx, |s, cx| {
                                    if e.pressed_button == Some(MouseButton::Left) {
                                        s.compare_move(e.position, cx);
                                    } else if let Some(c) = s.pickers.assist.comparison.as_mut() {
                                        c.gesture = None;
                                    }
                                });
                            }
                        });
                        w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                            if phase.capture() && e.button == MouseButton::Left {
                                let _ = owner.update(cx, |s, cx| {
                                    s.compare_move(e.position, cx);
                                    if let Some(c) = s.pickers.assist.comparison.as_mut() {
                                        c.gesture = None;
                                    }
                                });
                            }
                        });
                    },
                )
                .size_full(),
            )
    }
    pub(in crate::desktop::pickers) fn comparison_view(
        &self,
        j: usize,
        choices: &[(String, [i32; 4])],
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let a = &self.pickers.assist;
        let c = a.comparison.as_ref()?;
        let target = a.target(cx);
        let src = self.pickers.image.as_ref()?.1;
        let mut bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                button("返回微调")
                    .debug_selector(|| "compare-back".into())
                    .on_click(cx.listener(|s, _, w, cx| s.toggle_comparison(false, w, cx))),
            )
            .child("同步宽,高")
            .child(div().w(px(130.)).child(a.input.clone()?));
        for (name, sz) in [
            ("原尺寸", src),
            ("横向", [src[0] * 2, src[1]]),
            ("纵向", [src[0], src[1] * 2]),
            ("双向", src.map(|n| n * 2)),
        ] {
            bar = bar.child(
                button(name)
                    .debug_selector(move || format!("compare-{name}"))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.set_target(sz.map(|n| n.min(65536)), cx);
                        if let Some(c) = s.pickers.assist.comparison.as_mut() {
                            c.placed = None;
                            c.gesture = None;
                        }
                    })),
            );
        }
        for (label, zoom) in [("适配", 1), ("2×", 2), ("4×", 4), ("8×", 8)] {
            bar = bar.child(
                button(label)
                    .debug_selector(move || format!("compare-zoom-{zoom}"))
                    .when(c.zoom == zoom, |v| v.bg(rgb(0x37668c)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Some(c) = s.pickers.assist.comparison.as_mut() {
                            c.zoom = zoom;
                            c.placed = None;
                            c.gesture = None;
                            cx.notify();
                        }
                    })),
            );
        }
        bar = bar.child(
            button(if c.hide_seams {
                "显示接缝"
            } else {
                "隐藏接缝"
            })
            .debug_selector(|| "compare-seams".into())
            .on_click(cx.listener(|s, _, _, cx| {
                if let Some(c) = s.pickers.assist.comparison.as_mut() {
                    c.hide_seams = !c.hide_seams;
                    cx.notify();
                }
            })),
        );
        let mut panes = div().flex().gap_2().flex_1().min_h_0();
        for (i, (name, grid)) in choices.iter().enumerate() {
            let mut card = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_2()
                .p_2()
                .bg(rgb(0x242930))
                .child(div().truncate().child(format!("{}. {name}", i + 1)))
                .child(format!("中心区 {}", nine::describe(*grid)));
            if let Some(sz) = target {
                let marks = c.scans[i].marks(&self.pickers.image.as_ref()?.0, src, sz, *grid);
                let count = marks.len();
                card = card
                    .child(
                        div()
                            .text_color(rgb(if count == 0 { 0xbfd4e4 } else { 0xffcf94 }))
                            .child(if sz == src {
                                "原尺寸 · 未拉伸".to_owned()
                            } else if count == 0 {
                                "未发现明显接缝".to_owned()
                            } else {
                                format!("疑似接缝 {count} 处")
                            }),
                    )
                    .child(self.candidate_pane(i, *grid, sz, cx));
                if enabled {
                    card = card.child(
                        primary("选用此方案")
                            .id(("compare-use", i))
                            .debug_selector(move || format!("compare-use-{i}"))
                            .on_click(
                                cx.listener(move |s, _, w, cx| s.apply_grid_candidate(j, i, w, cx)),
                            ),
                    );
                }
            } else {
                card = card.child("宽、高各为 1–65536 的整数");
            }
            panes = panes.child(card);
        }
        Some(div().size_full().track_focus(&self.canvas_focus).flex().flex_col().p_4().gap_3().text_sm().text_color(rgb(0xe2e6eb)).bg(rgb(0x292c32))
            .capture_key_down(cx.listener(|s,e:&gpui::KeyDownEvent,w,cx|{if e.keystroke.key=="escape"{s.toggle_comparison(false,w,cx);cx.stop_propagation();}}))
            .child(format!("候选大图对比   /   原图 {} × {}    ·    拖动蓝角同步拉伸，拖动画面同步平移，Esc 返回微调",src[0],src[1]))
            .child(bar).child(div().flex().gap_3().text_xs().child(div().text_color(rgb(0xff699e)).child("粉色 · 透明度突变")).child(div().text_color(rgb(0xffbf4b)).child("黄色 · 纹理突变")).child("点击标记同步放大定位，隐藏接缝可查看原始纹理")).child(panes).child(div().text_color(rgb(0xffcf94)).child(self.status.clone())))
    }
    #[cfg(test)]
    pub(in crate::desktop) fn compare_bounds(&self, i: usize) -> Rect {
        self.pickers.assist.comparison.as_ref().unwrap().panes[i]
            .get()
            .unwrap()
            .rect
    }
}

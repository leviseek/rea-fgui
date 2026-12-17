//! Edit resource scale through the existing catalog transaction. All preview state is temporary.
use super::*;
use gpui::{point, MouseUpEvent};
type Rect = Bounds<Pixels>;
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Stretch {
    Wide,
    Tall,
    #[default]
    Both,
}
impl Stretch {
    fn target(self, [w, h]: [i32; 2]) -> [i32; 2] {
        match self {
            Self::Wide => [w * 2, h],
            Self::Tall => [w, h * 2],
            Self::Both => [w * 2, h * 2],
        }
    }
}
pub(super) fn center([x, y, r, b]: [i32; 4]) -> [i32; 4] {
    [x, y, r - x, b - y]
}
pub(super) fn describe([x, y, w, h]: [i32; 4]) -> String {
    format!("{x},{y},{w},{h}")
}
pub(super) fn fit(area: Rect, [w, h]: [i32; 2]) -> Rect {
    let k = ((f32::from(area.size.width) - 32.).max(1.) / w as f32)
        .min((f32::from(area.size.height) - 32.).max(1.) / h as f32);
    let span = size(px(w as f32 * k), px(h as f32 * k));
    let c = area.center();
    Bounds::new(point(c.x - span.width * 0.5, c.y - span.height * 0.5), span)
}
// The full texture is transformed independently for each slice, clipped to its destination.
// The editor can therefore preview a large target without allocating a stretched bitmap.
pub(super) fn paint_slices(
    window: &mut Window,
    area: Rect,
    frame: &Arc<RenderImage>,
    src: [i32; 2],
    target: [i32; 2],
    grid: [i32; 4],
) {
    let dst = area;
    let k = f32::from(dst.size.width) / target[0] as f32;
    for slice in fgui_render::nine_slice(
        src.map(f64::from),
        target.map(f64::from),
        grid.map(f64::from),
    ) {
        let [x, y, w, h] = slice.source.map(|n| n as f32);
        let [dx, dy, dw, dh] = slice.target.map(|n| n as f32 * k);
        let at = point(dst.left() + px(dx), dst.top() + px(dy));
        let bounds = Bounds::new(at, size(px(dw), px(dh)));
        let sx = dw / w;
        let sy = dh / h;
        let full = Bounds::new(
            point(at.x - px(x * sx), at.y - px(y * sy)),
            size(px(src[0] as f32 * sx), px(src[1] as f32 * sy)),
        );
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |w| {
            let _ = w.paint_image(full, Default::default(), frame.clone(), 0, false);
        });
    }
}
pub(super) fn lines(
    window: &mut Window,
    area: Rect,
    sz: [i32; 2],
    edges: [i32; 4],
    active: Option<usize>,
) {
    for (i, n) in edges.into_iter().enumerate() {
        let fraction = n as f32 / sz[i % 2] as f32;
        let x = area.left() + area.size.width * fraction;
        let y = area.top() + area.size.height * fraction;
        let color = if active == Some(i) {
            0xffbd56
        } else {
            0x53dbff
        };
        let (line, handle) = if i % 2 == 0 {
            (
                Bounds::new(
                    point(x - px(1.), area.top()),
                    size(px(2.), area.size.height),
                ),
                Bounds::new(
                    point(x - px(5.), area.top() - px(10.)),
                    size(px(10.), px(8.)),
                ),
            )
        } else {
            (
                Bounds::new(
                    point(area.left(), y - px(1.)),
                    size(area.size.width, px(2.)),
                ),
                Bounds::new(
                    point(area.left() - px(10.), y - px(5.)),
                    size(px(8.), px(10.)),
                ),
            )
        };
        window.paint_quad(gpui::fill(line, rgb(color)));
        window.paint_quad(gpui::fill(handle, rgb(color)));
    }
}
fn capture(owner: gpui::WeakEntity<Editor>, bounds: Rect, window: &mut Window) {
    let moving = owner.clone();
    window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
        if !phase.capture() {
            return;
        }
        let _ = moving.update(cx, |s, cx| {
            if !matches!(s.pickers.drag, Some(Slide::Grid(_))) {
                return;
            }
            if e.pressed_button == Some(MouseButton::Left) {
                s.slide(e.position, bounds, cx);
            } else {
                s.pickers.drag = None;
                cx.notify();
            }
        });
    });
    window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
        if !phase.capture() || e.button != MouseButton::Left {
            return;
        }
        let _ = owner.update(cx, |s, cx| {
            if matches!(s.pickers.drag, Some(Slide::Grid(_))) {
                s.slide(e.position, bounds, cx);
                s.pickers.drag = None;
                cx.notify();
            }
        });
    });
}
impl Editor {
    pub(in crate::desktop) fn grid_open(&self) -> bool {
        self.editing.as_ref().is_some_and(|(k, _)| k == "图片缩放") && self.pickers.image.is_some()
    }
    fn close_nine(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.adjusting_grid() {
            self.return_grid(false, w, cx);
            return;
        }
        self.pickers.drag = None;
        self.editing = None;
        self.status.clear();
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    pub(in crate::desktop) fn grid_editor(&self, cx: &mut Context<Self>) -> Div {
        let (frame, sz) = self.pickers.image.as_ref().unwrap();
        let sz = *sz;
        let input = self.value.read(cx).content.trim();
        let grid = valid_edges(input, sz);
        let guides = edges(input, sz);
        let mode = match input {
            "normal" | "普通" => Some("普通"),
            "tile" | "平铺" => Some("平铺"),
            _ if grid.is_some() => Some("九宫格"),
            _ => None,
        };
        let target = self.pickers.assist.target(cx);
        let source = frame.clone();
        let preview = frame.clone();
        let active = match self.pickers.drag {
            Some(Slide::Grid(i)) => Some(i),
            _ => None,
        };
        let owner = cx.weak_entity();
        let bounds = Rc::new(Cell::new(Rect::default()));
        let painted = bounds.clone();
        let original = div()
            .id("nine-source")
            .debug_selector(|| "nine-source".into())
            .flex_1()
            .min_h_0()
            .bg(rgb(0x202328))
            .overflow_hidden()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    let area = bounds.get();
                    let pt = relative(e.position, area);
                    let len = [f32::from(area.size.width), f32::from(area.size.height)];
                    let dist = |i: usize| {
                        let a = i % 2;
                        (pt[a] - guides[i] as f32 / sz[a] as f32).abs() * len[a]
                    };
                    let top = e.position.y < area.top();
                    let left = e.position.x < area.left();
                    if e.position.y < area.top() - px(14.)
                        || e.position.x < area.left() - px(14.)
                        || e.position.x > area.right() + px(6.)
                        || e.position.y > area.bottom() + px(6.)
                    {
                        return;
                    }
                    let Some(i) = (0..4)
                        .filter(|&i| (!top || i % 2 == 0) && (!left || i % 2 == 1) && dist(i) <= 7.)
                        .min_by(|&a, &b| dist(a).total_cmp(&dist(b)))
                    else {
                        return;
                    };
                    s.pickers.drag = Some(Slide::Grid(i));
                    s.slide(e.position, area, cx);
                    cx.stop_propagation();
                }),
            )
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |a, _, w, _| {
                        let rect = fit(a, sz);
                        painted.set(rect);
                        let _ = w.paint_image(rect, Default::default(), source, 0, false);
                        lines(w, rect, sz, guides, active);
                        capture(owner, rect, w);
                    },
                )
                .size_full(),
            );
        let batch = self.adjusting_grid();
        let mut modes = div().flex().items_center().gap_2();
        for title in ["普通", "平铺", "九宫格"].into_iter().filter(|_| !batch) {
            let val = if title == "九宫格" {
                describe(center(guides))
            } else {
                title.to_owned()
            };
            modes = modes.child(
                button(title)
                    .debug_selector(move || format!("nine-{title}"))
                    .when(mode == Some(title), |d| d.bg(rgb(0x37668c)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.value.update(cx, |v, cx| v.set(val.clone(), cx))
                    })),
            );
        }
        let mut preset = div().flex().items_center().gap_2();
        for (title, stretch) in [
            ("横向", Stretch::Wide),
            ("纵向", Stretch::Tall),
            ("双向", Stretch::Both),
        ] {
            preset = preset.child(
                button(title)
                    .debug_selector(move || format!("stretch-{title}"))
                    .when(target == Some(stretch.target(sz)), |d| d.bg(rgb(0x37668c)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.set_target(stretch.target(sz), cx);
                    })),
            );
        }
        let right = match (grid, target) {
            (Some(g), Some(t)) => self.stretch_panel(preview, sz, center(g), t, cx),
            _ => div()
                .flex_1()
                .min_h_0()
                .bg(rgb(0x202328))
                .flex()
                .items_center()
                .justify_center()
                .child(if target.is_none() {
                    "预览宽、高各为 1–65536 的整数"
                } else if mode.is_none() {
                    "请输入有效的九宫格中心区"
                } else {
                    "拖动蓝线或选择九宫格开始预览"
                }),
        };
        let title = self
            .pickers
            .target
            .and_then(|i| self.ws.entries.get(i))
            .map(|e| e.path.clone())
            .unwrap_or_default();
        let note = if mode.is_none() {
            "中心区需要四个整数，宽高为正，且不能超出原图"
        } else if grid.is_some_and(|g| g[2] - g[0] == sz[0] || g[3] - g[1] == sz[1]) {
            "中心区占满一轴，当前渲染器将整图缩放"
        } else {
            "左侧拖动切线或输入 X,Y,宽,高；右侧拖动四角预览，宽高只用于预览"
        };
        div()
            .size_full()
            .bg(rgb(0x292c32))
            .text_color(rgb(0xe2e6eb))
            .text_sm()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .capture_key_down(
                cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| s.grid_step_key(e, w, cx)),
            )
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    s.close_nine(w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(div().truncate().child(format!(
                "{}   /   {title}    ·    {} × {}",
                if batch {
                    "批量九宫格 · 微调"
                } else {
                    "图片缩放"
                },
                sz[0],
                sz[1]
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(modes)
                    .child(self.preset_button(cx))
                    .child("中心区")
                    .child(div().w(px(218.)).child(self.value.clone())),
            )
            .when(batch, |d| d.child(self.grid_navigation(cx)))
            .children(self.grid_candidates(cx))
            .child(self.assist_bar(sz, grid, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().h(px(28.)).child("原图 · 切割线"))
                            .child(original),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                preset.flex_wrap().child("宽,高").child(
                                    div()
                                        .w(px(120.))
                                        .child(self.pickers.assist.input.as_ref().unwrap().clone()),
                                ),
                            )
                            .child(right),
                    ),
            )
            .child(
                div()
                    .text_color(rgb(if mode.is_none() { 0xffb285 } else { 0xbed0df }))
                    .child(note),
            )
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
                            .child(if self.status.is_empty() {
                                if batch {
                                    "仅更新本张预览，返回列表后统一保存".to_string()
                                } else {
                                    "保存到 package.xml".to_string()
                                }
                            } else {
                                self.status.clone()
                            }),
                    )
                    .child(
                        button("取消")
                            .debug_selector(|| "cancel-library-input".into())
                            .on_click(cx.listener(|s, _, w, cx| s.close_nine(w, cx))),
                    )
                    .child(
                        primary(if batch { "应用到本张" } else { "保存" })
                            .debug_selector(|| "apply-library-input".into())
                            .when(mode.is_none(), |s| s.opacity(0.45))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                if mode.is_some() {
                                    if batch {
                                        s.return_grid(true, w, cx);
                                        return;
                                    }
                                    s.apply(cx);
                                    if s.editing.is_none() {
                                        w.focus(&s.canvas_focus);
                                    }
                                }
                            })),
                    ),
            )
    }
}

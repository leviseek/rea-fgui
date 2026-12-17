//! Inspector presets and paired fields share the same validation path as typed values.
use super::*;

pub(in crate::desktop) struct Aspect {
    entry: usize,
    id: String,
    pub(super) size: [f64; 2],
}
impl Aspect {
    pub(super) fn linked(size: [f64; 2], axis: usize, value: f64) -> Result<String, String> {
        let other = (value * size[1 - axis] / size[axis]).round().max(1.);
        if other > 65536. {
            return Err("等比调整后宽高不能超过 65536".into());
        }
        Ok(if axis == 0 {
            format!("{value},{other}")
        } else {
            format!("{other},{value}")
        })
    }
}
impl Editor {
    pub(in crate::desktop) fn aspect_size(&self) -> Option<[f64; 2]> {
        let doc = self.ws.doc()?;
        let n = doc.elements.get(doc.node)?;
        if !self.can_inline("size") || doc.selection().len() != 1 {
            return None;
        }
        let (a, b) = self
            .staged_value("size")
            .or_else(|| n.attrs.get("size").map(String::as_str))?
            .split_once(',')?;
        let pair = [a.trim().parse::<f64>().ok()?, b.trim().parse().ok()?];
        pair.iter()
            .all(|n| (1.0..=65536.).contains(n))
            .then_some(pair)
    }
    pub(in crate::desktop) fn aspect_active(&self) -> bool {
        self.aspect.as_ref().is_some_and(|a| {
            self.ws.doc().is_some_and(|d| {
                a.entry == d.entry
                    && d.selection().len() == 1
                    && d.elements.get(d.node).is_some_and(|n| n.id == a.id)
            })
        })
    }
    pub(in crate::desktop) fn toggle_aspect(&mut self, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        if self.aspect_active() {
            self.aspect = None;
        } else if let Some(size) = self.aspect_size() {
            let d = self.ws.doc().unwrap();
            self.aspect = Some(Aspect {
                entry: d.entry,
                id: d.elements[d.node].id.clone(),
                size,
            });
        }
        cx.notify();
    }
    pub(in crate::desktop) fn pivot_options(
        &self,
        button: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = self.docks.menu == Some("pivot");
        let button = button
            .debug_selector(|| "pivot-options".into())
            .on_click(cx.listener(move |s, _, w, cx| {
                if s.leave(cx) {
                    s.docks.menu = (!open).then_some("pivot");
                    w.focus(&s.canvas_focus);
                    cx.notify();
                }
            }));
        if !open {
            return button;
        }
        let raw = self
            .staged_value("pivot")
            .or_else(|| {
                let d = self.ws.doc()?;
                d.elements
                    .get(d.node)?
                    .attrs
                    .get("pivot")
                    .map(String::as_str)
            })
            .unwrap_or("0,0");
        let current = raw
            .split_once(',')
            .and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)));
        let mut grid = div()
            .id("pivot-matrix")
            .absolute()
            .right_0()
            .top(px(21.))
            .p(px(4.))
            .w(px(88.))
            .flex()
            .flex_wrap()
            .gap(px(3.))
            .shadow_md()
            .occlude()
            .bg(rgb(0x272a30))
            .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                s.docks.menu = None;
                cx.notify();
            }));
        for i in 0usize..9 {
            let x = (i % 3) as f64 / 2.;
            let y = (i / 3) as f64 / 2.;
            let active = current == Some((x, y));
            grid = grid.child(
                div()
                    .id(("pivot-point", i))
                    .debug_selector(move || format!("pivot-point-{i}"))
                    .size(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .bg(rgb(if active { 0x386a9b } else { 0x41454b }))
                    .hover(|d| d.bg(rgb(0x507ca5)))
                    .child(div().size(px(6.)).rounded_full().bg(rgb(0xe3e8ee)))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.docks.menu = None;
                        if !active {
                            s.set_inline_choice("pivot", "0,0", &format!("{x},{y}"), w, cx);
                        }
                        cx.notify();
                    })),
            );
        }
        button.child(gpui::deferred(grid).with_priority(3))
    }
    pub(in crate::desktop) fn font_options(
        &self,
        field: Stateful<Div>,
        key: &'static str,
        current: &str,
        h: i32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = self.docks.menu == Some(key);
        let mut arrow = div()
            .id(("font-menu", usize::from(key == "fontSize")))
            .debug_selector(move || format!("choices-{key}"))
            .flex_none()
            .w(px(16.))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|d| d.bg(rgb(0x37556d)))
            .child("▾")
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |s, _, w, cx| {
                    cx.stop_propagation();
                    if s.leave(cx) {
                        s.docks.menu = (!open).then_some(key);
                        w.focus(&s.canvas_focus);
                        cx.notify();
                    }
                }),
            );
        if open {
            let choices: Vec<(String, String)> = if key == "fontSize" {
                [
                    8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 32, 36, 40, 48, 56, 64, 72,
                    96,
                ]
                .into_iter()
                .map(|size| (size.to_string(), size.to_string()))
                .collect()
            } else {
                let mut fonts = vec![("默认字体".into(), String::new())];
                for e in &self.ws.entries {
                    let kind = &self.ws.project.packages[e.package].info.resources[e.resource].kind;
                    if kind == "font" {
                        fonts.push((format!("工程 · {}", e.path), self.ws.resource_url(e)));
                    }
                }
                let mut names = cx.text_system().all_font_names();
                names.sort_unstable();
                names.dedup();
                fonts.extend(
                    names
                        .into_iter()
                        .filter(|n| !n.is_empty() && !n.chars().any(char::is_control))
                        .map(|n| (n.clone(), n)),
                );
                fonts
            };
            let mut menu = div()
                .id("font-presets")
                .absolute()
                .top(px(h as f32))
                .right_0()
                .w(px(if key == "font" { 222. } else { 80. }))
                .max_h(px(172.))
                .overflow_y_scroll()
                .shadow_md()
                .occlude()
                .bg(rgb(0x35383d))
                .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                    s.docks.menu = None;
                    cx.notify();
                }));
            for (i, (name, value)) in choices.into_iter().enumerate() {
                let selected = value == current;
                menu = menu.child(
                    div()
                        .id(("font-option", i))
                        .debug_selector(move || format!("pick-{key}-{i}"))
                        .h(px(22.))
                        .px_1()
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .when(selected, |d| d.bg(rgb(0x37556d)))
                        .hover(|d| d.bg(rgb(0x476585)))
                        .child(div().truncate().child(name))
                        .on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(move |s, _, w, cx| {
                                cx.stop_propagation();
                                s.docks.menu = None;
                                if !selected {
                                    s.set_inline_choice(
                                        key,
                                        if key == "fontSize" { "12" } else { "" },
                                        &value,
                                        w,
                                        cx,
                                    );
                                }
                                cx.notify();
                            }),
                        ),
                );
            }
            arrow = arrow.child(gpui::deferred(menu).with_priority(3));
        }
        field.child(arrow)
    }
}

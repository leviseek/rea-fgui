use super::*;
use std::{
    collections::HashMap,
    rc::{Rc, Weak},
};

// Input entities and shared actions paint independently of Editor::render.
#[derive(Default)]
struct Windows(HashMap<gpui::WindowId, Weak<Skin>>);
impl gpui::Global for Windows {}
impl Skin {
    pub(in crate::desktop) fn attach(self, window: &Window, cx: &mut App) -> Rc<Self> {
        let skin = Rc::new(self);
        let windows = &mut cx.default_global::<Windows>().0;
        windows.retain(|_, s| s.strong_count() > 0);
        windows.insert(window.window_handle().window_id(), Rc::downgrade(&skin));
        skin
    }
    pub(super) fn local_profile(&self) -> Div {
        // Local sessions use a circular silhouette in the UserInfo loader slot.
        let view = self.part("user_info", false);
        let [x, y, w, h] = view.rects["n138"];
        let ink = rgb(0xbfbfbf);
        div()
            .relative()
            .w(px(view.size[0] as f32))
            .h(px(view.size[1] as f32))
            .child(
                div()
                    .absolute()
                    .left(px(x as f32))
                    .top(px((y + (h - w) / 2) as f32))
                    .size(px(w as f32))
                    .rounded_full()
                    .border_1()
                    .border_color(ink)
                    .child(
                        div()
                            .absolute()
                            .top(px(3.))
                            .left(px(5.5))
                            .size(px(7.))
                            .rounded_full()
                            .bg(ink),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left(px(3.))
                            .w(px(12.))
                            .h(px(7.))
                            .rounded_full()
                            .bg(ink),
                    ),
            )
    }
    pub(in crate::desktop) fn layer_status(&self, key: &str, marked: bool) -> Div {
        let (icon, fallback) = match (key, marked) {
            (_, false) => ("layer_dot", "·"),
            ("locked", true) => ("layer_locked", "锁"),
            _ => ("layer_hidden", "隐"),
        };
        self.icons
            .get(icon)
            .map_or_else(|| div().child(fallback), |v| v.layer())
            .relative()
            .left(px(if key == "visible" { 1. } else { -1. }))
            .top(px(-1.))
    }
    pub(in crate::desktop) fn panel_icon(&self, kind: &str) -> Div {
        div()
            .flex_none()
            .size(px(16.))
            .when_some(self.icons.get(kind), |d, v| {
                d.child(
                    gpui::img(v.image.clone())
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain),
                )
            })
    }
    pub(in crate::desktop) fn icon(&self, kind: &str) -> Div {
        div().flex_none().size(px(18.)).when_some(
            self.icons
                .get(&kind.to_lowercase())
                .or_else(|| self.icons.get("misc")),
            |d, v| {
                d.child(
                    gpui::img(v.image.clone())
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain),
                )
            },
        )
    }
}
impl View {
    // Keep the two side rules at their native width. Stretching the full
    // file tab blends each one into the fill when the document name grows.
    pub(in crate::desktop) fn file_background(&self) -> Div {
        let [width, height] = self.size;
        let surface = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .overflow_hidden();
        if width < 3 {
            return surface.child(self.fill());
        }
        surface
            .child(self.region([0, 0, 1, height]))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .relative()
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .left(px(-3.))
                            .right(px(-3.))
                            .top_0()
                            .bottom_0()
                            .child(self.fill()),
                    ),
            )
            .child(self.region([width - 1, 0, 1, height]))
    }
    pub(in crate::desktop) fn fill(&self) -> impl IntoElement {
        gpui::img(self.image.clone())
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .object_fit(gpui::ObjectFit::Fill)
    }
    pub(in crate::desktop) fn region(&self, [x, y, w, h]: [i32; 4]) -> Div {
        div()
            .relative()
            .flex_none()
            .overflow_hidden()
            .w(px(w as f32))
            .h(px(h as f32))
            .child(
                self.layer()
                    .absolute()
                    .left(px(-x as f32))
                    .top(px(-y as f32)),
            )
    }
}
pub(crate) fn surface(key: &'static str, active: bool) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let Some(skin) = cx
                .try_global::<Windows>()
                .and_then(|m| m.0.get(&window.window_handle().window_id()))
                .and_then(Weak::upgrade)
            else {
                return;
            };
            let _ = window.paint_image(
                bounds,
                Default::default(),
                skin.part(key, active).image.clone(),
                0,
                false,
            );
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

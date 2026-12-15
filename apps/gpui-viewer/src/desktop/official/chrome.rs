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

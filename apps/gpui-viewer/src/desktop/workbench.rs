//! Shared desktop chrome. Fixed-size controls leave the remaining area to the scene.
use super::*;

pub(super) const BASE: u32 = 0x14151a;
pub(super) const PANEL: u32 = 0x212329;
pub(super) const RAISED: u32 = 0x292c34;
pub(super) const LINE: u32 = 0x373a44;
pub(super) const INK: u32 = 0xeaeaf1;
pub(super) const MUTED: u32 = 0xb1b5c4;
pub(super) const ACCENT: u32 = 0xb4acff;
pub(super) const SELECTED: u32 = 0x393659;
pub(super) const STAGE: u32 = 0x191a20;

pub(super) fn button(label: &'static str) -> Stateful<Div> {
    action(label, false)
}
pub(super) fn primary(label: &'static str) -> Stateful<Div> {
    action(label, true)
}
fn action(label: &'static str, emphasized: bool) -> Stateful<Div> {
    let (ink, base, hover, down) = if emphasized {
        (BASE, ACCENT, 0xcac4ff, 0xa39aee)
    } else {
        (INK, 0x343740, 0x474b58, SELECTED)
    };
    div()
        .id(label)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .h(px(28.))
        .px(px(10.))
        .rounded(px(5.))
        .text_size(px(13.))
        .text_color(rgb(ink))
        .whitespace_nowrap()
        .cursor_pointer()
        .bg(rgb(base))
        .hover(move |s| s.bg(rgb(hover)))
        .active(move |s| s.bg(rgb(down)))
        .relative()
        .child(
            div()
                .absolute()
                .size_full()
                .top_0()
                .left_0()
                .opacity(if emphasized { 0.24 } else { 0.72 })
                .child(super::official::surface("button", emphasized)),
        )
        .child(label)
}
pub(super) fn heading(label: String) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .h(px(36.))
        .px_3()
        .bg(rgb(RAISED))
        .relative()
        .child(super::official::surface("menu", false))
        .border_b_1()
        .border_color(rgb(LINE))
        .text_size(px(13.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(INK))
        .child(label)
}
pub(super) fn toolbar() -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .h(px(48.))
        .bg(rgb(PANEL))
        .border_b_1()
        .border_color(rgb(BASE))
}
pub(super) fn brand(title: &'static str) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .child(
            div()
                .text_color(rgb(ACCENT))
                .font_weight(gpui::FontWeight::BOLD)
                .text_size(px(16.))
                .child("REA"),
        )
        .child(div().text_color(rgb(MUTED)).text_size(px(13.)).child(title))
}
pub(super) fn rule() -> Div {
    div().w(px(1.)).h(px(18.)).mx_1().bg(rgb(LINE)).flex_none()
}
pub(super) fn section(title: &'static str) -> Div {
    div()
        .w_full()
        .mt_2()
        .pt_2()
        .border_t_1()
        .border_color(rgb(LINE))
        .text_size(px(12.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(MUTED))
        .child(title)
}

//! Compare at native resolution. View mode and marker opacity share the same mask.
mod regions;
use super::{button, div, render_image, rgb, Arc, Context, Div, Editor, RenderImage, Window};
use gpui::prelude::*;
use image::RgbaImage;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Compare,
    Overlay,
    Only,
}
pub(super) struct Difference {
    mode: Mode,
    strength: u8,
    changed: usize,
    total: usize,
    mask: Option<Arc<RenderImage>>,
    regions: regions::Regions,
}
impl Default for Difference {
    fn default() -> Self {
        Self {
            mode: Mode::Compare,
            strength: 70,
            changed: 0,
            total: 0,
            mask: None,
            regions: Default::default(),
        }
    }
}
fn make_mask(before: &RgbaImage, after: &RgbaImage) -> (usize, RgbaImage) {
    debug_assert_eq!(before.dimensions(), after.dimensions());
    let mut mask = RgbaImage::new(after.width(), after.height());
    let mut changed = 0;
    for ((a, b), pixel) in before.pixels().zip(after.pixels()).zip(mask.pixels_mut()) {
        // Ignore hidden RGB, but keep changes that make a pixel disappear.
        if a != b && (a[3] != 0 || b[3] != 0) {
            changed += 1;
            *pixel = image::Rgba([255, 183, 45, 255]);
        }
    }
    (changed, mask)
}
impl Difference {
    pub(super) fn update(&mut self, a: &RgbaImage, b: &RgbaImage) {
        let (changed, mask) = make_mask(a, b);
        self.changed = changed;
        self.total = mask.as_raw().len() / 4;
        self.regions.refresh(&mask);
        self.mask = Some(render_image(mask));
    }
    pub(super) fn release(&mut self, w: &mut Window, cx: &mut Context<Editor>) {
        if let Some(old) = self.mask.take() {
            cx.drop_image(old, Some(w));
        }
        self.changed = 0;
        self.regions.clear();
        self.total = 0;
    }
    pub(super) fn has_region(&self, at: [usize; 2]) -> bool {
        self.regions.hit(at).is_some()
    }
    pub(super) fn pick_region(&mut self, at: [usize; 2]) -> bool {
        self.regions.pick(at)
    }
    pub(super) fn region_outline(&self) -> Option<[u32; 4]> {
        self.regions.outline()
    }
    pub(super) fn current_region(&self) -> Option<usize> {
        self.regions.current_id()
    }
    pub(super) fn region_spans(
        &self,
        id: usize,
    ) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
        self.regions.spans(id)
    }
    pub(super) fn next_region(&mut self, backward: bool) -> Option<[usize; 2]> {
        self.regions.step(backward)
    }
    pub(super) fn active(&self) -> bool {
        self.mode != Mode::Compare
    }
    pub(super) fn layers(&self) -> (bool, Option<&Arc<RenderImage>>, f32) {
        (
            self.mode == Mode::Overlay,
            self.mask.as_ref(),
            f32::from(self.strength) / 100.,
        )
    }
    fn label(&self) -> String {
        let ratio = 100. * self.changed as f64 / self.total.max(1) as f64;
        let percent = if self.changed > 0 && ratio < 0.01 {
            "<0.01%".to_owned()
        } else {
            format!("{ratio:.2}%")
        };
        format!("变化 {} / {} 像素 · {percent}", self.changed, self.total)
    }
    pub(super) fn region_list(&self, cx: &mut Context<Editor>) -> gpui::Stateful<Div> {
        self.regions.list(cx)
    }
    pub(super) fn controls(&self, cx: &mut Context<Editor>) -> Div {
        let mut row = div().flex().flex_wrap().items_center().gap_1().text_xs();
        for (mode, label, id) in [
            (Mode::Compare, "原图对比", "skin-diff-off"),
            (Mode::Overlay, "高亮变化", "skin-diff-overlay"),
            (Mode::Only, "只看差异", "skin-diff-only"),
        ] {
            row = row.child(
                button(label)
                    .debug_selector(move || id.into())
                    .when(self.mode == mode, |d| d.bg(rgb(0x30668f)))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if let Some(p) = v.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) {
                            p.viewport.stop();
                            p.difference.mode = mode;
                            cx.notify();
                        }
                    })),
            );
        }
        if self.active() {
            row = row.child("强度");
            for (strength, label) in [(35, "35%"), (70, "70%"), (100, "100%")] {
                row = row.child(
                    button(label)
                        .debug_selector(move || format!("skin-strength-{strength}"))
                        .when(self.strength == strength, |d| d.bg(rgb(0x30668f)))
                        .on_click(cx.listener(move |v, _, _, cx| {
                            if let Some(p) = v.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) {
                                p.difference.strength = strength;
                                cx.notify();
                            }
                        })),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(row)
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0xffcf83))
                    .child(self.label()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0xbcd9ed))
                    .child(self.regions.label()),
            )
    }
}
#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn skin_diff(&self, index: usize) -> (String, bool, u8, [u8; 4]) {
        let d = &self
            .batch_skin
            .as_ref()
            .unwrap()
            .plan
            .as_ref()
            .unwrap()
            .difference;
        let bytes = d.mask.as_ref().unwrap().as_bytes(0).unwrap();
        (
            d.label(),
            d.mode == Mode::Only,
            d.strength,
            bytes[index * 4..index * 4 + 4].try_into().unwrap(),
        )
    }
}
#[cfg(test)]
#[test]
fn skin_difference_transparency() {
    let a = RgbaImage::from_raw(
        4,
        1,
        vec![1, 2, 3, 0, 1, 2, 3, 1, 1, 2, 3, 255, 1, 2, 3, 70],
    )
    .unwrap();
    let b = RgbaImage::from_raw(
        4,
        1,
        vec![4, 5, 6, 0, 1, 2, 3, 0, 1, 2, 3, 255, 1, 2, 4, 70],
    )
    .unwrap();
    let (n, mask) = make_mask(&a, &b);
    assert_eq!(n, 2);
    assert_eq!(
        mask.pixels().map(|p| p[3]).collect::<Vec<_>>(),
        [0, 255, 0, 255]
    );
    assert!(Difference {
        changed: 1,
        total: 100000,
        ..Default::default()
    }
    .label()
    .contains("<0.01%"));
}

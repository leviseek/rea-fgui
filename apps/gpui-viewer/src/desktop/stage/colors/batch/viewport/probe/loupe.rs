//! Compare neighboring source pixels. Each cell is a solid quad, never a filtered texture.
use super::{div, px, read, rgb, Color, Context, Div, Editor, Layout, Pixel, Plan, Rect, Window};
use crate::desktop::stage::button;
use gpui::{fill, point, prelude::*, rgba, size, Bounds};

#[derive(Clone, Copy, Default)]
pub(in crate::desktop::stage::colors::batch::viewport) enum Loupe {
    #[default]
    Off,
    X8,
    X16,
    X32,
}
impl Loupe {
    fn scale(self) -> usize {
        match self {
            Self::Off => 0,
            Self::X8 => 8,
            Self::X16 => 16,
            Self::X32 => 32,
        }
    }
}
// A clipped neighborhood retains its center; out-of-image cells stay blank.
fn source(
    [x, y]: Pixel,
    [width, height]: Pixel,
    col: usize,
    row: usize,
    radius: usize,
) -> Option<Pixel> {
    let x = (x + col).checked_sub(radius)?;
    let y = (y + row).checked_sub(radius)?;
    (x < width && y < height).then_some([x, y])
}
fn square(w: &mut Window, x: f32, y: f32, side: f32, color: gpui::Rgba) {
    w.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(side), px(side))),
        color,
    ));
}
fn cell(w: &mut Window, x: f32, y: f32, step: f32, color: Color, center: bool) {
    let inset = if center {
        square(w, x, y, step, rgb(0x080d14));
        square(w, x + 1., y + 1., step - 2., rgb(0xffd06a));
        2.
    } else {
        0.
    };
    let (x, y) = (x + inset, y + inset);
    let side = step - if center { 4. } else { 1. };
    if color[3] < 255 {
        square(w, x, y, side, rgb(0x78828e));
        let h = (side / 2.).floor();
        square(w, x, y, h, rgb(0xc9cfd5));
        square(w, x + h, y + h, side - h, rgb(0xc9cfd5));
    }
    square(w, x, y, side, rgba(u32::from_be_bytes(color)));
}
impl Plan {
    pub(in crate::desktop::stage::colors::batch::viewport) fn loupe_controls(
        &self,
        cx: &mut Context<Editor>,
    ) -> Div {
        let mut row = div()
            .flex()
            .items_center()
            .gap_1()
            .text_xs()
            .child("放大镜");
        for (mode, label) in [
            (Loupe::Off, "关"),
            (Loupe::X8, "8×"),
            (Loupe::X16, "16×"),
            (Loupe::X32, "32×"),
        ] {
            let n = mode.scale();
            row = row.child(
                button(label)
                    .debug_selector(move || format!("skin-loupe-{n}"))
                    .when(self.viewport.loupe.scale() == n, |d| d.bg(rgb(0x30668f)))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if let Some(plan) = v.skin_plan() {
                            plan.viewport.loupe = mode;
                            cx.notify();
                        }
                    })),
            );
        }
        row.child("左：前   右：后")
    }
    pub(in crate::desktop::stage::colors::batch::viewport) fn loupe_view(
        &self,
        area: Div,
        layout: Layout,
    ) -> Div {
        let step = self.viewport.loupe.scale();
        let (Some(at), Some(before), Some(after)) =
            (self.probe.at, self.before.as_ref(), self.image.as_ref())
        else {
            return area;
        };
        if step == 0 {
            return area;
        }
        let frames = [before.clone(), after.clone()];
        let view = self.viewport;
        area.child(
            div().absolute().inset_0().child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds: Rect, _, w, _| {
                        let width = f32::from(bounds.size.width);
                        let height = f32::from(bounds.size.height);
                        let limit = ((width - 20.) / 2.).min(height - 12.).min(176.);
                        if limit < step as f32 {
                            return;
                        }
                        let radius = ((limit as usize / step) - 1) / 2;
                        let side = ((radius * 2 + 1) * step) as f32;
                        let lens_w = 2. * side + 16.;
                        let lens_h = side + 8.;
                        let pane = layout.pane(bounds, false);
                        let dest = layout.destination(pane, view);
                        let [iw, ih] = layout.image;
                        let dims = [iw as usize, ih as usize];
                        let sx = f32::from(dest.origin.x - bounds.origin.x)
                            + (at[0] as f32 + 0.5) * f32::from(dest.size.width) / iw;
                        let sy = f32::from(dest.origin.y - bounds.origin.y)
                            + (at[1] as f32 + 0.5) * f32::from(dest.size.height) / ih;
                        // Favor a vertical offset so the corresponding pixel in both panes stays visible.
                        let left = (sx - lens_w / 2.).clamp(0., width - lens_w);
                        let (x, y) = if sy + 14. + lens_h <= height {
                            (left, sy + 14.)
                        } else if sy >= lens_h + 14. {
                            (left, sy - lens_h - 14.)
                        } else {
                            (
                                if sx < width / 2. { width - lens_w } else { 0. },
                                (sy - lens_h / 2.).clamp(0., height - lens_h),
                            )
                        };
                        let x = (f32::from(bounds.origin.x) + x).round();
                        let y = (f32::from(bounds.origin.y) + y.clamp(0., height - lens_h)).round();
                        let outline =
                            Bounds::new(point(px(x), px(y)), size(px(lens_w), px(lens_h)));
                        w.paint_quad(fill(outline, rgb(0x0b1119)));
                        for (i, frame) in frames.iter().enumerate() {
                            let start = x + 4. + (side + 8.) * i as f32;
                            for row in 0..=radius * 2 {
                                for col in 0..=radius * 2 {
                                    if let Some(color) = source(at, dims, col, row, radius)
                                        .and_then(|p| read(frame, dims[0], p))
                                    {
                                        cell(
                                            w,
                                            start + (col * step) as f32,
                                            y + 4. + (row * step) as f32,
                                            step as f32,
                                            color,
                                            col == radius && row == radius,
                                        );
                                    }
                                }
                            }
                        }
                    },
                )
                .size_full(),
            ),
        )
    }
}
#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn skin_loupe(&self) -> usize {
        self.batch_skin
            .as_ref()
            .unwrap()
            .plan
            .as_ref()
            .unwrap()
            .viewport
            .loupe
            .scale()
    }
}
#[test]
fn skin_loupe_edges_keep_sample_centered() {
    for radius in [2, 5, 10] {
        for at in [[0, 0], [2, 0], [0, 1], [2, 1]] {
            let mut found = Vec::new();
            for row in 0..=2 * radius {
                for col in 0..=2 * radius {
                    if let Some(xy) = source(at, [3, 2], col, row, radius) {
                        found.push(xy);
                    }
                }
            }
            assert_eq!(found, [[0, 0], [1, 0], [2, 0], [0, 1], [1, 1], [2, 1]]);
            assert_eq!(source(at, [3, 2], radius, radius, radius), Some(at));
        }
    }
}

use super::{coords, div, outline, point, px, rgb, size, Bounds, Div, Stage, Transform, Workspace};
use gpui::prelude::*;

type Rect = [i32; 4];
const COLOR: u32 = 0xffca72;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading {
    Gap([i32; 2]),
    Margins([i32; 4]), // left, top, right, bottom
}
#[derive(Clone, Copy)]
pub(super) struct Measurement {
    selection: Rect,
    reference: Rect,
    pub reading: Reading,
}
fn envelope(rects: impl Iterator<Item = Rect>) -> Option<Rect> {
    rects.reduce(|mut a, b| {
        for i in 0..2 {
            let end = (a[i] + a[i + 2]).max(b[i] + b[i + 2]);
            a[i] = a[i].min(b[i]);
            a[i + 2] = end - a[i];
        }
        a
    })
}
fn pair(raw: &str) -> Option<[i32; 2]> {
    let (a, b) = raw.split_once(',')?;
    let parse = |v: &str| {
        v.trim()
            .parse::<f32>()
            .ok()
            .filter(|n| n.abs() <= 65536.)
            .map(|n| n.round() as i32)
    };
    Some([parse(a)?, parse(b)?])
}
impl Stage {
    pub(in crate::desktop) fn end_measure(&mut self) -> bool {
        std::mem::take(&mut self.measuring)
    }
    pub(super) fn measurement(&self, ws: &Workspace) -> Option<Measurement> {
        if !self.measuring || self.gesture.is_some() || self.hand_active() {
            return None;
        }
        let pos = self.pointer?;
        let p = point(px(pos[0]), px(pos[1]));
        let b = self.bounds.get();
        if !b.contains(&p) || self.map_at(p).is_some() {
            return None;
        }
        if self.rulers && (0..2).any(|i| pos[i] - coords(b.origin)[i] < super::rulers::BAND[i]) {
            return None;
        }
        let doc = ws.doc()?;
        let bounds =
            |indices: Vec<usize>| envelope(indices.into_iter().filter_map(|i| self.hits.rect(i)));
        let selection = bounds(doc.visual_selection())?;
        let [x, y] = self.transform().local(pos);
        if let Some(i) = doc
            .canvas_hit(&self.hits, x, y)
            .filter(|&i| !doc.selection().contains(&i))
        {
            let target = bounds(doc.visual_indices(&[i]))?;
            return Some(Measurement::new(selection, target, false));
        }
        let parent = if let Some(group) = doc.opened_group() {
            let (index, node) = doc
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .enumerate()
                .find(|(_, e)| e.kind == "group" && e.id == group)?;
            match (
                node.attrs.get("xy").and_then(|v| pair(v)),
                node.attrs.get("size").and_then(|v| pair(v)),
            ) {
                (Some([x, y]), Some([w, h])) if w > 0 && h > 0 => [x, y, w, h],
                _ => bounds(doc.visual_indices(&[index]))?,
            }
        } else {
            [0, 0, self.image[0] as i32, self.image[1] as i32]
        };
        Some(Measurement::new(selection, parent, true))
    }
}
impl Measurement {
    fn new(a: Rect, b: Rect, parent: bool) -> Self {
        let reading = if parent {
            Reading::Margins([
                a[0] - b[0],
                a[1] - b[1],
                b[0] + b[2] - a[0] - a[2],
                b[1] + b[3] - a[1] - a[3],
            ])
        } else {
            Reading::Gap(
                [0, 1].map(|i| (a[i].max(b[i]) - (a[i] + a[i + 2]).min(b[i] + b[i + 2])).max(0)),
            )
        };
        Self {
            selection: a,
            reference: b,
            reading,
        }
    }
    pub fn label(self, rulers: bool) -> Div {
        let [left, top] = if rulers {
            super::rulers::BAND
        } else {
            [0., 0.]
        };
        let label = match self.reading {
            Reading::Gap([x, y]) => format!("水平 {x} px    垂直 {y} px"),
            Reading::Margins([l, t, r, b]) => format!("左 {l}    上 {t}    右 {r}    下 {b}  px"),
        };
        div()
            .absolute()
            .left(px(left + 8.))
            .top(px(top + 8.))
            .px_2()
            .py_1()
            .rounded_sm()
            .bg(rgb(0x29241e))
            .text_color(rgb(COLOR))
            .text_xs()
            .child(label)
    }
    pub fn paint(self, t: Transform, window: &mut gpui::Window) {
        let a = self.selection.map(|n| n as f32);
        let b = self.reference.map(|n| n as f32);
        window.paint_quad(outline(t.rect(b), rgb(COLOR), Default::default()));
        for i in 0..2 {
            let j = 1 - i;
            let mut line = |from: f32, to: f32, lane: f32| {
                let p = t.origin[i] + from.min(to) * t.scale;
                let length = (to - from).abs() * t.scale;
                if length < 1. {
                    return;
                }
                let q = t.origin[j] + lane * t.scale;
                let mut paint = |u, v, w, h| {
                    let [x, y, w, h] = if i == 0 { [u, v, w, h] } else { [v, u, h, w] };
                    window.paint_quad(gpui::fill(
                        Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
                        rgb(COLOR),
                    ));
                };
                paint(p, q, length, 1.);
                for x in [p, p + length] {
                    paint(x, q - 3., 1., 7.);
                }
            };
            match self.reading {
                Reading::Margins(_) => {
                    let lane = a[j] + a[j + 2] / 2.;
                    line(b[i], a[i], lane);
                    line(a[i] + a[i + 2], b[i] + b[i + 2], lane);
                }
                Reading::Gap(gap) if gap[i] > 0 => {
                    let start = (a[i] + a[i + 2]).min(b[i] + b[i + 2]);
                    let end = a[i].max(b[i]);
                    // For diagonally separated rectangles join the two nearest corners with an L.
                    let lane = if gap[j] > 0 {
                        let side = if i == 0 { a } else { b };
                        if side[j] < a[j].max(b[j]) {
                            side[j] + side[j + 2]
                        } else {
                            side[j]
                        }
                    } else {
                        (a[j].max(b[j]) + (a[j] + a[j + 2]).min(b[j] + b[j + 2])) / 2.
                    };
                    line(start, end, lane);
                }
                _ => {}
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measurement_projects_edges_and_keeps_signed_margins() {
        let a = [5, 15, 30, 20];
        for (b, gap) in [
            ([45, 60, 10, 10], [10, 25]),
            ([-15, 16, 10, 8], [10, 0]),
            ([10, 35, 10, 8], [0, 0]),
            ([10, 20, 4, 5], [0, 0]),
        ] {
            assert_eq!(Measurement::new(a, b, false).reading, Reading::Gap(gap));
            assert_eq!(Measurement::new(b, a, false).reading, Reading::Gap(gap));
        }
        assert_eq!(
            Measurement::new(a, [10, 10, 40, 20], true).reading,
            Reading::Margins([-5, 5, 15, -5])
        );
    }
}

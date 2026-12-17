use super::{div, point, px, rgb, size, Bounds, Div, Pixels, Transform};
use gpui::prelude::*;

type Rect = [i32; 4];
const SNAP_PX: f32 = 5.;

#[derive(Default)]
pub(super) struct Guides {
    axes: [Vec<i32>; 2],
    peers: Vec<Rect>,
    rulers: [Vec<i32>; 2],
    grid: Option<i32>,
}
#[derive(Default, Clone, Copy)]
pub(super) struct Feedback {
    pub lines: [Option<i32>; 2],
    pub spacing: [Option<Spacing>; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Spacing {
    // Two equal intervals on the same row/column, in design pixels.
    starts: [i32; 2],
    pub gap: i32,
    lane: i32,
}
fn anchors(r: Rect, i: usize) -> [i32; 3] {
    [r[i], r[i] + r[i + 2] / 2, r[i] + r[i + 2]]
}
impl Guides {
    pub fn new(peers: Vec<Rect>, image: [f32; 2]) -> Self {
        let mut axes = [Vec::new(), Vec::new()];
        let canvas = [0, 0, image[0] as i32, image[1] as i32];
        for rect in std::iter::once(canvas).chain(peers.iter().copied()) {
            for (i, axis) in axes.iter_mut().enumerate() {
                axis.extend(anchors(rect, i));
            }
        }
        Self {
            axes,
            peers,
            ..Default::default()
        }
    }
    pub fn with_rulers(mut self, lines: &[Vec<i32>; 2]) -> Self {
        self.rulers = lines.clone();
        self
    }
    pub fn with_grid(mut self, step: i32) -> Self {
        self.grid = (step > 0).then_some(step);
        self
    }
    pub fn snap(
        &self,
        rect: Rect,
        mut delta: [i32; 2],
        edge: [i32; 2],
        scale: f32,
    ) -> ([i32; 2], Feedback) {
        let raw = delta;
        let mut grid_won = [false; 2];
        let mut feedback = Feedback::default();
        for i in 0..2 {
            if edge != [0, 0] && edge[i] == 0 {
                delta[i] = 0;
            }
            if delta[i] == 0 {
                continue;
            }
            // Compare screen distance first, then intentional guides, peer alignment,
            // equal spacing and finally grid. Grid moves the leading edge, not the center.
            let mut best = (SNAP_PX, u8::MAX);
            let mut offer = |a: i32, guide: i32, rank: u8| {
                let correction = guide - a - raw[i];
                let distance = correction.abs() as f32 * scale;
                if distance < SNAP_PX && (distance, rank) < best {
                    best = (distance, rank);
                    delta[i] = guide - a;
                    feedback.lines[i] = Some(guide);
                }
            };
            for (k, a) in anchors(rect, i).into_iter().enumerate() {
                if edge != [0, 0] && k as i32 != edge[i] + 1 {
                    continue;
                }
                for &guide in &self.rulers[i] {
                    offer(a, guide, 0);
                }
                for (index, &guide) in self.axes[i].iter().enumerate() {
                    let same_kind = (index % 3 == 1) == (k == 1);
                    offer(a, guide, if same_kind { 1 } else { 2 });
                }
                if let Some(step) = self.grid.filter(|_| edge != [0, 0] || k == 0) {
                    let v = a + raw[i];
                    let line = (v + step / 2).div_euclid(step) * step;
                    offer(a, line, 4);
                }
            }
            grid_won[i] = best.1 == 4;
        }
        if edge != [0, 0] || raw == [0, 0] {
            return (delta, feedback);
        }
        // Compare spacing with alignment against the same unsnapped pointer. Never move a locked axis.
        for i in 0..2 {
            if raw[i] == 0 {
                continue;
            }
            let mut moved = [rect[0] + delta[0], rect[1] + delta[1], rect[2], rect[3]];
            moved[i] = rect[i] + raw[i];
            if let Some((adjust, _)) = self.spacing(moved, i) {
                if (adjust.abs() as f32) * scale >= SNAP_PX {
                    continue;
                }
                let distance = (delta[i] - raw[i]).abs();
                if feedback.lines[i].is_none()
                    || adjust.abs() < distance
                    || (grid_won[i] && adjust.abs() == distance)
                {
                    delta[i] = raw[i] + adjust;
                    feedback.lines[i] = None;
                }
            }
        }
        // Resolve labels at the final position: the perpendicular snap may change the row.
        let moved = [rect[0] + delta[0], rect[1] + delta[1], rect[2], rect[3]];
        for i in 0..2 {
            if raw[i] != 0 {
                if let Some((0, spacing)) = self.spacing(moved, i) {
                    feedback.spacing[i] = Some(spacing);
                }
            }
        }
        (delta, feedback)
    }
    // Sweep immediate neighbours only; a containing background is not a gap boundary.
    fn spacing(&self, moving: Rect, i: usize) -> Option<(i32, Spacing)> {
        let j = 1 - i;
        let start = moving[i];
        let end = start + moving[i + 2];
        let overlaps = |r: &&Rect| r[j] < moving[j] + moving[j + 2] && r[j] + r[j + 2] > moving[j];
        let peers = self.peers.iter().filter(overlaps);
        let left = peers
            .clone()
            .filter(|r| r[i] + r[i + 2] <= start)
            .max_by_key(|r| r[i] + r[i + 2]);
        let right = peers.clone().filter(|r| r[i] >= end).min_by_key(|r| r[i]);
        let mut best = None;
        let mut propose = |a: &Rect, b: &Rect, adjust: i32, starts: [i32; 2], gap: i32| {
            let lo = moving[j].max(a[j]).max(b[j]);
            let hi = (moving[j] + moving[j + 2])
                .min(a[j] + a[j + 2])
                .min(b[j] + b[j + 2]);
            if gap <= 0
                || lo >= hi
                || best.is_some_and(|(d, _): (i32, Spacing)| d.abs() <= adjust.abs())
            {
                return;
            }
            best = Some((
                adjust,
                Spacing {
                    starts,
                    gap,
                    lane: lo + (hi - lo) / 2,
                },
            ));
        };
        if let (Some(a), Some(b)) = (left, right) {
            let p = a[i] + a[i + 2];
            let free = b[i] - p - moving[i + 2];
            // Integer deltas cannot divide an odd remainder evenly.
            if free % 2 == 0 {
                let gap = free / 2;
                propose(a, b, p + gap - start, [p, b[i] - gap], gap);
            }
        }
        if let Some(b) = left {
            if let Some(a) = peers
                .clone()
                .filter(|r| r[i] + r[i + 2] <= b[i])
                .max_by_key(|r| r[i] + r[i + 2])
            {
                let p = a[i] + a[i + 2];
                let q = b[i] + b[i + 2];
                let gap = b[i] - p;
                let d = q + gap - start;
                if right.is_none_or(|r| end + d <= r[i]) {
                    propose(a, b, d, [p, q], gap);
                }
            }
        }
        if let Some(a) = right {
            let p = a[i] + a[i + 2];
            if let Some(b) = peers.filter(|r| r[i] >= p).min_by_key(|r| r[i]) {
                let gap = b[i] - p;
                let d = a[i] - gap - end;
                if left.is_none_or(|r| start + d >= r[i] + r[i + 2]) {
                    propose(a, b, d, [a[i] - gap, p], gap);
                }
            }
        }
        best
    }
}

impl Spacing {
    pub fn paint(self, axis: usize, t: Transform, window: &mut gpui::Window) {
        let lane = t.origin[1 - axis] + self.lane as f32 * t.scale;
        let length = self.gap as f32 * t.scale;
        let mut draw = |x, y, w, h| {
            let [x, y, w, h] = if axis == 0 {
                [x, y, w, h]
            } else {
                [y, x, h, w]
            };
            window.paint_quad(gpui::fill(
                Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
                rgb(0xff8ed0),
            ));
        };
        for start in self.starts {
            let p = t.origin[axis] + start as f32 * t.scale;
            draw(p, lane, length, 1.);
            for x in [p, p + length] {
                draw(x, lane - 3., 1., 7.);
            }
        }
    }
    pub fn labels(self, axis: usize, t: Transform, b: Bounds<Pixels>) -> Vec<Div> {
        let label = format!("{} px", self.gap);
        let width = label.len() as f32 * 7. + 10.;
        let height = 18.;
        let lane = t.origin[1 - axis] + self.lane as f32 * t.scale;
        let mut labels = vec![];
        for start in self.starts {
            let mid = t.origin[axis] + (start as f32 + self.gap as f32 / 2.) * t.scale;
            let (x, y) = if axis == 0 {
                (mid - width / 2., lane - height - 5.)
            } else {
                (lane + 5., mid - height / 2.)
            };
            if !labels.is_empty()
                && (self.starts[1] - self.starts[0]) as f32 * t.scale
                    < (if axis == 0 { width } else { height }) + 3.
            {
                break;
            }
            let x = x - f32::from(b.origin.x);
            let y = y - f32::from(b.origin.y);
            let w = f32::from(b.size.width);
            let h = f32::from(b.size.height);
            if x + width < 0. || y + height < 0. || x > w || y > h {
                continue;
            }
            labels.push(
                div()
                    .absolute()
                    .left(px(x.clamp(0., (w - width).max(0.))))
                    .top(px(y.clamp(0., (h - height).max(0.))))
                    .w(px(width))
                    .h(px(height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .bg(rgb(0x45213b))
                    .text_color(rgb(0xffc8eb))
                    .text_size(px(11.))
                    .child(label.clone()),
            );
        }
        labels
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_uses_design_origin_and_defers_on_ties() {
        let rect = [0, 0, 20, 20];
        let grid = Guides::new(vec![], [400., 300.]).with_grid(16);
        assert_eq!(grid.snap(rect, [30, -34], [0, 0], 2.).0, [32, -32]);
        assert_eq!(grid.snap(rect, [30, 0], [0, 0], 3.).0, [30, 0]);
        assert_eq!(grid.snap(rect, [11, 3], [1, 0], 1.).0, [12, 0]);
        let peers = Guides::new(vec![[36, 50, 20, 20]], [400., 300.]).with_grid(16);
        assert_eq!(peers.snap(rect, [34, 0], [0, 0], 1.).0, [36, 0]);
        let marked = peers.with_rulers(&[vec![32], vec![]]);
        assert_eq!(marked.snap(rect, [34, 0], [0, 0], 1.).0, [32, 0]);
        assert_eq!(marked.snap(rect, [35, 0], [0, 0], 1.).0, [36, 0]);
        let row = Guides::new(vec![[0, 0, 10, 20], [20, 0, 10, 20]], [400., 300.]).with_grid(36);
        assert_eq!(row.snap(rect, [38, 0], [0, 0], 1.).0, [40, 0]);
    }
    #[test]
    fn spacing_centers_unequal_peers_and_extends_both_ends() {
        let g = Guides::new(vec![[30, 10, 20, 20], [110, 15, 30, 30]], [500., 400.]);
        let r = [10, 20, 20, 12];
        let (delta, info) = g.snap(r, [58, 0], [0, 0], 2.);
        assert_eq!(delta, [60, 0]);
        assert_eq!(
            info.spacing[0],
            Some(Spacing {
                starts: [50, 90],
                gap: 20,
                lane: 25
            })
        );
        for (dx, expected) in [(-57, -60), (188, 190)] {
            let (delta, info) = g.snap(r, [dx, 0], [0, 0], 1.);
            assert_eq!(delta, [expected, 0]);
            assert_eq!(info.spacing[0].unwrap().gap, 60);
        }
        assert_eq!(g.snap(r, [58, 0], [0, 0], 3.).0, [58, 0]);
        assert_eq!(g.snap(r, [58, 0], [1, 0], 1.).1.spacing, [None; 2]);
    }
    #[test]
    fn spacing_rejects_odd_remainders_disjoint_lanes_and_nearer_alignment() {
        let r = [20, 10, 12, 20];
        let snap = |peers| Guides::new(peers, [400., 500.]).snap(r, [0, 58], [0, 0], 1.);
        let a = [10, 30, 20, 20];
        let b = [15, 110, 30, 30];
        assert_eq!(snap(vec![a, b]).0, [0, 60]);
        for peers in [vec![a, [15, 111, 30, 30]], vec![a, [30, 110, 30, 30]]] {
            let (delta, info) = snap(peers);
            assert_eq!(delta, [0, 58]);
            assert_eq!(info.spacing, [None; 2]);
        }
        let (delta, info) = snap(vec![a, b, [90, 69, 10, 30]]);
        assert_eq!(delta, [0, 59]);
        assert_eq!(info.lines[1], Some(69));
        assert_eq!(info.spacing, [None; 2]);
    }
}

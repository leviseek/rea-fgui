//! Compare edge profiles at source and target pixel centres. These are risk markers,
//! not a GPU readback. Scan only neighbouring slice strips, never a full target bitmap.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Alpha,
    Texture,
}
#[derive(Clone, Copy, Debug)]
pub(in crate::desktop::pickers::assist) struct Mark {
    axis: usize,
    cut: i32,
    lo: i32,
    hi: i32,
    kind: Kind,
}
impl Mark {
    fn rect(self, v: Placement) -> Rect {
        let k = v.scale;
        let x = px(self.cut as f32 * k);
        let off = px(self.lo as f32 * k);
        let span = px((self.hi - self.lo) as f32 * k).max(px(5.));
        if self.axis == 0 {
            Rect::new(
                point(v.rect.left() + x - px(2.), v.rect.top() + off),
                size(px(4.), span),
            )
        } else {
            Rect::new(
                point(v.rect.left() + off, v.rect.top() + x - px(2.)),
                size(span, px(4.)),
            )
        }
    }
    pub(in crate::desktop::pickers::assist) fn paint(self, w: &mut Window, v: Placement) {
        let color = if self.kind == Kind::Alpha {
            0xff699e
        } else {
            0xffbf4b
        };
        w.paint_quad(gpui::fill(self.rect(v), rgb(color)));
    }
    pub(super) fn hit(self, v: Placement, pt: Point<Pixels>) -> bool {
        let r = self.rect(v);
        pt.x >= r.left() - px(4.)
            && pt.x <= r.right() + px(4.)
            && pt.y >= r.top() - px(4.)
            && pt.y <= r.bottom() + px(4.)
    }
    pub(super) fn focus(self, v: Placement, target: [i32; 2], zoom: u8) -> Placement {
        let mut out = Placement::fit(v.area, target);
        out.scale *= zoom as f32;
        let mut pos = [0.; 2];
        pos[self.axis] = self.cut as f32;
        pos[1 - self.axis] = (self.lo + self.hi) as f32 * 0.5;
        let mid = v.area.center();
        out.rect = Rect::new(
            point(
                mid.x - px(pos[0] * out.scale),
                mid.y - px(pos[1] * out.scale),
            ),
            size(
                px(target[0] as f32 * out.scale),
                px(target[1] as f32 * out.scale),
            ),
        );
        out
    }
}
#[derive(Default)]
pub(super) struct Cache(std::cell::RefCell<Option<([i32; 2], [i32; 4], Rc<Vec<Mark>>)>>);
impl Cache {
    pub(super) fn marks(
        &self,
        frame: &RenderImage,
        src: [i32; 2],
        target: [i32; 2],
        grid: [i32; 4],
    ) -> Rc<Vec<Mark>> {
        // The comparison owns a single immutable frame for its entire lifetime.
        if let Some((t, g, m)) = &*self.0.borrow() {
            if *t == target && *g == grid {
                return m.clone();
            }
        }
        let m = Rc::new(scan(
            frame.as_bytes(0).unwrap_or_default(),
            src,
            target,
            grid,
        ));
        self.0.replace(Some((target, grid, m.clone())));
        m
    }
}
pub(in crate::desktop::pickers) fn counts(
    bytes: &[u8],
    src: [i32; 2],
    target: [i32; 2],
    grid: [i32; 4],
) -> [usize; 2] {
    let marks = scan(bytes, src, target, grid);
    let alpha = marks.iter().filter(|m| m.kind == Kind::Alpha).count();
    [alpha, marks.len() - alpha]
}
pub(in crate::desktop::pickers::assist) fn preview_marks(
    frame: &RenderImage,
    src: [i32; 2],
    target: [i32; 2],
    grid: [i32; 4],
) -> Vec<Mark> {
    scan(frame.as_bytes(0).unwrap_or_default(), src, target, grid)
}
fn diff(p: &[u8], q: &[u8]) -> [i32; 2] {
    let alpha = i32::from(p[3].abs_diff(q[3]));
    let mut color = 0;
    for k in 0..3 {
        color = color.max(
            (i32::from(p[k]) * i32::from(p[3]) - i32::from(q[k]) * i32::from(q[3])).abs() / 255,
        );
    }
    [alpha, color]
}
fn scan(bytes: &[u8], src: [i32; 2], target: [i32; 2], grid: [i32; 4]) -> Vec<Mark> {
    let mut out: Vec<Mark> = Vec::new();
    if src == target || bytes.len() != src[0] as usize * src[1] as usize * 4 {
        return out;
    }
    let slices = fgui_render::nine_slice(
        src.map(f64::from),
        target.map(f64::from),
        grid.map(f64::from),
    );
    for axis in 0..2 {
        if src[axis] == target[axis] {
            continue;
        }
        let other = 1 - axis;
        let pixel = |u: i32, v: i32| {
            let (x, y) = if axis == 0 { (u, v) } else { (v, u) };
            let at = 4 * (y as usize * src[0] as usize + x as usize);
            &bytes[at..at + 4]
        };
        for left in &slices {
            let a = left.target.map(|n| n as i32);
            let cut = a[axis] + a[axis + 2];
            if cut >= target[axis] {
                continue;
            }
            let Some(right) = slices
                .iter()
                .find(|r| r.target[axis] == cut as f64 && r.target[other] == a[other] as f64)
            else {
                continue;
            };
            let end = (a[other] + a[other + 2]).min(target[other]);
            let step = ((end - a[other] + 1023) / 1024).max(1);
            let map = |s: &fgui_render::Slice, k: usize, t: i32| {
                let n =
                    ((t as f64 + 0.5 - s.target[k]) * s.source[k + 2] / s.target[k + 2]).floor();
                (s.source[k] + n) as i32
            };
            let x = map(left, axis, cut - 1);
            let y = map(right, axis, cut);
            let before = (left.source[axis] + left.source[axis + 2]) as i32 - 1;
            let after = right.source[axis] as i32;
            for v in (a[other]..end).step_by(step as usize) {
                let row = map(left, other, v);
                let at = |u| pixel(u, row);
                let actual = diff(at(x), at(y));
                let original = if after == before + 1 {
                    diff(at(before), at(after))
                } else {
                    [0; 2]
                };
                let mut delta = [actual[0] - original[0], actual[1] - original[1]];
                // A one-pixel trough or coloured stripe just inside the stretch zone
                // can widen even when the immediate boundary contrast stays unchanged.
                for (s, dir, edge, outer) in [(right, 1, y, x), (left, -1, x, y)] {
                    if s.source[axis + 2] < 2. || s.target[axis + 2] <= s.source[axis + 2] {
                        continue;
                    }
                    let next = map(s, axis, if dir == 1 { cut + 1 } else { cut - 2 });
                    if next != edge {
                        continue;
                    }
                    let inside = diff(at(edge), at(edge + dir));
                    let baseline = diff(at(outer), at(edge + dir));
                    for k in 0..2 {
                        delta[k] = delta[k].max(actual[k].min(inside[k]) - baseline[k]);
                    }
                }
                let kind = if delta[0] >= 60 {
                    Kind::Alpha
                } else if delta[1] >= 76 {
                    Kind::Texture
                } else {
                    continue;
                };
                let hi = (v + step).min(end);
                if let Some(last) = out
                    .last_mut()
                    .filter(|m| m.axis == axis && m.cut == cut && m.kind == kind && m.hi == v)
                {
                    last.hi = hi;
                } else {
                    out.push(Mark {
                        axis,
                        cut,
                        lo: v,
                        hi,
                        kind,
                    });
                }
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nine_seams_profiles() {
        let src = [10, 8];
        let g = [2, 2, 6, 4];
        let mut pixels = [80, 80, 80, 255].repeat(80);
        for row in 0..8 {
            pixels[(row * 10 + 1) * 4..(row * 10 + 2) * 4].copy_from_slice(&[255; 4]);
        }
        let probe = |p: &[u8], t| scan(p, src, t, g);
        assert!(probe(&pixels, [30, 8]).is_empty());
        for row in 3..5 {
            pixels[(row * 10 + 7) * 4 + 3] = 0;
        }
        assert!(probe(&pixels, src).is_empty());
        let marks = probe(&pixels, [30, 8]);
        assert_eq!(marks.len(), 1);
        let m = marks[0];
        assert_eq!(
            (m.axis, m.cut, m.lo, m.hi, m.kind),
            (0, 28, 3, 5, Kind::Alpha)
        );
        pixels[(2 * 10 + 5) * 4] = 255;
        let marks = probe(&pixels, [10, 28]);
        assert!(marks
            .iter()
            .any(|m| m.axis == 1 && m.cut == 2 && m.kind == Kind::Texture));
        for p in pixels.chunks_exact_mut(4) {
            p[3] = 0;
        }
        assert!(probe(&pixels, [65536, 65536]).is_empty());
    }
    #[test]
    fn nine_seams_compressed_center() {
        let mut b = [0, 0, 0, 255].repeat(100);
        for row in 0..10 {
            b[(row * 10 + 8) * 4] = 255;
        }
        let m = scan(&b, [10, 10], [4, 10], [2, 2, 6, 6]);
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].cut, m[0].lo, m[0].hi), (2, 0, 10));
    }
}

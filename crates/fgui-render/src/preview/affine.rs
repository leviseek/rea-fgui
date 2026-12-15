//! Draw a transformed element in its own local coordinates, then resample into the parent clip.
use super::*;

fn two(raw: Option<&str>, default: [f64; 2]) -> [f64; 2] {
    let parse = |s: &str| {
        s.trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && v.abs() <= 1_000_000.)
    };
    raw.and_then(|s| s.split_once(','))
        .and_then(|(a, b)| Some([parse(a)?, parse(b)?]))
        .unwrap_or(default)
}
// Runtime geometry follows the same nested coordinate spaces as the painted layers.
// A captured drag keeps projecting outside a clip after its initial hit.
#[derive(Clone, Default)]
pub(super) struct Space(Option<Arc<Layer>>);
struct Layer {
    parent: Space,
    transform: Affine,
    bounds: Box2,
    clip: Box2,
}
impl Space {
    fn project(&self, pt: [f64; 2]) -> [f64; 2] {
        let Some(layer) = &self.0 else {
            return pt;
        };
        let b = layer.bounds;
        let a = &layer.transform;
        let px = f64::from(b.w) * a.pivot[0];
        let py = f64::from(b.h) * a.pivot[1];
        let x = (pt[0] - px) * a.scale[0];
        let y = (pt[1] - py) * a.scale[1];
        layer.parent.project([
            f64::from(b.x) + px + a.cos * x - a.sin * y,
            f64::from(b.y) + py + a.sin * x + a.cos * y,
        ])
    }

    pub(super) fn child(&self, transform: Affine, bounds: Box2, clip: Box2) -> Self {
        Self(Some(Arc::new(Layer {
            parent: self.clone(),
            transform,
            bounds,
            clip,
        })))
    }
    pub(super) fn is_root(&self) -> bool {
        self.0.is_none()
    }
    pub(super) fn same(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
    fn unproject(&self, pt: [f64; 2], clip: bool) -> Option<[f64; 2]> {
        let Some(layer) = self.0.as_ref() else {
            return Some(pt);
        };
        let parent = layer.parent.unproject(pt, clip)?;
        if clip && !contains(layer.clip, parent) {
            return None;
        }
        let local = layer.transform.inverse(layer.bounds, parent);
        if clip
            && !contains(
                Box2 {
                    x: 0,
                    y: 0,
                    ..layer.bounds
                },
                local,
            )
        {
            return None;
        }
        Some(local)
    }
    pub(super) fn point(&self, pt: [f32; 2]) -> [f32; 2] {
        self.unproject(pt.map(f64::from), false)
            .unwrap()
            .map(|n| n as f32)
    }
}
fn contains(area: Box2, [x, y]: [f64; 2]) -> bool {
    x >= f64::from(area.x)
        && y >= f64::from(area.y)
        && x < f64::from(area.x) + f64::from(area.w)
        && y < f64::from(area.y) + f64::from(area.h)
}
#[derive(Default)]
pub struct RuntimeHits {
    entries: Vec<(usize, Box2, Space)>,
    pub(super) space: Space,
}
impl RuntimeHits {
    /// Menus are painted in root coordinates above the panel's viewport.
    pub fn widget_bounds(&self, index: usize) -> Option<[i32; 4]> {
        let (_, b, space) = self.entries.iter().find(|(key, _, _)| *key == index)?;
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for x in [b.x, b.x + b.w] {
            for y in [b.y, b.y + b.h] {
                let pt = space.project([x.into(), y.into()]);
                for i in 0..2 {
                    lo[i] = lo[i].min(pt[i]);
                    hi[i] = hi[i].max(pt[i]);
                }
            }
        }
        Some([
            lo[0].round() as i32,
            lo[1].round() as i32,
            (hi[0] - lo[0]).round() as i32,
            (hi[1] - lo[1]).round() as i32,
        ])
    }
    pub(super) fn clear(&mut self) {
        self.entries.clear();
        self.space = Space::default();
    }
    pub(super) fn push(&mut self, key: usize, area: Box2) {
        self.entries.push((key, area, self.space.clone()));
    }
    pub fn hit_test(&self, x: f32, y: f32) -> Option<usize> {
        self.entries.iter().rev().find_map(|(key, area, space)| {
            let pt = space.unproject([x.into(), y.into()], true)?;
            contains(*area, pt).then_some(*key)
        })
    }
    /// The first entry belongs to the widget itself, before its decoration.
    pub fn widget_point(&self, index: usize, point: [f32; 2]) -> Option<([f32; 2], [i32; 4])> {
        let (_, b, space) = self.entries.iter().find(|(key, _, _)| *key == index)?;
        Some((space.point(point), [b.x, b.y, b.w, b.h]))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Affine {
    scale: [f64; 2],
    pivot: [f64; 2],
    sin: f64,
    cos: f64,
}
impl Affine {
    fn inverse(&self, b: Box2, [x, y]: [f64; 2]) -> [f64; 2] {
        let (px, py) = (
            f64::from(b.w) * self.pivot[0],
            f64::from(b.h) * self.pivot[1],
        );
        let (dx, dy) = (x - (f64::from(b.x) + px), y - (f64::from(b.y) + py));
        [
            px + (self.cos * dx + self.sin * dy) / self.scale[0],
            py + (-self.sin * dx + self.cos * dy) / self.scale[1],
        ]
    }
    pub(super) fn singular(&self) -> bool {
        self.scale.contains(&0.)
    }
    pub(super) fn read(el: &Element) -> Option<Self> {
        let scale = two(el.attr("scale"), [1., 1.]);
        let angle = el
            .attr("rotation")
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(0.)
            .rem_euclid(360.);
        if scale == [1., 1.] && angle == 0. {
            return None;
        }
        let (sin, cos) = angle.to_radians().sin_cos();
        Some(Self {
            scale,
            pivot: two(el.attr("pivot"), [0., 0.]),
            sin,
            cos,
        })
    }
    pub(super) fn paint(
        &self,
        frame: &mut Frame,
        src: &RgbaImage,
        b: Box2,
        clip: Box2,
        straight: bool,
    ) -> Box2 {
        let [sx, sy] = self.scale;
        let (s, c) = (self.sin, self.cos);
        let (w, h) = (f64::from(b.w), f64::from(b.h));
        let (px, py) = (w * self.pivot[0], h * self.pivot[1]);
        let (cx, cy) = (f64::from(b.x) + px, f64::from(b.y) + py);
        let (mut x0, mut y0, mut x1, mut y1) = (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        for (u, v) in [(0., 0.), (w, 0.), (0., h), (w, h)] {
            let (u, v) = ((u - px) * sx, (v - py) * sy);
            let (x, y) = (cx + c * u - s * v, cy + s * u + c * v);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        let left = (x0 + 1e-8).floor().max(f64::from(clip.x)) as i32;
        let top = (y0 + 1e-8).floor().max(f64::from(clip.y)) as i32;
        let right = (x1 - 1e-8).ceil().min(f64::from(clip.x + clip.w)) as i32;
        let bottom = (y1 - 1e-8).ceil().min(f64::from(clip.y + clip.h)) as i32;
        for y in top..bottom {
            for x in left..right {
                let [u, v] = self.inverse(b, [f64::from(x) + 0.5, f64::from(y) + 0.5]);
                if u >= 0. && v >= 0. && u < w && v < h {
                    frame.blend(x, y, sample(src, u - 0.5, v - 0.5, straight));
                }
            }
        }
        Box2 {
            x: left,
            y: top,
            w: right.saturating_sub(left),
            h: bottom.saturating_sub(top),
        }
    }
}
// TestView samples straight RGBA on SVG textures. A flattened layer instead needs
// alpha-weighted interpolation so invisible pixels do not darken its edges.
fn sample(img: &RgbaImage, x: f64, y: f64, straight: bool) -> [u8; 4] {
    let x = x.max(0.);
    let y = y.max(0.);
    let (a, b) = (x as u32, y as u32);
    let (u, v) = (x.fract(), y.fract());
    let mut alpha = 0.;
    let mut channels = [0.; 3];
    for (i, wx) in [(a, 1. - u), ((a + 1).min(img.width() - 1), u)] {
        for (j, wy) in [(b, 1. - v), ((b + 1).min(img.height() - 1), v)] {
            let p = img[(i, j)].0;
            let weight = wx * wy;
            let coverage = weight * f64::from(p[3]);
            alpha += coverage;
            let weight = if straight { weight } else { coverage };
            for k in 0..3 {
                channels[k] += weight * f64::from(p[k]);
            }
        }
    }
    if alpha == 0. {
        return [0; 4];
    }
    let divisor = if straight { 1. } else { alpha };
    let [r, g, b] = channels.map(|v| (v / divisor).round() as u8);
    [r, g, b, alpha.round() as u8]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_and_flattened_layer_sample_transparent_edges_differently() {
        let mut src = RgbaImage::new(2, 1);
        src[(0, 0)] = image::Rgba([200, 100, 50, 255]);
        assert_eq!(sample(&src, 0.5, 0., true), [100, 50, 25, 128]);
        assert_eq!(sample(&src, 0.5, 0., false), [200, 100, 50, 128]);
    }
    #[test]
    fn mirrored_child_respects_rotated_parent_clip_and_draw_order() {
        let root = Box2 {
            x: 0,
            y: 0,
            w: 180,
            h: 160,
        };
        let mut hits = RuntimeHits::default();
        hits.push(7, root);
        let rotation = Affine {
            scale: [2., 1.],
            pivot: [0., 0.],
            sin: 1.,
            cos: 0.,
        };
        let parent = Box2 {
            x: 120,
            y: 10,
            w: 60,
            h: 60,
        };
        hits.space = hits.space.child(rotation, parent, Box2 { h: 65, ..root });
        let mirror = Affine {
            scale: [-1., 1.],
            pivot: [0.5, 0.5],
            sin: 0.,
            cos: 1.,
        };
        hits.space = hits.space.child(
            mirror,
            Box2 {
                x: 10,
                y: 5,
                w: 20,
                h: 20,
            },
            Box2 {
                x: 0,
                y: 0,
                w: 60,
                h: 60,
            },
        );
        hits.push(
            9,
            Box2 {
                x: 0,
                y: 0,
                w: 10,
                h: 20,
            },
        );
        assert_eq!(hits.hit_test(105., 60.), Some(9));
        assert_eq!(hits.hit_test(105., 40.), Some(7), "mirrored-away half");
        assert_eq!(hits.hit_test(105., 68.), Some(7), "outside parent clip");
        assert_eq!(hits.space.point([105., 60.]), [5., 10.]);
    }
}

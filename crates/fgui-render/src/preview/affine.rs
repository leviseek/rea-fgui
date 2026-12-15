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
pub(super) struct Affine {
    scale: [f64; 2],
    pivot: [f64; 2],
    sin: f64,
    cos: f64,
}
impl Affine {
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
    pub(super) fn paint(&self, frame: &mut Frame, src: &RgbaImage, b: Box2, clip: Box2) -> Box2 {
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
                let (dx, dy) = (f64::from(x) + 0.5 - cx, f64::from(y) + 0.5 - cy);
                let u = px + (c * dx + s * dy) / sx;
                let v = py + (-s * dx + c * dy) / sy;
                if u >= 0. && v >= 0. && u < w && v < h {
                    frame.blend(x, y, sample(src, u - 0.5, v - 0.5));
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
// Interpolate premultiplied channels to avoid dark fringes around translucent icons.
fn sample(img: &RgbaImage, x: f64, y: f64) -> [u8; 4] {
    let x = x.max(0.);
    let y = y.max(0.);
    let (a, b) = (x as u32, y as u32);
    let (u, v) = (x.fract(), y.fract());
    let mut alpha = 0.;
    let mut channels = [0.; 3];
    for (i, wx) in [(a, 1. - u), ((a + 1).min(img.width() - 1), u)] {
        for (j, wy) in [(b, 1. - v), ((b + 1).min(img.height() - 1), v)] {
            let p = img[(i, j)].0;
            let weight = wx * wy * f64::from(p[3]);
            alpha += weight;
            for k in 0..3 {
                channels[k] += weight * f64::from(p[k]);
            }
        }
    }
    if alpha == 0. {
        return [0; 4];
    }
    let [r, g, b] = channels.map(|v| (v / alpha).round() as u8);
    [r, g, b, alpha.round() as u8]
}

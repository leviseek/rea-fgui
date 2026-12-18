//! 与窗口系统无关的 FGUI 静态绘制。
mod preview;
mod text;
mod transition;
pub use preview::{
    button_title_width, decode as decode_image, movieclip::MovieClip, percent_position, Frame,
    HitMap, Renderer,
};
pub use text::{label_size, plain_text_size};
pub use transition::{AudioEvent, Transition};
/// Parse local XY pairs once for both editor validation and design preview.
pub fn polygon_points(raw: &str) -> Option<Vec<(f32, f32)>> {
    let mut coords = raw.split(',');
    let mut vertices = Vec::new();
    let number = |s: &str| s.trim().parse::<f32>().ok().filter(|n| n.abs() <= 65536.);
    while let Some(x) = coords.next() {
        if vertices.len() == 1024 {
            return None;
        }
        vertices.push((number(x)?, number(coords.next()?)?));
    }
    let &(x, y) = vertices.first()?;
    let &(u, v) = vertices.iter().find(|&&pt| pt != (x, y))?;
    vertices
        .iter()
        .any(|&(a, b)| (u - x) * (b - y) != (v - y) * (a - x))
        .then_some(vertices)
}
/// 一次贴图的源矩形和目标矩形，均为 [x, y, width, height]。
#[derive(Debug, PartialEq)]
pub struct Slice {
    pub source: [f64; 4],
    pub target: [f64; 4],
}

/// 与 viewer/render/geometry.ts 的 drawNineSlice 保持相同的列优先绘制顺序。
pub fn nine_slice([iw, ih]: [f64; 2], [w, h]: [f64; 2], [x, y, gw, gh]: [f64; 4]) -> Vec<Slice> {
    if iw <= 0. || ih <= 0. {
        return vec![];
    }
    if gw <= 0. || gh <= 0. || gw >= iw || gh >= ih {
        return vec![Slice {
            source: [0., 0., iw, ih],
            target: [0., 0., w, h],
        }];
    }
    fn axis(src: f64, dst: f64, start: f64, span: f64) -> [[f64; 4]; 3] {
        let end = src - start - span;
        let center = (dst - start - end).max(0.);
        [
            [0., start, 0., start],
            [start, span, start, center],
            [start + span, end, start + center, end],
        ]
    }
    let mut out = Vec::with_capacity(9);
    for [sx, sw, dx, dw] in axis(iw, w, x, gw) {
        for [sy, sh, dy, dh] in axis(ih, h, y, gh) {
            if sw > 0. && sh > 0. && dw > 0. && dh > 0. {
                out.push(Slice {
                    source: [sx, sy, sw, sh],
                    target: [dx, dy, dw, dh],
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corners_stay_fixed_and_center_stretches() {
        let ops = nine_slice([16., 12.], [30., 20.], [2., 3., 10., 5.]);
        assert_eq!(ops.len(), 9);
        assert_eq!(ops[4].source, [2., 3., 10., 5.]);
        assert_eq!(ops[4].target, [2., 3., 24., 13.]);
        assert_eq!(ops[8].target, [26., 16., 4., 4.]);
    }
    #[test]
    fn degenerate_slices_follow_canvas() {
        assert_eq!(nine_slice([16., 12.], [3., 3.], [2., 3., 10., 5.]).len(), 4);
        assert_eq!(
            nine_slice([16., 12.], [30., 20.], [0., 0., 16., 12.]).len(),
            1
        );
        assert!(nine_slice([0., 12.], [30., 20.], [2., 3., 10., 5.]).is_empty());
    }
}

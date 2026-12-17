use super::{coords, div, px, rgb, Bounds, Div, Pixels, Transform};
use gpui::prelude::*;

// Ruler bands are in screen pixels. Guides and ticks use design coordinates.
pub(super) const BAND: [f32; 2] = [40., 22.];
const COLOR: u32 = 0x49d6e9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Guide {
    pub axis: usize,
    pub original: Option<i32>,
    pub value: i32,
}
impl Guide {
    pub fn hit(
        t: Transform,
        b: Bounds<Pixels>,
        pos: [f32; 2],
        lines: &[Vec<i32>; 2],
    ) -> Option<Self> {
        let origin = coords(b.origin);
        let band = [0, 1].map(|i| pos[i] - origin[i] < BAND[i]);
        if band == [true, true] {
            return None;
        }
        let local = t.local(pos);
        if let Some(axis) = band.iter().position(|&v| v) {
            return Some(Self {
                axis,
                original: None,
                value: local[axis].round() as i32,
            });
        }
        let mut best = None;
        let mut nearest = 4.;
        for (axis, values) in lines.iter().enumerate() {
            for &value in values {
                let d = (local[axis] - value as f32).abs() * t.scale;
                if d < nearest {
                    best = Some(Self {
                        axis,
                        original: Some(value),
                        value,
                    });
                    nearest = d;
                }
            }
        }
        best
    }
    pub fn update(&mut self, t: Transform, pos: [f32; 2]) {
        self.value = t.local(pos)[self.axis].round() as i32;
    }
    pub fn on_band(self, b: Bounds<Pixels>, pos: [f32; 2]) -> bool {
        pos[self.axis] - coords(b.origin)[self.axis] < BAND[self.axis]
    }
    pub fn commit(self, lines: &mut [Vec<i32>; 2], remove: bool) {
        let values = &mut lines[self.axis];
        if let Some(old) = self.original {
            values.retain(|&x| x != old);
        }
        if !remove && !values.contains(&self.value) {
            values.push(self.value);
        }
    }
}

fn step(scale: f32) -> i32 {
    let mut unit = 1;
    loop {
        for n in [1, 2, 5] {
            let v = unit * n;
            if v as f32 * scale >= 64. {
                return v;
            }
        }
        unit *= 10;
    }
}
fn block(x: f32, y: f32, w: f32, h: f32, color: u32) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .bg(rgb(color))
}

pub(super) fn overlay(
    t: Transform,
    b: Bounds<Pixels>,
    lines: &[Vec<i32>; 2],
    drag: Option<Guide>,
    pointer: Option<[f32; 2]>,
) -> Div {
    let mut layer = div().absolute().inset_0().overflow_hidden();
    let extent = [f32::from(b.size.width), f32::from(b.size.height)];
    let offset = coords(b.origin);
    let origin = [0, 1].map(|i| t.origin[i] - offset[i]);
    let major = step(t.scale);
    let minor = (major / 5).max(1);
    let deleting = drag.zip(pointer).is_some_and(|(g, p)| g.on_band(b, p));
    for i in 0..2 {
        let draw = |pos: f32, color| {
            if i == 0 {
                block(pos, 0., 1., extent[1], color)
            } else {
                block(0., pos, extent[0], 1., color)
            }
        };
        for &v in &lines[i] {
            if !drag.is_some_and(|g| g.axis == i && g.original == Some(v)) {
                layer = layer.child(draw((origin[i] + v as f32 * t.scale).round(), COLOR));
            }
        }
        if let Some(g) = drag.filter(|g| g.axis == i && !deleting) {
            layer = layer.child(draw(
                (origin[i] + g.value as f32 * t.scale).round(),
                0xffc76b,
            ));
        }
    }
    layer = layer
        .child(block(0., 0., extent[0], BAND[1], 0x24292f))
        .child(block(0., 0., BAND[0], extent[1], 0x24292f));
    for i in 0..2 {
        let stride = minor as f32 * t.scale;
        let first = ((BAND[i] - origin[i]) / stride).ceil() as i32;
        let last = ((extent[i] - origin[i]) / stride).floor() as i32;
        for k in first..=last {
            let value = k * minor;
            let pos = (origin[i] + value as f32 * t.scale).round();
            let numbered = value % major == 0;
            let len = if numbered { 7. } else { 3. };
            let color = if value == 0 { COLOR } else { 0x929ca6 };
            layer = layer.child(if i == 0 {
                block(pos, BAND[1] - len, 1., len, color)
            } else {
                block(BAND[0] - len, pos, len, 1., color)
            });
            if numbered {
                let label = if i == 0 {
                    div().left(px(pos + 2.)).top(px(0.))
                } else {
                    div()
                        .left(px(0.))
                        .top(px(pos - 7.))
                        .w(px(BAND[0] - 8.))
                        .text_right()
                };
                layer = layer.child(
                    label
                        .absolute()
                        .text_size(px(10.))
                        .text_color(rgb(if value == 0 { COLOR } else { 0xc6cdd4 }))
                        .child(value.to_string()),
                );
            }
        }
    }
    layer = layer.child(
        block(0., 0., BAND[0], BAND[1], 0x191e24)
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(10.))
            .text_color(rgb(0xabbbca))
            .child("px"),
    );
    if let Some((g, p)) = drag.zip(pointer) {
        let msg = if deleting {
            if g.original.is_some() {
                "松开删除"
            } else {
                "松开取消"
            }
            .to_owned()
        } else {
            format!("{}: {} px", ["X", "Y"][g.axis], g.value)
        };
        let at = [0, 1]
            .map(|i| (p[i] - offset[i] + 12.).clamp(0., (extent[i] - [100., 24.][i]).max(0.)));
        layer = layer.child(
            div()
                .absolute()
                .left(px(at[0]))
                .top(px(at[1]))
                .rounded_sm()
                .px_2()
                .py_1()
                .bg(rgb(0x182831))
                .text_color(rgb(0xffd899))
                .text_size(px(11.))
                .child(msg),
        );
    }
    layer
}
#[cfg(test)]
mod tests {
    #[test]
    fn ruler_snap_respects_screen_tolerance_and_resize_axis() {
        let guides =
            super::super::Guides::new(vec![], [400., 300.]).with_rulers(&[vec![73], vec![86]]);
        let rect = [10, 20, 20, 20];
        let (delta, feedback) = guides.snap(rect, [41, 5], [1, 0], 2.);
        assert_eq!(delta, [43, 0]);
        assert_eq!(feedback.lines, [Some(73), None]);
        assert_eq!(guides.snap(rect, [41, 5], [1, 0], 3.).0, [41, 0]);
        assert_eq!(guides.snap(rect, [0, 55], [0, 0], 1.).0, [0, 56]);
    }
}

use super::{
    coords, outline, point, px, rgb, size, Bounds, Context, Editor, Gesture, Pixels, Stage,
    Transform, View,
};
use gpui::Window;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(super) struct Map {
    pub panel: Bounds<Pixels>,
    pub thumb: Transform,
    pub viewport: Option<Bounds<Pixels>>,
    center: [f32; 2],
    image: [f32; 2],
    inset: [f32; 2],
    scale: f32,
}
impl Map {
    pub fn new(b: Bounds<Pixels>, view: View, image: [f32; 2], rulers: bool) -> Option<Self> {
        let inset = if rulers { super::rulers::BAND } else { [0.; 2] };
        let w = f32::from(b.size.width) - inset[0];
        let h = f32::from(b.size.height) - inset[1];
        if w < 140. || h < 110. || image.iter().any(|&v| v <= 0.) {
            return None;
        }
        let width = (w * 0.36).clamp(96., 196.);
        let height = (h * 0.30).clamp(72., 136.);
        let panel = Bounds::new(
            point(b.right() - px(width + 10.), b.bottom() - px(height + 10.)),
            size(px(width), px(height)),
        );
        let inner = Bounds::new(
            point(panel.origin.x + px(7.), panel.origin.y + px(7.)),
            size(px(width - 14.), px(height - 14.)),
        );
        let thumb = View::default().transform(inner, image);
        let t = view.transform(b, image);
        let start = coords(b.origin);
        let lo = t.local([start[0] + inset[0], start[1] + inset[1]]);
        let hi = t.local([f32::from(b.right()), f32::from(b.bottom())]);
        let center = [0, 1].map(|i| (lo[i] + hi[i]) * 0.5);
        let [x, y] = lo.map(|v| v.max(0.));
        let [right, bottom] = [0, 1].map(|i| hi[i].min(image[i]));
        let viewport = (right > x && bottom > y).then(|| thumb.rect([x, y, right - x, bottom - y]));
        Some(Self {
            panel,
            thumb,
            viewport,
            center,
            image,
            inset,
            scale: t.scale,
        })
    }
    fn pan(self, center: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| {
            self.inset[i] * 0.5
                + (self.image[i] * 0.5 - center[i].clamp(0., self.image[i])) * self.scale
        })
    }
    fn contains_image(self, p: [f32; 2]) -> bool {
        (0..2).all(|i| {
            p[i] >= self.thumb.origin[i] && p[i] < self.thumb.origin[i] + self.thumb.size[i]
        })
    }
    pub fn paint(self, frame: Arc<gpui::RenderImage>, window: &mut Window) {
        window.paint_quad(gpui::fill(self.panel, gpui::rgba(0x171e27f2)));
        window.paint_quad(outline(self.panel, rgb(0x768698), Default::default()));
        let image = self.thumb.rect([0., 0., self.image[0], self.image[1]]);
        window.paint_quad(gpui::fill(image, rgb(0x525c67)));
        if let Err(e) = window.paint_image(image, Default::default(), frame, 0, false) {
            eprintln!("导航缩略图绘制失败: {e}");
            return;
        }
        if let Some(rect) = self.viewport {
            window.paint_quad(gpui::fill(rect, gpui::rgba(0x5bcfff25)));
            window.paint_quad(outline(rect, rgb(0x79e4ff), Default::default()));
        }
    }
}

pub(super) struct MapDrag {
    map: Map,
    start: [f32; 2],
    origin: [f32; 2],
    inside: bool,
    dragged: bool,
}
impl MapDrag {
    pub fn update(&mut self, pos: [f32; 2], release: bool) -> [f32; 2] {
        let delta = [0, 1].map(|i| pos[i] - self.start[i]);
        self.dragged |= delta[0].hypot(delta[1]) >= 3.;
        if self.inside && self.dragged {
            self.map
                .pan([0, 1].map(|i| self.map.center[i] + delta[i] / self.map.thumb.scale))
        } else if self.inside && !release {
            self.origin
        } else {
            self.map.pan(self.map.thumb.local(pos))
        }
    }
}
impl Stage {
    pub(super) fn map(&self) -> Option<Map> {
        if !self.minimap {
            return None;
        }
        Map::new(self.bounds.get(), self.view, self.image, self.rulers)
    }
    pub(super) fn map_at(&self, p: gpui::Point<Pixels>) -> Option<Map> {
        self.map().filter(|map| map.panel.contains(&p))
    }
    pub(super) fn restore_map_drag(&mut self) {
        if let Some(Gesture::Map(drag)) = &self.gesture {
            self.view.pan = drag.origin;
        }
    }
}
impl Editor {
    pub(in crate::desktop) fn toggle_minimap(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        stage.minimap = !stage.minimap;
        self.status = if stage.minimap {
            "导航缩略图 · 点击定位 · 拖动视口 · Ctrl+M 隐藏"
        } else {
            "已隐藏导航缩略图"
        }
        .into();
        window.focus(&self.canvas_focus);
        cx.notify();
    }
    pub(super) fn map_down(
        &mut self,
        p: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(map) = self.preview.stage.map_at(p) else {
            return false;
        };
        if self.preview.stage.gesture.is_some() || !map.contains_image(coords(p)) || !self.leave(cx)
        {
            return true;
        }
        window.focus(&self.canvas_focus);
        let stage = &mut self.preview.stage;
        let mut drag = MapDrag {
            map,
            start: coords(p),
            origin: stage.view.pan,
            inside: map.viewport.is_some_and(|r| r.contains(&p)),
            dragged: false,
        };
        stage.view.pan = drag.update(coords(p), false);
        stage.gesture = Some(Gesture::Map(drag));
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimap_tracks_visible_design_rect_with_rulers_and_offscreen_pan() {
        let b = Bounds::new(point(px(100.), px(30.)), size(px(440.), px(222.)));
        let mut view = View {
            zoom: 2.,
            actual_size: true,
            pan: [20., 11.],
        };
        let map = Map::new(b, view, [1000., 500.], true).unwrap();
        assert_eq!(map.center, [500., 250.]);
        let visible = map.viewport.unwrap();
        let start = map.thumb.local(coords(visible.origin));
        assert!((start[0] - 400.).abs() < 0.01 && (start[1] - 200.).abs() < 0.01);
        view.pan = map.pan([0., 0.]);
        let clipped = Map::new(b, view, [1000., 500.], true)
            .unwrap()
            .viewport
            .unwrap();
        assert!((f32::from(clipped.size.width) / map.thumb.scale - 100.).abs() < 0.01);
        view.pan = [5000., 0.];
        assert!(Map::new(b, view, [1000., 500.], true)
            .unwrap()
            .viewport
            .is_none());
    }
}

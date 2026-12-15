//! Shared viewport, scrollbar geometry and event routing for lists and panels.
use super::*;
pub(super) struct Viewport {
    pub(super) bounds: Box2,
    pub(super) clip: Box2,
    pub(super) margin: [i32; 4],
    pub(super) size: [i32; 2],
    pub(super) extent: [i32; 2],
    pub(super) bars: bool,
    pub(super) alpha: u8,
}
impl LiveLists {
    // A path prefix is a scroll parent only if it painted a viewport in this frame.
    pub(super) fn chain(&self, path: &[usize]) -> Vec<Vec<usize>> {
        (0..=path.len())
            .rev()
            .filter_map(|n| {
                let key = &path[..n];
                if n != path.len() && !self.visible.contains(key) {
                    return None;
                }
                self.states
                    .get(key)
                    .filter(|s| s.limit != [0, 0])
                    .map(|_| key.to_vec())
            })
            .collect()
    }
}
impl Scene<'_> {
    pub(super) fn finish_scroll(&mut self, mut state: ListState, view: Viewport) {
        let Viewport {
            bounds: b,
            clip,
            margin: [mt, mb, ml, mr],
            size: viewport,
            extent,
            bars,
            alpha,
        } = view;
        state.space = self.renderer.runtime_hits.space.clone();
        let previous = state.offset;
        for axis in 0..2 {
            let limit = state.limit[axis];
            let span = viewport[axis];
            state.offset[axis] = state.offset[axis].min(limit);
            if !bars || span <= 0 || limit == 0 {
                continue;
            }
            let thumb = ((i64::from(span) * i64::from(span) / i64::from(extent[axis])) as i32)
                .clamp(8.min(span), span);
            let pos =
                (i64::from(span - thumb) * i64::from(state.offset[axis]) / i64::from(limit)) as i32;
            let rect = |start, length| {
                if axis == 0 {
                    Box2 {
                        x: b.x + ml + start,
                        y: b.y + b.h - mb - 10,
                        w: length,
                        h: 8,
                    }
                } else {
                    Box2 {
                        x: b.x + b.w - mr - 10,
                        y: b.y + mt + start,
                        w: 8,
                        h: length,
                    }
                }
            };
            self.frame
                .rect(rect(0, span).clip(clip), [42, 51, 64, alpha]);
            self.frame
                .rect(rect(pos, thumb).clip(clip), [131, 153, 176, alpha]);
            if let Some(key) = self.renderer.add_row_hit(
                rect(pos, thumb).clip(clip),
                RowHit {
                    path: self.path.clone(),
                    item: None,
                    expanded: None,
                },
            ) {
                if let Some(lists) = &mut self.renderer.live_lists {
                    lists.thumbs.insert(
                        key,
                        drag::Thumb {
                            axis,
                            travel: span - thumb,
                        },
                    );
                }
            }
        }
        if previous != state.offset {
            self.renderer.lists_changed = true;
        }
        if let Some(lists) = &mut self.renderer.live_lists {
            lists.visible.insert(self.path.clone());
            lists.states.insert(self.path.clone(), state);
        }
    }
    pub(super) fn finish_panel(
        &mut self,
        root: &Element,
        bounds: Box2,
        clip: Box2,
        extent: [i32; 2],
        alpha: u8,
    ) {
        let mut state = self
            .renderer
            .live_lists
            .as_mut()
            .and_then(|l| l.states.remove(&self.path))
            .unwrap_or_default();
        state.horizontal = matches!(root.attr("scroll"), Some("horizontal" | "hz"));
        let both = root.attr("scroll") == Some("both");
        let size = [bounds.w.max(0), bounds.h.max(0)];
        state.limit = [
            if both || state.horizontal {
                (extent[0] - size[0]).max(0)
            } else {
                0
            },
            if state.horizontal {
                0
            } else {
                (extent[1] - size[1]).max(0)
            },
        ];
        let bars = root.attr("scrollBar") != Some("hidden")
            && num(root.attr("scrollBarFlags"), 0) & 4 == 0;
        self.finish_scroll(
            state,
            Viewport {
                bounds,
                clip,
                margin: [0; 4],
                size,
                extent,
                bars,
                alpha,
            },
        );
    }
}

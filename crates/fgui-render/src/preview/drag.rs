//! Scroll gestures capture a list by instance path, never by a transient row hit.
use super::*;
use std::time::Instant;

const SLOP: f32 = 5.;
const FRICTION: f32 = 7.;
#[derive(Clone, Copy)]
pub(super) struct Thumb {
    pub(super) axis: usize,
    pub(super) travel: i32,
}
struct Drag {
    path: Vec<usize>,
    start: [f32; 2],
    origin: [i32; 2],
    thumb: Option<Thumb>,
    moved: bool,
    last: Instant,
    velocity: [f32; 2],
}
struct Coast {
    path: Vec<usize>,
    position: [f32; 2],
    velocity: [f32; 2],
    last: Instant,
}
#[derive(Default)]
pub(super) struct Gestures {
    drag: Option<Drag>,
    coast: Option<Coast>,
}
impl Renderer {
    /// Returns true when the gesture owns the event. Below the threshold the
    /// normal row and button handlers still see the original down/up pair.
    pub fn list_drag(&mut self, point: Option<[f32; 2]>, event: &str, now: Instant) -> bool {
        let Some(lists) = self.live_lists.as_mut() else {
            return false;
        };
        if event == "cancel" {
            lists.gestures = Gestures::default();
            lists.pressed = None;
            return false;
        }
        if event == "down" {
            lists.gestures = Gestures::default();
            let Some(start) = point else {
                return false;
            };
            let Some(key) = self.runtime_hits.hit_test(start[0], start[1]) else {
                return false;
            };
            let Some(hit) = lists.hits.get(&key) else {
                return false;
            };
            let Some(path) = lists.chain(&hit.path).into_iter().next() else {
                return false;
            };
            let state = &lists.states[&path];
            let thumb = lists.thumbs.get(&key).copied();
            lists.gestures.drag = Some(Drag {
                path,
                start,
                origin: state.offset,
                thumb,
                moved: thumb.is_some(),
                last: now,
                velocity: [0.; 2],
            });
            lists.pressed = None;
            return thumb.is_some();
        }
        let Some(mut drag) = lists.gestures.drag.take() else {
            return false;
        };
        if !drag.moved && event == "move" {
            if let Some(pt) = point {
                if let Some(path) = lists.chain(&drag.path).into_iter().find(|p| {
                    let s = &lists.states[p];
                    let a = s.space.point(drag.start);
                    let b = s.space.point(pt);
                    (0..2).any(|i| {
                        let d = a[i] - b[i];
                        d.abs() >= SLOP
                            && if d > 0. {
                                s.offset[i] < s.limit[i]
                            } else {
                                s.offset[i] > 0
                            }
                    })
                }) {
                    drag.origin = lists.states[&path].offset;
                    drag.path = path;
                }
            }
        }
        let Some(state) = lists.states.get_mut(&drag.path) else {
            lists.pressed = None;
            return true;
        };
        if let Some(pt) = point {
            let start = state.space.point(drag.start);
            let pt = state.space.point(pt);
            let delta = [pt[0] - start[0], pt[1] - start[1]];
            drag.moved |= event == "move"
                && delta
                    .iter()
                    .enumerate()
                    .any(|(i, d)| state.limit[i] > 0 && d.abs() >= SLOP);
            if drag.moved {
                let dt = now.saturating_duration_since(drag.last).as_secs_f32();
                let before = state.offset;
                for (i, d) in delta.into_iter().enumerate() {
                    let shift = if let Some(thumb) = drag.thumb {
                        if i != thumb.axis {
                            continue;
                        }
                        d * state.limit[i] as f32 / thumb.travel.max(1) as f32
                    } else {
                        -d
                    };
                    state.offset[i] = drag.origin[i]
                        .saturating_add(shift.round() as i32)
                        .clamp(0, state.limit[i]);
                }
                if state.offset != before {
                    for (i, old) in before.into_iter().enumerate() {
                        drag.velocity[i] =
                            ((state.offset[i] - old) as f32 / dt.max(0.008)).clamp(-3000., 3000.);
                    }
                    drag.last = now;
                }
            }
        }
        let consumed = drag.moved;
        if consumed {
            lists.pressed = None;
        }
        if event == "up" && consumed && lists.bindings.contains_key(&drag.path) {
            lists.turn_page(&drag.path, None);
            return true;
        }
        if event == "up" {
            if consumed
                && drag.thumb.is_none()
                && point.is_some()
                && now.saturating_duration_since(drag.last).as_millis() < 100
                && drag.velocity.iter().any(|v| v.abs() > 60.)
            {
                lists.gestures.coast = Some(Coast {
                    path: drag.path,
                    position: state.offset.map(|x| x as f32),
                    velocity: drag.velocity,
                    last: now,
                });
            }
        } else {
            lists.gestures.drag = Some(drag);
        }
        consumed
    }
    pub fn list_coasting(&self) -> bool {
        self.live_lists
            .as_ref()
            .is_some_and(|l| l.gestures.coast.is_some())
    }
    pub fn advance_lists(&mut self, now: Instant) -> bool {
        let Some(lists) = &mut self.live_lists else {
            return false;
        };
        let Some(mut coast) = lists.gestures.coast.take() else {
            return false;
        };
        let Some(state) = lists.states.get_mut(&coast.path) else {
            return false;
        };
        let dt = now.saturating_duration_since(coast.last).as_secs_f32();
        coast.last = now;
        let decay = (-FRICTION * dt).exp();
        let before = state.offset;
        for (axis, v) in coast.velocity.iter_mut().enumerate() {
            let pos = &mut coast.position[axis];
            *pos += *v * (1. - decay) / FRICTION;
            state.offset[axis] = (*pos).round().clamp(0., state.limit[axis] as f32) as i32;
            *v *= decay;
            if *pos <= 0. || *pos >= state.limit[axis] as f32 || v.abs() < 8. {
                *v = 0.;
            }
        }
        if coast.velocity != [0., 0.] {
            lists.gestures.coast = Some(coast);
        }
        before != state.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    fn fixture() -> Renderer {
        let mut r = Renderer::default();
        r.enable_runtime_lists();
        let path = vec![7];
        r.live_lists.as_mut().unwrap().states.insert(
            path.clone(),
            ListState {
                limit: [0, 200],
                ..Default::default()
            },
        );
        r.add_row_hit(
            Box2 {
                x: 0,
                y: 0,
                w: 100,
                h: 100,
            },
            RowHit {
                path,
                item: Some(1),
                expanded: None,
            },
        );
        r
    }
    fn offset(r: &Renderer) -> i32 {
        r.live_lists.as_ref().unwrap().states[&vec![7]].offset[1]
    }
    #[test]
    fn flick_decelerates_independently_of_frame_rate() {
        let now = Instant::now();
        let at = |ms| now + Duration::from_millis(ms);
        let mut result = Vec::new();
        for step in [10, 50] {
            let mut r = fixture();
            assert!(!r.list_drag(Some([10., 80.]), "down", now));
            assert!(r.list_drag(Some([10., 55.]), "move", at(50)));
            assert!(r.list_drag(Some([10., 55.]), "up", at(50)));
            assert_eq!(offset(&r), 25);
            assert!(r.list_coasting());
            let mut distances = Vec::new();
            for i in 1..=2 {
                let before = offset(&r);
                for j in 1..=100 / step {
                    r.advance_lists(at(50 + (i - 1) * 100 + j * step));
                }
                distances.push(offset(&r) - before);
            }
            assert!(distances[0] > distances[1] && distances[1] > 0);
            result.push(offset(&r));
            r.advance_lists(at(1500));
            assert!(!r.list_coasting());
            assert!((95..=97).contains(&offset(&r)));
        }
        assert_eq!(result[0], result[1]);
    }
    #[test]
    fn drag_release_pause_cancel_and_boundary() {
        let now = Instant::now();
        let at = |ms| now + Duration::from_millis(ms);
        for mode in ["pause", "cancel", "edge", "down"] {
            let mut r = fixture();
            r.list_drag(Some([20., 80.]), "down", now);
            r.list_drag(Some([20., 20.]), "move", at(20));
            r.list_drag(
                Some([20., 20.]),
                "up",
                at(if mode == "pause" { 220 } else { 20 }),
            );
            match mode {
                "edge" => {
                    r.advance_lists(at(500));
                    assert_eq!(offset(&r), 200);
                }
                "pause" => {}
                _ => {
                    r.list_drag(Some([20., 20.]), mode, at(30));
                }
            }
            assert!(!r.list_coasting());
            assert!(!r.advance_lists(at(1000)));
        }
    }
}

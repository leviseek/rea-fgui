//! Resolve instance-specific child timelines once per draft, never during a seek.
use super::{at, Transition};
use fgui_model::{Component, Package, Project};
use fgui_xml::Element;
use std::path::PathBuf;

/// A child stop only silences voices belonging to that instance and its descendants.
pub struct AudioEvent<'a> {
    pub frame: f64,
    pub scope: Vec<usize>,
    pub sound: Option<(&'a str, f32)>,
}
#[derive(Clone, Copy)]
struct Clock {
    origin: f64,
    scale: f64,
    cutoff: f64,
}
impl Clock {
    fn at(self, frame: f64) -> f64 {
        self.origin + self.scale * frame
    }
}
struct Scan<'a> {
    lo: f64,
    hi: f64,
    scope: Vec<usize>,
    events: Vec<AudioEvent<'a>>,
    remaining: usize,
}
impl<'a> Scan<'a> {
    fn visit(&mut self, clip: &'a Transition, clock: Clock) {
        if self.remaining == 0 || clock.origin > self.hi || clock.cutoff <= self.lo {
            return;
        }
        self.remaining -= 1;
        for (at, url, volume) in &clip.sounds {
            let frame = clock.at(*at);
            if frame > self.hi || frame >= clock.cutoff {
                break;
            }
            if frame > self.lo {
                self.events.push(AudioEvent {
                    frame,
                    scope: self.scope.clone(),
                    sound: Some((url, *volume)),
                });
            }
        }
        for (index, trigger) in clip.children.iter().enumerate() {
            let start = clock.at(trigger.start);
            if start > self.hi {
                break;
            }
            // Replacement ends the entire instance. A stop item only limits each play.
            let cutoff = trigger
                .replaced
                .map(|f| clock.at(f))
                .unwrap_or(f64::INFINITY)
                .min(clock.cutoff);
            if cutoff <= self.lo || !trigger.clip.has_audio() {
                continue;
            }
            self.scope.push(index);
            if cutoff < clock.cutoff && cutoff <= self.hi {
                self.events.push(AudioEvent {
                    frame: cutoff,
                    scope: self.scope.clone(),
                    sound: None,
                });
            }
            let scale = clock.scale * clip.fps / trigger.clip.fps;
            let cycle = trigger.cycle(clip.fps);
            let span = cycle.frames * scale;
            if span > 0. && !cycle.continuous {
                // Include the preceding cycle so a boundary stop precedes frame-zero cues.
                let first = (((self.lo - start) / span).floor() as u64).saturating_sub(1);
                let mut last = ((self.hi.min(cutoff) - start) / span).floor() as u64;
                if trigger.times > 0 {
                    last = last.min((trigger.times - 1) as u64);
                }
                for n in first..=last {
                    if self.remaining == 0 {
                        break;
                    }
                    let origin = start + n as f64 * span;
                    if origin >= cutoff {
                        break;
                    }
                    let end = start + (n + 1) as f64 * span;
                    if cycle.limited && end > self.lo && end <= self.hi && end < cutoff {
                        self.events.push(AudioEvent {
                            frame: end,
                            scope: self.scope.clone(),
                            sound: None,
                        });
                    }
                    self.visit(
                        &trigger.clip,
                        Clock {
                            origin,
                            scale,
                            cutoff: if cycle.limited {
                                cutoff.min(end)
                            } else {
                                cutoff
                            },
                        },
                    );
                }
            } else if !cycle.limited {
                self.visit(
                    &trigger.clip,
                    Clock {
                        origin: start,
                        scale,
                        cutoff,
                    },
                );
            }
            self.scope.pop();
        }
    }
}
impl Transition {
    pub fn has_audio(&self) -> bool {
        !self.sounds.is_empty() || self.children.iter().any(|c| c.clip.has_audio())
    }
    /// Root-frame interval (lo, hi]. A seek has no events, even when crossing a cue.
    pub fn audio_events(&self, lo: f64, hi: f64) -> Vec<AudioEvent<'_>> {
        if !lo.is_finite() || !hi.is_finite() || hi <= lo || !self.has_audio() {
            return Vec::new();
        }
        let mut scan = Scan {
            lo,
            hi,
            scope: Vec::new(),
            events: Vec::new(),
            remaining: 4096,
        };
        scan.visit(
            self,
            Clock {
                origin: 0.,
                scale: 1.,
                cutoff: f64::INFINITY,
            },
        );
        scan.events.sort_by(|a, b| {
            a.frame
                .total_cmp(&b.frame)
                .then_with(|| a.sound.is_some().cmp(&b.sound.is_some()))
        });
        scan.events
    }
}

pub(super) struct Trigger {
    target: String,
    start: f64,
    stop: Option<f64>,
    replaced: Option<f64>,
    times: i32,
    clip: Transition,
}
struct Cycle {
    frames: f64,
    limited: bool,
    continuous: bool,
}
impl Trigger {
    // SDK Transition._play pairs playTimes=0 with the preceding start. The
    // resulting endTime applies to every iteration, not to the entire run.
    fn cycle(&self, fps: f64) -> Cycle {
        let limit = self
            .stop
            .map(|stop| (stop - self.start) * self.clip.fps / fps)
            .filter(|&limit| self.clip.looping || limit <= self.clip.duration);
        Cycle {
            frames: limit.unwrap_or(self.clip.duration),
            limited: limit.is_some(),
            continuous: self.clip.looping && limit.is_none(),
        }
    }
    fn local(&self, frame: f64, fps: f64) -> f64 {
        let elapsed = (frame - self.start) * self.clip.fps / fps;
        let cycle = self.cycle(fps);
        let span = cycle.frames;
        if cycle.continuous {
            return elapsed;
        }
        if span <= 0. || (self.times > 0 && elapsed >= span * f64::from(self.times)) {
            span
        } else {
            elapsed.rem_euclid(span)
        }
    }
}
struct Resolver<'a> {
    project: &'a Project,
    stack: Vec<PathBuf>,
    remaining: usize,
}
impl Resolver<'_> {
    fn resolve(&mut self, pkg: &Package, base: &Component, node: &Element, clip: &mut Transition) {
        let mut commands: Vec<_> = node
            .elems()
            .filter(|e| e.name == "item" && e.attr("type") == Some("Transition"))
            .collect();
        commands.sort_by(|a, b| at(a, "time").total_cmp(&at(b, "time")));
        for item in commands {
            // Plain Transition::read already counted this item as unsupported.
            if self.link(pkg, base, clip, item).is_some() {
                clip.skipped -= 1;
            }
        }
        for child in &clip.children {
            let cycle = child.cycle(clip.fps);
            let loops = cycle.continuous || child.times < 0;
            let count = if loops { 1. } else { f64::from(child.times) };
            let span = cycle.frames * clip.fps / child.clip.fps;
            let end = child.start + span * count;
            let finish = if loops {
                child.replaced.unwrap_or(end)
            } else {
                child.replaced.unwrap_or(end).min(end)
            };
            clip.duration = clip.duration.max(finish.ceil());
            clip.looping |= loops && child.replaced.is_none() && span > 0.;
            clip.markers.push(finish.ceil());
            clip.skipped += child.clip.skipped;
        }
        clip.markers.sort_by(f64::total_cmp);
        clip.markers.dedup();
    }
    fn link(
        &mut self,
        pkg: &Package,
        base: &Component,
        clip: &mut Transition,
        item: &Element,
    ) -> Option<()> {
        let target = item.attr("target")?;
        let value = item.attr("value").or_else(|| item.attr("startValue"))?;
        let (name, times) = value.split_once(',').unwrap_or((value, "1"));
        let times = times.trim().parse::<i32>().ok()?;
        if name.is_empty() || times < -1 || item.attr("tween") == Some("true") {
            return None;
        }
        let start = at(item, "time");
        if times == 0 {
            let child = clip.children.iter_mut().rev().find(|c| {
                c.target == target
                    && c.clip.name == name
                    && c.stop.is_none()
                    && c.replaced.is_none()
            })?;
            child.stop = Some(start);
            return Some(());
        }
        if self.stack.len() >= 32 || self.remaining == 0 {
            return None;
        }
        let el = base
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")?
            .elems()
            .find(|e| e.name == "component" && e.attr("id") == Some(target))?;
        let pkg = match el.attr("pkg").filter(|s| !s.is_empty()) {
            Some(id) => self.project.package_by_id(id)?,
            None => pkg,
        };
        self.remaining -= 1;
        let child = self.project.load_component(pkg, el.attr("src")?).ok()?;
        if self.stack.contains(&child.path) {
            return None;
        }
        let node = child
            .doc
            .root
            .elems()
            .find(|e| e.name == "transition" && e.attr("name") == Some(name))?;
        let mut linked = Transition::read(&child)
            .into_iter()
            .find(|c| c.name == name)?;
        self.stack.push(child.path.clone());
        self.resolve(pkg, &child, node, &mut linked);
        self.stack.pop();
        // A new start replaces the previous clock on this instance.
        if let Some(prev) = clip
            .children
            .iter_mut()
            .rev()
            .find(|c| c.target == target && c.replaced.is_none())
        {
            prev.replaced = Some(start);
        }
        clip.children.push(Trigger {
            target: target.into(),
            start,
            stop: None,
            replaced: None,
            times,
            clip: linked,
        });
        Some(())
    }
}
impl Transition {
    pub fn read_linked(project: &Project, pkg: &Package, base: &Component) -> Vec<Self> {
        let mut clips = Self::read(base);
        let mut resolver = Resolver {
            project,
            stack: vec![base.path.clone()],
            remaining: 1024,
        };
        for (clip, node) in clips
            .iter_mut()
            .zip(base.doc.root.elems().filter(|n| n.name == "transition"))
        {
            resolver.resolve(pkg, base, node, clip);
        }
        clips
    }
    pub(crate) fn child_at(&self, id: &str, frame: f64) -> Option<(&Self, f64)> {
        let t = self
            .children
            .iter()
            .rev()
            .find(|t| t.target == id && t.start <= frame)?;
        Some((&t.clip, t.local(frame, self.fps)))
    }
}

#[cfg(test)]
mod clock_tests {
    use super::*;
    fn timeline(fps: f64, duration: f64) -> Transition {
        Transition {
            name: "child".into(),
            fps,
            duration,
            markers: vec![],
            skipped: 0,
            looping: false,
            sounds: vec![],
            tracks: vec![],
            children: vec![],
        }
    }
    #[test]
    fn seek_nested_instances_in_both_directions_across_truncated_repeats() {
        let mut parent = timeline(24., 40.);
        for (id, begin, times, stop) in [("left", 4., 2, Some(10.)), ("right", 8., 1, None)] {
            parent.children.push(Trigger {
                target: id.into(),
                start: begin,
                stop,
                replaced: None,
                times,
                clip: timeline(60., 30.),
            });
        }
        let local = |id, frame| parent.child_at(id, frame).map(|(_, t)| t);
        // 6 parent frames = 15 child frames, and the paired stop limits each cycle.
        for (frame, left, right) in [
            (20., Some(15.), Some(30.)),
            (16., Some(15.), Some(20.)),
            (11., Some(2.5), Some(7.5)),
            (10., Some(0.), Some(5.)),
            (7., Some(7.5), None),
            (3., None, None),
            (11., Some(2.5), Some(7.5)),
        ] {
            assert_eq!(local("left", frame), left);
            assert_eq!(local("right", frame), right);
        }
    }
}

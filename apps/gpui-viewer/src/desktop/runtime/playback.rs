//! One independent clock per (instance path, transition). A completed clock holds
//! its final pose until replay, stopOnExit, or leaving the preview.
use super::*;
use fgui_xml::Element;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Default)]
pub(super) struct Player {
    library: BTreeMap<PathBuf, Vec<Transition>>,
    sources: BTreeMap<Vec<usize>, PathBuf>,
    playing: Vec<Playback>,
    pub(super) mixer: sound::Mixer,
}
struct Playback {
    path: Vec<usize>,
    index: usize,
    start: Instant,
    delay: f64,
    times: i32,
    done: bool,
    heard: f64,
}
impl Playback {
    fn frame(
        &mut self,
        clip: &Transition,
        now: Instant,
        ws: &Workspace,
        mixer: &mut sound::Mixer,
    ) -> Option<f64> {
        let elapsed = now.saturating_duration_since(self.start).as_secs_f64() - self.delay;
        if elapsed < 0. {
            return None;
        }
        let frame = elapsed * clip.fps;
        if clip.has_audio() && frame > self.heard {
            let mut lo = self.heard;
            if let Some(since) = mixer.since().filter(|t| *t > self.start) {
                lo = lo
                    .max((since.duration_since(self.start).as_secs_f64() - self.delay) * clip.fps);
            }
            self.heard = frame;
            if mixer.active() {
                for event in sound::events(clip, lo, frame, self.times) {
                    let mut scope = sound::scope(&self.path, self.index);
                    scope.extend(event.scope);
                    if let Some((url, volume)) = event.sound {
                        mixer.emit(ws, url, volume, scope);
                    } else {
                        mixer.cancel(&scope);
                    }
                }
            }
        }
        if clip.looping {
            return Some(frame.floor());
        }
        if clip.duration == 0. || self.times > 0 && frame >= clip.duration * f64::from(self.times) {
            self.done = true;
            Some(clip.duration)
        } else {
            Some(frame.rem_euclid(clip.duration).floor())
        }
    }
}
impl Player {
    pub(super) fn register(
        &mut self,
        ws: &Workspace,
        pkg: &fgui_model::Package,
        base: &fgui_model::Component,
        path: &[usize],
    ) {
        if !base.doc.root.elems().any(|e| e.name == "transition") {
            return;
        }
        self.library
            .entry(base.path.clone())
            .or_insert_with(|| Transition::read_linked(&ws.project, pkg, base));
        self.sources.insert(path.to_vec(), base.path.clone());
    }
    pub(super) fn action(&mut self, path: &[usize], action: &Element, matched: bool, now: Instant) {
        let Some(source) = self.sources.get(path) else {
            return;
        };
        let Some(index) = self.library[source]
            .iter()
            .position(|c| Some(c.name.as_str()) == action.attr("transitionName"))
        else {
            return;
        };
        if !matched && !matches!(action.attr("stopOnExit"), Some("true" | "1")) {
            return;
        }
        self.mixer.cancel(&sound::scope(path, index));
        self.playing.retain(|p| p.path != path || p.index != index);
        if matched {
            let delay = action
                .attr("delay")
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v >= 0.)
                .unwrap_or(0.);
            let times = action
                .attr("playTimes")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            self.playing.push(Playback {
                path: path.to_vec(),
                index,
                start: now,
                delay,
                times,
                done: false,
                heard: -1.,
            });
        }
    }
    pub(super) fn frames(
        &mut self,
        now: Instant,
        ws: &Workspace,
    ) -> HashMap<Vec<usize>, Vec<(&Transition, f64)>> {
        self.mixer.flush(ws);
        let mut out = HashMap::new();
        for play in &mut self.playing {
            let clip = &self.library[&self.sources[&play.path]][play.index];
            if let Some(t) = play.frame(clip, now, ws, &mut self.mixer) {
                out.entry(play.path.clone())
                    .or_insert_with(Vec::new)
                    .push((clip, t));
            }
        }
        out
    }
    pub(super) fn ticking(&self) -> bool {
        self.playing.iter().any(|p| !p.done)
    }
    pub(super) fn clear(&mut self) {
        self.playing.clear();
        self.mixer.stop();
    }
    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        self.playing
            .iter()
            .map(|p| self.library[&self.sources[&p.path]][p.index].name.as_str())
    }
}

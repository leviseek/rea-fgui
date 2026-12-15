//! A single bounded mixer for preview clicks and independent playback clocks.
use super::super::timeline::audio::Audio;
use super::*;
use fgui_xml::Element;

#[derive(Clone)]
pub(super) struct Click {
    url: String,
    volume: f32,
}
impl Click {
    pub(super) fn read(instance: Option<&Element>, definition: Option<&Element>) -> Option<Self> {
        let attr = |key: &str| {
            instance
                .and_then(|e| e.attr(key))
                .or_else(|| definition.and_then(|e| e.attr(key)))
        };
        let url = attr("sound").filter(|v| !v.is_empty())?.to_owned();
        // Button XML stores a gain (1 = full volume), whereas Sound tracks use percentages.
        let volume = attr("soundVolume")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(1.)
            .clamp(0., 1.)
            * 100.;
        Some(Self { url, volume })
    }
}
#[derive(Default)]
pub(super) struct Mixer {
    audio: Audio,
    pending: Vec<Click>,
    inactive: bool,
    resume: Option<Instant>,
}
impl Mixer {
    pub(super) fn muted(&self) -> bool {
        self.audio.muted
    }
    pub(super) fn error(&self) -> Option<String> {
        self.audio.error.clone()
    }
    pub(super) fn active(&self) -> bool {
        !self.audio.muted && !self.inactive
    }
    pub(super) fn since(&self) -> Option<Instant> {
        self.resume
    }
    pub(super) fn toggle(&mut self) {
        self.audio.muted = !self.audio.muted;
        self.stop();
    }
    pub(super) fn focus(&mut self, focused: bool) {
        if self.inactive == focused {
            self.inactive = !focused;
            self.stop();
        }
    }
    pub(super) fn stop(&mut self) {
        self.audio.stop();
        self.pending.clear();
        self.audio.error = None;
        self.resume = Some(Instant::now());
    }
    pub(super) fn cancel(&mut self, scope: &[usize]) {
        self.audio.stop_scope(scope);
    }
    pub(super) fn click(&mut self, sound: &Click) {
        if self.active() && self.pending.len() < 16 {
            self.pending.push(sound.clone());
        }
    }
    pub(super) fn flush(&mut self, ws: &Workspace) {
        for sound in std::mem::take(&mut self.pending) {
            self.emit(ws, &sound.url, sound.volume, vec![]);
        }
    }
    pub(super) fn emit(&mut self, ws: &Workspace, url: &str, volume: f32, scope: Vec<usize>) {
        if !self.active() || volume <= 0. || !volume.is_finite() {
            return;
        }
        match ws.sound_path(url) {
            Ok(path) => self.audio.play_scoped(&path, volume.min(100.), scope),
            Err(e) => self.audio.error = Some(e),
        }
    }
    #[cfg(test)]
    pub(super) fn count(&self) -> usize {
        self.audio.voice_count()
    }
}
// Playback scopes are length-prefixed to keep parent tracks, child panels and
// nested timeline triggers in disjoint namespaces. Clicks have the empty scope.
pub(super) fn scope(path: &[usize], index: usize) -> Vec<usize> {
    let mut scope = Vec::with_capacity(path.len() + 2);
    scope.push(path.len());
    scope.extend_from_slice(path);
    scope.push(index);
    scope
}
// Scan absolute time, splitting only controller repetitions. Internal looping
// tracks and child clocks are already handled by Transition::audio_events.
pub(super) fn events(
    clip: &Transition,
    lo: f64,
    hi: f64,
    times: i32,
) -> Vec<fgui_render::AudioEvent<'_>> {
    if !clip.has_audio() || hi <= lo || hi < 0. || !hi.is_finite() {
        return Vec::new();
    }
    let len = clip.duration;
    if clip.looping || len <= 0. {
        return clip.audio_events(lo, hi);
    }
    let last = if times > 0 {
        (hi / len).floor().min(f64::from(times - 1))
    } else {
        (hi / len).floor()
    };
    let first = (lo / len).floor().max(0.).max(last - 63.);
    let mut out = Vec::new();
    for pass in first as u64..=last as u64 {
        let start = pass as f64 * len;
        for mut event in clip.audio_events((lo - start).max(-1.), (hi - start).min(len)) {
            event.frame += start;
            out.push(event);
            if out.len() >= 4096 {
                return out;
            }
        }
    }
    out
}

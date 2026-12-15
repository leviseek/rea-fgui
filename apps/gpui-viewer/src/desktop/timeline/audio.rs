//! Timeline edge detection is separate from device I/O. Seeking never auditions a cue.
use std::path::Path;
#[derive(Default)]
pub(in crate::desktop) struct Audio {
    from: Option<f64>,
    voices: Vec<(Vec<usize>, Voice)>,
    pub muted: bool,
    pub error: Option<String>,
}
impl Audio {
    pub fn stop(&mut self) {
        self.voices.clear();
        self.from = None;
    }
    pub fn begin(&mut self, frame: f64) {
        self.stop();
        self.error = None;
        self.from = Some(if frame == 0. { -1. } else { frame });
    }
    pub fn interval(&mut self, frame: f64) -> Option<(f64, f64)> {
        let last = self.from?;
        self.from = Some(frame);
        (frame > last && !self.muted).then_some((last, frame))
    }
    pub fn playing(&mut self) -> bool {
        self.voices.retain(|(_, voice)| voice.playing());
        !self.voices.is_empty()
    }
    #[cfg(test)]
    pub fn voice_count(&self) -> usize {
        self.voices.len()
    }
    pub fn stop_scope(&mut self, scope: &[usize]) {
        self.voices.retain(|(owner, _)| !owner.starts_with(scope));
    }
    pub fn play(&mut self, path: &Path, volume: f32) {
        self.play_scoped(path, volume, Vec::new());
    }
    pub fn play_scoped(&mut self, path: &Path, volume: f32, scope: Vec<usize>) {
        if volume == 0. || self.muted {
            return;
        }
        self.playing();
        if self.voices.len() >= 16 {
            self.voices.remove(0);
        }
        match Voice::start(path, volume) {
            Ok(v) => self.voices.push((scope, v)),
            Err(e) => self.error = Some(e),
        }
    }
}
#[cfg(windows)]
use windows_audio::Voice;
#[cfg(windows)]
mod windows_audio {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    #[link(name = "winmm")]
    extern "system" {
        fn mciSendStringW(
            command: *const u16,
            response: *mut u16,
            len: u32,
            window: *mut std::ffi::c_void,
        ) -> u32;
    }
    fn send(command: &str) -> Result<String, String> {
        let wide: Vec<_> = command.encode_utf16().chain([0]).collect();
        let mut out = [0u16; 128];
        // SAFETY: the command is NUL-terminated, the writable response size is in UTF-16 units, and no callback is requested.
        let code = unsafe {
            mciSendStringW(
                wide.as_ptr(),
                out.as_mut_ptr(),
                out.len() as u32,
                std::ptr::null_mut(),
            )
        };
        if code != 0 {
            return Err(format!("音效播放失败（Windows MCI {code}）"));
        }
        Ok(String::from_utf16_lossy(
            &out[..out.iter().position(|x| *x == 0).unwrap_or(out.len())],
        ))
    }
    pub(super) struct Voice(String);
    impl Voice {
        pub(super) fn start(path: &Path, volume: f32) -> Result<Self, String> {
            static NEXT: AtomicU64 = AtomicU64::new(1);
            let id = format!("reaSound{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let file = path.to_str().ok_or("无法读取音效路径")?;
            let file = file.strip_prefix(r"\\?\").unwrap_or(file);
            if file.contains('"') || file.chars().any(char::is_control) {
                return Err("音效路径无效".into());
            }
            send(&format!("open \"{file}\" type mpegvideo alias {id}"))?;
            let voice = Self(id);
            let id = &voice.0;
            send(&format!(
                "setaudio {id} volume to {}",
                (volume * 10.).round() as u32
            ))?;
            send(&format!("play {id}"))?;
            Ok(voice)
        }
        pub(super) fn playing(&self) -> bool {
            send(&format!("status {} mode", self.0)).is_ok_and(|s| s == "playing")
        }
    }
    impl Drop for Voice {
        fn drop(&mut self) {
            let _ = send(&format!("close {}", self.0));
        }
    }
}
#[cfg(not(windows))]
struct Voice;
#[cfg(not(windows))]
impl Voice {
    fn start(_: &Path, _: f32) -> Result<Self, String> {
        Err("当前平台仅支持编辑音效".into())
    }
    fn playing(&self) -> bool {
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(windows)]
    #[ignore = "需要 Windows MCI 音频后端，使用静音 PCM 验证"]
    fn windows_silent_wav() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("静音 测试.wav");
        let mut wav=b"RIFF\x64\x06\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x40\x06\0\0".to_vec();
        wav.resize(1644, 0);
        std::fs::write(&path, wav).unwrap();
        let mut audio = Audio::default();
        audio.begin(0.);
        let path = path.canonicalize().unwrap();
        audio.play_scoped(&path, 35., vec![0, 1]);
        assert_eq!(audio.error, None);
        audio.stop_scope(&[1]);
        assert_eq!(audio.voices.len(), 1);
        audio.stop_scope(&[0]);
        assert!(audio.voices.is_empty());
        audio.play(&path, 35.);
        assert_eq!(audio.error, None);
        assert_eq!(audio.voices.len(), 1);
        audio.stop();
        assert!(audio.voices.is_empty());
    }
    #[test]
    fn cues_cover_skipped_frames_pause_seek_and_replay() {
        let mut audio = Audio::default();
        let mut triggered = vec![];
        let mut tick = |a: &mut Audio, f: f64| {
            if let Some((lo, hi)) = a.interval(f) {
                triggered.extend([0., 2., 3., 6.].into_iter().filter(|v| *v > lo && *v <= hi));
            }
        };
        audio.begin(0.);
        tick(&mut audio, 0.);
        tick(&mut audio, 3.);
        tick(&mut audio, 3.);
        audio.stop();
        tick(&mut audio, 6.);
        audio.begin(3.);
        tick(&mut audio, 6.);
        audio.stop();
        tick(&mut audio, 1.);
        audio.begin(1.);
        tick(&mut audio, 2.);
        audio.begin(0.);
        tick(&mut audio, 0.);
        audio.muted = true;
        tick(&mut audio, 6.);
        assert_eq!(triggered, vec![0., 2., 3., 6., 2., 0.]);
    }
}

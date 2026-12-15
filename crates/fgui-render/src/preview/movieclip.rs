use super::*;
use fgui_model::MovieclipState;

/// JTA source frames share textures; only materialize requested frames on the logical canvas.
pub struct MovieClip {
    state: MovieclipState,
    // (exclusive end in ms, source frame), including the return leg of a swing.
    ends: Vec<(u64, usize)>,
    repeat: u64,
    cached: HashMap<usize, Arc<RgbaImage>>,
}
impl MovieClip {
    pub fn load(path: &Path) -> Result<Self, String> {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        let state = fgui_model::movieclipedit::parse_bytes(&data).map_err(|e| e.to_string())?;
        Self::from_state(state)
    }
    pub fn state(&self) -> &MovieclipState {
        &self.state
    }
    pub fn from_state(state: MovieclipState) -> Result<Self, String> {
        if !(1..=127).contains(&state.fps)
            || !(0..=255).contains(&state.speed)
            || !(0..=255).contains(&state.repeat_delay)
        {
            return Err("无效动画时间参数".into());
        }
        let n = state.frames.len();
        if n == 0 {
            return Err("没有可预览的帧".into());
        }
        let (w, h) = (state.width, state.height);
        if w <= 0 || h <= 0 || w.max(h) > 8192 || i64::from(w) * i64::from(h) > 16_777_216 {
            return Err(format!("无效动画尺寸 {w} × {h}"));
        }
        // The publisher truncates interval, addDelay and repeatDelay separately.
        let ms = |units: i32| (1000. / state.fps as f64 * units as f64) as u64;
        let interval = ms(state.speed.max(1));
        let repeat = ms(state.repeat_delay);
        let mut ends = Vec::new();
        let mut end = 0;
        let turn = if state.swing { n - 1 } else { 0 };
        for i in (0..n).chain((1..turn).rev()) {
            let f = &state.frames[i];
            if f.delay < 0
                || f.width < 0
                || f.height < 0
                || f.texture >= state.textures.len() as i32
            {
                return Err(format!("帧 {i} 数据无效"));
            }
            end += interval + ms(f.delay);
            ends.push((end, i));
        }
        Ok(Self {
            state,
            ends,
            repeat,
            cached: HashMap::new(),
        })
    }
    pub fn frame_count(&self) -> usize {
        self.state.frames.len()
    }
    pub fn frame_start_ms(&self, index: usize) -> u64 {
        let index = index.min(self.frame_count() - 1);
        if index == 0 {
            0
        } else {
            self.ends[index - 1].0
        }
    }
    /// Absolute sampling, including after backward seeks. Repeat delay holds frame zero
    /// only after a wrap, never on the first pass.
    pub fn sample(&self, elapsed_ms: u64) -> (usize, u64) {
        let span = self.ends.last().unwrap().0;
        let t = if elapsed_ms < span {
            elapsed_ms
        } else {
            let cycle = (elapsed_ms - span) % (span + self.repeat);
            if cycle < self.repeat {
                return (0, self.repeat - cycle + self.ends[0].0);
            }
            cycle - self.repeat
        };
        let (end, index) = self.ends[self.ends.partition_point(|&(end, _)| end <= t)];
        (index, end - t)
    }
    pub fn pixels(&mut self, index: usize) -> Result<Arc<RgbaImage>, String> {
        if let Some(img) = self.cached.get(&index) {
            return Ok(img.clone());
        }
        let f = self.state.frames.get(index).ok_or("帧号越界")?;
        let canvas = self.pixels_at(index, f.x, f.y)?;
        if self.cached.len() >= 128 || (self.cached.len() + 1) * canvas.len() > 32 << 20 {
            self.cached.clear();
        }
        let img = Arc::new(canvas);
        self.cached.insert(index, img.clone());
        Ok(img)
    }
    /// Render from the original texture so dragging a clipped frame can reveal hidden pixels.
    pub fn pixels_at(&self, index: usize, x: i32, y: i32) -> Result<RgbaImage, String> {
        let (w, h) = (self.state.width as u32, self.state.height as u32);
        let mut canvas = RgbaImage::new(w, h);
        if let Some(img) = self.frame_image(index)? {
            image::imageops::replace(&mut canvas, &img, x.into(), y.into());
        }
        Ok(canvas)
    }
    /// Frame pixels at the declared size, before canvas translation and clipping.
    pub fn frame_image(&self, index: usize) -> Result<Option<RgbaImage>, String> {
        let f = self.state.frames.get(index).ok_or("帧号越界")?;
        if f.texture >= 0 && f.width > 0 && f.height > 0 {
            let bytes = &self.state.textures[f.texture as usize];
            let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
                .with_guessed_format()
                .map_err(|e| e.to_string())?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            limits.max_alloc = Some(128 << 20);
            reader.limits(limits);
            let img = reader
                .decode()
                .map_err(|e| format!("帧 {index}: {e}"))?
                .into_rgba8();
            let (fw, fh) = (f.width as u32, f.height as u32);
            if fw * fh > 16_777_216 {
                return Err(format!("帧 {index} 尺寸过大"));
            }
            let img = if img.dimensions() == (fw, fh) {
                img
            } else {
                image::imageops::resize(&img, fw, fh, image::imageops::FilterType::Nearest)
            };
            Ok(Some(img))
        } else {
            Ok(None)
        }
    }
}

impl Renderer {
    pub fn invalidate_movieclip(&mut self, path: &Path) {
        self.movies.remove(path);
    }

    /// Earliest pending frame boundary on the runtime clock, absent for still scenes.
    pub fn next_movieclip_ms(&self) -> Option<u64> {
        self.next_movieclip
    }

    pub(super) fn movie_image(
        &mut self,
        path: PathBuf,
        el: &Element,
        gear: Option<&str>,
    ) -> Result<Arc<RgbaImage>, String> {
        if self.movies.len() >= 16 && !self.movies.contains_key(&path) {
            self.movies.clear();
        }
        let clip = self
            .movies
            .entry(path)
            .or_insert_with_key(|path| MovieClip::load(path))
            .as_mut()
            .map_err(|e| e.clone())?;
        let (frame, playing) = match gear {
            Some(value) => {
                let (f, p) = value.split_once(',').unwrap_or((value, "p"));
                (num(Some(f), 0), p != "s")
            }
            None => (
                num(el.attr("frame"), 0),
                !matches!(el.attr("playing"), Some("false" | "0")),
            ),
        };
        let index = (frame.max(0) as usize).min(clip.frame_count() - 1);
        let Some(time) = self
            .movie_time
            .filter(|_| playing && clip.frame_count() > 1)
        else {
            return clip.pixels(index);
        };
        let (index, remaining) = clip.sample(time.saturating_add(clip.frame_start_ms(index)));
        let next = time.saturating_add(remaining);
        self.next_movieclip = Some(self.next_movieclip.map_or(next, |n| n.min(next)));
        clip.pixels(index)
    }
}

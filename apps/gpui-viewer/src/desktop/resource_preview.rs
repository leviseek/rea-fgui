//! Small, proportional samples for the library dock and pointer card.
use super::*;
#[cfg(test)]
use std::path::Path;

fn font_sample(data: Vec<u8>) -> Option<image::RgbaImage> {
    use freetype::{bitmap::PixelMode, face::LoadFlag};
    let library = freetype::Library::init().ok()?;
    let face = library.new_memory_face(data, 0).ok()?;
    let mut out = image::RgbaImage::new(432, 204);
    let mut ink = false;
    for (size, baseline, line) in [
        (69, 80, "Aa Bb 字体"),
        (41, 148, "0123456789"),
        (30, 192, "FairyGUI 样张预览"),
    ] {
        face.set_pixel_sizes(0, size).ok()?;
        let mut pen = 12i32;
        for ch in line.chars() {
            if face.get_char_index(ch as usize).is_none()
                || face.load_char(ch as usize, LoadFlag::RENDER).is_err()
            {
                continue;
            }
            let g = face.glyph();
            let bm = g.bitmap();
            let pitch = bm.pitch();
            if pitch < 0
                || bm.width() > 512
                || bm.rows() > 512
                || bm.pixel_mode().ok()? != PixelMode::Gray
            {
                continue;
            }
            for y in 0..bm.rows() {
                for x in 0..bm.width() {
                    let a = *bm.buffer().get(y as usize * pitch as usize + x as usize)?;
                    if a != 0 {
                        if let Some(pixel) = out.get_pixel_mut_checked(
                            (pen + g.bitmap_left() + x) as u32,
                            (baseline - g.bitmap_top() + y) as u32,
                        ) {
                            *pixel = image::Rgba([233, 238, 246, a]);
                            ink = true;
                        }
                    }
                }
            }
            pen += (g.advance().x / 64) as i32;
            if pen >= 415 {
                break;
            }
        }
    }
    ink.then_some(out)
}

// Max absolute amplitude per time bucket: preserve isolated peaks and opposite-phase stereo.
fn wave(data: &[u8]) -> Option<image::RgbaImage> {
    if data.get(..4)? != b"RIFF" || data.get(8..12)? != b"WAVE" {
        return None;
    }
    let word = |s: &[u8], i: usize| Some(u16::from_le_bytes(s.get(i..i + 2)?.try_into().ok()?));
    let mut chunks = data.get(12..)?;
    let (mut fmt, mut samples) = (None, None);
    while chunks.len() >= 8 {
        let n = u32::from_le_bytes(chunks[4..8].try_into().ok()?) as usize;
        let chunk = chunks.get(8..8 + n)?;
        match &chunks[..4] {
            b"fmt " => fmt = Some(chunk),
            b"data" => samples = Some(chunk),
            _ => {}
        }
        if fmt.is_some() && samples.is_some() {
            break;
        }
        chunks = chunks.get(8 + n + (n & 1)..)?;
    }
    let (f, s) = (fmt?, samples?);
    let kind = word(f, 0)?;
    let channels = word(f, 2)? as usize;
    let stride = word(f, 12)? as usize;
    let bits = word(f, 14)?;
    if !matches!((kind, bits), (1, 8 | 16 | 24 | 32) | (3, 32))
        || channels == 0
        || stride != channels * usize::from(bits / 8)
        || s.len() < stride
    {
        return None;
    }
    let mut peaks = [0f32; 216];
    let frames = s.len() / stride;
    for (t, frame) in s.chunks_exact(stride).enumerate() {
        let peak = &mut peaks[t * 216 / frames];
        for sample in frame.chunks_exact(stride / channels) {
            let a = match (kind, bits) {
                (1, 8) => (sample[0] as f32 - 128.) / 128.,
                (1, 16) => i16::from_le_bytes(sample.try_into().ok()?) as f32 / 32768.,
                (1, 24) => {
                    i32::from_le_bytes([0, sample[0], sample[1], sample[2]]) as f32 / 2147483648.
                }
                (1, 32) => i32::from_le_bytes(sample.try_into().ok()?) as f32 / 2147483648.,
                (3, 32) => f32::from_le_bytes(sample.try_into().ok()?),
                _ => return None,
            };
            if a.is_finite() {
                *peak = peak.max(a.abs().min(1.));
            }
        }
    }
    let mut out = image::RgbaImage::new(432, 180);
    for (i, peak) in peaks.into_iter().enumerate() {
        let h = (peak * 86.).round() as u32;
        for y in 89 - h..=90 + h {
            for x in 0..2 {
                out.put_pixel(i as u32 * 2 + x, y, image::Rgba([103, 210, 197, 255]));
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resource_waveform_keeps_stereo_peaks() {
        let mut data=b"RIFF\x2c\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\x40\x1f\0\0\0\x7d\0\0\x04\0\x10\0data\x08\0\0\0".to_vec();
        data.extend([0, 0, 0, 0, 255, 127, 0, 128]);
        let pixels = wave(&data).unwrap();
        assert_eq!(pixels[(0, 10)][3], 0);
        assert_eq!(pixels[(216, 10)][3], 255);
        for n in 0..data.len() {
            assert!(wave(&data[..n]).is_none());
        }
        data[32] = 0;
        assert!(wave(&data).is_none());
    }
    #[test]
    fn resource_font_sample_draws_ink() {
        assert!(font_sample(vec![0; 32]).is_none());
        if let Some(dir) = std::env::var_os("WINDIR") {
            let path = Path::new(&dir).join("Fonts/arial.ttf");
            if let Ok(bytes) = std::fs::read(path) {
                assert!(
                    font_sample(bytes)
                        .unwrap()
                        .pixels()
                        .filter(|p| p[3] > 0)
                        .count()
                        > 600
                );
            }
        }
    }
}

fn bitmap_sample(ws: &Workspace, i: usize) -> Option<image::RgbaImage> {
    let e = &ws.entries[i];
    let pkg = &ws.project.packages[e.package];
    let state = ws.project.read_font(&pkg.info.dir, &e.id).ok()?.state;
    let mut out = image::RgbaImage::new(432, 120);
    let mut pen = 6i64;
    let mut last = None;
    for g in state.glyphs.iter().filter(|g| g.id > 32).take(8) {
        let Some(id) = g.img.as_ref().or(state.atlas_image.as_ref()) else {
            continue;
        };
        if last.as_ref().is_none_or(|(key, _)| key != id) {
            let res = pkg.resource_by_id(id).filter(|r| r.kind == "image")?;
            let file = pkg.resource_file(res).canonicalize().ok()?;
            if !file.starts_with(pkg.dir().canonicalize().ok()?) {
                return None;
            }
            last = Some((
                id.clone(),
                fgui_render::decode_image(&file, [res.width, res.height])?,
            ));
        }
        let image = &last.as_ref()?.1;
        let (x, y, w, h) = if g.img.is_some() {
            (0, 0, image.width(), image.height())
        } else {
            (g.x as u32, g.y as u32, g.width as u32, g.height as u32)
        };
        if w == 0
            || h == 0
            || x.saturating_add(w) > image.width()
            || y.saturating_add(h) > image.height()
        {
            continue;
        }
        let glyph = image::imageops::crop_imm(image, x, y, w, h);
        let (tw, th) = fit(w, h, 96.min((432 - pen) as u32), 96);
        let small = image::imageops::thumbnail(&*glyph, tw, th);
        image::imageops::overlay(&mut out, &small, pen, (120 - i64::from(small.height())) / 2);
        pen += i64::from(small.width()) + 6;
        if pen >= 400 {
            break;
        }
    }
    (pen > 6).then_some(out)
}

pub(super) mod inspect;

enum Visual {
    File(std::path::PathBuf),
    Frame(Arc<RenderImage>),
    Movie(Box<fgui_render::MovieClip>),
    Loading(std::path::PathBuf, bool),
    Info(String),
}
pub(super) struct Sample {
    picture: inspect::pixels::Picture,
    visual: Visual,
    frame: Option<(usize, Arc<RenderImage>)>,
    elapsed: u64,
    timer: Option<gpui::Task<()>>,
    paused: bool,
    dock: Option<Entity<inspect::Inspection>>,
}
impl Sample {
    pub(super) fn from_editor(
        editor: &Entity<Editor>,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Self {
        let visual = resource_visual(&editor.read(cx).ws, index);
        Self::with_visual(visual, cx)
    }
    pub(super) fn from_workspace(ws: &Workspace, index: usize, cx: &mut Context<Self>) -> Self {
        Self::with_visual(resource_visual(ws, index), cx)
    }
    fn with_visual(visual: Visual, cx: &mut Context<Self>) -> Self {
        if let Visual::Loading(path, is_font) = &visual {
            let path = path.clone();
            let is_font = *is_font;
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let bytes = std::fs::read(&path).ok()?;
                        if is_font {
                            font_sample(bytes)
                        } else {
                            wave(&bytes)
                        }
                    })
                    .await;
                let _ = this.update(cx, |v, cx| {
                    v.visual = result
                        .map(|image| Visual::Frame(render_image(image)))
                        .unwrap_or_else(|| {
                            Visual::Info(
                                if is_font {
                                    "字体样张不可用"
                                } else {
                                    "该格式暂无波形 · 单击试听"
                                }
                                .into(),
                            )
                        });
                    cx.notify();
                });
            })
            .detach();
        }
        cx.on_release(|v, cx| {
            if let Visual::Frame(img) = &v.visual {
                cx.drop_image(img.clone(), None);
            }
            if let Some((_, img)) = v.frame.take() {
                cx.drop_image(img, None);
            }
        })
        .detach();
        Self {
            visual,
            picture: Default::default(),
            frame: None,
            elapsed: 0,
            paused: false,
            timer: None,
            dock: None,
        }
    }
    fn advance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Visual::Movie(clip) = &mut self.visual else {
            return;
        };
        let (index, delay) = clip.sample(self.elapsed);
        if self.frame.as_ref().map(|f| f.0) != Some(index) {
            if let Some((_, old)) = self.frame.take() {
                cx.drop_image(old, Some(window));
            }
            if let Ok(image) = clip.pixels(index) {
                let pixels = if self.dock.is_none() && (image.width() > 432 || image.height() > 288)
                {
                    let (tw, th) = fit(image.width(), image.height(), 432, 288);
                    image::imageops::thumbnail(&*image, tw, th)
                } else {
                    Arc::unwrap_or_clone(image)
                };
                self.frame = Some((index, render_image(pixels)));
            }
        }
        if clip.frame_count() > 1 && !self.paused && self.timer.is_none() {
            let delay = delay.max(16);
            let timer = cx
                .background_executor()
                .timer(std::time::Duration::from_millis(delay));
            self.timer = Some(cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |v, cx| {
                    v.elapsed += delay;
                    v.timer = None;
                    cx.notify();
                });
            }));
        }
    }
}
#[cfg(test)]
thread_local! {static LAST_FRAME: std::cell::Cell<Option<usize>>=const {std::cell::Cell::new(None)};}
#[cfg(test)]
pub(super) fn last_frame() -> Option<usize> {
    LAST_FRAME.with(|v| v.take())
}
impl Render for Sample {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui::StyledImage as _;
        self.advance(window, cx);
        if let (Some(_), Visual::File(path)) = (&self.dock, &self.visual) {
            if let gpui::ImageSource::Resource(resource) = gpui::ImageSource::from(path.clone()) {
                if let Some(Ok(image)) = window.get_asset::<gpui::ImgResourceLoader>(&resource, cx)
                {
                    return self.image_dock(image, cx);
                }
                if !self.picture.requested {
                    self.picture.requested = true;
                    let (ready, _) = cx.fetch_asset::<gpui::ImgResourceLoader>(&resource);
                    cx.spawn(async move |this, cx| {
                        let _ = ready.await;
                        let _ = this.update(cx, |_, cx| cx.notify());
                    })
                    .detach();
                }
            }
        }
        #[cfg(test)]
        if self.dock.is_some() {
            LAST_FRAME.with(|v| v.set(self.frame.as_ref().map(|f| f.0)));
        }
        #[cfg(test)]
        let stamp = match &self.visual {
            Visual::Movie(_) => format!(
                "sample-frame-{}",
                self.frame.as_ref().map_or(usize::MAX, |f| f.0)
            ),
            Visual::Frame(pixels)
                if pixels
                    .as_bytes(0)
                    .is_some_and(|b| b.chunks_exact(4).any(|p| p[3] != 0)) =>
            {
                "sample-ink".to_string()
            }
            _ => "sample-other".to_string(),
        };
        let content = match &self.visual {
            Visual::File(path) => gpui::img(path.clone())
                .size_full()
                .object_fit(gpui::ObjectFit::Contain)
                .with_fallback(|| div().text_xs().child("无法预览图片").into_any_element())
                .into_any_element(),
            Visual::Frame(frame) => gpui::img(frame.clone())
                .size_full()
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element(),
            Visual::Loading(..) => div().child("载入中…").into_any_element(),
            Visual::Movie(_) => {
                if let Some((_, frame)) = &self.frame {
                    gpui::img(frame.clone())
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain)
                        .into_any_element()
                } else {
                    div().child("动画预览不可用").into_any_element()
                }
            }
            Visual::Info(info) => div().p_2().child(info.clone()).into_any_element(),
        };

        let body = div();
        #[cfg(test)]
        let body = body.debug_selector(move || stamp.clone());
        let content = body
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .text_color(rgb(0xbdbdbd))
            .child(content);
        let Some(state) = &self.dock else {
            return content.bg(rgb(0x252525));
        };
        let mut shell = div().size_full().flex().flex_col().overflow_hidden();
        if matches!(
            self.visual,
            Visual::Frame(_) | Visual::Movie(_) | Visual::File(_)
        ) {
            shell = shell.child(inspect::pane(state, content, cx));
        } else {
            return content.bg(rgb(0x252525));
        }
        if matches!(&self.visual,Visual::Movie(clip) if clip.frame_count()>1) {
            shell = shell.child(self.transport(cx));
        }
        shell
    }
}
fn resource_visual(ws: &Workspace, i: usize) -> Visual {
    let e = &ws.entries[i];
    let pkg = &ws.project.packages[e.package];
    let item = &pkg.info.resources[e.resource];
    if e.component {
        let mut renderer = fgui_render::Renderer::default();
        let doc = ws.tabs.iter().find(|d| d.entry == i);
        let pages = doc.map(|d| d.pages.clone()).unwrap_or_default();
        let ops = doc.map_or(&[][..], |d| d.pending.as_slice());
        return match renderer.render_pages(&ws.project, &pkg.info.dir, &e.id, ops, &pages) {
            Ok(frame) => {
                let mut image = frame.pixels;
                if image.width() > 432 || image.height() > 288 {
                    image = image::DynamicImage::ImageRgba8(image)
                        .thumbnail(432, 288)
                        .into_rgba8();
                }
                Visual::Frame(render_image(image))
            }
            Err(_) => Visual::Info("组件预览不可用".into()),
        };
    }
    let path = pkg.resource_file(item);
    if item.kind == "image" {
        return Visual::File(path);
    }
    if item.kind == "movieclip" {
        if let Ok(clip) = fgui_render::MovieClip::load(&path) {
            return Visual::Movie(Box::new(clip));
        }
    }
    if item.kind == "font" && e.name.to_ascii_lowercase().ends_with(".fnt") {
        if let Some(image) = bitmap_sample(ws, i) {
            return Visual::Frame(render_image(image));
        }
    } else if matches!(item.kind.as_str(), "font" | "sound")
        && std::fs::metadata(&path).is_ok_and(|m| m.len() <= 32 << 20)
    {
        return Visual::Loading(path, item.kind == "font");
    }
    let bytes = std::fs::metadata(&path)
        .map(|m| format!("{} B", m.len()))
        .unwrap_or_else(|_| "文件不可用".into());
    let kind = match item.kind.as_str() {
        "sound" => "音频",
        "font" => "字体",
        "movieclip" => "动画",
        "spine" => "骨骼动画",
        other => other,
    };
    Visual::Info(format!("{kind} · {bytes}"))
}

impl Editor {
    pub(super) fn resource_dock(
        &self,
        i: usize,
        inspection: Entity<inspect::Inspection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let e = &self.ws.entries[i];
        let pkg = &self.ws.project.packages[e.package];
        let r = &pkg.info.resources[e.resource];
        let key = gpui::SharedString::from(format!(
            "library-preview:{}:{}:{}:{:?}",
            pkg.resource_file(r).display(),
            pkg.info.id,
            e.id,
            r.scale9
        ));
        let sample = window.use_keyed_state(key, cx, |_, cx| {
            let mut sample = Sample::with_visual(resource_visual(&self.ws, i), cx);
            cx.observe(&inspection, |_, _, cx| cx.notify()).detach();
            sample.picture.grid = r.scale9;
            sample.dock = Some(inspection);
            sample
        });
        let details = match r.kind.as_str() {
            "image" => match (r.width, r.height) {
                (Some(w), Some(h)) => format!("{w} × {h}"),
                _ => "图片".into(),
            },
            "font" | "movieclip" => "双击打开".into(),
            "sound" => if self.listening == Some(i) {
                "单击停止"
            } else {
                "单击试听"
            }
            .into(),
            _ => r.kind.clone(),
        };
        let name = e.name.clone();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .px_2()
            .pb(px(7.))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .h(px(29.))
                    .gap_1()
                    .text_color(rgb(0xbdbdbd))
                    .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                    .child(div().flex_none().child(details))
                    .when(r.kind == "image" && self.ws.require_main().is_ok(), |d| {
                        d.child(
                            div()
                                .id("edit-nine")
                                .debug_selector(|| "edit-nine".into())
                                .cursor_pointer()
                                .flex_none()
                                .rounded_sm()
                                .px_1()
                                .py(px(3.))
                                .text_color(rgb(0xcce2ff))
                                .bg(rgb(0x364b61))
                                .hover(|s| s.bg(rgb(0x446c8d)))
                                .child("编辑九宫格")
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    if s.project_tools.selected == Some(i) {
                                        s.project_action("图片缩放", w, cx);
                                    }
                                })),
                        )
                    }),
            )
            .child(
                div()
                    .debug_selector(move || format!("dock-{name}"))
                    .flex_1()
                    .min_h_0()
                    .child(sample),
            )
    }
}

fn fit(w: u32, h: u32, mw: u32, mh: u32) -> (u32, u32) {
    let k = (mw as f64 / w as f64).min(mh as f64 / h as f64);
    (
        ((w as f64 * k).round() as u32).max(1),
        ((h as f64 * k).round() as u32).max(1),
    )
}

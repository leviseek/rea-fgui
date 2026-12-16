//! Use the local SimSun monochrome strike for Builder's 12-pixel Chinese labels.
//! Neither the font nor the generated bitmaps are written to the project.
use super::*;
use std::sync::OnceLock;
use ttf_parser::{Face, RasterImageFormat};

fn system_font() -> Option<Face<'static>> {
    static DATA: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    let bytes = DATA
        .get_or_init(|| {
            let dir = PathBuf::from(std::env::var_os("WINDIR")?);
            std::fs::read(dir.join("Fonts").join("simsun.ttc")).ok()
        })
        .as_ref()?;
    Face::parse(bytes, 0).ok()
}

fn raster(label: &str, ink: u32) -> Option<image::RgbaImage> {
    let width = label.chars().count();
    if !(1..=64).contains(&width) || !label.chars().all(|ch| ('一'..='鿿').contains(&ch)) {
        return None;
    }
    let font = system_font()?;
    let mut out = image::RgbaImage::new(width as u32 * 12, 12);
    let color = image::Rgba([(ink >> 16) as u8, (ink >> 8) as u8, ink as u8, 255]);
    for (i, ch) in label.chars().enumerate() {
        let glyph = font.glyph_raster_image(font.glyph_index(ch)?, 12)?;
        if glyph.pixels_per_em != 12 || glyph.width > 12 || glyph.height > 12 {
            return None;
        }
        let stride = match glyph.format {
            RasterImageFormat::BitmapMono => (glyph.width as usize).div_ceil(8) * 8,
            RasterImageFormat::BitmapMonoPacked => glyph.width as usize,
            _ => return None,
        };
        for y in 0..glyph.height as usize {
            for x in 0..glyph.width as usize {
                let bit = y * stride + x;
                if glyph.data.get(bit / 8)? & (0x80 >> (bit % 8)) != 0 {
                    let px = i as i32 * 12 + i32::from(glyph.x) + x as i32;
                    let py = 10 - i32::from(glyph.y) - i32::from(glyph.height) + y as i32;
                    *out.get_pixel_mut_checked(px as u32, py as u32)? = color;
                }
            }
        }
    }
    Some(out)
}

// Unity hints the Latin outlines against a monochrome grid, but rasterizes
// them with grayscale coverage. Reuse glyphs rather than caching user strings.
struct Letter {
    advance: i32,
    left: i32,
    top: i32,
    mask: image::GrayImage,
}

fn alphabet(size: u32) -> Option<&'static BTreeMap<char, Letter>> {
    static FONT: OnceLock<Option<BTreeMap<char, Letter>>> = OnceLock::new();
    static SMALL: OnceLock<Option<BTreeMap<char, Letter>>> = OnceLock::new();
    let cache = if size == 11 { &SMALL } else { &FONT };
    cache
        .get_or_init(|| {
            use freetype::{face::LoadFlag, RenderMode};
            let path = PathBuf::from(std::env::var_os("WINDIR")?)
                .join("Fonts")
                .join("arial.ttf");
            let library = freetype::Library::init().ok()?;
            let face = library.new_memory_face(std::fs::read(path).ok()?, 0).ok()?;
            face.set_pixel_sizes(0, size).ok()?;
            let mut alphabet = BTreeMap::new();
            for ch in ' '..='~' {
                face.load_char(ch as usize, LoadFlag::TARGET_MONO).ok()?;
                let slot = face.glyph();
                slot.render_glyph(RenderMode::Normal).ok()?;
                let bitmap = slot.bitmap();
                let (width, height) = (bitmap.width() as u32, bitmap.rows() as u32);
                if width > 32 || height > 32 || bitmap.pitch() < 0 {
                    return None;
                }
                let mut mask = image::GrayImage::new(width, height);
                if width > 0 && height > 0 {
                    let pixels = bitmap.buffer();
                    for (x, y, p) in mask.enumerate_pixels_mut() {
                        p[0] = *pixels.get(y as usize * bitmap.pitch() as usize + x as usize)?;
                    }
                }
                alphabet.insert(
                    ch,
                    Letter {
                        advance: (slot.advance().x / 64) as i32,
                        left: slot.bitmap_left(),
                        top: slot.bitmap_top(),
                        mask,
                    },
                );
            }
            Some(alphabet)
        })
        .as_ref()
}

fn latin() -> Option<&'static BTreeMap<char, Letter>> {
    alphabet(12)
}

// Static resource labels share the same glyphs as live field values.
fn latin_bitmap(label: &str, size: u32, ink: u32) -> Option<image::RgbaImage> {
    let font = alphabet(size)?;
    if label.is_empty() || label.len() > 64 {
        return None;
    }
    let width = label
        .chars()
        .try_fold(0i32, |pen, ch| Some(pen + font.get(&ch)?.advance))?;
    // Ink may extend beyond the advance, notably Arial W at 11px.
    // Symmetric padding keeps the layout center on the advance box.
    let mut result = image::RgbaImage::new(width as u32 + 4, 14);
    let mut pen = 2;
    for ch in label.chars() {
        let g = &font[&ch];
        for (x, y, alpha) in g.mask.enumerate_pixels() {
            if alpha[0] == 0 {
                continue;
            }
            let pixel = result.get_pixel_mut_checked(
                (pen + g.left + x as i32) as u32,
                (10 - g.top + y as i32) as u32,
            )?;
            *pixel = image::Rgba([(ink >> 16) as u8, (ink >> 8) as u8, ink as u8, alpha[0]]);
        }
        pen += g.advance;
    }
    Some(result)
}

// Match the desktop's 8-bit coverage blend; imageops::overlay truncates
// fractional channels and makes antialiased text too dark on opaque fills.
pub(super) fn paint_label(
    frame: &mut image::RgbaImage,
    bitmap: &image::RgbaImage,
    left: i32,
    top: i32,
) {
    for (x, y, src) in bitmap.enumerate_pixels() {
        if src[3] == 0 {
            continue;
        }
        let Some(dst) =
            frame.get_pixel_mut_checked((left + x as i32) as u32, (top + y as i32) as u32)
        else {
            continue;
        };
        if dst[3] == 255 || src[3] == 255 {
            let a = u32::from(src[3]);
            for k in 0..3 {
                dst[k] =
                    ((u32::from(src[k]) * a + u32::from(dst[k]) * (255 - a) + 127) / 255) as u8;
            }
            dst[3] = 255;
        } else {
            image::Pixel::blend(dst, src);
        }
    }
}

pub(super) fn axis_labels(frame: &mut image::RgbaImage, rects: &BTreeMap<String, [i32; 4]>) {
    for (key, letter) in [
        ("x", "X"),
        ("y", "Y"),
        ("width", "W"),
        ("height", "H"),
        ("scaleX", "X"),
        ("scaleY", "Y"),
        ("skewX", "X"),
        ("skewY", "Y"),
        ("pivotX", "X"),
        ("pivotY", "Y"),
    ] {
        let Some(&[x, y, w, h]) = rects.get(key) else {
            continue;
        };
        if w < 17 || h < 18 {
            continue;
        }
        let Some(bitmap) = latin_bitmap(letter, 11, 0xbdbdbd) else {
            continue;
        };
        // The XYInput template reserves a 14px caption just inside the frame.
        let bg = *frame.get_pixel((x + 1) as u32, (y + h / 2) as u32);
        for yy in y + 2..y + h - 2 {
            for xx in x + 1..x + 15 {
                frame.put_pixel(xx as u32, yy as u32, bg);
            }
        }
        let left = x + 1 + (14 - bitmap.width() as i32) / 2;
        paint_label(frame, &bitmap, left, y + 4);
    }
}
#[derive(Default)]
pub(super) struct Labels {
    captions: std::cell::RefCell<BTreeMap<(&'static str, u32), Option<Arc<RenderImage>>>>,
    letters: std::cell::RefCell<BTreeMap<(char, u32), Arc<RenderImage>>>,
}
impl Labels {
    pub(super) fn images(&self) -> Vec<Arc<RenderImage>> {
        self.captions
            .borrow()
            .values()
            .flatten()
            .chain(self.letters.borrow().values())
            .cloned()
            .collect()
    }
}
impl Skin {
    // The baseline is relative to the middle of the enclosing control. Leave
    // editing, IME, non-ASCII strings and unusually long values to GPUI.
    pub(in crate::desktop) fn optional_value(&self, value: &str) -> Div {
        if value != "(无)" {
            return self.latin_label(value, 0xbdbdbd, 4.);
        }
        div()
            .flex()
            .items_center()
            .flex_none()
            .child(self.latin_label("(", 0xbdbdbd, 4.))
            .child(self.caption("无", 0xbdbdbd))
            .child(self.latin_label(")", 0xbdbdbd, 4.))
    }
    pub(in crate::desktop) fn latin_label(&self, value: &str, ink: u32, baseline: f32) -> Div {
        let fallback = || {
            div()
                .text_xs()
                .text_color(rgb(ink))
                .truncate()
                .child(value.to_owned())
        };
        let Some(font) = latin() else {
            return fallback();
        };
        if value.len() > 128 || !value.chars().all(|ch| font.contains_key(&ch)) {
            return fallback();
        }
        let mut line = div().relative().flex_none().h(px(16.));
        let mut pen = 0;
        let mut cache = self.labels.letters.borrow_mut();
        for ch in value.chars() {
            let glyph = &font[&ch];
            let (width, height) = glyph.mask.dimensions();
            if width != 0 && height != 0 {
                let image = cache.entry((ch, ink)).or_insert_with(|| {
                    render_image(image::RgbaImage::from_fn(width, height, |x, y| {
                        image::Rgba([
                            (ink >> 16) as u8,
                            (ink >> 8) as u8,
                            ink as u8,
                            glyph.mask.get_pixel(x, y)[0],
                        ])
                    }))
                });
                line = line.child(
                    gpui::img(image.clone())
                        .absolute()
                        .left(px((pen + glyph.left) as f32))
                        .top(px(8. + baseline - glyph.top as f32))
                        .w(px(width as f32))
                        .h(px(height as f32)),
                );
            }
            pen += glyph.advance;
        }
        line.w(px(pen as f32))
    }
}
impl Skin {
    pub(in crate::desktop) fn caption(&self, label: &'static str, ink: u32) -> Div {
        let mut cache = self.labels.captions.borrow_mut();
        let image = cache
            .entry((label, ink))
            .or_insert_with(|| raster(label, ink).map(render_image));
        match image {
            Some(img) => div()
                .flex_none()
                .w(px(label.chars().count() as f32 * 12.))
                .h(px(12.))
                .child(gpui::img(img.clone()).size_full()),
            None => div().text_xs().text_color(rgb(ink)).child(label),
        }
    }
}

pub(super) fn is_check(key: &str) -> bool {
    matches!(
        key,
        "visible" | "grayed" | "touchable" | "useSourceSize" | "aspectLocked" | "anchor"
    )
}

// Remove the original caption only when all characters have a usable strike.
// Frame hit bounds retain the active controller's visibility and layout.
pub(super) fn take_labels(
    component: &mut fgui_model::Component,
    name: &str,
) -> BTreeMap<String, image::RgbaImage> {
    let mut labels = BTreeMap::new();
    // Keep the original titles during layout. Their measured widths position
    // subsequent checkboxes in the horizontal group.
    if name == "BasicPropsPanel.xml" {
        if let Some(list) = component.doc.root.elems().find(|n| n.name == "displayList") {
            for el in list.elems() {
                let Some(key) = el.attr("name").filter(|k| is_check(k)) else {
                    continue;
                };
                let ink = if key == "useSourceSize" {
                    0x878787
                } else {
                    0xbdbdbd
                };
                if let Some(bitmap) = el
                    .elems()
                    .find(|n| n.name == "Button")
                    .and_then(|b| b.attr("title"))
                    .and_then(|v| raster(v, ink))
                {
                    labels.insert(key.to_owned(), bitmap);
                }
            }
        }
    }
    if name == "RelationPropsItem.xml" {
        if let Some(list) = component
            .doc
            .root
            .children_mut()
            .find(|n| n.name == "displayList")
        {
            for el in list
                .children_mut()
                .filter(|n| n.attr("name") == Some("n18"))
            {
                if let Some(bitmap) = el.attr("text").and_then(|v| raster(v, 0xbdbdbd)) {
                    labels.insert("n18".into(), bitmap);
                    el.set_attr("autoSize", "none");
                    el.set_attr("text", "");
                }
            }
        }
    }
    if !matches!(
        name,
        "BasicPropsPanel.xml"
            | "GraphPropsPanel.xml"
            | "EffectPropsPanel.xml"
            | "EtcPropsPanel.xml"
    ) {
        return labels;
    }
    if let Some(list) = component
        .doc
        .root
        .children_mut()
        .find(|n| n.name == "displayList")
    {
        for el in list.children_mut().filter(|n| {
            n.name == "text"
                && n.attr("align") == Some("center")
                && n.attr("fontSize") == Some("12")
                && n.attr("color") == Some("#bdbdbd")
                && (n.attr("autoSize") == Some("none")
                    || (name == "EffectPropsPanel.xml" && n.attr("name") == Some("n59")))
        }) {
            if let (Some(key), Some(bitmap)) = (
                el.attr("name"),
                el.attr("text")
                    .and_then(|v| raster(v, 0xbdbdbd).or_else(|| latin_bitmap(v, 12, 0xbdbdbd))),
            ) {
                labels.insert(key.to_owned(), bitmap);
                el.set_attr("autoSize", "none");
                el.set_attr("text", "");
            }
        }
    }
    labels
}

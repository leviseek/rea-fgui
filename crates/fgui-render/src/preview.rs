use crate::{nine_slice, text::Fonts};
use fgui_model::{Component, Package, Project, ResourceInfo};
use fgui_xml::Element;
use image::{Rgba, RgbaImage};
use resvg::{tiny_skia, usvg};
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Frame {
    pub pixels: RgbaImage,
    pub warnings: BTreeSet<String>,
}
#[derive(Default)]
pub struct Renderer {
    images: HashMap<PathBuf, Arc<RgbaImage>>,
    fonts: Fonts,
}
#[derive(Clone, Copy)]
pub(crate) struct Box2 {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Box2 {
    pub fn clip(self, b: Self) -> Self {
        let x = self.x.max(b.x);
        let y = self.y.max(b.y);
        Self {
            x,
            y,
            w: ((self.x + self.w).min(b.x + b.w) - x).max(0),
            h: ((self.y + self.h).min(b.y + b.h) - y).max(0),
        }
    }
}
pub(crate) fn num(s: Option<&str>, default: i32) -> i32 {
    s.and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .map(|n| n.round_ties_even().clamp(-65536., 65536.) as i32)
        .unwrap_or(default)
}
fn pair(s: Option<&str>) -> [i32; 2] {
    let mut v = s.unwrap_or("").split(',');
    [num(v.next(), 0), num(v.next(), 0)]
}
pub(crate) fn color(raw: &str) -> [u8; 4] {
    let s = raw.trim_start_matches('#');
    let [a, r, g, b] = u32::from_str_radix(s, 16).unwrap_or(0).to_be_bytes();
    [r, g, b, if s.len() == 8 { a } else { 255 }]
}
pub(crate) fn mul(a: u8, b: u8) -> u8 {
    ((a as u32 * b as u32 + 127) / 255) as u8
}
impl Frame {
    pub(crate) fn blend(&mut self, x: i32, y: i32, [r, g, b, a]: [u8; 4]) {
        let p = &mut self.pixels[(x as u32, y as u32)].0;
        if a == 255 {
            *p = [r, g, b, 255];
            return;
        }
        for (ch, src) in p.iter_mut().zip([r, g, b]) {
            *ch = mul(src, a).saturating_add(mul(*ch, 255 - a));
        }
    }
    fn rect(&mut self, b: Box2, rgba: [u8; 4]) {
        for y in b.y..b.y + b.h {
            for x in b.x..b.x + b.w {
                self.blend(x, y, rgba);
            }
        }
    }
    fn sprite(&mut self, img: &RgbaImage, b: Box2, clip: Box2, res: &ResourceInfo, tint: [u8; 4]) {
        let (iw, ih) = (img.width() as i32, img.height() as i32);
        if iw == 0 || ih == 0 {
            return;
        }
        let grid = res.scale9.unwrap_or_default().map(f64::from);
        let tile = res.scale.as_deref() == Some("tile");
        for slice in nine_slice([iw as f64, ih as f64], [b.w as f64, b.h as f64], grid) {
            let [sx, sy, sw, sh] = slice.source.map(|n| n as i32);
            let [dx, dy, w, h] = slice.target.map(|n| n as i32);
            if w <= 0 || h <= 0 {
                continue;
            }
            let dst = Box2 {
                x: b.x + dx,
                y: b.y + dy,
                w,
                h,
            };
            let area = clip.clip(dst);
            let coord = |i: i32, start: i32, span: i32, len: i32| {
                if tile {
                    i % span
                } else {
                    start + (((i as i64 * 2 + 1) * span as i64) / (len as i64 * 2)) as i32
                }
            };
            for y in area.y..area.y + area.h {
                let iy = coord(y - dst.y, sy, sh, h);
                for x in area.x..area.x + area.w {
                    let ix = coord(x - dst.x, sx, sw, w);
                    if let Some(p) = img.get_pixel_checked(ix as u32, iy as u32) {
                        let mut rgba = p.0;
                        for (c, k) in rgba.iter_mut().zip(tint) {
                            *c = mul(*c, k);
                        }
                        self.blend(x, y, rgba);
                    }
                }
            }
        }
    }
}
fn decode(path: &Path) -> Option<RgbaImage> {
    if path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("svg"))
    {
        let data = std::fs::read(path).ok()?;
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).ok()?;
        let size = tree.size().to_int_size();
        if size.width().max(size.height()) > 4096 {
            return None;
        }
        let mut pix = tiny_skia::Pixmap::new(size.width(), size.height())?;
        resvg::render(&tree, tiny_skia::Transform::identity(), &mut pix.as_mut());
        let mut img = RgbaImage::from_raw(size.width(), size.height(), pix.take())?;
        for p in img.pixels_mut() {
            let a = p.0[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut p.0[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        Some(img)
    } else {
        let reader = image::ImageReader::open(path)
            .ok()?
            .with_guessed_format()
            .ok()?;
        let (w, h) = reader.into_dimensions().ok()?;
        if w.max(h) > 8192 {
            return None;
        }
        Some(image::open(path).ok()?.into_rgba8())
    }
}
struct Scene<'a> {
    project: &'a Project,
    renderer: &'a mut Renderer,
    frame: Frame,
    stack: Vec<PathBuf>,
    remaining: usize,
}
impl Renderer {
    pub fn render(&mut self, project: &Project, package: &str, key: &str) -> Result<Frame, String> {
        let pkg = project.package(package).map_err(|e| e.to_string())?;
        let comp = project
            .load_component(pkg, key)
            .map_err(|e| e.to_string())?;
        let [w, h] = pair(comp.doc.root.attr("size"));
        if w <= 0 || h <= 0 || w.max(h) > 8192 || w as u64 * h as u64 > 16_777_216 {
            return Err(format!("无效画布尺寸 {w} × {h}"));
        }
        let frame = Frame {
            pixels: RgbaImage::from_pixel(w as u32, h as u32, Rgba([32, 32, 32, 255])),
            warnings: BTreeSet::new(),
        };
        let mut scene = Scene {
            project,
            renderer: self,
            frame,
            stack: vec![],
            remaining: 20000,
        };
        let bounds = Box2 { x: 0, y: 0, w, h };
        scene.component(pkg, &comp, bounds, bounds, None, 255);
        Ok(scene.frame)
    }
}
impl<'a> Scene<'a> {
    fn component(
        &mut self,
        pkg: &'a Package,
        comp: &Component,
        bounds: Box2,
        clip: Box2,
        host: Option<&Element>,
        opacity: u8,
    ) {
        if self.stack.len() >= 32 || self.stack.contains(&comp.path) {
            self.frame.warnings.insert("cycle".into());
            return;
        }
        let root = &comp.doc.root;
        let Some(dl) = root.elems().find(|e| e.name == "displayList") else {
            return;
        };
        let [cw, ch] = pair(root.attr("size"));
        let clip = if matches!(root.attr("overflow"), Some("hidden" | "scroll")) {
            clip.clip(bounds)
        } else {
            clip
        };
        if clip.w == 0 || clip.h == 0 {
            return;
        }
        let mut pages = comp.controller_pages();
        if let Some(raw) = host.and_then(|h| h.attr("controller")) {
            let mut parts = raw.split(',');
            while let (Some(k), Some(v)) = (parts.next(), parts.next()) {
                pages.insert(k.into(), v.into());
            }
        }
        let hidden = comp.gear_hidden_with(&pages);
        let ext = host.and_then(|e| {
            e.elems().find(|n| {
                matches!(
                    n.name.as_str(),
                    "Button" | "Label" | "ComboBox" | "ProgressBar"
                )
            })
        });
        self.stack.push(comp.path.clone());
        for el in dl.elems() {
            if self.remaining == 0 {
                self.frame.warnings.insert("node limit".into());
                break;
            }
            self.remaining -= 1;
            if el.name == "group"
                || el.attr("visible") == Some("false")
                || ["id", "group"]
                    .iter()
                    .any(|k| el.attr(k).is_some_and(|v| hidden.contains(v)))
            {
                continue;
            }
            let gear = |kind: &str| {
                let g = el.elems().find(|e| e.name == kind)?;
                let page = pages.get(g.attr("controller")?)?;
                g.attr("pages")
                    .and_then(|v| v.split(',').position(|x| x == page))
                    .and_then(|i| g.attr("values")?.split('|').nth(i))
                    .filter(|s| !s.is_empty())
                    .or_else(|| g.attr("default"))
            };
            let [x, y] = pair(gear("gearXY").or_else(|| el.attr("xy")));
            let [w, h] = pair(gear("gearSize").or_else(|| el.attr("size")));
            let mut b = Box2 {
                x: bounds.x + x,
                y: bounds.y + y,
                w,
                h,
            };
            let alpha = el
                .attr("alpha")
                .and_then(|a| a.parse::<f32>().ok())
                .unwrap_or(1.);
            let mut alpha = mul(opacity, (alpha.clamp(0., 1.) * 255.).round() as u8);
            if el.attr("grayed") == Some("true") {
                alpha /= 2;
            }
            if el.attr("rotation").is_some_and(|v| v != "0")
                || el.attr("scale").is_some_and(|v| v != "1,1")
            {
                self.frame.warnings.insert("transform".into());
            }
            let mut target = pkg;
            let mut id = el.attr("src");
            let mut pid = el.attr("pkg");
            if el.name == "loader" {
                let url = ext
                    .and_then(|e| e.attr("icon"))
                    .or_else(|| el.attr("url"))
                    .unwrap_or("");
                if url.is_empty() {
                    continue;
                }
                if let Some((p, i)) = url
                    .strip_prefix("ui://")
                    .and_then(|s| s.split_at_checked(8))
                {
                    pid = Some(p);
                    id = Some(i);
                }
            }
            if let Some(p) = pid {
                let Some(other) = self.project.package_by_id(p) else {
                    self.frame.warnings.insert(format!("package {p}"));
                    continue;
                };
                target = other;
            }
            let res = id.and_then(|i| target.resource_by_id(i));
            let mut image = None;
            let mut child = None;
            if matches!(el.name.as_str(), "image" | "loader" | "component") {
                let Some(r) = res else {
                    self.frame
                        .warnings
                        .insert(format!("missing {}", id.unwrap_or("url")));
                    continue;
                };
                let natural = if r.kind == "component" {
                    match self.project.load_component(target, &r.id) {
                        Ok(c) => {
                            let s = pair(c.doc.root.attr("size"));
                            child = Some(c);
                            s
                        }
                        Err(_) => {
                            self.frame.warnings.insert(format!("component {}", r.name));
                            continue;
                        }
                    }
                } else {
                    let path = target.resource_file(r);
                    let cache = &mut self.renderer.images;
                    if !cache.contains_key(&path) {
                        let Some(img) = decode(&path) else {
                            self.frame.warnings.insert(format!("image {}", r.name));
                            continue;
                        };
                        if cache.len() >= 512 {
                            cache.clear();
                        }
                        cache.insert(path.clone(), Arc::new(img));
                    }
                    let img = cache[&path].clone();
                    let size = [img.width() as i32, img.height() as i32];
                    image = Some((img, r));
                    size
                };
                if el.attr("size").is_none() {
                    [b.w, b.h] = natural;
                }
            }
            for rel in el
                .elems()
                .filter(|e| e.name == "relation" && e.attr("target").unwrap_or("").is_empty())
            {
                for side in rel.attr("sidePair").unwrap_or("").split(',') {
                    match side.trim_end_matches('%') {
                        "width-width" | "width" => b.w += bounds.w - cw,
                        "height-height" | "height" => b.h += bounds.h - ch,
                        "left-right" | "right-right" | "right" => b.x += bounds.w - cw,
                        "bottom-bottom" | "bottom" => b.y += bounds.h - ch,
                        "center-center" | "center" if bounds.w != cw => {
                            b.x = bounds.x + (bounds.w - b.w + 1) / 2
                        }
                        "middle-middle" | "middle" if bounds.h != ch || el.name == "text" => {
                            b.y = bounds.y + (bounds.h - b.h + 1) / 2
                        }
                        _ => {}
                    }
                }
            }
            if let Some(c) = child {
                self.component(target, &c, b, clip, Some(el), alpha);
                continue;
            }
            let tint = gear("gearColor")
                .and_then(|s| s.split(',').next())
                .or_else(|| el.attr("color"));
            if let Some((img, r)) = image {
                let mut t = color(tint.unwrap_or("#ffffff"));
                t[3] = mul(t[3], alpha);
                self.frame.sprite(&img, b, clip, r, t);
                continue;
            }
            match el.name.as_str() {
                "text" | "richtext" => {
                    let text = ext
                        .and_then(|e| e.attr("title"))
                        .filter(|s| !s.is_empty())
                        .or_else(|| gear("gearText"))
                        .or_else(|| el.attr("text"))
                        .unwrap_or("");
                    let mut c = color(
                        ext.and_then(|e| e.attr("titleColor"))
                            .or(tint)
                            .unwrap_or("#000000"),
                    );
                    c[3] = mul(c[3], alpha);
                    self.renderer
                        .fonts
                        .draw(&mut self.frame, el, text, b, clip, c);
                }
                "graph" => {
                    if el.attr("type") == Some("rect") {
                        let mut c = color(el.attr("fillColor").unwrap_or("#ffffff"));
                        c[3] = mul(c[3], alpha);
                        self.frame.rect(clip.clip(b), c);
                    } else if el.attr("type").is_some() {
                        self.frame.warnings.insert("graph".into());
                    }
                }
                kind => {
                    self.frame.warnings.insert(kind.into());
                }
            }
        }
        self.stack.pop();
    }
}

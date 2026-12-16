//! Single-page region skeletons. All paths come from registered package dependencies.
use super::*;
use serde_json::Value;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

pub(super) struct Rig {
    data: Value,
    sprites: HashMap<String, Pixmap>,
    dragon: bool,
}
fn number(v: &Value, k: &str, default: f32) -> f32 {
    v[k].as_f64().map_or(default, |n| n as f32)
}
fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map_or(&[], Vec::as_slice)
}
fn named<'a>(items: &'a [Value], name: &str) -> Option<&'a Value> {
    items.iter().find(|v| v["name"] == name)
}
fn read(path: &Path) -> Result<String, String> {
    if path.metadata().map_err(|e| e.to_string())?.len() > 16 * 1024 * 1024 {
        return Err("skeleton file too large".into());
    }
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}
fn regions(text: &str, dragon: bool) -> Result<Vec<(String, [u32; 4])>, String> {
    let mut result = vec![];
    if dragon {
        let atlas: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        for v in list(&atlas, "SubTexture") {
            if v["rotated"] == true {
                return Err("rotated atlas".into());
            }
            result.push((
                v["name"].as_str().ok_or("region name")?.to_owned(),
                ["x", "y", "width", "height"].map(|k| number(v, k, 0.) as u32),
            ));
        }
    } else {
        let mut name = None;
        let mut pos = None;
        for line in text
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .skip(1)
        {
            let Some((key, value)) = line.split_once(':') else {
                name = Some(line);
                pos = None;
                continue;
            };
            let Some(region) = name else { continue };
            let mut values = value
                .split(',')
                .map(|s| s.trim().parse::<u32>().map_err(|_| "bad atlas bounds"));
            let mut next = || values.next().ok_or("short atlas bounds")?;
            match key {
                "rotate" if !matches!(value.trim(), "false" | "0") => {
                    return Err("rotated atlas".into())
                }
                "bounds" => result.push((region.to_string(), [next()?, next()?, next()?, next()?])),
                "xy" => pos = Some([next()?, next()?]),
                "size" => {
                    if let Some([x, y]) = pos {
                        result.push((region.to_string(), [x, y, next()?, next()?]))
                    }
                }
                _ => {}
            }
        }
    }
    Ok(result)
}
impl Rig {
    fn load(pkg: &Package, r: &ResourceInfo) -> Result<Self, String> {
        let dragon = r.kind == "dragonbones";
        if !r.name.to_ascii_lowercase().ends_with(".json") {
            return Err("requires JSON skeleton".into());
        }
        let data: Value =
            serde_json::from_str(&read(&pkg.resource_file(r))?).map_err(|e| e.to_string())?;
        let mut texture = None;
        let mut atlas = None;
        for id in &r.require {
            let dep = pkg.resource_by_id(id).ok_or("missing dependency")?;
            let path = pkg.resource_file(dep);
            if dep.name.to_ascii_lowercase().ends_with(".png") {
                if texture.is_some() {
                    return Err("multiple textures".into());
                }
                texture = Some(decode(&path, [None, None]).ok_or("texture decode")?);
            } else if dep.name.ends_with(".atlas")
                || dep.name.ends_with(".atlas.txt")
                || dragon && dep.name.ends_with(".json")
            {
                atlas = Some(read(&path)?);
            }
        }
        let img = texture.ok_or("missing texture")?;
        let mut sprites = HashMap::new();
        let mut budget = 16_777_216u64;
        for (id, [x, y, w, h]) in regions(&atlas.ok_or("missing atlas")?, dragon)? {
            budget = budget
                .checked_sub(w as u64 * h as u64)
                .ok_or("atlas too large")?;
            if x.saturating_add(w) > img.width() || y.saturating_add(h) > img.height() {
                return Err("atlas bounds".into());
            }
            let mut pix = Pixmap::new(w, h).ok_or("empty region")?;
            for (i, c) in pix.pixels_mut().iter_mut().enumerate() {
                let [red, g, b, a] = img.get_pixel(x + i as u32 % w, y + i as u32 / w).0;
                *c = tiny_skia::ColorU8::from_rgba(red, g, b, a).premultiply();
            }
            sprites.insert(id, pix);
        }
        Ok(Self {
            data,
            sprites,
            dragon,
        })
    }
}

// Spine key times are absolute seconds. DragonBones uses cumulative frame durations.
// Slot switches use the same boundaries as transforms, but never interpolate.
fn key_at(keys: &[Value], time: f32, dragon: bool) -> Option<(&Value, Option<(&Value, f32)>)> {
    let mut start = 0.;
    for (i, key) in keys.iter().enumerate() {
        if !dragon {
            start = number(key, "time", 0.);
        }
        if time < start {
            return None;
        }
        let Some(next) = keys.get(i + 1) else {
            return Some((key, None));
        };
        let end = if dragon {
            start + number(key, "duration", 1.).max(0.)
        } else {
            number(next, "time", 0.)
        };
        if time < end {
            let blend = (key["curve"] != "stepped").then(|| (next, (time - start) / (end - start)));
            return Some((key, blend));
        }
        start = end;
    }
    None
}
fn sample(keys: &[Value], time: f32, dragon: bool, k: &str, default: f32) -> f32 {
    let Some((key, blend)) = key_at(keys, time, dragon) else {
        return default;
    };
    let a = number(key, k, default);
    blend.map_or(a, |(next, t)| a + (number(next, k, default) - a) * t)
}
fn spine_duration(anim: &Value) -> f32 {
    let mut end = 0f32;
    for (kind, tracks) in [
        ("bones", &["translate", "rotate", "scale"][..]),
        ("slots", &["attachment"][..]),
    ] {
        if let Some(items) = anim[kind].as_object() {
            for item in items.values() {
                for track in tracks {
                    if let Some(last) = list(item, track).last() {
                        end = end.max(number(last, "time", 0.));
                    }
                }
            }
        }
    }
    end
}
impl Renderer {
    pub(super) fn skeleton_image(
        &mut self,
        pkg: &Package,
        r: &ResourceInfo,
        el: &Element,
    ) -> Result<Arc<RgbaImage>, String> {
        let path = pkg.resource_file(r);
        if self.rigs.len() >= 8 && !self.rigs.contains_key(&path) {
            self.rigs.clear();
        }
        let rig = self
            .rigs
            .entry(path)
            .or_insert_with(|| Rig::load(pkg, r))
            .as_ref()
            .map_err(Clone::clone)?;
        let db = rig.dragon;
        let root = if db {
            list(&rig.data, "armature")
                .first()
                .ok_or("missing armature")?
        } else {
            &rig.data
        };
        let name = el.attr("animationName").unwrap_or("");
        let anim = if name.is_empty() {
            &Value::Null
        } else if db {
            named(list(root, "animation"), name).ok_or("unknown animation")?
        } else {
            root["animations"].get(name).ok_or("unknown animation")?
        };
        let fps = if db {
            number(root, "frameRate", number(&rig.data, "frameRate", 24.))
        } else {
            number(&root["skeleton"], "fps", 30.)
        }
        .clamp(1., 240.);
        let duration = if db {
            number(anim, "duration", 0.)
        } else {
            spine_duration(anim)
        };
        let running = self
            .movie_time
            .filter(|_| !matches!(el.attr("playing"), Some("false" | "0")));
        let frame = num(el.attr("frame"), 0).max(0) as f32;
        let mut time = if db { frame } else { frame / fps };
        if let Some(ms) = running.filter(|_| duration > 0.) {
            time += ms as f32 / 1000. * if db { fps } else { 1. };
            let looping = !matches!(el.attr("loop"), Some("false" | "0"));
            if looping || time < duration {
                let next = ms.saturating_add(16);
                self.next_movieclip = Some(self.next_movieclip.map_or(next, |n| n.min(next)));
            }
            if looping {
                time = time.rem_euclid(duration);
            }
        }
        if duration > 0. {
            time = time.min(if db {
                (duration - 1.).max(0.)
            } else {
                duration
            });
        }
        let (w, h) = (r.width.unwrap_or(0), r.height.unwrap_or(0));
        if w <= 0 || h <= 0 || i64::from(w) * i64::from(h) > 4_194_304 {
            return Err("skeleton dimensions".into());
        }
        let mut canvas = Pixmap::new(w as u32, h as u32).ok_or("empty skeleton")?;
        let [ax, ay] = pair(r.anchor.as_deref());
        let base = Transform::from_translate(ax as f32, ay as f32);
        let sign = if db { 1. } else { -1. };
        let mut poses = HashMap::new();
        for b in list(root, if db { "bone" } else { "bones" }) {
            let id = b["name"].as_str().ok_or("bone name")?;
            let parent = if let Some(p) = b["parent"].as_str() {
                *poses.get(p).ok_or("unknown parent")?
            } else {
                base
            };
            let rest = if db { &b["transform"] } else { b };
            let tracks = if db {
                named(list(anim, "bone"), id).unwrap_or(&Value::Null)
            } else {
                &anim["bones"][id]
            };
            let keys = list(tracks, if db { "translateFrame" } else { "translate" });
            let offset = |key| number(rest, key, 0.) + sample(keys, time, db, key, 0.);
            let angles = list(tracks, if db { "rotateFrame" } else { "rotate" });
            let angle = number(rest, if db { "skX" } else { "rotation" }, 0.)
                + sample(
                    angles,
                    time,
                    db,
                    if db {
                        "rotate"
                    } else if angles.first().is_some_and(|a| a.get("angle").is_some()) {
                        "angle"
                    } else {
                        "value"
                    },
                    0.,
                );
            let scales = list(tracks, if db { "scaleFrame" } else { "scale" });
            let scale =
                |axis, rest_key| number(rest, rest_key, 1.) * sample(scales, time, db, axis, 1.);
            let pose = parent
                .pre_translate(offset("x"), sign * offset("y"))
                .pre_rotate(sign * angle)
                .pre_scale(
                    scale("x", if db { "scX" } else { "scaleX" }),
                    scale("y", if db { "scY" } else { "scaleY" }),
                );
            poses.insert(id, pose);
        }
        let skins = list(root, if db { "skin" } else { "skins" });
        let default_skin = named(skins, "default").or_else(|| skins.first());
        let skin = match el.attr("skinName").filter(|s| !s.is_empty()) {
            Some(s) => named(skins, s),
            None => default_skin,
        }
        .ok_or("unknown skin")?;
        for slot in list(root, if db { "slot" } else { "slots" }) {
            let id = slot["name"].as_str().ok_or("slot name")?;
            let bone = slot[if db { "parent" } else { "bone" }]
                .as_str()
                .ok_or("slot bone")?;
            let pose = poses.get(bone).ok_or("unknown bone")?;
            let (part, key) = if db {
                let display = named(list(anim, "slot"), id)
                    .and_then(|track| key_at(list(track, "displayFrame"), time, true));
                let index = match display {
                    Some((key, _)) => key["value"].as_i64().unwrap_or(0),
                    None => slot["displayIndex"].as_i64().unwrap_or(0),
                };
                if index < 0 {
                    continue;
                }
                let Some(s) = named(list(skin, "slot"), id) else {
                    continue;
                };
                let Some(part) = list(s, "display").get(index as usize) else {
                    continue;
                };
                (part, part["name"].as_str().ok_or("display name")?)
            } else {
                // A null attachment key hides the slot. Only the absence of a key uses setup.
                let attachment = key_at(list(&anim["slots"][id], "attachment"), time, false);
                let Some(key) = attachment
                    .map_or(&slot["attachment"], |(key, _)| &key["name"])
                    .as_str()
                else {
                    continue;
                };
                let part = skin["attachments"][id]
                    .get(key)
                    .or_else(|| default_skin?["attachments"][id].get(key))
                    .unwrap_or(&Value::Null);
                if part.is_null() {
                    continue;
                }
                (part, key)
            };
            if part["type"]
                .as_str()
                .is_some_and(|s| !matches!(s, "image" | "region"))
            {
                return Err("unsupported attachment type".into());
            }
            let tex = rig
                .sprites
                .get(part["path"].as_str().unwrap_or(key))
                .ok_or("missing region")?;
            let t = if db { &part["transform"] } else { part };
            let sx = number(part, "width", tex.width() as f32) / tex.width() as f32
                * number(t, if db { "scX" } else { "scaleX" }, 1.);
            let sy = number(part, "height", tex.height() as f32) / tex.height() as f32
                * number(t, if db { "scY" } else { "scaleY" }, 1.);
            let transform = pose
                .pre_translate(number(t, "x", 0.), sign * number(t, "y", 0.))
                .pre_rotate(sign * number(t, if db { "skX" } else { "rotation" }, 0.))
                .pre_scale(sx, sy)
                .pre_translate(-0.5 * tex.width() as f32, -0.5 * tex.height() as f32);
            canvas.draw_pixmap(0, 0, tex.as_ref(), &PixmapPaint::default(), transform, None);
        }
        let mut img = RgbaImage::new(w as u32, h as u32);
        for (dst, src) in img.pixels_mut().zip(canvas.pixels()) {
            let c = src.demultiply();
            *dst = Rgba([c.red(), c.green(), c.blue(), c.alpha()]);
        }
        Ok(Arc::new(img))
    }
}

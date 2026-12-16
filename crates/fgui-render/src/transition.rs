//! Frame-addressed FairyGUI preview. Every seek starts from the same design snapshot.
mod nested;
use fgui_model::Component;
use fgui_xml::{Element, Node};
pub use nested::AudioEvent;

pub struct Transition {
    pub name: String,
    pub fps: f64,
    pub duration: f64,
    pub markers: Vec<f64>,
    pub skipped: usize,
    /// The rail covers one representative span; sampling still uses absolute time.
    pub looping: bool,
    pub sounds: Vec<(f64, String, f32)>,
    tracks: Vec<Track>,
    children: Vec<nested::Trigger>,
}
struct Track {
    target: String,
    start: f64,
    length: f64,
    cycles: u32,
    yoyo: bool,
    ease: String,
    action: Action,
    path: Vec<fgui_model::motion_path::PathKnot>,
}
enum Action {
    Pair(&'static str, [f64; 2], [f64; 2]),
    Rotation(f64, f64),
    Color(&'static str, [u8; 4], [u8; 4]),
    Opacity(f64, f64),
    Visible(bool),
}
fn number(s: &str) -> Option<f64> {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && n.abs() <= 1_000_000.)
}
fn xy(raw: &str, base: [f64; 2]) -> Option<[f64; 2]> {
    let (x, y) = raw.split_once(',')?;
    let part = |s: &str, old| {
        if s.trim() == "-" {
            Some(old)
        } else {
            number(s)
        }
    };
    Some([part(x, base[0])?, part(y, base[1])?])
}
fn rgba(value: &str) -> Option<[u8; 4]> {
    let hex = value.strip_prefix('#')?;
    if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(crate::preview::color(value))
}
fn at(e: &Element, key: &str) -> f64 {
    e.attr(key).and_then(number).unwrap_or(0.).max(0.)
}
impl Track {
    fn read(e: &Element, base: &Element, start: f64, length: f64, cycles: u32) -> Option<Self> {
        let a = e.attr("startValue").or_else(|| e.attr("value"));
        let b = e.attr("endValue").or(a);
        let action = match e.attr("type")?.to_ascii_lowercase().as_str() {
            kind @ ("xy" | "size" | "scale" | "pivot") => {
                let (key, default) = match kind {
                    "scale" => ("scale", "1,1"),
                    "pivot" => ("pivot", "0,0"),
                    "size" => ("size", "0,0"),
                    _ => ("xy", "0,0"),
                };
                let old = xy(base.attr(key).unwrap_or(default), [0.; 2])?;
                Action::Pair(key, xy(a.unwrap_or("-,-"), old)?, xy(b?, old)?)
            }
            "rotation" => {
                let old = base.attr("rotation").and_then(number).unwrap_or(0.);
                let angle = |s: &str| if s == "-" { Some(old) } else { number(s) };
                Action::Rotation(angle(a.unwrap_or("-"))?, angle(b?)?)
            }
            "color" => {
                let key = match base.name.as_str() {
                    "graph" => "fillColor",
                    "text" | "richtext" | "loader" | "image" => "color",
                    _ => return None,
                };
                let default = if matches!(base.name.as_str(), "text" | "richtext") {
                    "#000000"
                } else {
                    "#ffffff"
                };
                Action::Color(
                    key,
                    rgba(a.or_else(|| base.attr(key)).unwrap_or(default))?,
                    rgba(b?)?,
                )
            }
            "alpha" => {
                let old = base.attr("alpha").and_then(number).unwrap_or(1.);
                let alpha = |s: &str| if s == "-" { Some(old) } else { number(s) };
                Action::Opacity(alpha(a.unwrap_or("-"))?, alpha(b?)?)
            }
            "visible" => Action::Visible(match e.attr("value")? {
                "true" | "1" => true,
                "false" | "0" => false,
                _ => return None,
            }),
            _ => return None,
        };
        let ease = e
            .attr("ease")
            .unwrap_or("Quad.Out")
            .to_ascii_lowercase()
            .replace(['.', '_'], "");
        if length > 0.
            && !matches!(
                ease.as_str(),
                "linear"
                    | "quadin"
                    | "quadout"
                    | "quadinout"
                    | "sinein"
                    | "sineout"
                    | "sineinout"
                    | "cubicin"
                    | "cubicout"
                    | "cubicinout"
                    | "quartin"
                    | "quartout"
                    | "quartinout"
                    | "quintin"
                    | "quintout"
                    | "quintinout"
            )
        {
            return None;
        }
        Some(Self {
            target: e.attr("target")?.to_owned(),
            start,
            length,
            cycles,
            yoyo: e.attr("yoyo") == Some("true"),
            ease,
            action,
            path: if let Some(raw) = e.attr("path") {
                let knots = fgui_model::motion_path::parse_path(raw).ok()?;
                if e.attr("type") != Some("XY") {
                    return None;
                }
                knots
            } else {
                vec![]
            },
        })
    }
    fn progress(&self, frame: f64) -> f64 {
        if self.length == 0. {
            return 1.;
        }
        let local = (frame - self.start) / self.length;
        let (cycle, mut x) = if self.cycles > 0 && local >= f64::from(self.cycles) {
            (u64::from(self.cycles - 1), 1.)
        } else {
            (local.floor() as u64, local.fract())
        };
        if self.yoyo && cycle % 2 == 1 {
            x = 1. - x;
        }
        match self.ease.as_str() {
            "linear" => x,
            "quadin" => x * x,
            "quadinout" => {
                if x < 0.5 {
                    2. * x * x
                } else {
                    1. - 2. * (1. - x).powi(2)
                }
            }
            "sinein" => 1. - (x * std::f64::consts::FRAC_PI_2).cos(),
            "sineout" => (x * std::f64::consts::FRAC_PI_2).sin(),
            "sineinout" => (1. - (x * std::f64::consts::PI).cos()) / 2.,
            "quartin" => x.powi(4),
            "quartout" => 1. - (1. - x).powi(4),
            "quartinout" => {
                if x < 0.5 {
                    8. * x.powi(4)
                } else {
                    1. - 8. * (1. - x).powi(4)
                }
            }
            "quintin" => x.powi(5),
            "quintout" => 1. - (1. - x).powi(5),
            "quintinout" => {
                if x < 0.5 {
                    16. * x.powi(5)
                } else {
                    1. - 16. * (1. - x).powi(5)
                }
            }
            "cubicin" => x.powi(3),
            "cubicout" => 1. - (1. - x).powi(3),
            "cubicinout" => {
                if x < 0.5 {
                    4. * x.powi(3)
                } else {
                    1. - 4. * (1. - x).powi(3)
                }
            }
            _ => 1. - (1. - x).powi(2),
        }
    }
}
impl Transition {
    pub fn read(comp: &Component) -> Vec<Self> {
        let root = &comp.doc.root;
        let list = root.elems().find(|e| e.name == "displayList");
        root.elems()
            .filter(|e| e.name == "transition")
            .map(|tr| {
                let fps = f64::from(fgui_model::transition_frame_rate(tr.attr("frameRate")));
                let mut clip = Self {
                    name: tr.attr("name").unwrap_or("未命名").to_string(),
                    fps,
                    duration: 0.,
                    markers: vec![],
                    looping: false,
                    skipped: 0,
                    sounds: vec![],
                    tracks: vec![],
                    children: vec![],
                };
                for e in tr.elems().filter(|e| e.name == "item") {
                    let start = at(e, "time");
                    let length = if e.attr("tween") == Some("true") {
                        at(e, "duration")
                    } else {
                        0.
                    };
                    let repeat = e
                        .attr("repeat")
                        .and_then(|s| s.parse::<i32>().ok())
                        .unwrap_or(0);
                    let cycles = if repeat < 0 && length > 0. {
                        0
                    } else {
                        repeat.max(0) as u32 + 1
                    };
                    let span = if cycles == 0 && e.attr("yoyo") == Some("true") {
                        2
                    } else {
                        cycles.max(1)
                    };
                    let end = start + length * f64::from(span);
                    clip.duration = clip.duration.max(end);
                    clip.markers.extend([start, end]);
                    if e.attr("type") == Some("Sound") && length == 0. {
                        let raw = e
                            .attr("value")
                            .or_else(|| e.attr("startValue"))
                            .unwrap_or_default();
                        let (url, vol) = raw.split_once(',').unwrap_or((raw, "100"));
                        if let Some(vol) = vol
                            .parse::<f32>()
                            .ok()
                            .filter(|n| (0.0..=100.).contains(n) && url.starts_with("ui://"))
                        {
                            clip.sounds.push((start, url.into(), vol));
                            continue;
                        }
                    }
                    let track = e
                        .attr("target")
                        .and_then(|id| {
                            list?
                                .elems()
                                .find(|el| el.attr("id") == Some(id) && el.name != "group")
                        })
                        .and_then(|base| Track::read(e, base, start, length, cycles));
                    if let Some(track) = track {
                        clip.looping |= cycles == 0;
                        clip.tracks.push(track);
                    } else {
                        clip.skipped += 1;
                    }
                }
                clip.sounds.sort_by(|a, b| a.0.total_cmp(&b.0));
                clip.tracks.sort_by(|a, b| a.start.total_cmp(&b.start));
                clip.markers.sort_by(f64::total_cmp);
                clip.markers.dedup();
                clip
            })
            .collect()
    }
    /// Label times are relative to the transition, not to a particular playback cycle.
    pub fn label_frames(&self, base: &Component) -> Vec<(String, f64)> {
        let mut labels = Vec::new();
        let Some(clip) = base
            .doc
            .root
            .elems()
            .find(|e| e.name == "transition" && e.attr("name") == Some(self.name.as_str()))
        else {
            return labels;
        };
        for item in clip.elems().filter(|e| e.name == "item") {
            let start = at(item, "time");
            if let Some(label) = item.attr("label").filter(|s| !s.is_empty()) {
                labels.push((label.to_string(), start));
            }
            if item.attr("tween") == Some("true") {
                if let Some(label) = item.attr("endLabel").filter(|s| !s.is_empty()) {
                    labels.push((label.to_string(), start + at(item, "duration")));
                }
            }
        }
        labels.sort_by(|a, b| a.1.total_cmp(&b.1));
        labels
    }
    pub fn sample(&self, base: &Component, frame: f64) -> Component {
        Self::sample_many(base, &[(self, frame)])
    }
    pub(crate) fn sample_many(base: &Component, motions: &[(&Self, f64)]) -> Component {
        let mut out = Component {
            package: base.package.clone(),
            name: base.name.clone(),
            path: base.path.clone(),
            doc: base.doc.clone(),
        };
        if let Some(list) = out
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
        {
            for &(clip, frame) in motions {
                for t in clip.tracks.iter().take_while(|t| t.start <= frame) {
                    let Some(el) = list
                        .children_mut()
                        .find(|e| e.attr("id") == Some(t.target.as_str()))
                    else {
                        continue;
                    };
                    let p = t.progress(frame);
                    let mix = |a: f64, b: f64| a + (b - a) * p;
                    match t.action {
                        Action::Pair(key, a, b) => {
                            if matches!(key, "xy" | "size") {
                                let gear = if key == "xy" { "gearXY" } else { "gearSize" };
                                el.children
                                    .retain(|n| !matches!(n,Node::Elem(e) if e.name==gear));
                            }
                            // Sample once for both axes, including eased and reversed multi-segment tracks.
                            let point = fgui_model::motion_path::sample_path(&t.path, p);
                            let coord = |i: usize| {
                                let v = point.map_or_else(|| mix(a[i], b[i]), |xy| a[i] + xy[i]);
                                match key {
                                    // TestView truncates the interpolated local position toward zero.
                                    "xy" => {
                                        if v.abs() < 1. {
                                            0.
                                        } else {
                                            v.trunc()
                                        }
                                    }
                                    "size" => v.round().clamp(0., 65536.),
                                    _ => v,
                                }
                            };
                            el.set_attr(key, &format!("{},{}", coord(0), coord(1)));
                        }
                        Action::Rotation(a, b) => el.set_attr("rotation", &mix(a, b).to_string()),
                        Action::Color(key, a, b) => {
                            el.children
                                .retain(|n| !matches!(n,Node::Elem(e) if e.name=="gearColor"));
                            let c = |i: usize| mix(f64::from(a[i]), f64::from(b[i])).round() as u8;
                            el.set_attr(
                                key,
                                &format!("#{:02x}{:02x}{:02x}{:02x}", c(3), c(0), c(1), c(2)),
                            );
                        }
                        Action::Opacity(a, b) => {
                            el.set_attr("alpha", &mix(a, b).clamp(0., 1.).to_string())
                        }
                        Action::Visible(on) => {
                            el.set_attr("visible", if on { "true" } else { "false" })
                        }
                    }
                }
            }
        }
        out
    }
}

//! Frame-addressed FairyGUI preview. Every seek starts from the same design snapshot.
use fgui_model::Component;
use fgui_xml::{Element, Node};

pub struct Transition {
    pub name: String,
    pub fps: f64,
    pub duration: f64,
    pub markers: Vec<f64>,
    pub skipped: usize,
    tracks: Vec<Track>,
}
struct Track {
    target: String,
    start: f64,
    length: f64,
    cycles: u32,
    yoyo: bool,
    ease: String,
    action: Action,
}
enum Action {
    Position([f64; 2], [f64; 2]),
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
fn at(e: &Element, key: &str) -> f64 {
    e.attr(key).and_then(number).unwrap_or(0.).max(0.)
}
impl Track {
    fn read(e: &Element, base: &Element, start: f64, length: f64, cycles: u32) -> Option<Self> {
        let a = e.attr("startValue").or_else(|| e.attr("value"));
        let b = e.attr("endValue").or(a);
        let action = match e.attr("type")?.to_ascii_lowercase().as_str() {
            "xy" => {
                let old = xy(base.attr("xy").unwrap_or("0,0"), [0.; 2])?;
                Action::Position(xy(a.unwrap_or("-,-"), old)?, xy(b?, old)?)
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
        })
    }
    fn progress(&self, frame: f64) -> f64 {
        if self.length == 0. {
            return 1.;
        }
        let local = ((frame - self.start) / self.length).min(f64::from(self.cycles));
        let cycle = (local.floor() as u32).min(self.cycles - 1);
        let mut x = local - f64::from(cycle);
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
                let fps = tr
                    .attr("fps")
                    .and_then(number)
                    .filter(|f| *f > 0.)
                    .unwrap_or(24.);
                let mut clip = Self {
                    name: tr.attr("name").unwrap_or("未命名").to_string(),
                    fps,
                    duration: 0.,
                    markers: vec![],
                    skipped: 0,
                    tracks: vec![],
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
                    let cycles = repeat.max(0) as u32 + 1;
                    let end = start + length * f64::from(cycles);
                    clip.duration = clip.duration.max(end);
                    clip.markers.extend([start, end]);
                    let track = e
                        .attr("target")
                        .and_then(|id| {
                            list?
                                .elems()
                                .find(|el| el.attr("id") == Some(id) && el.name != "group")
                        })
                        .and_then(|base| Track::read(e, base, start, length, cycles));
                    if let Some(track) = track {
                        clip.tracks.push(track);
                    } else {
                        clip.skipped += 1;
                    }
                }
                clip.tracks.sort_by(|a, b| a.start.total_cmp(&b.start));
                clip.markers.sort_by(f64::total_cmp);
                clip.markers.dedup();
                clip
            })
            .collect()
    }
    pub fn sample(&self, base: &Component, frame: f64) -> Component {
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
            for t in self.tracks.iter().take_while(|t| t.start <= frame) {
                let Some(el) = list
                    .children_mut()
                    .find(|e| e.attr("id") == Some(t.target.as_str()))
                else {
                    continue;
                };
                let p = t.progress(frame);
                let mix = |a: f64, b: f64| a + (b - a) * p;
                match t.action {
                    Action::Position(a, b) => {
                        el.children
                            .retain(|n| !matches!(n,Node::Elem(e) if e.name=="gearXY"));
                        el.set_attr(
                            "xy",
                            &format!("{},{}", mix(a[0], b[0]).round(), mix(a[1], b[1]).round()),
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
        out
    }
}

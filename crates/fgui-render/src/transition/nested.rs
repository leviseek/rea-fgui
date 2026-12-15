//! Resolve instance-specific child timelines once per draft, never during a seek.
use super::{at, Transition};
use fgui_model::{Component, Package, Project};
use fgui_xml::Element;
use std::path::PathBuf;

pub(super) struct Trigger {
    target: String,
    start: f64,
    stop: Option<f64>,
    times: i32,
    clip: Transition,
}
impl Trigger {
    fn local(&self, frame: f64, fps: f64) -> f64 {
        let elapsed = (frame.min(self.stop.unwrap_or(frame)) - self.start) * self.clip.fps / fps;
        let span = self.clip.duration;
        if self.clip.looping || span <= 0. {
            return elapsed;
        }
        if self.times > 0 && elapsed >= span * f64::from(self.times) {
            span
        } else {
            elapsed.rem_euclid(span)
        }
    }
}
struct Resolver<'a> {
    project: &'a Project,
    stack: Vec<PathBuf>,
    remaining: usize,
}
impl Resolver<'_> {
    fn resolve(&mut self, pkg: &Package, base: &Component, node: &Element, clip: &mut Transition) {
        let mut commands: Vec<_> = node
            .elems()
            .filter(|e| e.name == "item" && e.attr("type") == Some("Transition"))
            .collect();
        commands.sort_by(|a, b| at(a, "time").total_cmp(&at(b, "time")));
        for item in commands {
            // Plain Transition::read already counted this item as unsupported.
            if self.link(pkg, base, clip, item).is_some() {
                clip.skipped -= 1;
            }
        }
        for child in &clip.children {
            let loops = child.clip.looping || child.times < 0;
            let count = if loops { 1. } else { f64::from(child.times) };
            let end = child.start + child.clip.duration * count * clip.fps / child.clip.fps;
            let finish = if loops {
                child.stop.unwrap_or(end)
            } else {
                end.min(child.stop.unwrap_or(end))
            };
            clip.duration = clip.duration.max(finish.ceil());
            clip.looping |= loops && child.stop.is_none() && child.clip.duration > 0.;
            clip.markers.push(finish.ceil());
            clip.skipped += child.clip.skipped;
        }
        clip.markers.sort_by(f64::total_cmp);
        clip.markers.dedup();
    }
    fn link(
        &mut self,
        pkg: &Package,
        base: &Component,
        clip: &mut Transition,
        item: &Element,
    ) -> Option<()> {
        let target = item.attr("target")?;
        let value = item.attr("value").or_else(|| item.attr("startValue"))?;
        let (name, times) = value.split_once(',').unwrap_or((value, "1"));
        let times = times.trim().parse::<i32>().ok()?;
        if name.is_empty() || times < -1 || item.attr("tween") == Some("true") {
            return None;
        }
        let start = at(item, "time");
        if times == 0 {
            let child = clip
                .children
                .iter_mut()
                .rev()
                .find(|c| c.target == target && c.clip.name == name && c.stop.is_none())?;
            child.stop = Some(start);
            return Some(());
        }
        if self.stack.len() >= 32 || self.remaining == 0 {
            return None;
        }
        let el = base
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")?
            .elems()
            .find(|e| e.name == "component" && e.attr("id") == Some(target))?;
        let pkg = match el.attr("pkg").filter(|s| !s.is_empty()) {
            Some(id) => self.project.package_by_id(id)?,
            None => pkg,
        };
        self.remaining -= 1;
        let child = self.project.load_component(pkg, el.attr("src")?).ok()?;
        if self.stack.contains(&child.path) {
            return None;
        }
        let node = child
            .doc
            .root
            .elems()
            .find(|e| e.name == "transition" && e.attr("name") == Some(name))?;
        let mut linked = Transition::read(&child)
            .into_iter()
            .find(|c| c.name == name)?;
        self.stack.push(child.path.clone());
        self.resolve(pkg, &child, node, &mut linked);
        self.stack.pop();
        // A new start replaces the previous clock on this instance.
        if let Some(prev) = clip
            .children
            .iter_mut()
            .rev()
            .find(|c| c.target == target && c.stop.is_none())
        {
            prev.stop = Some(start);
        }
        clip.children.push(Trigger {
            target: target.into(),
            start,
            stop: None,
            times,
            clip: linked,
        });
        Some(())
    }
}
impl Transition {
    pub fn read_linked(project: &Project, pkg: &Package, base: &Component) -> Vec<Self> {
        let mut clips = Self::read(base);
        let mut resolver = Resolver {
            project,
            stack: vec![base.path.clone()],
            remaining: 1024,
        };
        for (clip, node) in clips
            .iter_mut()
            .zip(base.doc.root.elems().filter(|n| n.name == "transition"))
        {
            resolver.resolve(pkg, base, node, clip);
        }
        clips
    }
    pub(crate) fn child_at(&self, id: &str, frame: f64) -> Option<(&Self, f64)> {
        let t = self
            .children
            .iter()
            .rev()
            .find(|t| t.target == id && t.start <= frame)?;
        Some((&t.clip, t.local(frame, self.fps)))
    }
}

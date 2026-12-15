//! Controller actions are evaluated against a temporary instance tree. One cascade
//! may update several sibling instances but never revisits a controller on its active path.
use super::*;
use fgui_xml::Element;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Actions {
    scopes: BTreeMap<Vec<usize>, Scope>,
}
#[derive(Default)]
struct Scope {
    children: BTreeMap<String, usize>,
    controllers: BTreeMap<String, Definition>,
}
struct Definition {
    pages: Vec<(String, String)>,
    actions: Vec<Element>,
}
impl Actions {
    pub(super) fn register(&mut self, path: &[usize], root: &Element) {
        let mut scope = Scope::default();
        for el in root.elems() {
            if el.name == "displayList" {
                for (i, child) in el
                    .elems()
                    .enumerate()
                    .filter(|(_, c)| c.name == "component")
                {
                    if let Some(id) = child.attr("id").filter(|s| !s.is_empty()) {
                        scope.children.insert(id.to_owned(), i);
                    }
                }
            } else if el.name == "controller" {
                let Some(name) = el.attr("name") else {
                    continue;
                };
                let parts = el
                    .attr("pages")
                    .unwrap_or_default()
                    .split(',')
                    .collect::<Vec<_>>();
                let pages = parts
                    .chunks_exact(2)
                    .map(|p| (p[0].to_owned(), p[1].to_owned()))
                    .collect();
                let actions = el.elems().filter(|e| e.name == "action").cloned().collect();
                scope
                    .controllers
                    .insert(name.to_owned(), Definition { pages, actions });
            }
        }
        self.scopes.insert(path.to_vec(), scope);
    }
    fn definition(&self, path: &[usize], name: &str) -> Option<&Definition> {
        self.scopes.get(path)?.controllers.get(name)
    }
    fn target(
        &self,
        source: &Address,
        action: &Element,
        selected: usize,
    ) -> Option<(Address, String)> {
        let mut path = source.0.clone();
        if let Some(id) = action.attr("objectId").filter(|s| !s.is_empty()) {
            let index = *self.scopes.get(&path)?.children.get(id)?;
            path.push(index);
        }
        let name = action.attr("controller")?;
        let target = self.definition(&path, name)?;
        let page = match action.attr("targetPage")? {
            "~1" => &target.pages.get(selected)?.0,
            "~2" => {
                let label = &self
                    .definition(&source.0, &source.1)?
                    .pages
                    .get(selected)?
                    .1;
                &target.pages.iter().find(|(_, title)| title == label)?.0
            }
            id => &target.pages.iter().find(|(key, _)| key == id)?.0,
        };
        Some(((path, name.to_owned()), page.clone()))
    }
}
type Address = (Vec<usize>, String);
fn matches_page(action: &Element, key: &str, page: &str) -> bool {
    action
        .attr(key)
        .is_none_or(|s| s.is_empty() || s.split(',').any(|id| id == page))
}
impl Runtime {
    pub(super) fn change(&mut self, controller: String, page: String) {
        self.change_at(&[], controller, page);
    }
    pub(super) fn change_at(&mut self, path: &[usize], controller: String, page: String) {
        let mut active = BTreeSet::new();
        let mut budget = 1024;
        self.dispatch_page((path.to_vec(), controller), page, &mut active, &mut budget);
    }
    fn dispatch_page(
        &mut self,
        source: Address,
        page: String,
        active: &mut BTreeSet<Address>,
        budget: &mut usize,
    ) {
        if *budget == 0 || active.len() >= 64 || active.contains(&source) {
            return;
        }
        let Some(def) = self.actions.definition(&source.0, &source.1) else {
            return;
        };
        let Some(selected) = def.pages.iter().position(|(id, _)| *id == page) else {
            return;
        };
        let current = if source.0.is_empty() {
            self.pages.get_mut(&source.1)
        } else {
            self.panels
                .get_mut(&source.0)
                .and_then(|p| p.pages.get_mut(&source.1))
        };
        let Some(current) = current else {
            return;
        };
        if current == &page {
            return;
        }
        let old = std::mem::replace(current, page.clone());
        self.dirty = true;
        *budget -= 1;
        let actions = def.actions.clone();
        active.insert(source.clone());
        for action in &actions {
            let matched =
                matches_page(action, "fromPage", &old) && matches_page(action, "toPage", &page);
            if action.attr("type") == Some("change_page") {
                if matched {
                    if let Some((next, value)) = self.actions.target(&source, action, selected) {
                        self.dispatch_page(next, value, active, budget);
                    }
                }
            } else if source.0.is_empty() {
                self.play_action(action, matched);
            }
        }
        active.remove(&source);
    }
    fn play_action(&mut self, action: &Element, matched: bool) {
        let Some(index) = self
            .clips
            .iter()
            .position(|clip| Some(clip.name.as_str()) == action.attr("transitionName"))
        else {
            return;
        };
        if matched {
            let delay = action
                .attr("delay")
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v >= 0.)
                .unwrap_or(0.);
            let times = action
                .attr("playTimes")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            self.play = Some(Playback {
                index,
                start: Instant::now(),
                delay,
                times,
                done: false,
            });
        } else if action.attr("stopOnExit") == Some("true")
            && self.play.as_ref().is_some_and(|p| p.index == index)
        {
            self.play = None;
        }
    }
}

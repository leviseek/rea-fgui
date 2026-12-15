//! Live values are kept in the preview snapshot only. The project XML is never edited.
use super::*;
use fgui_xml::Element;
fn number(el: &Element, key: &str, default: f64) -> f64 {
    el.attr(key)
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|n| n.is_finite() && n.abs() <= 1e9)
        .unwrap_or(default)
}
fn range(el: &Element, ratio: f64) -> f64 {
    let min = number(el, "min", 0.);
    let max = number(el, "max", 100.).max(min);
    min + (max - min) * ratio.clamp(0., 1.)
}
#[derive(Default)]
pub(in crate::desktop) struct Widgets {
    paths: BTreeMap<usize, Vec<usize>>,
    values: BTreeMap<usize, Element>,
    meters: BTreeMap<Vec<usize>, Vec<usize>>,
    sliders: BTreeMap<usize, (bool, bool, bool)>,
    combos: Vec<usize>,
    drag: Option<usize>,
    pressed: Option<usize>,
    menu: Option<Menu>,
    pub(in crate::desktop) mirror: bool,
    pub(super) can_link: bool,
    pub(super) label: String,
}
struct Menu {
    index: usize,
    rect: [i32; 4],
    first: usize,
    count: usize,
    selected: usize,
    down: Option<usize>,
}
const ROW: i32 = 22;
impl Menu {
    fn hit(&self, point: Option<[f32; 2]>) -> Option<usize> {
        let [x, y] = point?;
        let [l, t, w, h] = self.rect;
        if x < l as f32 || x >= (l + w) as f32 || y < t as f32 || y >= (t + h) as f32 {
            return None;
        }
        Some(self.first + ((y - t as f32) / ROW as f32) as usize)
    }
}
fn page_ids<'a>(base: &'a fgui_model::Component, key: &str) -> Vec<&'a str> {
    base.doc
        .root
        .elems()
        .find(|e| e.name == "controller" && e.attr("name") == Some(key))
        .and_then(|e| e.attr("pages"))
        .unwrap_or_default()
        .split(',')
        .step_by(2)
        .collect()
}
impl Widgets {
    // Reuse the instance walk and its recursion budget. Each copy has independent values.
    pub(super) fn register(
        &mut self,
        key: usize,
        scope: &[usize],
        index: usize,
        el: &Element,
        root: &Element,
    ) -> bool {
        let Some(ext) = el
            .elems()
            .find(|e| matches!(e.name.as_str(), "Slider" | "ProgressBar" | "ComboBox"))
        else {
            return false;
        };
        let mut path = scope.to_vec();
        path.push(index);
        let enabled = !matches!(el.attr("touchable"), Some("false" | "0"))
            && !matches!(el.attr("grayed"), Some("true" | "1"));
        match ext.name.as_str() {
            "Slider" if enabled => {
                let def = root.elems().find(|e| e.name == "Slider");
                let flag = |k: &str| def.is_some_and(|e| matches!(e.attr(k), Some("true" | "1")));
                let vertical = root
                    .elems()
                    .find(|e| e.name == "displayList")
                    .is_some_and(|dl| dl.elems().any(|e| e.attr("name") == Some("bar_v")));
                self.sliders
                    .insert(key, (vertical, flag("reverse"), flag("wholeNumbers")));
                self.can_link |= self.meters.contains_key(scope);
            }
            "ProgressBar" => {
                self.can_link |= self.sliders.keys().any(|k| {
                    self.paths[k]
                        .split_last()
                        .is_some_and(|(_, parent)| parent == scope)
                });
                self.meters.entry(scope.to_vec()).or_default().push(key);
            }
            "ComboBox" if enabled => {
                self.combos.push(key);
            }
            _ => return true,
        }
        self.paths.insert(key, path);
        self.values.insert(key, ext.clone());
        true
    }
    pub(super) fn install(&self, renderer: &mut Renderer) {
        for key in self.sliders.keys().chain(self.combos.iter()) {
            renderer.widget_paths.insert(self.paths[key].clone(), *key);
        }
    }
    fn publish(&self, key: usize, renderer: &mut Renderer) {
        renderer
            .widget_values
            .insert(self.paths[&key].clone(), self.values[&key].clone());
    }
    pub(super) fn scroll(&mut self, delta: f32) -> bool {
        let Some(menu) = self.menu.as_mut() else {
            return false;
        };
        let rows = (menu.rect[3] / ROW) as usize;
        menu.first = menu
            .first
            .saturating_add_signed(delta.signum() as isize)
            .min(menu.count.saturating_sub(rows));
        menu.down = None;
        true
    }
}
impl Runtime {
    fn slider_move(&mut self, index: usize, pt: [f32; 2]) {
        let Some((pt, rect)) = self.renderer.runtime_hits.widget_point(index, pt) else {
            return;
        };
        let (vertical, reverse, whole) = self.widgets.sliders[&index];
        let axis = usize::from(vertical);
        let mut ratio =
            ((pt[axis] - rect[axis] as f32) / rect[axis + 2].max(1) as f32).clamp(0., 1.) as f64;
        if reverse {
            ratio = 1. - ratio;
        }
        let slider = self.widgets.values.get_mut(&index).unwrap();
        let mut value = range(slider, ratio);
        if whole {
            value = value.round().clamp(range(slider, 0.), range(slider, 1.));
        }
        let min = range(slider, 0.);
        let span = range(slider, 1.) - min;
        let fraction = if span > 0. { (value - min) / span } else { 0. };
        slider.set_attr("value", &value.to_string());
        self.widgets.label = format!("滑块 {value:.2}");
        self.widgets.publish(index, &mut self.renderer);
        if self.widgets.mirror {
            let (_, parent) = self.widgets.paths[&index].split_last().unwrap();
            if let Some(meters) = self.widgets.meters.get(parent) {
                for &key in meters {
                    let meter = self.widgets.values.get_mut(&key).unwrap();
                    meter.set_attr("value", &range(meter, fraction).to_string());
                    self.widgets.publish(key, &mut self.renderer);
                }
            }
        }
    }
    fn widget_pages(&self, index: usize, key: &str) -> Option<(Vec<String>, &str)> {
        let (_, parent) = self.widgets.paths.get(&index)?.split_last()?;
        if parent.is_empty() {
            Some((
                page_ids(&self.base, key)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                self.pages.get(key)?,
            ))
        } else {
            let panel = self.panels.get(parent)?;
            Some((panel.options.get(key)?.clone(), panel.pages.get(key)?))
        }
    }
    fn open_combo(&mut self, index: usize) {
        let Some(el) = self.widgets.values.get(&index) else {
            return;
        };
        let Some([x, y, w, h]) = self.renderer.runtime_hits.widget_bounds(index) else {
            return;
        };
        let options = el.elems().filter(|e| e.name == "item").collect::<Vec<_>>();
        if options.is_empty() {
            return;
        }
        let selected = el
            .attr("selectionController")
            .and_then(|key| {
                let (ids, current) = self.widget_pages(index, key)?;
                ids.iter().position(|id| id == current)
            })
            .or_else(|| {
                options
                    .iter()
                    .position(|it| it.attr("title") == el.attr("title"))
            })
            .unwrap_or(0)
            .min(options.len() - 1);
        let [width, height] = self.size.map(|n| n as i32);
        let below = height - y - h;
        let rows = (number(el, "visibleItemCount", 10.).clamp(1., 100.) as usize)
            .min(options.len())
            .min((below.max(y) / ROW).max(1) as usize);
        let menu_h = rows as i32 * ROW;
        let top = if below >= menu_h {
            y + h
        } else {
            (y - menu_h).max(0)
        };
        let width = w.max(70).min(width - x);
        let first = selected.min(options.len() - rows);
        self.widgets.menu = Some(Menu {
            index,
            rect: [x, top, width, menu_h],
            first,
            count: options.len(),
            selected,
            down: None,
        });
    }
    fn choose(&mut self, index: usize, option: usize) {
        let Some(el) = self.widgets.values.get(&index) else {
            return;
        };
        let key = el.attr("selectionController").map(str::to_owned);
        let Some(item) = el.elems().filter(|e| e.name == "item").nth(option) else {
            return;
        };
        let title = item.attr("title").unwrap_or_default().to_owned();
        let icon = item.attr("icon").map(str::to_owned);
        let page = key
            .as_ref()
            .and_then(|key| self.widget_pages(index, key)?.0.get(option).cloned());
        if let (Some(key), Some(page)) = (key, page) {
            let parent = self.widgets.paths[&index].split_last().unwrap().1.to_vec();
            self.change_at(&parent, key, page);
        }
        if let Some(el) = self.widgets.values.get_mut(&index) {
            el.set_attr("title", &title);
            if let Some(icon) = icon {
                el.set_attr("icon", &icon);
            } else {
                el.remove_attr("icon");
            }
        }
        self.widgets.publish(index, &mut self.renderer);
        self.widgets.label = title;
    }
    pub(super) fn widget_pointer(&mut self, pt: Option<[f32; 2]>, event: &str) -> bool {
        if event == "cancel" {
            self.widgets.pressed = None;
            self.widgets.drag = None;
            self.widgets.menu = None;
            return false;
        }
        if let Some(menu) = self.widgets.menu.as_mut() {
            let hit = menu.hit(pt);
            match event {
                "down" => {
                    menu.down = hit;
                    if hit.is_none() {
                        self.widgets.menu = None;
                    }
                }
                "up" => {
                    let menu = self.widgets.menu.take().unwrap();
                    if let Some(i) = hit.filter(|i| Some(*i) == menu.down) {
                        self.choose(menu.index, i);
                    }
                }
                _ => {}
            }
            return true;
        }
        if let Some(index) = self.widgets.drag {
            if let Some(point) = pt {
                self.slider_move(index, point);
            }
            if event == "up" {
                self.widgets.drag = None;
            }
            return true;
        }
        let hit = pt.and_then(|[x, y]| self.renderer.runtime_hits.hit_test(x, y));
        if event == "up" {
            if let Some(index) = self.widgets.pressed.take() {
                if hit == Some(index) {
                    self.open_combo(index);
                }
                return true;
            }
        }
        if event == "down" {
            if let Some(index) = hit {
                if self.widgets.sliders.contains_key(&index) {
                    self.widgets.drag = Some(index);
                    self.slider_move(index, pt.unwrap());
                    return true;
                }
                if self.widgets.combos.contains(&index) {
                    self.widgets.pressed = Some(index);
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn paint_menu(&mut self, frame: &mut fgui_render::Frame) {
        if let Some(menu) = &self.widgets.menu {
            if let Some(combo) = self.widgets.values.get(&menu.index) {
                self.renderer.draw_dropdown(
                    frame,
                    combo,
                    menu.rect,
                    menu.first,
                    menu.selected,
                    ROW,
                );
            }
        }
    }
}

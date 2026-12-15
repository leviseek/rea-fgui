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
fn instance(base: &fgui_model::Component, index: usize) -> Option<&Element> {
    base.doc
        .root
        .elems()
        .find(|e| e.name == "displayList")?
        .elems()
        .nth(index)
}
fn combo(base: &fgui_model::Component, index: usize) -> Option<&Element> {
    instance(base, index)?
        .elems()
        .find(|e| e.name == "ComboBox")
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
    pub(super) fn read(
        ws: &Workspace,
        pkg: &fgui_model::Package,
        base: &fgui_model::Component,
    ) -> Self {
        let mut result = Self::default();
        let mut meter = false;
        let Some(list) = base.doc.root.elems().find(|e| e.name == "displayList") else {
            return result;
        };
        for (index, el) in list
            .elems()
            .enumerate()
            .filter(|(_, el)| el.name == "component")
        {
            if el.elems().any(|e| e.name == "ProgressBar") {
                meter = true;
            }
            if matches!(el.attr("touchable"), Some("false" | "0"))
                || matches!(el.attr("grayed"), Some("true" | "1"))
            {
                continue;
            }
            if el.elems().any(|e| e.name == "ComboBox") {
                result.combos.push(index);
                continue;
            }
            if !el.elems().any(|e| e.name == "Slider") {
                continue;
            }
            let Some(package) = (match el.attr("pkg") {
                Some(id) => ws.project.package_by_id(id),
                None => Some(pkg),
            }) else {
                continue;
            };
            let Ok(child) = ws
                .project
                .load_component(package, el.attr("src").unwrap_or_default())
            else {
                continue;
            };
            let root = &child.doc.root;
            let def = root.elems().find(|e| e.name == "Slider");
            let flag = |key: &str| def.is_some_and(|e| matches!(e.attr(key), Some("true" | "1")));
            let vertical = root
                .elems()
                .find(|e| e.name == "displayList")
                .is_some_and(|dl| dl.elems().any(|e| e.attr("name") == Some("bar_v")));
            result
                .sliders
                .insert(index, (vertical, flag("reverse"), flag("wholeNumbers")));
        }
        result.can_link = meter && !result.sliders.is_empty();
        result
    }
    pub(super) fn keys(&self) -> impl Iterator<Item = usize> + '_ {
        self.sliders.keys().chain(self.combos.iter()).copied()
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
        let Some(list) = self
            .base
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
        else {
            return;
        };
        let Some(slider) = list
            .children_mut()
            .nth(index)
            .and_then(|e| e.children_mut().find(|c| c.name == "Slider"))
        else {
            return;
        };
        let mut value = range(slider, ratio);
        if whole {
            value = value.round().clamp(range(slider, 0.), range(slider, 1.));
        }
        let min = range(slider, 0.);
        let span = range(slider, 1.) - min;
        let fraction = if span > 0. { (value - min) / span } else { 0. };
        slider.set_attr("value", &value.to_string());
        self.widgets.label = format!("滑块 {value:.2}");
        if self.widgets.mirror {
            for meter in list
                .children_mut()
                .flat_map(|el| el.children_mut())
                .filter(|c| c.name == "ProgressBar")
            {
                meter.set_attr("value", &range(meter, fraction).to_string());
            }
        }
    }
    fn open_combo(&mut self, index: usize) {
        let Some(el) = combo(&self.base, index) else {
            return;
        };
        let Some([x, y, w, h]) = self.hits.rect(index) else {
            return;
        };
        let options = el.elems().filter(|e| e.name == "item").collect::<Vec<_>>();
        if options.is_empty() {
            return;
        }
        let selected = el
            .attr("selectionController")
            .and_then(|key| {
                page_ids(&self.base, key)
                    .iter()
                    .position(|id| Some(*id) == self.pages.get(key).map(String::as_str))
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
        let Some(el) = combo(&self.base, index) else {
            return;
        };
        let key = el.attr("selectionController").map(str::to_owned);
        let Some(item) = el.elems().filter(|e| e.name == "item").nth(option) else {
            return;
        };
        let title = item.attr("title").unwrap_or_default().to_owned();
        let icon = item.attr("icon").map(str::to_owned);
        if let Some(key) = key {
            if let Some(page) = page_ids(&self.base, &key)
                .get(option)
                .map(|s| s.to_string())
            {
                self.change(key, page);
            }
        }
        if let Some(el) = self
            .base
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
            .and_then(|l| l.children_mut().nth(index))
            .and_then(|e| e.children_mut().find(|e| e.name == "ComboBox"))
        {
            el.set_attr("title", &title);
            if let Some(icon) = icon {
                el.set_attr("icon", &icon);
            } else {
                el.remove_attr("icon");
            }
        }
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
            if let Some(combo) = combo(&self.base, menu.index) {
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

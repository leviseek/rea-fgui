use super::*;
use fgui_model::StructOp;

fn supported(kind: &str) -> bool {
    matches!(
        kind,
        "gearDisplay" | "gearXY" | "gearSize" | "gearColor" | "gearText"
    )
}
fn base_value(el: &ElementInfo, kind: &str) -> Option<String> {
    let key = match kind {
        "gearXY" => "xy",
        "gearSize" => "size",
        "gearColor" if matches!(el.kind.as_str(), "text" | "richtext" | "image" | "loader") => {
            "color"
        }
        "gearText" if matches!(el.kind.as_str(), "text" | "richtext") => "text",
        _ => return None,
    };
    el.attrs.get(key).cloned().or_else(|| match key {
        "color" => Some(
            if matches!(el.kind.as_str(), "text" | "richtext") {
                "#000000"
            } else {
                "#ffffff"
            }
            .into(),
        ),
        "text" => Some(String::new()),
        _ => None,
    })
}
fn page_value(kind: &str, input: &str, previous: &str) -> Result<String, String> {
    if input.contains('|') || input.chars().any(char::is_control) {
        return Err("页值不能包含 | 或换行".into());
    }
    let parts: Vec<_> = previous.split(',').collect();
    match kind {
        "gearText" if !input.is_empty() => Ok(input.into()),
        "gearColor" => {
            let hex = input.strip_prefix('#').ok_or("颜色需要 # 前缀")?;
            if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("请输入 #RRGGBB 或 #AARRGGBB".into());
            }
            Ok(format!(
                "{input}{}",
                previous
                    .find(',')
                    .map(|i| &previous[i..])
                    .unwrap_or_default()
            ))
        }
        "gearXY" | "gearSize" => {
            let [x, y] = pair(input).ok_or("请输入两个有效数字，用逗号分隔")?;
            if kind == "gearXY" {
                if parts.len() > 2 {
                    return Err("暂不支持百分比坐标".into());
                }
                return Ok(format!("{x},{y}"));
            }
            if x <= 0. || y <= 0. {
                return Err("宽高必须大于零".into());
            }
            match parts.as_slice() {
                [_, _, sx, sy] => Ok(format!("{x},{y},{sx},{sy}")),
                [_, _] | [""] => Ok(format!("{x},{y},1,1")),
                _ => Err("不支持此尺寸格式".into()),
            }
        }
        _ => Err("不支持该页值".into()),
    }
}
#[derive(Clone)]
pub enum ControlEdit {
    Create(String),
    Rename(String),
    Add(String),
    PageName(String),
    Shift(i32),
    Default,
    RemovePage,
    Remove,
}
pub struct Controller {
    pub default: String,
    pub name: String,
    pub choices: Vec<(String, String)>,
}
impl Document {
    pub(super) fn controllers_for(comp: &fgui_model::Component) -> Vec<Controller> {
        comp.controllers()
            .into_iter()
            .filter_map(|c| {
                let name = c.get("name")?.clone();
                let parts = c.get("pages")?.split(',').collect::<Vec<_>>();
                let choices: Vec<_> = parts
                    .chunks_exact(2)
                    .filter(|p| !p[0].is_empty())
                    .map(|p| {
                        (
                            p[0].to_owned(),
                            if p[1].is_empty() { p[0] } else { p[1] }.to_owned(),
                        )
                    })
                    .collect();
                let first = choices.first()?;
                let default = c
                    .get("selected")
                    .filter(|id| choices.iter().any(|p| &p.0 == *id))
                    .unwrap_or(&first.0)
                    .clone();
                Some(Controller {
                    name,
                    choices,
                    default,
                })
            })
            .collect()
    }
    pub fn can_bind(&self, kind: &str) -> bool {
        let Some(el) = self.elements.get(self.node) else {
            return false;
        };
        el.depth == 1
            && !el.id.is_empty()
            && (kind == "gearDisplay" || base_value(el, kind).is_some())
            && !self.elements[self.node + 1..]
                .iter()
                .take_while(|e| e.depth > 1)
                .any(|e| e.depth == 2 && e.kind == kind)
    }
    pub(super) fn gear_origin(&self) -> Option<[f64; 2]> {
        let el = self.elements.get(self.node)?;
        let gear = self.gear("gearXY")?;
        if el
            .attrs
            .get("locked")
            .is_some_and(|v| matches!(v.as_str(), "true" | "1"))
            || matches!(
                gear.attrs.get("positionsInPercent").map(String::as_str),
                Some("true" | "1")
            )
            || el.attrs.get("rotation").is_some_and(|v| v != "0")
            || el.attrs.get("scale").is_some_and(|v| v != "1,1")
        {
            return None;
        }
        pair(&self.gear_value("gearXY")?.1)
    }
    fn gear(&self, kind: &str) -> Option<&ElementInfo> {
        let parent = self.elements.get(self.node)?;
        if parent.depth != 1 || parent.id.is_empty() {
            return None;
        }
        let mut matches = self.elements[self.node + 1..]
            .iter()
            .take_while(|e| e.depth > 1)
            .filter(|e| e.depth == 2 && e.kind == kind);
        let gear = matches.next()?;
        matches.next().is_none().then_some(gear)
    }
    pub fn gear_value(&self, kind: &str) -> Option<(&str, String)> {
        let gear = self.gear(kind)?;
        let controller = gear.attrs.get("controller")?;
        let page = self.pages.get(controller)?;
        let index = gear
            .attrs
            .get("pages")
            .and_then(|s| s.split(',').position(|p| p == page));
        let value = match kind {
            "gearDisplay" => index.is_some().to_string(),
            "gearXY" | "gearSize" | "gearText" | "gearColor" => {
                let raw = index
                    .and_then(|i| gear.attrs.get("values")?.split('|').nth(i))
                    .filter(|v| !v.is_empty())
                    .or_else(|| gear.attrs.get("default").map(String::as_str))
                    .map(String::from)
                    .or_else(|| base_value(&self.elements[self.node], kind))?;
                match kind {
                    "gearColor" => raw.split(',').next()?.to_owned(),
                    "gearSize" => raw.split(',').take(2).collect::<Vec<_>>().join(","),
                    _ => raw,
                }
            }
            _ => return None,
        };
        Some((controller, value))
    }
}
impl Workspace {
    pub fn change_controller(&mut self, name: &str, change: ControlEdit) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let pkg = &self.project.packages[entry.package];
        let current = doc.pages.get(name).cloned();
        let (action, value) = match change {
            ControlEdit::Create(s) => ("create", Some(s)),
            ControlEdit::Rename(s) => ("rename", Some(s)),
            ControlEdit::Add(s) => ("add_page", Some(s)),
            ControlEdit::PageName(s) => ("page_name", Some(s)),
            ControlEdit::Shift(-1) => ("earlier", None),
            ControlEdit::Shift(1) => ("later", None),
            ControlEdit::Shift(_) => return Err("无效方向".into()),
            ControlEdit::Default => ("default", None),
            ControlEdit::RemovePage => ("remove_page", None),
            ControlEdit::Remove => ("remove", None),
        };
        let op = StructOp {
            op: "controller".into(),
            kind: Some(action.into()),
            name: value.clone(),
            new_id: current.clone(),
            package: pkg.info.dir.clone(),
            component: entry.id.clone(),
            element: name.into(),
            ..Default::default()
        };
        self.apply(vec![Command::Struct(op)], None)?;
        let doc = &mut self.tabs[self.active];
        if action == "add_page" {
            if let Some(c) = doc.controllers.iter().find(|c| c.name == name) {
                doc.pages
                    .insert(name.into(), c.choices.last().unwrap().0.clone());
            }
        }
        if action == "rename" {
            if let (Some(n), Some(page)) = (value, current) {
                doc.pages.insert(n.trim().into(), page);
            }
        }
        Ok(())
    }
    pub fn switch_page(&mut self, name: &str, page: &str) -> Result<(), String> {
        let doc = self.tabs.get_mut(self.active).ok_or("未打开组件")?;
        if !doc
            .controllers
            .iter()
            .any(|c| c.name == name && c.choices.iter().any(|(id, _)| id == page))
        {
            return Err("控制器页面不存在".into());
        }
        if doc.pages.get(name).is_none_or(|id| id != page) {
            doc.pages.insert(name.to_owned(), page.to_owned());
            doc.revision += 1;
        }
        Ok(())
    }
    pub fn bind_gear(&mut self, kind: &str, controller: Option<&str>) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let el = doc.elements.get(doc.node).ok_or("请先选择元素")?;
        if !self.writable()
            || !supported(kind)
            || doc.selection().len() != 1
            || el.depth != 1
            || el.id.is_empty()
            || el
                .attrs
                .get("locked")
                .is_some_and(|v| matches!(v.as_str(), "true" | "1"))
        {
            return Err("请单选可写且未锁定的元素".into());
        }
        let entry = &self.entries[doc.entry];
        let pkg = &self.project.packages[entry.package];
        let mut op = StructOp {
            element: el.id.clone(),
            package: pkg.info.dir.clone(),
            component: entry.id.clone(),
            kind: Some(kind.into()),
            ..Default::default()
        };
        if let Some(name) = controller {
            if !doc.can_bind(kind) {
                return Err("该类型不支持或已有绑定".into());
            }
            let ctl = doc
                .controllers
                .iter()
                .find(|c| c.name == name)
                .ok_or("未知控制器")?;
            let mut gear = fgui_xml::Element {
                name: kind.into(),
                attrs: vec![],
                children: vec![],
                self_closing: true,
            };
            gear.set_attr("controller", name);
            if kind == "gearDisplay" {
                let ids = ctl
                    .choices
                    .iter()
                    .map(|(id, _)| id.as_str())
                    .collect::<Vec<_>>();
                gear.set_attr("pages", &ids.join(","));
            } else {
                let mut value = base_value(el, kind).ok_or("缺少基础属性")?;
                if kind == "gearSize" {
                    value = page_value(kind, &value, &value)?;
                }
                gear.set_attr("default", &value);
            }
            op.op = "bind_gear".into();
            op.raw = Some(fgui_xml::write_raw_element(&gear));
        } else {
            op.op = "unbind_gear".into();
        }
        self.apply(vec![Command::Struct(op)], None)
    }
    pub fn save_gear(&mut self, kind: &str, value: &str) -> Result<(), String> {
        if !self.writable() {
            return Err("当前组件只读".into());
        }
        let doc = self.doc().ok_or("未打开组件")?;
        let (controller, old) = doc.gear_value(kind).ok_or("请单选带有此 Gear 的元素")?;
        let parent = &doc.elements[doc.node];
        if doc.selection().len() != 1
            || parent
                .attrs
                .get("locked")
                .is_some_and(|v| matches!(v.as_str(), "true" | "1"))
        {
            return Err("请单选未锁定的元素".into());
        }
        if value == old {
            return Err("属性值未变化".into());
        }
        let page = &doc.pages[controller];
        let e = &self.entries[doc.entry];
        let pkg = &self.project.packages[e.package];
        let (comp, files) = self
            .project
            .load_component_snapshot(pkg, &e.id)
            .map_err(|e| e.to_string())?;
        if files != doc.files {
            return Err("文件已被修改，请重新打开组件".into());
        }
        let mut gear = comp
            .element(&parent.id)
            .map_err(|e| e.to_string())?
            .elems()
            .find(|g| g.name == kind)
            .ok_or("找不到 Gear")?
            .clone();
        let mut pages: Vec<String> = gear
            .attr("pages")
            .filter(|s| !s.is_empty())
            .map(|s| s.split(',').map(String::from).collect())
            .unwrap_or_default();
        let index = pages.iter().position(|p| p == page);
        if pages.iter().collect::<HashSet<_>>().len() != pages.len() {
            return Err("Gear 存在重复页".into());
        }
        match kind {
            "gearDisplay" => match (value, index) {
                ("true", None) => pages.push(page.clone()),
                ("false", Some(i)) => {
                    pages.remove(i);
                }
                _ => return Err("可见性应为 true 或 false".into()),
            },
            "gearXY" | "gearSize" | "gearText" | "gearColor" => {
                let mut values: Vec<String> = gear
                    .attr("values")
                    .filter(|s| !s.is_empty())
                    .map(|s| s.split('|').map(String::from).collect())
                    .unwrap_or_default();
                if values.len() != pages.len()
                    || matches!(gear.attr("positionsInPercent"), Some("true" | "1"))
                {
                    return Err("暂不支持此页值格式".into());
                }
                let prior = index
                    .map(|i| values[i].as_str())
                    .filter(|s| !s.is_empty())
                    .or_else(|| gear.attr("default"))
                    .unwrap_or(&old);
                let next = page_value(kind, value, prior)?;
                if let Some(i) = index {
                    values[i] = next;
                } else {
                    pages.push(page.clone());
                    values.push(next);
                }
                gear.set_attr("values", &values.join("|"));
            }
            _ => return Err("不支持的 Gear".into()),
        }
        gear.set_attr("pages", &pages.join(","));
        let op = StructOp {
            op: "gear".into(),
            package: pkg.info.dir.clone(),
            component: e.id.clone(),
            element: parent.id.clone(),
            kind: Some(kind.into()),
            raw: Some(fgui_xml::write_raw_element(&gear)),
            ..Default::default()
        };
        self.apply(vec![Command::Struct(op)], None)
    }
}

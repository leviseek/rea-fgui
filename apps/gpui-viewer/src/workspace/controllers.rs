use super::*;
use fgui_model::StructOp;

pub struct Controller {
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
                (!choices.is_empty()).then_some(Controller { name, choices })
            })
            .collect()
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
            "gearXY" => index
                .and_then(|i| gear.attrs.get("values")?.split('|').nth(i))
                .filter(|s| !s.is_empty())
                .or_else(|| gear.attrs.get("default").map(String::as_str))
                .or_else(|| self.elements[self.node].attrs.get("xy").map(String::as_str))?
                .to_owned(),
            _ => return None,
        };
        Some((controller, value))
    }
}
impl Workspace {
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
            "gearXY" => {
                let [x, y] = pair(value).ok_or("请输入 x,y 两个有效坐标")?;
                let xy = format!("{x},{y}");
                let mut values: Vec<String> = gear
                    .attr("values")
                    .filter(|s| !s.is_empty())
                    .map(|s| s.split('|').map(String::from).collect())
                    .unwrap_or_default();
                if values.len() != pages.len() || gear.attr("positionsInPercent") == Some("true") {
                    return Err("暂不支持此位置数据格式".into());
                }
                if let Some(i) = index {
                    if values[i].split(',').count() > 2 {
                        return Err("暂不支持百分比坐标".into());
                    }
                    values[i] = xy;
                } else {
                    pages.push(page.clone());
                    values.push(xy);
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

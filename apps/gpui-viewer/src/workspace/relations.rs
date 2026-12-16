use super::*;
use fgui_model::StructOp;
// A snapshot belongs to one open component: controller and relation IDs are local.
#[derive(Default, Clone)]
pub(super) struct PropertyClipboard {
    gears: Vec<(String, String)>,
    relations: Vec<(String, String)>,
}

impl Document {
    fn property_children(&self, gear: bool) -> impl Iterator<Item = &ElementInfo> {
        self.elements
            .iter()
            .skip(self.node.saturating_add(1))
            .take_while(|e| e.depth > 1)
            .filter(move |e| {
                e.depth == 2
                    && if gear {
                        e.kind.starts_with("gear")
                    } else {
                        e.kind == "relation"
                    }
            })
    }
    pub fn has_properties(&self, gear: bool) -> bool {
        self.selection().len() == 1 && self.property_children(gear).next().is_some()
    }
    pub fn has_property_clip(&self, gear: bool) -> bool {
        if gear {
            !self.property_clip.gears.is_empty()
        } else {
            !self.property_clip.relations.is_empty()
        }
    }
}

impl Workspace {
    pub fn copy_properties(&mut self, gear: bool) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        if !doc.has_properties(gear) {
            return Err("没有可复制的属性".into());
        }
        if gear {
            let entry = &self.entries[doc.entry];
            let (component, files) = self
                .project
                .load_component_snapshot(&self.project.packages[entry.package], &entry.id)
                .map_err(|e| e.to_string())?;
            if files != doc.files {
                return Err("工程文件已修改，请重新打开".into());
            }
            let el = component
                .element(&doc.elements[doc.node].id)
                .map_err(|e| e.to_string())?;
            let mut gears = Vec::new();
            for node in el.elems().filter(|n| n.name.starts_with("gear")) {
                if !matches!(
                    node.name.as_str(),
                    "gearDisplay"
                        | "gearLook"
                        | "gearDisplay2"
                        | "gearAnimation"
                        | "gearIcon"
                        | "gearFontSize"
                        | "gearXY"
                        | "gearSize"
                        | "gearColor"
                        | "gearText"
                ) {
                    return Err("选区含暂不支持的属性控制".into());
                }
                gears.push((node.name.clone(), fgui_xml::write_raw_element(node)));
            }
            if gears.is_empty() {
                return Err("没有可复制的属性控制".into());
            }
            self.tabs[self.active].property_clip.gears = gears;
        } else {
            let mut pairs = Vec::new();
            for child in doc.property_children(false) {
                let target = child.attrs.get("target").cloned().unwrap_or_default();
                for side in child
                    .attrs
                    .get("sidePair")
                    .ok_or("关联缺少类型")?
                    .split(',')
                {
                    if side.trim().is_empty() {
                        return Err("关联类型无效".into());
                    }
                    pairs.push((target.clone(), side.trim().to_owned()));
                }
            }
            self.tabs[self.active].property_clip.relations = pairs;
        }
        Ok(())
    }
    fn property_target(&self, gear: bool) -> Result<&ElementInfo, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let el = doc.elements.get(doc.node).ok_or("请先选择元素")?;
        if !self.writable()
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
        if !doc.has_property_clip(gear) {
            return Err("当前组件没有已复制的属性".into());
        }
        if doc.has_properties(gear) {
            return Err("目标已有同类属性，未覆盖".into());
        }
        if gear
            && doc
                .property_clip
                .gears
                .iter()
                .any(|(kind, _)| !doc.can_bind(kind))
        {
            return Err("目标不支持已复制的属性控制".into());
        }
        if !gear
            && doc
                .property_clip
                .relations
                .iter()
                .any(|(target, _)| *target == el.id)
        {
            return Err("不能关联自身".into());
        }
        Ok(el)
    }
    pub fn can_paste_properties(&self, gear: bool) -> bool {
        self.property_target(gear).is_ok()
    }
    pub fn paste_properties(&mut self, gear: bool) -> Result<(), String> {
        let el = self.property_target(gear)?;
        let doc = self.doc().ok_or("未打开组件")?;
        let mut changes = Vec::new();
        if gear {
            for (kind, raw) in &doc.property_clip.gears {
                let mut op = self.layout_op("bind_gear")?;
                op.element = el.id.clone();
                op.kind = Some(kind.clone());
                op.raw = Some(raw.clone());
                changes.push(Command::Struct(op));
            }
        } else {
            for (target, side) in &doc.property_clip.relations {
                let mut op = self.layout_op("relation")?;
                op.element = el.id.clone();
                op.name = Some(target.clone());
                op.kind = Some(side.clone());
                changes.push(Command::Struct(op));
            }
        }
        self.apply(changes, None)
    }
}

impl Workspace {
    fn layout_op(&self, op: &str) -> Result<StructOp, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let e = &self.entries[doc.entry];
        Ok(StructOp {
            package: self.project.packages[e.package].info.dir.clone(),
            component: e.id.clone(),
            op: op.into(),
            ..Default::default()
        })
    }
    pub fn set_relation(&mut self, target: &str, side: &str, percent: bool) -> Result<(), String> {
        self.relation(
            target,
            &format!("{side}{}", if percent { "%" } else { "" }),
            false,
        )
    }
    pub fn relation(&mut self, target: &str, side: &str, remove: bool) -> Result<(), String> {
        let mut op = self.layout_op(if remove { "unrelate" } else { "relation" })?;
        let doc = self.doc().unwrap();
        if doc.selection().len() != 1 {
            return Err("请单选一个元素".into());
        }
        op.element = doc.elements[doc.node].id.clone();
        op.name = Some(target.into());
        op.kind = Some(side.into());
        self.apply(vec![Command::Struct(op)], None)
    }
    // Commit the directly edited object and any followers as one undo step.
    pub(super) fn linked_transform(&self, commands: &mut Vec<Command>) -> Result<(), String> {
        let [Command::Set(op)] = commands.as_slice() else {
            return Ok(());
        };
        let doc = self.doc().ok_or("未打开组件")?;
        if !doc
            .elements
            .iter()
            .any(|e| e.kind == "relation" && e.attrs.get("target") == Some(&op.element))
        {
            return Ok(());
        }
        let entry = &self.entries[doc.entry];
        let mut component = self
            .project
            .load_component(&self.project.packages[entry.package], &entry.id)
            .map_err(|e| e.to_string())?;
        component
            .reflow_child(
                &op.element,
                op.attrs.get("xy").and_then(|s| pair(s)),
                op.attrs.get("size").and_then(|s| pair(s)),
            )
            .map_err(|e| e.to_string())?;
        let mut changes = vec![];
        for (before, after) in doc.elements.iter().zip(component.display_elements()) {
            if before.id != after.id || before.depth != after.depth {
                return Err("组件结构已变化，请刷新后重试".into());
            }
            if before.depth != 1 || before.id == op.element {
                continue;
            }
            let mut attrs = BTreeMap::new();
            for key in ["xy", "size"] {
                if let Some(value) = after
                    .attrs
                    .get(key)
                    .filter(|v| Some(*v) != before.attrs.get(key))
                {
                    attrs.insert(key.to_owned(), value.clone());
                }
            }
            if !attrs.is_empty() {
                changes.push(Command::Set(SetOp {
                    package: op.package.clone(),
                    component: op.component.clone(),
                    element: before.id.clone(),
                    attrs,
                    remove: vec![],
                }));
            }
        }
        commands.extend(changes);
        Ok(())
    }
    pub fn resize_root(&mut self, size: [i32; 2]) -> Result<(), String> {
        let mut op = self.layout_op("resize_layout")?;
        op.name = Some(format!("{},{}", size[0], size[1]));
        self.apply(vec![Command::Struct(op)], None)
    }
    pub fn layout_preview(&self, size: [i32; 2]) -> Result<fgui_render::Frame, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let e = &self.entries[doc.entry];
        let pkg = &self.project.packages[e.package];
        let (mut comp, files) = self
            .project
            .load_component_snapshot(pkg, &e.id)
            .map_err(|e| e.to_string())?;
        if files != doc.files {
            return Err("工程文件已修改，请重新打开".into());
        }
        comp.resize_layout(size).map_err(|e| e.to_string())?;
        fgui_render::Renderer::default().render_component(&self.project, pkg, &comp, &doc.pages)
    }
}

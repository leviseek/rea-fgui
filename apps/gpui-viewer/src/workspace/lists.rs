use super::*;
impl Document {
    pub fn list_node(&self) -> Option<&ElementInfo> {
        self.elements.get(self.node).filter(|e| {
            self.extra.is_empty()
                && e.depth == 1
                && matches!(e.kind.as_str(), "list" | "tree")
                && !e.id.is_empty()
        })
    }
    pub fn list_items(&self) -> Vec<&ElementInfo> {
        if self.list_node().is_none() {
            return vec![];
        }
        self.elements[self.node + 1..]
            .iter()
            .take_while(|e| e.depth > 1)
            .filter(|e| e.depth == 2 && e.kind == "item")
            .collect()
    }
    pub fn item_index(&self) -> usize {
        self.list_node()
            .and_then(|e| self.item_preview.as_ref().filter(|(id, _)| id == &e.id))
            .map_or(0, |(_, i)| *i)
            .min(self.list_items().len().saturating_sub(1))
    }
}
impl Workspace {
    pub fn pick_item(&mut self, i: usize) -> Result<(), String> {
        let doc = self.tabs.get_mut(self.active).ok_or("未打开组件")?;
        if i >= doc.list_items().len() {
            return Err("无效列表项".into());
        }
        doc.item_preview = Some((doc.list_node().unwrap().id.clone(), i));
        doc.revision += 1;
        Ok(())
    }
    pub fn list_edit(&mut self, action: &str, value: &str) -> Result<(), String> {
        let mut op = self.structural_op("list_edit")?;
        let doc = self.doc().unwrap();
        let list = doc.list_node().ok_or("请单选列表或树")?;
        if matches!(action, "defaultItem" | "icon" | "selectedIcon" | "url") && !value.is_empty() {
            let entry = self
                .entries
                .iter()
                .find(|e| self.resource_url(e) == value)
                .ok_or("找不到资源，请使用工程资源 URL")?;
            if matches!(action, "icon" | "selectedIcon") {
                if self.project.packages[entry.package].info.resources[entry.resource].kind
                    != "image"
                {
                    return Err("请选择图片资源".into());
                }
            } else {
                if !entry.component {
                    return Err("请选择组件模板".into());
                }
                self.check_nested(entry)?;
            }
        }
        let i = doc.item_index();
        let items = doc.list_items();
        let tree = list.kind == "tree"
            || list
                .attrs
                .get("treeView")
                .is_some_and(|v| v == "true" || v == "1");
        let level = |j: usize| {
            if tree {
                items
                    .get(j)
                    .and_then(|e| e.attrs.get("level"))
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0)
            } else {
                0
            }
        };
        let end = |n: usize| {
            (n + 1..items.len())
                .find(|j| level(*j) <= level(n))
                .unwrap_or(items.len())
        };
        let next = match action {
            "up" => (0..i).rev().find(|j| level(*j) <= level(i)).unwrap_or(i),
            "down" => i + end(end(i)) - end(i),
            "add" | "child" => end(i),
            _ => i,
        };
        op.element = list.id.clone();
        op.kind = Some(action.into());
        op.name = Some(value.to_string());
        op.index = Some(i);
        self.apply(vec![Command::Struct(op)], None)?;
        let doc = &mut self.tabs[self.active];
        let count = doc.list_items().len();
        doc.item_preview = doc
            .list_node()
            .filter(|_| count > 0)
            .map(|node| (node.id.clone(), next.min(count - 1)));
        Ok(())
    }
    pub fn resource_url(&self, e: &Entry) -> String {
        format!("ui://{}{}", self.project.packages[e.package].info.id, e.id)
    }
}

use super::*;
impl Document {
    pub fn group_index(&self, i: usize) -> Option<usize> {
        let e = &self.elements[self.row(i)?];
        let id = e.attrs.get("group")?;
        self.elements
            .iter()
            .filter(|e| e.depth == 1)
            .position(|g| g.kind == "group" && g.id == *id)
    }
    pub fn group_selected(&self) -> bool {
        self.elements
            .get(self.node)
            .is_some_and(|e| e.depth == 1 && e.kind == "group")
            && self.extra.is_empty()
    }
    // Group nodes have no renderable pixels. Use the members for bounds and snapping.
    pub fn visual_selection(&self) -> Vec<usize> {
        let selection = self.selection();
        let groups: HashSet<_> = selection
            .iter()
            .filter_map(|i| self.row(*i))
            .map(|row| &self.elements[row])
            .filter(|el| el.kind == "group")
            .map(|el| &el.id)
            .collect();
        if groups.is_empty() {
            return selection;
        }
        self.elements
            .iter()
            .filter(|e| e.depth == 1)
            .enumerate()
            .filter_map(|(i, e)| {
                (e.kind != "group"
                    && (selection.contains(&i)
                        || e.attrs.get("group").is_some_and(|id| groups.contains(id))))
                .then_some(i)
            })
            .collect()
    }
    pub(super) fn move_indices(&self) -> Result<Vec<usize>, String> {
        let mut indices = self.selection();
        let mut groups = HashSet::new();
        for i in &indices {
            let el = &self.elements[self.row(*i).unwrap()];
            if el.attrs.contains_key("group") {
                return Err("请从画布选择整组移动".into());
            }
            if el.kind == "group" {
                groups.insert(el.id.as_str());
            }
        }
        if !groups.is_empty() {
            for (i, e) in self.elements.iter().filter(|e| e.depth == 1).enumerate() {
                if e.attrs
                    .get("group")
                    .is_some_and(|g| groups.contains(g.as_str()))
                {
                    if e.kind == "group" {
                        return Err("暂不支持移动嵌套组".into());
                    }
                    indices.push(i);
                }
            }
        }
        Ok(indices)
    }
}
impl Workspace {
    pub fn group_selection(&mut self) -> Result<(), String> {
        let mut op = self.structural_op("group")?;
        op.members = self
            .structure_selection()?
            .into_iter()
            .map(|(_, id)| id)
            .collect();
        if op.members.len() < 2 {
            return Err("请先多选至少两个元素".into());
        }
        self.apply(vec![Command::Struct(op)], None)
    }
    fn edit_selected_group(&mut self, action: &str, kind: &str, gap: usize) -> Result<(), String> {
        let mut op = self.structural_op(action)?;
        let doc = self.doc().ok_or("未打开组件")?;
        if !doc.group_selected() {
            return Err("请单选一个组".into());
        }
        op.element = doc.elements[doc.node].id.clone();
        op.kind = Some(kind.into());
        op.index = Some(gap);
        self.apply(vec![Command::Struct(op)], None)
    }
    pub fn ungroup(&mut self) -> Result<(), String> {
        self.edit_selected_group("ungroup", "none", 0)
    }
    pub fn group_layout(&mut self, kind: &str, gap: usize) -> Result<(), String> {
        self.edit_selected_group("group_layout", kind, gap)
    }
}

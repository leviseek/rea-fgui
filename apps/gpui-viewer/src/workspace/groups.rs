use super::*;
impl Document {
    fn group_root(&self, i: usize, skip_locked: bool) -> Option<usize> {
        let mut current = i;
        let mut seen = HashSet::new();
        loop {
            let node = &self.elements[self.row(current)?];
            if skip_locked && locked(node) {
                return None;
            }
            let Some(id) = node.attrs.get("group") else {
                return Some(current);
            };
            if !seen.insert(current) {
                return None;
            }
            current = self
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.kind == "group" && e.id == *id)?;
        }
    }
    pub fn group_index(&self, i: usize) -> Option<usize> {
        self.group_root(i, false).filter(|&root| root != i)
    }
    pub(super) fn canvas_target(&self, i: usize) -> Option<usize> {
        self.group_root(i, true)
    }
    pub fn canvas_hit(&self, hits: &fgui_render::HitMap, x: f32, y: f32) -> Option<usize> {
        hits.hits_at(x, y).find_map(|i| self.canvas_target(i))
    }
    pub fn hover_members(&self, row: usize) -> Vec<usize> {
        let Some(i) = self
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .position(|(r, _)| r == row)
        else {
            return vec![];
        };
        if self.elements[row].kind != "group" {
            return vec![i];
        }
        self.expand_groups(&[i])
            .filter_map(|(i, e)| (e.kind != "group" && !locked(e)).then_some(i))
            .collect()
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
        if !selection
            .iter()
            .any(|&i| self.elements[self.row(i).unwrap()].kind == "group")
        {
            return selection;
        }
        self.expand_groups(&selection)
            .filter_map(|(i, e)| (e.kind != "group").then_some(i))
            .collect()
    }
    // Follow member links independently of display order. Never visit a group twice.
    fn expand_groups(&self, selection: &[usize]) -> impl Iterator<Item = (usize, &ElementInfo)> {
        let mut children: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        let elements: Vec<_> = self.elements.iter().filter(|e| e.depth == 1).collect();
        for (i, e) in elements.iter().enumerate() {
            if let Some(parent) = e.attrs.get("group") {
                children.entry(parent).or_default().push(i);
            }
        }
        let mut stack = selection.to_vec();
        let mut included = HashSet::new();
        while let Some(i) = stack.pop() {
            if included.insert(i) && elements[i].kind == "group" {
                if let Some(members) = children.get(elements[i].id.as_str()) {
                    stack.extend(members);
                }
            }
        }
        elements
            .into_iter()
            .enumerate()
            .filter(move |(i, _)| included.contains(i))
    }
    pub(super) fn move_indices(&self) -> Result<Vec<usize>, String> {
        let indices = self.selection();
        let mut grouped = false;
        for &i in &indices {
            let el = &self.elements[self.row(i).unwrap()];
            if el.attrs.contains_key("group") {
                return Err("请从画布选择整组移动".into());
            }
            grouped |= el.kind == "group";
        }
        if grouped {
            return Ok(self.expand_groups(&indices).map(|(i, _)| i).collect());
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

use super::*;
// Snapshot the ancestor chain once on pointer down. Each level includes all direct
// siblings, even locked ones, but only the group itself receives a derived edit.
pub(super) struct GroupBounds {
    id: String,
    original: [Option<[f64; 2]>; 2],
    members: Vec<Target>,
}

impl Document {
    pub(super) fn group_bounds(
        &self,
        hits: Option<&fgui_render::HitMap>,
    ) -> Result<Vec<GroupBounds>, String> {
        let mut chain = Vec::new();
        let mut current = self.opened_group();
        let mut seen = HashSet::new();
        while let Some(id) = current {
            if id.is_empty() || !seen.insert(id) {
                return Err("组引用无效或存在循环".into());
            }
            let mut matches = self.elements.iter().enumerate().filter(|(_, e)| e.id == id);
            let (row, group) = matches.next().ok_or("找不到父组")?;
            let controlled = self.elements[row + 1..]
                .iter()
                .take_while(|e| e.depth > 1)
                .any(|e| matches!(e.kind.as_str(), "gearXY" | "gearSize"));
            if matches.next().is_some()
                || group.depth != 1
                || group.kind != "group"
                || locked(group)
                || controlled
            {
                return Err("父组已锁定、受控或标识无效".into());
            }
            let flag =
                |key: &str| matches!(group.attrs.get(key).map(String::as_str), Some("true" | "1"));
            if flag("autoSizeDisabled") {
                break;
            }
            let mut members = Vec::new();
            let exclude_hidden = flag("excludeInvisibles");
            for (i, e) in self.elements.iter().filter(|e| e.depth == 1).enumerate() {
                if e.attrs.get("group").map(String::as_str) != Some(id)
                    || (exclude_hidden
                        && matches!(
                            e.attrs.get("visible").map(String::as_str),
                            Some("false" | "0")
                        ))
                {
                    continue;
                }
                let origin = e
                    .attrs
                    .get("xy")
                    .and_then(|v| pair(v))
                    .ok_or("组成员缺少有效坐标")?;
                let size = match e.attrs.get("size") {
                    Some(raw) => pair(raw),
                    None => hits
                        .and_then(|map| map.rect(i))
                        .map(|[_, _, w, h]| [f64::from(w), f64::from(h)]),
                };
                if e.attrs.get("rotation").is_some_and(|v| v != "0")
                    || e.attrs.get("scale").is_some_and(|v| v != "1,1")
                    || e.attrs.get("skew").is_some_and(|v| v != "0,0")
                    || matches!(
                        e.attrs.get("anchor").map(String::as_str),
                        Some("true" | "1")
                    )
                {
                    return Err("暂不支持自动计算带变换成员的组边界".into());
                }
                members.push(Target {
                    id: e.id.clone(),
                    origin,
                    size,
                });
            }
            chain.push(GroupBounds {
                id: id.to_owned(),
                original: ["xy", "size"].map(|key| group.attrs.get(key).and_then(|v| pair(v))),
                members,
            });
            current = group.attrs.get("group").map(String::as_str);
        }
        Ok(chain)
    }
}

impl MoveStart {
    pub(super) fn update_groups(&self, ops: Vec<SetOp>) -> Result<Vec<SetOp>, String> {
        update_bounds(&self.groups, ops)
    }
}

pub(super) fn update_bounds(
    groups: &[GroupBounds],
    mut ops: Vec<SetOp>,
) -> Result<Vec<SetOp>, String> {
    if ops.is_empty() || groups.is_empty() {
        return Ok(ops);
    }
    for group in groups {
        // Position and size can arrive as separate edits in the same inspector draft.
        let mut edits = BTreeMap::new();
        for op in &ops {
            for key in ["xy", "size"] {
                if let Some(raw) = op.attrs.get(key) {
                    edits.insert((op.element.as_str(), key), raw);
                }
            }
        }
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        let mut changed = false;
        for member in &group.members {
            let mut value = |key: &str, original: Option<[f64; 2]>| match edits
                .get(&(member.id.as_str(), key))
            {
                Some(raw) => {
                    changed = true;
                    pair(raw)
                }
                None => original,
            };
            let xy = value("xy", Some(member.origin)).ok_or("组成员坐标超出范围")?;
            let size = value("size", member.size).ok_or("组成员缺少有效尺寸")?;
            for axis in 0..2 {
                if size[axis] <= 0. {
                    return Err("组成员尺寸无效".into());
                }
                low[axis] = low[axis].min(xy[axis]);
                high[axis] = high[axis].max(xy[axis] + size[axis]);
            }
        }
        if !changed {
            break;
        }
        let size = [high[0] - low[0], high[1] - low[1]];
        if size.iter().any(|&v| v > 65536.) {
            return Err("组尺寸超出范围".into());
        }
        let mut attrs = BTreeMap::new();
        for ((key, value), original) in [("xy", low), ("size", size)]
            .into_iter()
            .zip(group.original)
        {
            if Some(value) != original {
                attrs.insert(key.to_owned(), format!("{},{}", value[0], value[1]));
            }
        }
        if attrs.is_empty() {
            break;
        }
        ops.push(SetOp {
            element: group.id.clone(),
            package: ops[0].package.clone(),
            component: ops[0].component.clone(),
            attrs,
            remove: vec![],
        });
    }
    Ok(ops)
}

impl Document {
    pub fn opened_group(&self) -> Option<&str> {
        self.opened_groups.last().map(String::as_str)
    }
    pub(super) fn opened_member(&self, el: &ElementInfo) -> bool {
        self.opened_group()
            .is_some_and(|group| el.attrs.get("group").map(String::as_str) == Some(group))
    }
    pub(super) fn member_editable(&self, el: &ElementInfo) -> bool {
        el.kind != "group" && self.opened_member(el)
    }
    fn context_root(&self, i: usize, skip_locked: bool) -> Option<usize> {
        let opened = self.opened_group();
        let mut current = i;
        let mut seen = HashSet::new();
        loop {
            let node = &self.elements[self.row(current)?];
            if skip_locked && locked(node) {
                return None;
            }
            let parent = node.attrs.get("group").map(String::as_str);
            if let Some(group) = opened {
                if parent == Some(group) {
                    return Some(current);
                }
            } else if parent.is_none() {
                return Some(current);
            }
            let id = parent?;
            if !seen.insert(current) {
                return None;
            }
            current = self
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.kind == "group" && e.id == id)?;
        }
    }
    // A closed group is a single snapping peer, bounded by its visible members.
    pub fn guide_rects(&self, hits: &fgui_render::HitMap, copying: bool) -> Vec<[i32; 4]> {
        let selected = self.selection();
        let mut peers = BTreeMap::<usize, [i32; 4]>::new();
        for (index, rect) in hits.rects() {
            let Some(root) = self.context_root(index, false) else {
                continue;
            };
            if (!copying && selected.contains(&root)) || rect[2] <= 0 || rect[3] <= 0 {
                continue;
            }
            peers
                .entry(root)
                .and_modify(|bounds| {
                    for i in 0..2 {
                        let end = (bounds[i] + bounds[i + 2]).max(rect[i] + rect[i + 2]);
                        bounds[i] = bounds[i].min(rect[i]);
                        bounds[i + 2] = end - bounds[i];
                    }
                })
                .or_insert(rect);
        }
        peers.into_values().collect()
    }
    pub fn group_index(&self, i: usize) -> Option<usize> {
        let root = self.context_root(i, false)?;
        (root != i).then_some(root)
    }
    pub(super) fn canvas_target(&self, i: usize) -> Option<usize> {
        self.context_root(i, true)
    }
    // HitMap yields display indices front to back; the layer list uses XML rows.
    pub fn hit_rows(&self, hits: &fgui_render::HitMap, [x, y]: [f32; 2]) -> Vec<usize> {
        let mut seen = HashSet::new();
        hits.hits_at(x, y)
            .filter_map(|i| self.canvas_target(i))
            .filter(|&i| seen.insert(i))
            .filter_map(|i| self.row(i))
            .collect()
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
    /// A display-list snapshot, independent of the current selection and persisted attributes.
    pub fn set_isolation(&mut self, hide: bool) -> Result<(), String> {
        let selection = self.selection();
        if selection.is_empty() {
            return Err("请先选择要隔离的对象".into());
        }
        let mut mask = vec![false; self.elements.iter().filter(|e| e.depth == 1).count()];
        for (i, _) in self.expand_groups(&selection) {
            mask[i] = true;
        }
        self.isolation = Some((mask, if hide { 0 } else { 48 }));
        self.revision += 1;
        Ok(())
    }
    pub fn exit_isolation(&mut self) {
        if self.isolation.take().is_some() {
            self.revision += 1;
        }
    }
    pub fn isolated(&self) -> bool {
        self.isolation.is_some()
    }
    pub fn isolation_hidden(&self) -> bool {
        self.isolation
            .as_ref()
            .is_some_and(|(_, opacity)| *opacity == 0)
    }
    pub fn switch_isolation(&mut self) {
        if let Some((_, opacity)) = &mut self.isolation {
            *opacity = if *opacity == 0 { 48 } else { 0 };
            self.revision += 1;
        }
    }
    // Group nodes have no renderable pixels. Use the members for bounds and snapping.
    pub fn visual_selection(&self) -> Vec<usize> {
        self.visual_indices(&self.selection())
    }
    pub fn visual_indices(&self, selection: &[usize]) -> Vec<usize> {
        if !selection.iter().any(|&i| {
            self.row(i)
                .is_some_and(|row| self.elements[row].kind == "group")
        }) {
            return selection.to_vec();
        }
        self.expand_groups(selection)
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
                if self.member_editable(el) {
                    continue;
                }
                return Err(if self.opened_group().is_some() {
                    "请先进入该组或解组再移动对象".into()
                } else {
                    "请从画布选择整组移动".into()
                });
            }
            if el.kind == "group" && self.opened_group().is_some() {
                return Err("请进入该组后调整成员".into());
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
    /// 双击组：进入组内编辑作用域，只显示/命中该组的直接成员。
    pub fn enter_group(&mut self, row: usize) -> Result<String, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let node = doc.elements.get(row).ok_or("未找到组")?;
        if node.depth != 1 || node.kind != "group" {
            return Err("该对象不是组".into());
        }
        let id = node.id.clone();
        if id.is_empty() {
            return Err("组缺少 ID".into());
        }
        if doc.opened_groups.contains(&id) {
            return Err("该组已经在编辑中".into());
        }
        let label = if node.name.is_empty() {
            id.clone()
        } else {
            node.name.clone()
        };
        let doc = self.tabs.get_mut(self.active).unwrap();
        doc.opened_groups.push(id);
        doc.select_ids(&[]);
        Ok(label)
    }
    /// 退出当前组内编辑作用域；返回被关闭的组标签。
    pub fn close_group(&mut self) -> Result<Option<String>, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let Some(id) = doc.opened_groups.last().cloned() else {
            return Ok(None);
        };
        let label = doc
            .elements
            .iter()
            .find(|e| e.depth == 1 && e.kind == "group" && e.id == id)
            .map(|e| {
                if e.name.is_empty() {
                    e.id.clone()
                } else {
                    e.name.clone()
                }
            })
            .unwrap_or_else(|| id.clone());
        let doc = self.tabs.get_mut(self.active).unwrap();
        doc.opened_groups.pop();
        doc.exit_isolation();
        doc.select_ids(&[id]);
        Ok(Some(label))
    }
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

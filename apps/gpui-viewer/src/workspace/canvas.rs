use super::*;
use fgui_model::StructOp;
use fgui_xml::{write_raw_element, Element};

#[derive(Clone, Copy)]
pub enum Layout {
    Align(usize, i32),
    Distribute(usize),
    SameSize(usize),
    Grid,
}
impl Layout {
    pub fn minimum(self) -> usize {
        match self {
            Self::Align(..) => 1,
            Self::Distribute(_) => 3,
            Self::SameSize(_) | Self::Grid => 2,
        }
    }
}
#[derive(Clone)]
pub(super) struct Clipboard {
    items: Vec<Element>,
    copies: i32,
}
impl Document {
    fn select_rows(&mut self, rows: Vec<usize>) {
        self.extra.clear();
        let mut iter = rows.into_iter();
        self.node = iter.next().unwrap_or(usize::MAX);
        self.extra.extend(iter);
    }
    pub(super) fn update_structure(&mut self, component: &fgui_model::Component, ids: &[String]) {
        self.fixed = Self::fixed_indices(component);
        self.elements = component.display_elements();
        // Map restored members and pasted group copies back to one logical selection.
        let mut rows = std::collections::BTreeSet::new();
        for (i, (row, e)) in self
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .enumerate()
        {
            if ids.contains(&e.id) {
                let selected = self.group_index(i).and_then(|g| self.row(g)).unwrap_or(row);
                rows.insert(selected);
            }
        }
        self.select_rows(rows.into_iter().collect());
    }
}
impl Workspace {
    pub fn marquee(&mut self, hits: &fgui_render::HitMap, a: [f32; 2], b: [f32; 2], add: bool) {
        let Some(doc) = self.tabs.get_mut(self.active) else {
            return;
        };
        let mut rows = std::collections::BTreeSet::new();
        if add {
            rows.extend(doc.selection().into_iter().filter_map(|i| doc.row(i)));
        }
        for (i, r) in hits.rects() {
            if (0..2).all(|k| {
                r[k] as f32 >= a[k].min(b[k]) && (r[k] + r[k + 2]) as f32 <= a[k].max(b[k])
            }) {
                if let Some(row) = doc.canvas_target(i).and_then(|target| doc.row(target)) {
                    rows.insert(row);
                }
            }
        }
        doc.select_rows(rows.into_iter().collect());
    }
    fn active_move(&mut self) -> Result<MoveStart, String> {
        let index = self
            .doc()
            .and_then(|d| d.selection().first().copied())
            .ok_or("请先选择元素")?;
        self.begin_move(index)
    }
    pub fn nudge(&mut self, delta: [i32; 2]) -> Result<(), String> {
        let start = self.active_move()?;
        self.finish_transform(&start, delta, [0, 0])?;
        Ok(())
    }
    pub fn layout_available(&self, hits: &fgui_render::HitMap, layout: Layout) -> bool {
        let Some(doc) = self.doc() else {
            return false;
        };
        let selected = doc.selection();
        self.writable()
            && selected.len() >= layout.minimum()
            && selected.iter().all(|&i| {
                doc.target(i)
                    .is_some_and(|t| !matches!(layout, Layout::SameSize(_)) || t.size.is_some())
                    && hits.rect(i).is_some()
                    && (!matches!(layout, Layout::SameSize(_) | Layout::Grid)
                        || doc.row(i).is_some_and(|row| {
                            let e = &doc.elements[row];
                            e.kind != "group" && !e.attrs.contains_key("group") && !locked(e)
                        }))
            })
    }
    fn size_or_grid(
        &mut self,
        start: &MoveStart,
        hits: &fgui_render::HitMap,
        layout: Layout,
    ) -> Result<(), String> {
        if !self.layout_available(hits, layout) {
            return Err("请选择至少两个可编辑、可见的普通对象；同宽高需要明确尺寸".into());
        }
        let doc = self.doc().ok_or("请打开组件")?;
        let mut cells = Vec::new();
        let mut anchor = [i32::MAX; 2];
        let mut stride = [0; 2];
        for (n, &index) in start.selection.iter().enumerate() {
            let rect = hits.rect(index).ok_or("对象不可见")?;
            let row = doc.row(index).ok_or("选择已改变")?;
            let node = &doc.elements[row];
            if start.targets[n].id != node.id {
                return Err("选择已改变".into());
            }
            for axis in 0..2 {
                anchor[axis] = anchor[axis].min(rect[axis]);
                stride[axis] = stride[axis].max(rect[axis + 2]);
            }
            cells.push((row, n, rect));
        }
        let mut commands = vec![];
        match layout {
            Layout::SameSize(axis) if axis < 2 => {
                let reference = cells.iter().find(|c| c.0 == doc.node).unwrap_or(&cells[0]);
                let size = |row: usize| {
                    doc.elements[row]
                        .attrs
                        .get("size")
                        .and_then(|s| pair(s))
                        .ok_or("无法读取尺寸")
                };
                let target = size(reference.0)?[axis];
                for (row, _, _) in cells {
                    let mut wh = size(row)?;
                    if wh[axis] == target {
                        continue;
                    }
                    wh[axis] = target;
                    commands.push(self.property_for(
                        row,
                        "size",
                        &format!("{},{}", wh[0], wh[1]),
                    )?);
                }
            }
            Layout::Grid => {
                let columns = (cells.len() as f64).sqrt().ceil() as usize;
                cells.sort_by_key(|(_, n, r)| (r[1], r[0], *n));
                for (k, (_, n, r)) in cells.into_iter().enumerate() {
                    let t = &start.targets[n];
                    let mut xy = t.origin;
                    for (axis, cell) in [k % columns, k / columns].into_iter().enumerate() {
                        let dest = f64::from(anchor[axis]) + cell as f64 * f64::from(stride[axis]);
                        xy[axis] += dest - f64::from(r[axis]);
                        if !xy[axis].is_finite() || xy[axis].abs() > 65536. {
                            return Err("表格排列超出范围".into());
                        }
                    }
                    if xy != t.origin {
                        commands.push(Command::Set(SetOp {
                            package: start.package.clone(),
                            component: start.component.clone(),
                            element: t.id.clone(),
                            attrs: BTreeMap::from([("xy".into(), format!("{},{}", xy[0], xy[1]))]),
                            remove: vec![],
                        }));
                    }
                }
            }
            _ => return Err("无效的排版方式".into()),
        }
        if !commands.is_empty() {
            self.apply(commands, None)?;
        }
        Ok(())
    }
    pub fn arrange(&mut self, hits: &fgui_render::HitMap, layout: Layout) -> Result<(), String> {
        let start = self.active_move()?;
        if start.targets.len() != start.selection.len() {
            return Err("请使用组布局调整成员".into());
        }
        let axis = match layout {
            Layout::Align(i, _) | Layout::Distribute(i) => i,
            _ => return self.size_or_grid(&start, hits, layout),
        };
        let mut rects = vec![];
        for (n, index) in start.selection.iter().enumerate() {
            let r = hits.rect(*index).ok_or("选区包含不可见元素")?;
            rects.push((n, r[axis], r[axis + 2]));
        }
        let count = rects.len();
        if count == 0 {
            return Err("请选择要排版的元素".into());
        }
        rects.sort_by_key(|r| r.1);
        // A single object aligns against its component. Multiple objects
        // share the bounds of their selection, including their pivots.
        let (left, right) = if count == 1 && matches!(layout, Layout::Align(..)) {
            let dimensions =
                pair(&self.doc().ok_or("未打开组件")?.root_size).ok_or("组件尺寸无效")?;
            if !(1.0..=65536.0).contains(&dimensions[axis]) {
                return Err("组件尺寸超出范围".into());
            }
            (0, dimensions[axis].round() as i32)
        } else {
            (rects[0].1, rects.iter().map(|r| r.1 + r.2).max().unwrap())
        };
        let mut commands = vec![];
        let space = rects[count - 1].1 - left - rects[..count - 1].iter().map(|r| r.2).sum::<i32>();
        let mut cursor = left;
        for (k, (n, pos, len)) in rects.into_iter().enumerate() {
            let dest = match layout {
                Layout::SameSize(_) | Layout::Grid => unreachable!(),
                Layout::Align(_, side) => left + (right - left - len) * side / 2,
                Layout::Distribute(_) => {
                    if count < 3 {
                        return Err("等距分布至少需要三个元素".into());
                    }
                    let x = cursor + (space as f64 * k as f64 / (count - 1) as f64).round() as i32;
                    cursor += len;
                    x
                }
            };
            if dest == pos {
                continue;
            }
            let t = &start.targets[n];
            let mut xy = t.origin;
            xy[axis] += f64::from(dest - pos);
            if xy[axis].abs() > 65536. {
                return Err("坐标超出范围".into());
            }
            commands.push(Command::Set(SetOp {
                package: start.package.clone(),
                component: start.component.clone(),
                element: t.id.clone(),
                attrs: BTreeMap::from([("xy".into(), format!("{},{}", xy[0], xy[1]))]),
                remove: vec![],
            }));
        }
        if !commands.is_empty() {
            self.apply(commands, None)?;
        }
        Ok(())
    }
    fn exchange_targets(&self) -> Option<[Target; 2]> {
        let doc = self.doc()?;
        if !self.writable() || !doc.pending.is_empty() {
            return None;
        }
        let [i, j]: [usize; 2] = doc.selection().try_into().ok()?;
        for index in [i, j] {
            let node = &doc.elements[doc.row(index)?];
            if node.kind == "group" || node.attrs.contains_key("group") {
                return None;
            }
        }
        Some([doc.target(i)?, doc.target(j)?])
    }
    pub fn can_exchange_positions(&self) -> bool {
        self.exchange_targets().is_some()
    }
    pub fn exchange_positions(&mut self) -> Result<(), String> {
        let [a, b] = self
            .exchange_targets()
            .ok_or("请选中两个可独立移动的对象")?;
        if a.origin == b.origin {
            return Ok(());
        }
        let entry = &self.entries[self.doc().ok_or("未打开组件")?.entry];
        let set = |target: &Target, [x, y]: [f64; 2]| {
            Command::Set(SetOp {
                package: self.project.packages[entry.package].info.dir.clone(),
                component: entry.id.clone(),
                element: target.id.clone(),
                attrs: BTreeMap::from([("xy".into(), format!("{x},{y}"))]),
                remove: vec![],
            })
        };
        self.apply(vec![set(&a, b.origin), set(&b, a.origin)], None)
    }
    pub fn can_copy_selection(&self) -> bool {
        self.doc().is_some_and(|doc| {
            doc.move_indices().is_ok_and(|ids| {
                !ids.is_empty() && ids.into_iter().all(|i| doc.target(i).is_some())
            })
        })
    }
    pub fn can_edit_structure(&self) -> bool {
        self.writable()
            && self.doc().is_some_and(|doc| doc.pending.is_empty())
            && self.structure_selection().is_ok()
    }
    pub fn copy_selection(&mut self) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let pkg = &self.project.packages[entry.package];
        let (comp, files) = self
            .project
            .load_component_snapshot(pkg, &entry.id)
            .map_err(|e| e.to_string())?;
        if files != doc.files {
            return Err("文件已变更，请重新打开组件".into());
        }
        let list = comp
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .ok_or("缺少显示列表")?;
        let mut items = vec![];
        let mut indices = doc.move_indices()?;
        indices.sort_unstable();
        for i in indices {
            doc.target(i).ok_or("选区含不可复制的元素")?;
            items.push(list.elems().nth(i).ok_or("元素已变更")?.clone());
        }
        if items.is_empty() {
            return Err("请先选择元素".into());
        }
        self.tabs[self.active].clipboard = Some(Clipboard { items, copies: 0 });
        Ok(())
    }
    pub fn cut_selection(&mut self) -> Result<(), String> {
        let previous = self.doc().and_then(|d| d.clipboard.clone());
        self.copy_selection()?;
        if let Err(err) = self.remove_selected() {
            self.tabs[self.active].clipboard = previous;
            return Err(err);
        }
        Ok(())
    }
    pub fn clear_selection(&mut self) {
        if let Some(doc) = self.tabs.get_mut(self.active) {
            doc.select_rows(Vec::new());
        }
    }
    pub fn has_clipboard(&self) -> bool {
        self.doc().is_some_and(|d| d.clipboard.is_some())
    }
    pub fn paste(&mut self) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let pkg = &self.project.packages[entry.package];
        let clip = doc.clipboard.as_ref().ok_or("请先在当前组件内复制")?;
        let mut used: HashSet<String> = doc
            .elements
            .iter()
            .flat_map(|e| [e.id.clone(), e.name.clone()])
            .collect();
        let mut ids = BTreeMap::new();
        let mut serial = 0;
        for item in &clip.items {
            let old = item.attr("id").ok_or("缺少 ID")?;
            loop {
                serial += 1;
                let id = format!("n{serial}_copy");
                if used.insert(id.clone()) {
                    ids.insert(old.to_owned(), id);
                    break;
                }
            }
        }
        let mut ops = vec![];
        let base = doc.elements.iter().filter(|e| e.depth == 1).count();
        for (i, mut item) in clip.items.iter().cloned().enumerate() {
            let id = ids[item.attr("id").ok_or("缺少 ID")?].clone();
            item.set_attr("id", &id);
            item.set_attr("name", &id);
            let [x, y] = item.attr("xy").and_then(pair).ok_or("坐标无效")?;
            let d = f64::from(clip.copies + 1) * 10.;
            if x + d > 65536. || y + d > 65536. {
                return Err("粘贴超出坐标范围".into());
            }
            item.set_attr("xy", &format!("{},{}", x + d, y + d));
            if let Some(group) = item.attr("group").and_then(|g| ids.get(g)) {
                item.set_attr("group", group);
            }
            for child in item.children_mut().filter(|e| e.name == "relation") {
                if let Some(target) = child.attr("target").and_then(|v| ids.get(v)) {
                    child.set_attr("target", target);
                }
            }
            ops.push(Command::Struct(StructOp {
                op: "restore".into(),
                package: pkg.info.dir.clone(),
                component: entry.id.clone(),
                element: id,
                index: Some(base + i),
                raw: Some(write_raw_element(&item)),
                ..Default::default()
            }));
        }
        self.apply(ops, None)?;
        if let Some(c) = &mut self.tabs[self.active].clipboard {
            c.copies += 1;
        }
        Ok(())
    }
}

use super::*;
use fgui_model::StructOp;
use fgui_xml::{write_raw_element, Element};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Matrix {
    // Dimensions and spacing always use X, Y order (columns, rows).
    pub counts: [usize; 2],
    pub gaps: [i32; 2],
    pub column_first: bool,
    // Toolbar tables pack actual widths; the matrix and array tools use equal cells.
    pub table: bool,
    // 0: leading, 1: center, 2: trailing
    pub align: [u8; 2],
}
impl Matrix {
    pub fn square(n: usize) -> Self {
        let cols = (n as f64).sqrt().ceil().max(1.) as usize;
        Self {
            counts: [cols, n.div_ceil(cols)],
            gaps: [0; 2],
            column_first: false,
            table: false,
            align: [0; 2],
        }
    }
    fn validate(self, n: usize) -> Result<(), String> {
        if self.counts.contains(&0) || self.counts.iter().any(|&v| v > 65536) {
            return Err("行列数须为 1–65536".into());
        }
        if self.counts[0].saturating_mul(self.counts[1]) < n {
            return Err(format!("格子不足，需容纳 {n} 个对象"));
        }
        if self.gaps.iter().any(|v| v.unsigned_abs() > 65536) {
            return Err("间距须为 -65536 至 65536 px".into());
        }
        if self.align.iter().any(|&side| side > 2) {
            return Err("对齐方式无效".into());
        }
        Ok(())
    }
    fn cell(self, k: usize) -> [usize; 2] {
        let [cols, rows] = self.counts;
        if self.column_first {
            [k / rows, k % rows]
        } else {
            [k % cols, k / cols]
        }
    }
}
impl MoveStart {
    pub fn matrix_current(&self, ws: &Workspace) -> bool {
        ws.writable()
            && ws.doc().is_some_and(|d| {
                d.entry == self.entry
                    && d.revision == self.revision
                    && d.pending.is_empty()
                    && d.selection() == self.selection
            })
    }
    pub fn selection_count(&self) -> usize {
        self.selection.len()
    }
    pub fn table_defaults(&self, hits: &fgui_render::HitMap) -> Result<Matrix, String> {
        let mut rects = self
            .selection
            .iter()
            .map(|&i| hits.rect(i).ok_or("对象不可见"))
            .collect::<Result<Vec<_>, _>>()?;
        rects.sort_by_key(|r| r[0]);
        let [first, second, ..] = rects.as_slice() else {
            return Err("表格排列至少需要两个对象".into());
        };
        let x_gap = (second[0] - first[0] - first[2]).max(0);
        // Infer the first row from the connected vertical spans of its objects.
        rects.sort_by_key(|r| r[1]);
        let mut bottom = rects[0][1] + rects[0][3];
        let mut columns = rects.len();
        let mut y_gap = 0;
        for (i, r) in rects.iter().enumerate().skip(1) {
            if r[1] > bottom {
                columns = i;
                y_gap = r[1] - bottom;
                break;
            }
            bottom = bottom.max(r[1] + r[3]);
        }
        Ok(Matrix {
            counts: [columns, rects.len().div_ceil(columns)],
            gaps: [x_gap, y_gap],
            table: true,
            ..Matrix::square(rects.len())
        })
    }
    pub fn matrix_changes(
        &self,
        hits: &fgui_render::HitMap,
        spec: Matrix,
    ) -> Result<Vec<SetOp>, String> {
        spec.validate(self.selection.len())?;
        let mut anchor = [i32::MAX; 2];
        let mut size = [0; 2];
        let mut cells = Vec::new();
        for (n, &index) in self.selection.iter().enumerate() {
            let r = hits.rect(index).ok_or("对象不可见")?;
            for axis in 0..2 {
                anchor[axis] = anchor[axis].min(r[axis]);
                size[axis] = size[axis].max(r[axis + 2]);
            }
            cells.push((n, r));
        }
        // Keep the same reading order when switching the fill direction.
        cells.sort_by_key(|(n, r)| (r[1], r[0], *n));
        let mut cursor = anchor.map(i64::from);
        let mut row_height = 0;
        if spec.table {
            for row in cells.chunks_mut(spec.counts[0]) {
                row.sort_by_key(|(_, r)| r[0]);
            }
        }
        let mut edits = vec![];
        for (k, (n, r)) in cells.into_iter().enumerate() {
            if spec.table && k > 0 && k % spec.counts[0] == 0 {
                cursor[0] = i64::from(anchor[0]);
                cursor[1] += row_height + i64::from(spec.gaps[1]);
                row_height = 0;
            }
            let target = &self.targets[n];
            let mut xy = target.origin;
            for (axis, cell) in spec.cell(k).into_iter().enumerate() {
                let pad = (i64::from(size[axis]) - i64::from(r[axis + 2]))
                    * i64::from(spec.align[axis])
                    / 2;
                let stride = i64::from(size[axis]) + i64::from(spec.gaps[axis]);
                let dest = if spec.table {
                    cursor[axis]
                } else {
                    i64::from(anchor[axis]) + stride * cell as i64 + pad
                };
                xy[axis] += (dest - i64::from(r[axis])) as f64;
                if !xy[axis].is_finite() || xy[axis].abs() > 65536. {
                    return Err("矩阵排列超出坐标范围".into());
                }
            }
            if spec.table {
                cursor[0] += i64::from(r[2]) + i64::from(spec.gaps[0]);
                row_height = row_height.max(i64::from(r[3]));
            }
            if xy != target.origin {
                edits.push(SetOp {
                    package: self.package.clone(),
                    component: self.component.clone(),
                    element: target.id.clone(),
                    attrs: BTreeMap::from([("xy".into(), format!("{},{}", xy[0], xy[1]))]),
                    remove: vec![],
                });
            }
        }
        self.update_groups(edits)
    }
}
impl Workspace {
    pub fn begin_matrix(&mut self, hits: &fgui_render::HitMap) -> Result<MoveStart, String> {
        if !self.layout_available(hits, Layout::Grid) {
            return Err("请选择至少两个可见且可移动的普通对象".into());
        }
        let doc = self.doc().ok_or("请先打开组件")?;
        if !doc.pending.is_empty() {
            return Err("请先处理暂存属性".into());
        }
        let index = doc.selection()[0];
        let start = self.begin_move_with_hits(index, Some(hits))?;
        if start.targets.len() != start.selection.len() {
            return Err("请使用组布局调整成员".into());
        }
        Ok(start)
    }
    pub fn finish_matrix(
        &mut self,
        start: &MoveStart,
        hits: &fgui_render::HitMap,
        spec: Matrix,
    ) -> Result<(), String> {
        if !start.matrix_current(self) {
            return Err("选区或文档已变化，请重新打开矩阵排列".into());
        }
        let changes = start.matrix_changes(hits, spec)?;
        if changes.is_empty() {
            return Ok(());
        }
        self.apply(changes.into_iter().map(Command::Set).collect(), None)
    }
}
#[derive(Clone, Copy)]
pub enum Layout {
    Align(usize, i32),
    Distribute(usize),
    Gap(usize, i32),
    SameSize(usize),
    Grid,
}
impl Layout {
    pub fn minimum(self) -> usize {
        match self {
            Self::Align(..) => 1,
            Self::Distribute(_) => 3,
            Self::SameSize(_) | Self::Grid | Self::Gap(..) => 2,
        }
    }
}
#[derive(Clone)]
pub(super) struct Clipboard {
    items: Vec<Element>,
    pub(super) source: std::path::PathBuf,
    package_id: String,
    copies: BTreeMap<std::path::PathBuf, u32>,
}
struct CopyNames {
    used: HashSet<String>,
    serial: usize,
}
impl CopyNames {
    fn new(doc: &Document) -> Self {
        Self {
            used: doc
                .elements
                .iter()
                .flat_map(|e| [e.id.clone(), e.name.clone()])
                .collect(),
            serial: 0,
        }
    }
    fn next_id(&mut self) -> String {
        loop {
            self.serial += 1;
            let id = format!("n{}_copy", self.serial);
            if self.used.insert(id.clone()) {
                return id;
            }
        }
    }
}
// Each cell gets its own reference map, but all cells reserve names together.
pub struct ArrayStart {
    clip: Clipboard,
    component: fgui_model::Component,
    first: usize,
    entry: usize,
    revision: u64,
    selection: Vec<usize>,
    size: [i64; 2],
    prepared: Option<Matrix>,
}
impl ArrayStart {
    pub fn current(&self, ws: &Workspace) -> bool {
        ws.writable()
            && ws.doc().is_some_and(|doc| {
                doc.entry == self.entry
                    && doc.revision == self.revision
                    && doc.selection() == self.selection
                    && doc.pending.is_empty()
                    && doc.opened_group().is_none()
            })
    }
    pub fn prepare(
        &mut self,
        ws: &Workspace,
        spec: Matrix,
    ) -> Result<&fgui_model::Component, String> {
        self.prepared = None;
        if !self.current(ws) {
            return Err("文档或选区已变化，请重新打开阵列复制".into());
        }
        spec.validate(2).map_err(|e| {
            if spec.counts == [1, 1] {
                "请至少设置两个格子（含原件）".to_owned()
            } else {
                e
            }
        })?;
        let copies = spec.counts[0].saturating_mul(spec.counts[1]) - 1;
        if copies.saturating_mul(self.clip.items.len()) > 512 {
            return Err("单次最多新增 512 个对象（含组和成员）".into());
        }
        let mut names = CopyNames::new(ws.doc().ok_or("请打开组件")?);
        let list = self
            .component
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
            .ok_or("缺少显示列表")?;
        list.children.truncate(self.first);
        for k in 1..=copies {
            let cell = spec.cell(k);
            let mut delta = [0; 2];
            for axis in 0..2 {
                delta[axis] = i32::try_from(
                    (self.size[axis] + i64::from(spec.gaps[axis])) * cell[axis] as i64,
                )
                .map_err(|_| "副本超出坐标范围")?;
            }
            for mut item in ws.paste_with_names(&self.clip, &mut names)? {
                let origin = item.attr("xy").and_then(pair).ok_or("坐标无效")?;
                translate_copy(&mut item, origin, delta)?;
                list.children.push(fgui_xml::Node::Elem(item));
            }
        }
        self.prepared = Some(spec);
        Ok(&self.component)
    }
}
impl Workspace {
    pub fn begin_array(&self, hits: &fgui_render::HitMap) -> Result<ArrayStart, String> {
        let doc = self.doc().ok_or("请先打开组件")?;
        if !self.writable() || !doc.pending.is_empty() || doc.opened_group().is_some() {
            return Err("请先处理暂存属性并退出组内编辑".into());
        }
        let component = doc.motion_snapshot(self)?;
        let clip = self.selection_snapshot(&component)?;
        let first = component
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .ok_or("缺少显示列表")?
            .children
            .len();
        let mut lo = [i64::MAX; 2];
        let mut hi = [i64::MIN; 2];
        for index in doc.visual_selection() {
            if let Some(rect) = hits.rect(index) {
                for axis in 0..2 {
                    let origin = i64::from(rect[axis]);
                    lo[axis] = lo[axis].min(origin);
                    hi[axis] = hi[axis].max(origin + i64::from(rect[axis + 2]));
                }
            }
        }
        if lo[0] == i64::MAX {
            return Err("选区没有可见外框".into());
        }
        Ok(ArrayStart {
            clip,
            component,
            first,
            entry: doc.entry,
            revision: doc.revision,
            selection: doc.selection(),
            size: [hi[0] - lo[0], hi[1] - lo[1]],
            prepared: None,
        })
    }
    pub fn finish_array(&mut self, start: &ArrayStart, spec: Matrix) -> Result<(), String> {
        if !start.current(self) || start.prepared != Some(spec) {
            return Err("预览已失效，请重新打开阵列复制".into());
        }
        let list = start
            .component
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .ok_or("缺少显示列表")?;
        self.insert_copies(
            list.children[start.first..]
                .iter()
                .filter_map(|node| match node {
                    fgui_xml::Node::Elem(e) => Some(e),
                    _ => None,
                }),
        )
    }
}
pub struct DuplicateStart {
    component: fgui_model::Component,
    first: usize,
    origins: Vec<[f64; 2]>,
    entry: usize,
    revision: u64,
    selection: Vec<usize>,
}
fn translate_copy(item: &mut Element, [x, y]: [f64; 2], [dx, dy]: [i32; 2]) -> Result<(), String> {
    let (x, y) = (x + f64::from(dx), y + f64::from(dy));
    if x.abs() > 65536. || y.abs() > 65536. {
        return Err("副本超出坐标范围".into());
    }
    item.set_attr("xy", &format!("{x},{y}"));
    Ok(())
}
impl DuplicateStart {
    // Only the appended nodes are mutable. Recompute from the press point on every frame.
    pub fn preview(&mut self, delta: [i32; 2]) -> Result<&fgui_model::Component, String> {
        let list = self
            .component
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
            .ok_or("缺少显示列表")?;
        for (item, &origin) in list.children_mut().skip(self.first).zip(&self.origins) {
            translate_copy(item, origin, delta)?;
        }
        Ok(&self.component)
    }
    pub fn indices(&self) -> std::ops::Range<usize> {
        self.first..self.first + self.origins.len()
    }
}
impl Document {
    fn select_rows(&mut self, rows: Vec<usize>) {
        self.extra.clear();
        self.selection_order = rows;
        let mut iter = self.selection_order.iter().copied();
        self.node = iter.next().unwrap_or(usize::MAX);
        self.extra.extend(iter);
    }
    pub(super) fn select_ids(&mut self, ids: &[String]) {
        // Preserve the original alignment anchor across a layer reorder.
        let by_id: std::collections::HashMap<_, _> = self
            .elements
            .iter()
            .enumerate()
            .filter(|(_, el)| el.depth == 1)
            .map(|(row, el)| (el.id.as_str(), row))
            .collect();
        let rows = ids
            .iter()
            .filter_map(|id| by_id.get(id.as_str()).copied())
            .collect();
        self.select_rows(rows);
    }
    pub(super) fn update_structure(&mut self, component: &fgui_model::Component, ids: &[String]) {
        self.bottom_target = Self::bottom_target(component);
        // Structural commands can change display indices. Never apply a stale isolation mask.
        self.isolation = None;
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
impl Document {
    fn marquee_indices(
        &self,
        hits: &fgui_render::HitMap,
        a: [f32; 2],
        b: [f32; 2],
        add: bool,
    ) -> Vec<usize> {
        let mut indices = std::collections::BTreeSet::new();
        if add {
            indices.extend(self.selection());
        }
        let lo = [a[0].min(b[0]), a[1].min(b[1])];
        let hi = [a[0].max(b[0]), a[1].max(b[1])];
        for (i, r) in hits.rects() {
            // 与官方一致：框选选中与选框相交的根级对象，不要求完整包含。
            let (x0, y0) = (r[0] as f32, r[1] as f32);
            let (x1, y1) = ((r[0] + r[2]) as f32, (r[1] + r[3]) as f32);
            if x0 < hi[0] && x1 > lo[0] && y0 < hi[1] && y1 > lo[1] {
                if let Some(target) = self.canvas_target(i) {
                    indices.insert(target);
                }
            }
        }
        indices.into_iter().collect()
    }
}
impl Workspace {
    // Selection is independent of hit testing; locked layers remain protected by edit checks.
    pub fn select_canvas_all(&mut self, hits: &fgui_render::HitMap) {
        let Some(doc) = self.tabs.get_mut(self.active) else {
            return;
        };
        if doc.isolated() {
            self.marquee(hits, [f32::MIN; 2], [f32::MAX; 2], false);
            return;
        }
        let group = doc.opened_group();
        let rows = doc
            .elements
            .iter()
            .enumerate()
            .filter_map(|(row, el)| {
                (el.depth == 1 && el.attrs.get("group").map(String::as_str) == group).then_some(row)
            })
            .collect();
        doc.select_rows(rows);
    }
    pub fn marquee(&mut self, hits: &fgui_render::HitMap, a: [f32; 2], b: [f32; 2], add: bool) {
        let Some(doc) = self.tabs.get_mut(self.active) else {
            return;
        };
        let indices = doc.marquee_indices(hits, a, b, add);
        let rows = indices
            .into_iter()
            .filter_map(|index| doc.row(index))
            .collect();
        doc.select_rows(rows);
    }
    /// 框选拖动过程中的实时预览轮廓（不改变已提交选区）。
    pub fn marquee_preview(
        &self,
        hits: &fgui_render::HitMap,
        a: [f32; 2],
        b: [f32; 2],
        add: bool,
    ) -> Vec<usize> {
        let Some(doc) = self.doc() else {
            return vec![];
        };
        let indices = doc.marquee_indices(hits, a, b, add);
        doc.visual_indices(&indices)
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
                    && (!matches!(layout, Layout::SameSize(_) | Layout::Grid | Layout::Gap(..))
                        || doc.row(i).is_some_and(|row| {
                            let e = &doc.elements[row];
                            e.kind != "group"
                                && (!e.attrs.contains_key("group") || doc.member_editable(e))
                                && !locked(e)
                        }))
            })
    }
    fn same_size(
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
        for (n, &index) in start.selection.iter().enumerate() {
            let row = doc.row(index).ok_or("选择已改变")?;
            let node = &doc.elements[row];
            if start.targets[n].id != node.id {
                return Err("选择已改变".into());
            }
            cells.push(row);
        }
        let mut commands = vec![];
        match layout {
            Layout::SameSize(axis) if axis < 2 => {
                let (&reference, others) = doc
                    .selection_order
                    .split_first()
                    .filter(|_| {
                        doc.selection_order.len() == cells.len()
                            && doc.selection_order.iter().all(|row| cells.contains(row))
                    })
                    .ok_or("尺寸基准已变化")?;
                let size = |row: usize| {
                    doc.elements[row]
                        .attrs
                        .get("size")
                        .and_then(|s| pair(s))
                        .ok_or("无法读取尺寸")
                };
                let mut target = size(reference)?[axis];
                for &row in others {
                    // 6.1.4 carries the capped value forward in selection order.
                    // Toolbar equalization only observes the upper bound on this axis.
                    if let Some(raw) = doc.elements[row].attrs.get("restrictSize") {
                        let limit = raw
                            .split(',')
                            .nth(axis * 2 + 1)
                            .and_then(|s| s.trim().parse::<u32>().ok())
                            .ok_or("尺寸限制无效")?;
                        if limit > 0 {
                            target = target.min(f64::from(limit));
                        }
                    }
                    let mut wh = size(row)?;
                    if wh[axis] == target {
                        continue;
                    }
                    wh[axis] = target;
                    commands.push(self.checked_property(
                        row,
                        "size",
                        &format!("{},{}", wh[0], wh[1]),
                        true,
                    )?);
                }
            }
            _ => return Err("无效的排版方式".into()),
        }
        if !commands.is_empty() {
            // Equalizing preserves the reference and undoes the remaining targets in reverse.
            let mut order = LayoutSelection {
                group: doc.opened_group().map(str::to_owned),
                ids: doc
                    .selection_order
                    .iter()
                    .map(|&row| doc.elements[row].id.clone())
                    .collect(),
                keep_first: true,
            };
            order.reverse();
            self.apply_layout_history(start, commands, order)?;
        }
        Ok(())
    }
    fn apply_layout_history(
        &mut self,
        start: &MoveStart,
        commands: Vec<Command>,
        order: LayoutSelection,
    ) -> Result<(), String> {
        self.apply_transform(start, commands)?;
        self.tabs[self.active]
            .undo
            .last_mut()
            .expect("successful transform creates an undo step")
            .selection = Some(order);
        Ok(())
    }
    pub fn initial_gap(&self, hits: &fgui_render::HitMap, axis: usize) -> Option<i32> {
        if axis > 1 {
            return None;
        }
        let mut rects = self
            .doc()?
            .selection()
            .into_iter()
            .map(|index| hits.rect(index))
            .collect::<Option<Vec<_>>>()?;
        rects.sort_by_key(|r| r[axis]);
        let [first, second, ..] = rects.as_slice() else {
            return None;
        };
        Some((second[axis] - first[axis] - first[axis + 2]).max(0))
    }
    pub fn arrange(&mut self, hits: &fgui_render::HitMap, layout: Layout) -> Result<(), String> {
        if matches!(layout, Layout::Grid) {
            let start = self.begin_matrix(hits)?;
            return self.finish_matrix(&start, hits, Matrix::square(start.selection.len()));
        }
        if let Layout::Gap(axis, gap) = layout {
            if axis > 1 || gap.unsigned_abs() > 65536 {
                return Err("间距须为 -65536 至 65536 的整数".into());
            }
            if !self.layout_available(hits, layout) {
                return Err("请选择至少两个可见且可移动的普通对象".into());
            }
        }
        let index = self
            .doc()
            .and_then(|d| d.selection().first().copied())
            .ok_or("请先选择元素")?;
        let start = self.begin_move_with_hits(index, Some(hits))?;
        if start.targets.len() != start.selection.len() {
            return Err("请使用组布局调整成员".into());
        }
        let axis = match layout {
            Layout::Align(i, _) | Layout::Distribute(i) | Layout::Gap(i, _) if i < 2 => i,
            _ => return self.same_size(&start, hits, layout),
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
        // Multi-selection aligns to the first selected object, independently of
        // layer order and of the spatial sort used by distribution and gaps.
        let (left, right) = if count == 1 && matches!(layout, Layout::Align(..)) {
            let dimensions =
                pair(&self.doc().ok_or("未打开组件")?.root_size).ok_or("组件尺寸无效")?;
            if !(1.0..=65536.0).contains(&dimensions[axis]) {
                return Err("组件尺寸超出范围".into());
            }
            (0, dimensions[axis].round() as i32)
        } else if matches!(layout, Layout::Align(..)) {
            let doc = self.doc().ok_or("未打开组件")?;
            let anchor = doc
                .selection_order
                .first()
                .copied()
                .ok_or("请先选择对齐基准")?;
            let (_, pos, len) = rects
                .iter()
                .find(|(n, _, _)| doc.row(start.selection[*n]) == Some(anchor))
                .ok_or("对齐基准已变化")?;
            (*pos, *pos + *len)
        } else {
            (rects[0].1, rects.iter().map(|r| r.1 + r.2).max().unwrap())
        };
        let mut commands = vec![];
        let space = i64::from(rects[count - 1].1)
            - i64::from(left)
            - rects[..count - 1]
                .iter()
                .map(|r| i64::from(r.2))
                .sum::<i64>();
        let mut cursor = left;
        for (k, (n, pos, len)) in rects.into_iter().enumerate() {
            let dest = match layout {
                Layout::SameSize(_) | Layout::Grid => unreachable!(),
                // Truncate the final center coordinate toward zero, not the offset.
                Layout::Align(_, 1) if count > 1 => (left + right - len) / 2,
                Layout::Align(_, side) => left + (right - left - len) * side / 2,
                Layout::Gap(_, gap) => {
                    // The stable spatial sort preserves display order for tied leading edges.
                    let x = cursor;
                    if k + 1 < count {
                        cursor = x
                            .checked_add(len)
                            .and_then(|p| p.checked_add(gap))
                            .ok_or("间距排列超出范围")?;
                    }
                    x
                }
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
            xy[axis] += f64::from(dest) - f64::from(pos);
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
            self.apply_transform(&start, commands)?;
        }
        Ok(())
    }
    fn exchange_targets(&self) -> Option<Vec<Target>> {
        let doc = self.doc()?;
        if !self.writable() || !doc.pending.is_empty() {
            return None;
        }
        let selection = doc.selection();
        if selection.len() < 2 {
            return None;
        }
        let mut targets = Vec::with_capacity(selection.len());
        for index in selection {
            let node = &doc.elements[doc.row(index)?];
            if node.kind == "group"
                || (node.attrs.contains_key("group") && !doc.member_editable(node))
            {
                return None;
            }
            targets.push(doc.target(index)?);
        }
        Some(targets)
    }
    pub fn can_exchange_positions(&self) -> bool {
        self.exchange_targets().is_some()
    }
    pub fn exchange_positions(&mut self) -> Result<(), String> {
        let targets = self
            .exchange_targets()
            .ok_or("请选中至少两个可独立移动的对象")?;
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
        // Reverse positions in display-list order, leaving an odd middle item alone.
        let commands: Vec<_> = targets
            .iter()
            .zip(targets.iter().rev())
            .filter(|(a, b)| a.origin != b.origin)
            .map(|(a, b)| set(a, b.origin))
            .collect();
        if commands.is_empty() {
            return Ok(());
        }
        let start = self.active_move()?;
        // Exchange undo selects in display order, including the stationary middle item.
        let order = LayoutSelection {
            group: self.tabs[self.active].opened_group().map(str::to_owned),
            ids: targets.into_iter().map(|target| target.id).collect(),
            keep_first: false,
        };
        self.apply_layout_history(&start, commands, order)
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
        self.clipboard = Some(self.selection_snapshot(&doc.motion_snapshot(self)?)?);
        Ok(())
    }
    fn selection_snapshot(&self, comp: &fgui_model::Component) -> Result<Clipboard, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let pkg = &self.project.packages[self.entries[doc.entry].package];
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
        Ok(Clipboard {
            items,
            source: doc.path.clone(),
            package_id: pkg.info.id.clone(),
            copies: BTreeMap::new(),
        })
    }
    pub fn duplicate_selection(&mut self) -> Result<(), String> {
        let copy = self.begin_duplicate()?;
        self.finish_duplicate(copy, [10, 10])
    }
    pub fn begin_duplicate(&self) -> Result<DuplicateStart, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        if !self.writable() || !doc.pending.is_empty() {
            return Err("当前文档不可复制副本".into());
        }
        let mut component = doc.motion_snapshot(self)?;
        let clip = self.selection_snapshot(&component)?;
        let items = self.paste_items(&clip)?;
        let list = component
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
            .ok_or("缺少显示列表")?;
        let first = list.elems().count();
        let mut origins = Vec::new();
        for item in items {
            origins.push(item.attr("xy").and_then(pair).ok_or("坐标无效")?);
            list.children.push(fgui_xml::Node::Elem(item));
        }
        Ok(DuplicateStart {
            component,
            first,
            origins,
            entry: doc.entry,
            revision: doc.revision,
            selection: doc.selection(),
        })
    }
    pub fn finish_duplicate(
        &mut self,
        mut copy: DuplicateStart,
        delta: [i32; 2],
    ) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        if doc.entry != copy.entry
            || doc.revision != copy.revision
            || doc.selection() != copy.selection
        {
            return Err("文档或选区已改变，已取消复制".into());
        }
        if delta == [0, 0] {
            return Ok(());
        }
        let first = copy.first;
        let component = copy.preview(delta)?;
        let list = component
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .ok_or("缺少显示列表")?;
        self.insert_copies(list.elems().skip(first))
    }
    pub fn cut_selection(&mut self) -> Result<(), String> {
        let previous = self.clipboard.take();
        if let Err(err) = self.copy_selection().and_then(|_| self.remove_selected()) {
            self.clipboard = previous;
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
        self.clipboard.is_some() && self.doc().is_some()
    }
    pub fn paste(&mut self) -> Result<(), String> {
        self.paste_objects(false)
    }
    pub fn paste_in_place(&mut self) -> Result<(), String> {
        self.paste_objects(true)
    }
    /// Align the union of the copied rectangles, not each child, to a canvas point.
    pub fn paste_centered(&mut self, center: [f32; 2]) -> Result<(), String> {
        self.paste_view_impl(center, false).map(|_| ())
    }
    pub fn paste_at_view(&mut self, center: [f32; 2]) -> Result<&'static str, String> {
        self.paste_view_impl(center, true)
    }
    fn paste_view_impl(
        &mut self,
        center: [f32; 2],
        allow_fallback: bool,
    ) -> Result<&'static str, String> {
        if !center.iter().all(|n| n.is_finite()) {
            return Err("画布中心无效".into());
        }
        let clip = self.clipboard.as_ref().ok_or("请先复制对象")?;
        let mut items = self.paste_items(clip)?;
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for item in &items {
            let xy = item.attr("xy").and_then(pair).ok_or("坐标无效")?;
            let size = item
                .attr("size")
                .and_then(pair)
                .filter(|size| size.iter().all(|n| *n > 0.));
            let unsupported = matches!(item.attr("anchor"), Some("true" | "1"))
                || item.attr("skew").is_some_and(|v| v != "0,0")
                || item
                    .elems()
                    .any(|n| matches!(n.name.as_str(), "gearSize" | "gearXY"));
            let Some(size) = size.filter(|_| !unsupported) else {
                if allow_fallback {
                    self.insert_copies(items.iter())?;
                    return Ok("无法确定选区外框，已按原坐标粘贴");
                }
                return Err(
                    "中心粘贴需要明确尺寸且不含锚点、倾斜或受控几何属性，请使用原位粘贴".into(),
                );
            };
            for i in 0..2 {
                min[i] = min[i].min(xy[i]);
                max[i] = max[i].max(xy[i] + size[i]);
            }
        }
        let delta = [0, 1].map(|i| (f64::from(center[i]) - (min[i] + max[i]) * 0.5).round() as i32);
        for item in &mut items {
            let xy = item.attr("xy").and_then(pair).ok_or("坐标无效")?;
            translate_copy(item, xy, delta)?;
        }
        self.insert_copies(items.iter())?;
        Ok("已粘贴到视口中心")
    }
    fn check_pasted_resource(&self, package: &str, id: &str) -> Result<(), String> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.id == id && self.project.packages[e.package].info.id == package)
            .ok_or_else(|| format!("找不到粘贴对象引用的资源：{package}/{id}"))?;
        if entry.component {
            self.check_nested(entry)?;
        }
        Ok(())
    }
    fn paste_objects(&mut self, in_place: bool) -> Result<(), String> {
        let destination = self.doc().ok_or("未打开组件")?.path.clone();
        let clip = self.clipboard.as_ref().ok_or("请先复制对象")?;
        let number = clip.copies.get(&destination).copied().unwrap_or(0) + 1;
        let mut items = self.paste_items(clip)?;
        for item in &mut items {
            let xy = item.attr("xy").and_then(pair).ok_or("坐标无效")?;
            if !in_place {
                translate_copy(item, xy, [(number * 10) as i32; 2])?;
            }
        }
        self.insert_copies(items.iter())?;
        if !in_place {
            if let Some(clip) = &mut self.clipboard {
                clip.copies.insert(destination, number);
            }
        }
        Ok(())
    }
    fn paste_items(&self, clip: &Clipboard) -> Result<Vec<Element>, String> {
        let mut names = CopyNames::new(self.doc().ok_or("未打开组件")?);
        self.paste_with_names(clip, &mut names)
    }
    fn paste_with_names(
        &self,
        clip: &Clipboard,
        names: &mut CopyNames,
    ) -> Result<Vec<Element>, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let pkg = &self.project.packages[self.entries[doc.entry].package];
        let cross = clip.source != doc.path;
        let mut ids = BTreeMap::new();
        for item in &clip.items {
            let old = item.attr("id").ok_or("缺少 ID")?;
            ids.insert(old.to_owned(), names.next_id());
        }
        let mut items = Vec::new();
        for mut item in clip.items.iter().cloned() {
            let id = ids[item.attr("id").ok_or("缺少 ID")?].clone();
            item.set_attr("id", &id);
            item.set_attr("name", &id);
            if cross {
                // A local src is relative to the source package, even if the destination has the same ID.
                if let Some(src) = item.attr("src").filter(|s| !s.is_empty()) {
                    let owner = item
                        .attr("pkg")
                        .filter(|v| !v.is_empty())
                        .unwrap_or(&clip.package_id)
                        .to_owned();
                    self.check_pasted_resource(&owner, src)?;
                    if owner == pkg.info.id {
                        item.remove_attr("pkg");
                    } else {
                        item.set_attr("pkg", &owner);
                    }
                }
                for key in ["url", "defaultItem", "icon"] {
                    if let Some((owner, src)) = item
                        .attr(key)
                        .and_then(|v| v.strip_prefix("ui://"))
                        .filter(|v| !v.contains('/'))
                        .and_then(|v| v.split_at_checked(8))
                    {
                        self.check_pasted_resource(owner, src)?;
                    }
                }
                if item.elems().any(|e| e.name.starts_with("gear"))
                    || item.attr("pageController").is_some_and(|v| !v.is_empty())
                {
                    return Err("跨组件粘贴前请先解除源控制器绑定".into());
                }
            }
            if let Some(group) = item.attr("group").and_then(|g| ids.get(g)) {
                item.set_attr("group", group);
            } else if let Some(parent) = doc.opened_group() {
                item.set_attr("group", parent);
            } else if cross {
                item.remove_attr("group");
            }
            for child in item.children_mut().filter(|e| e.name == "relation") {
                if let Some(target) = child.attr("target").and_then(|v| ids.get(v)) {
                    child.set_attr("target", target);
                } else if cross && child.attr("target").is_some_and(|s| !s.is_empty()) {
                    return Err("跨组件粘贴时请一并复制关联目标".into());
                }
            }
            items.push(item);
        }
        Ok(items)
    }
    fn insert_copies<'a>(
        &mut self,
        items: impl Iterator<Item = &'a Element>,
    ) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let pkg = &self.project.packages[entry.package];
        let base = doc.elements.iter().filter(|e| e.depth == 1).count();
        let mut ops = Vec::new();
        for (i, item) in items.enumerate() {
            ops.push(Command::Struct(StructOp {
                op: "restore".into(),
                package: pkg.info.dir.clone(),
                component: entry.id.clone(),
                element: item.attr("id").ok_or("缺少 ID")?.to_owned(),
                index: Some(base + i),
                raw: Some(write_raw_element(item)),
                ..Default::default()
            }));
        }
        self.apply(ops, None)?;
        Ok(())
    }
}

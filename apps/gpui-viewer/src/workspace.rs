mod attributes;
mod batch_rename;
mod branch_review;
pub use batch_rename::RenameBatch;
mod buffers;
pub use attributes::{AttributeChange, StyleBrush};
pub use branch_review::BranchReview;
mod canvas;
#[cfg(feature = "desktop")]
mod canvas_settings;
#[cfg(feature = "desktop")]
pub use canvas_settings::{
    Grid, NineLibrary, NinePreset, Palette, StyleLibrary, ThemeException, ThemeExceptions,
    ThemeLibrary, ThemeRules,
};
mod catalog;
#[cfg(feature = "desktop")]
mod incremental;
pub use catalog::{
    publish_all, publish_branch, publish_definition, publish_package, publish_separate,
};
#[cfg(feature = "desktop")]
pub use incremental::publish_incremental;
mod controllers;
mod extract;
mod groups;
mod lists;
mod motion;
#[cfg(feature = "desktop")]
mod plugin;
mod relations;
pub use controllers::ControlEdit;
mod structure;
pub use canvas::{ArrayStart, DuplicateStart, Layout, Matrix};
use fgui_model::{Command, ElementInfo, Project, SetOp};
use std::collections::{BTreeMap, HashSet};
pub use structure::Insert;
#[cfg(test)]
pub(crate) mod tests;

pub struct Entry {
    pub package: usize,
    pub resource: usize,
    pub id: String,
    pub path: String,
    pub name: String,
    pub component: bool,
}
#[derive(Clone)]
pub struct Row {
    pub label: String,
    pub key: String,
    pub depth: usize,
    pub entry: Option<usize>,
}
struct Target {
    id: String,
    origin: [f64; 2],
    size: Option<[f64; 2]>,
}
pub struct MoveStart {
    entry: usize,
    node: usize,
    revision: u64,
    selection: Vec<usize>,
    targets: Vec<Target>,
    groups: Vec<groups::GroupBounds>,
    package: String,
    component: String,
}
fn pair(value: &str) -> Option<[f64; 2]> {
    let (x, y) = value.split_once(',')?;
    let parse = |s: &str| s.trim().parse::<f64>().ok().filter(|n| n.abs() <= 65536.);
    Some([parse(x)?, parse(y)?])
}
impl MoveStart {
    fn scale_selection(&self, delta: [i32; 2], edge: [i32; 2]) -> Result<Vec<SetOp>, String> {
        if self.targets.len() != self.selection.len() {
            return Err("请先解组再整体缩放".into());
        }
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for t in &self.targets {
            let size = t.size.ok_or("选区包含不能缩放的对象")?;
            for i in 0..2 {
                lo[i] = lo[i].min(t.origin[i]);
                hi[i] = hi[i].max(t.origin[i] + size[i]);
            }
        }
        let mut ops = vec![];
        for t in &self.targets {
            let mut size = t.size.unwrap();
            let mut xy = t.origin;
            for i in 0..2 {
                if edge[i] == 0 || delta[i] == 0 {
                    continue;
                }
                let span = hi[i] - lo[i];
                if span <= 0. {
                    return Err("选区尺寸无效".into());
                }
                let scale =
                    (span + f64::from(edge[i]) * f64::from(delta[i])).clamp(1., 65536.) / span;
                let anchor = if edge[i] < 0 { hi[i] } else { lo[i] };
                let start = anchor + (xy[i] - anchor) * scale;
                let end = start + size[i] * scale;
                xy[i] = start.round();
                size[i] = (end.round() - xy[i]).max(1.);
                if xy[i].abs() > 65536. || size[i] > 65536. {
                    return Err("缩放超出范围".into());
                }
            }
            let mut attrs = BTreeMap::new();
            if xy != t.origin {
                attrs.insert("xy".into(), format!("{},{}", xy[0], xy[1]));
            }
            if Some(size) != t.size {
                attrs.insert("size".into(), format!("{},{}", size[0], size[1]));
            }
            if !attrs.is_empty() {
                ops.push(SetOp {
                    package: self.package.clone(),
                    component: self.component.clone(),
                    element: t.id.clone(),
                    attrs,
                    remove: vec![],
                });
            }
        }
        Ok(ops)
    }
    // edge 为各轴的起边(-1)、不变(0)、终边(1)；两个零表示平移。
    pub fn changes(&self, delta: [i32; 2], edge: [i32; 2]) -> Result<Vec<SetOp>, String> {
        self.update_groups(self.target_changes(delta, edge)?)
    }
    fn target_changes(&self, delta: [i32; 2], edge: [i32; 2]) -> Result<Vec<SetOp>, String> {
        if self.targets.len() > 1 && edge != [0, 0] {
            return self.scale_selection(delta, edge);
        }
        let mut ops = vec![];
        for target in &self.targets {
            let mut attrs = BTreeMap::new();
            let mut xy = target.origin;
            if edge == [0, 0] {
                for i in 0..2 {
                    xy[i] += f64::from(delta[i]);
                }
            } else {
                if self.targets.len() != 1 {
                    return Err("仅支持单选调整尺寸".into());
                }
                let old = target.size.ok_or("该元素无法调整尺寸")?;
                let mut size = old;
                for i in 0..2 {
                    if edge[i] != 0 && delta[i] != 0 {
                        size[i] =
                            (old[i] + f64::from(edge[i]) * f64::from(delta[i])).clamp(1., 65536.);
                        if edge[i] < 0 {
                            xy[i] += old[i] - size[i];
                        }
                    }
                }
                if size != old {
                    attrs.insert("size".into(), format!("{},{}", size[0], size[1]));
                }
            }
            if xy.iter().any(|x| x.abs() > 65536.) {
                return Err("移动超出画布坐标范围".into());
            }
            if xy != target.origin {
                attrs.insert("xy".into(), format!("{},{}", xy[0], xy[1]));
            }
            if !attrs.is_empty() {
                ops.push(SetOp {
                    package: self.package.clone(),
                    component: self.component.clone(),
                    element: target.id.clone(),
                    attrs,
                    remove: vec![],
                });
            }
        }
        Ok(ops)
    }
}
impl Document {
    fn bottom_target(comp: &fgui_model::Component) -> Option<String> {
        let mut links = comp.doc.root.elems().filter(|el| el.name == "relation");
        let edge = links.next()?;
        if links.next().is_some() || edge.attr("sidePair") != Some("bottomext-bottom") {
            return None;
        }
        edge.attr("target")
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
    }

    pub fn motion_snapshot(&self, ws: &Workspace) -> Result<fgui_model::Component, String> {
        let entry = &ws.entries[self.entry];
        let pkg = &ws.project.packages[entry.package];
        let (base, files) = ws
            .project
            .load_component_snapshot(pkg, &entry.id)
            .map_err(|e| e.to_string())?;
        if files != self.files {
            return Err("组件已被外部修改，请重新打开".into());
        }
        Ok(base)
    }

    fn fixed_indices(comp: &fgui_model::Component) -> HashSet<usize> {
        comp.doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .into_iter()
            .flat_map(|d| d.elems())
            .enumerate()
            .filter_map(|(i, e)| {
                (matches!(e.attr("locked"), Some("true" | "1"))
                    || e.elems().any(|child| child.name == "gearXY"))
                .then_some(i)
            })
            .collect()
    }
    // Preserve source indices when nested metadata or non-matches skip rows.
    pub fn layer_rows(&self, query: &str) -> Vec<(usize, usize)> {
        let query = query.trim().to_lowercase();
        let opened = self.opened_group().map(str::to_owned);
        // Assign display indices before search hides rows. Canvas operations
        // use those indices; property editing uses the full XML row instead.
        self.elements
            .iter()
            .enumerate()
            .filter(|(_, node)| node.depth == 1)
            .enumerate()
            .filter_map(|(index, (row, node))| {
                if self
                    .isolation
                    .as_ref()
                    .is_some_and(|(mask, _)| mask.get(index) != Some(&true))
                {
                    return None;
                }
                let in_scope = opened
                    .as_deref()
                    .is_none_or(|group| node.attrs.get("group").map(String::as_str) == Some(group));
                (in_scope
                    && (query.is_empty()
                        || node.id.to_lowercase().contains(&query)
                        || node
                            .attrs
                            .get("name")
                            .is_some_and(|name| name.to_lowercase().contains(&query))))
                .then_some((index, row))
            })
            .collect()
    }
    pub fn vertices_locked(&self) -> bool {
        self.elements
            .get(self.node)
            .is_some_and(|n| self.vertex_locks.contains(&n.id))
    }
    pub fn vertex_index(&self) -> usize {
        self.vertex_focus
            .as_ref()
            .filter(|(id, _)| self.elements.get(self.node).is_some_and(|n| n.id == *id))
            .map_or(0, |(_, i)| *i)
    }
    pub fn selected(&self, row: usize) -> bool {
        row == self.node || self.extra.contains(&row)
    }
    pub fn selection(&self) -> Vec<usize> {
        self.elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .enumerate()
            .filter_map(|(index, (row, _))| self.selected(row).then_some(index))
            .collect()
    }
    pub(crate) fn row(&self, index: usize) -> Option<usize> {
        self.elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .nth(index)
            .map(|(row, _)| row)
    }
    fn target(&self, index: usize) -> Option<Target> {
        self.transform_target(index, false)
    }
    fn transform_target(&self, index: usize, translate: bool) -> Option<Target> {
        self.transform_with_size(index, translate, None)
    }
    fn transform_with_size(
        &self,
        index: usize,
        translate: bool,
        inherited: Option<[f64; 2]>,
    ) -> Option<Target> {
        let row = self.row(index)?;
        let e = &self.elements[row];
        if e.id.is_empty()
            || self.fixed.contains(&index)
            || self.elements.iter().filter(|n| n.id == e.id).count() != 1
            || e.attrs.get("rotation").is_some_and(|v| {
                v != "0" && (!translate || !v.parse::<f64>().is_ok_and(f64::is_finite))
            })
            || e.attrs.get("scale").is_some_and(|v| v != "1,1")
        {
            return None;
        }
        let origin = pair(e.attrs.get("xy")?)?;
        let size = match e.attrs.get("size") {
            Some(raw) => pair(raw),
            None => inherited,
        }
        .filter(|s| {
            !e.attrs.get("rotation").is_some_and(|v| v != "0")
                && s.iter().all(|n| *n >= 1.)
                && !matches!(
                    e.attrs.get("anchor").map(String::as_str),
                    Some("true" | "1")
                )
                && !self.elements[row + 1..]
                    .iter()
                    .take_while(|n| n.depth > 1)
                    .any(|n| n.kind == "gearSize")
        });
        Some(Target {
            id: e.id.clone(),
            origin,
            size,
        })
    }
    // A single untransformed instance can take its initial size from the live
    // frame. Keep the serialized attribute absent until the drag really resizes it.
    fn instance_target(&self, index: usize, hits: &fgui_render::HitMap) -> Option<Target> {
        let row = self.row(index)?;
        let e = &self.elements[row];
        if e.kind != "component"
            || e.attrs.contains_key("size")
            || (e.attrs.contains_key("group") && !self.member_editable(e))
            || e.attrs.get("src").is_none_or(String::is_empty)
            || e.attrs.get("skew").is_some_and(|s| s != "0,0")
        {
            return None;
        }
        let [_, _, w, h] = hits.rect(index)?;
        let target = self.transform_with_size(index, false, Some([w.into(), h.into()]))?;
        target.size?;
        Some(target)
    }
    pub fn resize_box(&self, hits: &fgui_render::HitMap) -> Option<(usize, [i32; 4])> {
        let indices = self.selection();
        if indices.len() == 1 {
            let i = self
                .resizable()
                .or_else(|| self.instance_target(indices[0], hits).map(|_| indices[0]))?;
            return Some((i, hits.rect(i)?));
        }
        let first = *indices.first()?;
        let mut rect = hits.rect(first)?;
        for i in indices {
            let el = &self.elements[self.row(i)?];
            if el.kind == "group"
                || (el.attrs.contains_key("group") && !self.member_editable(el))
                || el
                    .attrs
                    .get("anchor")
                    .is_some_and(|x| x == "true" || x == "1")
                || el.attrs.get("rotation").is_some_and(|v| v != "0")
                || el.attrs.get("scale").is_some_and(|v| v != "1,1")
                || el.attrs.get("skew").is_some_and(|v| v != "0,0")
            {
                return None;
            }
            self.target(i)?.size?;
            let r = hits.rect(i)?;
            for a in 0..2 {
                let end = (rect[a] + rect[a + 2]).max(r[a] + r[a + 2]);
                rect[a] = rect[a].min(r[a]);
                rect[a + 2] = end - rect[a];
            }
        }
        Some((first, rect))
    }
    pub fn resizable(&self) -> Option<usize> {
        let selection = self.selection();
        if selection.len() != 1 {
            return None;
        }
        let el = &self.elements[self.row(selection[0])?];
        if el.kind == "group" || (el.attrs.contains_key("group") && !self.member_editable(el)) {
            return None;
        }
        self.target(selection[0])?.size?;
        Some(selection[0])
    }
}
#[derive(Clone)]
pub struct HistoryStep {
    pub commands: Vec<Command>,
    selection: Option<LayoutSelection>,
}
#[derive(Clone)]
struct LayoutSelection {
    group: Option<String>,
    ids: Vec<String>,
    keep_first: bool,
}
impl LayoutSelection {
    fn reverse(&mut self) {
        self.ids[usize::from(self.keep_first)..].reverse();
    }
}
#[derive(Clone)]
pub struct Document {
    path: std::path::PathBuf,
    base: String,
    pub dirty: bool,
    pub motion_names: Vec<String>,
    pub item_preview: Option<(String, usize)>,
    pub root_size: String,
    bottom_target: Option<String>,
    pub controllers: Vec<controllers::Controller>,
    pub pages: BTreeMap<String, String>,
    property_clip: relations::PropertyClipboard,
    extra: std::collections::BTreeSet<usize>,
    // Preserve click order for the inspector; layer-ordered edits still use selection().
    selection_order: Vec<usize>,
    fixed: HashSet<usize>,
    pub pending: Vec<fgui_model::SetOp>,
    // Controller pages and list previews change the render revision only.
    pub edit_revision: u64,
    pub revision: u64,
    pub entry: usize,
    pub elements: Vec<ElementInfo>,
    pub node: usize,
    // Group editing stack: each entry is a group element id opened by double-click.
    pub opened_groups: Vec<String>,
    pub isolation: Option<(Vec<bool>, u8)>,
    // Local view state, independent of the XML revision and undo stack.
    pub guide_lines: [Vec<i32>; 2],
    // Editor-only state, keyed by element identity rather than display order.
    vertex_locks: HashSet<String>,
    pub vertex_focus: Option<(String, usize)>,
    pub undo: Vec<HistoryStep>,
    pub redo: Vec<HistoryStep>,
    files: BTreeMap<String, String>,
}
#[derive(Default)]
pub struct LibrarySplit {
    pub folder: String,
    // Folder indices address visible rows; files address stable resource entries.
    pub folders: Vec<usize>,
    pub files: Vec<usize>,
    pub marked: HashSet<usize>,
    anchor: Option<usize>,
}
impl LibrarySplit {
    pub fn select_file(&mut self, entry: usize, ctrl: bool, shift: bool) {
        let Some(end) = self.files.iter().position(|&i| i == entry) else {
            return;
        };
        if !ctrl {
            self.marked.clear();
        }
        if shift {
            let start = self
                .anchor
                .and_then(|a| self.files.iter().position(|&i| i == a))
                .unwrap_or(end);
            self.marked
                .extend(self.files[start.min(end)..=start.max(end)].iter().copied());
            self.anchor.get_or_insert(entry);
        } else {
            self.anchor = Some(entry);
            if ctrl && !self.marked.insert(entry) {
                self.marked.remove(&entry);
            }
        }
    }
    pub fn select_all(&mut self, all: bool) {
        self.marked.clear();
        self.anchor = None;
        if all {
            self.marked.extend(self.files.iter().copied());
            self.anchor = self.files.first().copied();
        }
    }
}
pub struct Workspace {
    #[cfg(feature = "desktop")]
    pub grid: Grid,
    pub buffered: bool,
    pub project: Project,
    pub entries: Vec<Entry>,
    pub rows: Vec<Row>,
    pub tabs: Vec<Document>,
    pub active: usize,
    folders: Vec<String>,
    closed: HashSet<String>,
    query: String,
    pub library_package: Option<String>,
    pub split_library: Option<LibrarySplit>,
    clipboard: Option<canvas::Clipboard>,
}
impl Workspace {
    /// 根级组件实例对应的子组件资源条目；双击进入组件时使用。
    pub fn component_entry(&self, row: usize) -> Result<usize, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let node = doc.elements.get(row).ok_or("未找到对象")?;
        if node.depth != 1 || node.kind != "component" {
            return Err("该对象不是组件实例".into());
        }
        let src = node
            .attrs
            .get("src")
            .filter(|s| !s.is_empty())
            .ok_or("组件实例未绑定资源")?;
        let owner = &self.entries[doc.entry];
        let default_pkg = &self.project.packages[owner.package].info.id;
        let pkg_id = node
            .attrs
            .get("pkg")
            .filter(|s| !s.is_empty())
            .unwrap_or(default_pkg);
        let pkg_idx = self
            .project
            .packages
            .iter()
            .position(|p| &p.info.id == pkg_id)
            .ok_or("找不到组件所在包")?;
        let pkg = &self.project.packages[pkg_idx];
        let (name, _) = self
            .project
            .component_path(pkg, src)
            .map_err(|e| e.to_string())?;
        self.entries
            .iter()
            .position(|e| {
                e.component
                    && e.package == pkg_idx
                    && (e.id.as_str() == src.as_str() || e.name == name)
            })
            .ok_or_else(|| format!("找不到子组件 {name}"))
    }
    pub fn new(project: Project) -> Self {
        let mut entries = vec![];
        for (package, pkg) in project.packages.iter().enumerate() {
            for (resource, r) in pkg.info.resources.iter().enumerate() {
                let path = format!("{}/{}/{}", pkg.info.dir, r.path.trim_matches('/'), r.name)
                    .replace("//", "/");
                entries.push(Entry {
                    package,
                    resource,
                    id: r.id.clone(),
                    path,
                    name: r.name.clone(),
                    component: r.kind == "component",
                });
            }
        }
        entries.sort_by_cached_key(|e| e.path.to_lowercase());
        let folders = project
            .packages
            .iter()
            .flat_map(|pkg| {
                pkg.folders()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|s| s != "/")
                    .map(move |s| format!("{}{}", pkg.info.dir, s.trim_end_matches('/')))
            })
            .collect();
        let mut ws = Self {
            #[cfg(feature = "desktop")]
            grid: Grid::load(&project),
            folders,
            project,
            buffered: false,
            entries,
            rows: vec![],
            tabs: vec![],
            active: 0,
            closed: HashSet::new(),
            query: String::new(),
            library_package: None,
            split_library: None,
            clipboard: None,
        };
        ws.filter("");
        ws
    }
    pub fn create_sibling(
        &mut self,
        name: &str,
        extension: Option<&str>,
        size: [i32; 2],
    ) -> Result<(), String> {
        if !self.writable() {
            return Err("请先打开目标目录中的可写组件".into());
        }
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let package = &self.project.packages[entry.package];
        let dir = package.info.dir.clone();
        let folder = package.info.resources[entry.resource].path.clone();
        self.create_in(&dir, &folder, name, extension, size)
    }
    pub fn set_split_library(&mut self, enabled: bool) {
        self.split_library = enabled.then(LibrarySplit::default);
        if enabled {
            let target = self.doc().map(|d| d.entry).filter(|&i| {
                self.library_package
                    .as_deref()
                    .is_none_or(|pkg| self.entries[i].path.split('/').next() == Some(pkg))
            });
            if target.is_some() {
                self.fold_library(target);
            } else {
                self.rebuild();
            }
        }
    }
    pub fn choose_folder(&mut self, key: &str) {
        let Some(split) = self.split_library.as_mut() else {
            return;
        };
        let toggle = split.folder == key || self.closed.contains(key);
        split.folder = key.to_owned();
        if toggle {
            self.toggle(key);
        } else {
            self.rebuild();
        }
    }
    pub fn scope_library(&mut self, package: Option<String>) {
        self.library_package = package;
        self.filter("");
    }
    pub fn filter(&mut self, query: &str) {
        self.query = query.trim().to_lowercase();
        self.rebuild();
    }
    pub fn fold_library(&mut self, locate: Option<usize>) -> Option<usize> {
        self.query.clear();
        if let Some(i) = locate {
            let path = &self.entries.get(i)?.path;
            if self
                .library_package
                .as_deref()
                .is_some_and(|p| path.split('/').next() != Some(p))
            {
                self.library_package = None;
            }
            if let Some(split) = &mut self.split_library {
                split.folder = path.rsplit_once('/').map_or("", |(dir, _)| dir).to_owned();
            }
            for (at, _) in path.match_indices('/') {
                self.closed.remove(&path[..at]);
            }
        } else {
            self.closed.extend(
                self.entries
                    .iter()
                    .filter_map(|e| e.path.split_once('/').map(|(pkg, _)| pkg.to_owned())),
            );
        }
        self.rebuild();
        locate.and_then(|i| self.rows.iter().position(|r| r.entry == Some(i)))
    }
    pub fn toggle(&mut self, key: &str) {
        if !self.closed.remove(key) {
            self.closed.insert(key.to_string());
        }
        self.rebuild();
    }
    fn rebuild(&mut self) {
        if let Some(split) = &mut self.split_library {
            split.select_all(false);
        }
        self.rows.clear();
        let mut seen = HashSet::new();
        let mut order: Vec<_> = self.entries.iter().enumerate().collect();
        order.sort_by_cached_key(|(_, e)| e.path.to_lowercase());
        'item: for (i, e) in order {
            if !e.path.to_lowercase().contains(&self.query)
                && !e.id.to_lowercase().contains(&self.query)
            {
                continue;
            }
            let mut depth = 0;
            for (offset, _) in e.path.match_indices('/') {
                let folder = &e.path[..offset];
                if seen.insert(folder) {
                    self.rows.push(Row {
                        label: folder.rsplit('/').next().unwrap_or(folder).into(),
                        key: folder.into(),
                        depth,
                        entry: None,
                    });
                }
                if self.folded(folder) {
                    continue 'item;
                }
                depth += 1;
            }
            self.rows.push(Row {
                label: e.name.clone(),
                key: e.path.clone(),
                depth,
                entry: Some(i),
            });
        }
        for pkg in &self.project.packages {
            let dir = &pkg.info.dir;
            if pkg.info.resources.is_empty() && dir.to_lowercase().contains(&self.query) {
                self.rows.push(Row {
                    label: dir.clone(),
                    key: dir.clone(),
                    depth: 0,
                    entry: None,
                });
            }
        }
        // Keep the existing resource order and add empty folders beneath their parents.
        let mut missing = self
            .folders
            .iter()
            .filter(|s| !seen.contains(s.as_str()) && s.to_lowercase().contains(&self.query))
            .collect::<Vec<_>>();
        missing.sort_by_key(|k| k.matches('/').count());
        for key in missing {
            let Some((parent, name)) = key.rsplit_once('/') else {
                continue;
            };
            if self.folded(parent) {
                continue;
            }
            if let Some(pos) = self
                .rows
                .iter()
                .position(|r| r.entry.is_none() && r.key == parent)
            {
                let depth = self.rows[pos].depth + 1;
                self.rows.insert(
                    pos + 1,
                    Row {
                        label: name.to_owned(),
                        key: key.to_string(),
                        depth,
                        entry: None,
                    },
                );
            }
        }
        if let Some(package) = self.library_package.as_deref() {
            self.rows
                .retain(|r| r.key.split('/').next() == Some(package));
        }
        // Search uses the flat list. Do not replace the directory selection with a search hit.
        if !self.query.is_empty() {
            return;
        }
        if let Some(split) = &mut self.split_library {
            split.folders = self
                .rows
                .iter()
                .enumerate()
                .filter_map(|(i, row)| row.entry.is_none().then_some(i))
                .collect();
            if !split
                .folders
                .iter()
                .any(|&i| self.rows[i].key == split.folder)
            {
                split.folder = split
                    .folders
                    .first()
                    .map(|&i| self.rows[i].key.clone())
                    .unwrap_or_default();
            }
            split.files = self
                .entries
                .iter()
                .enumerate()
                .filter_map(|(i, e)| {
                    let (parent, _) = e.path.rsplit_once('/')?;
                    (parent == split.folder).then_some(i)
                })
                .collect();
            split
                .files
                .sort_by_cached_key(|&i| self.entries[i].name.to_lowercase());
        }
    }
    pub fn folded(&self, path: &str) -> bool {
        self.query.is_empty() && self.closed.contains(path)
    }
    pub fn doc(&self) -> Option<&Document> {
        self.tabs.get(self.active)
    }
    pub fn open(&mut self, index: usize) -> Result<(), String> {
        if let Some(tab) = self.tabs.iter().position(|t| t.entry == index) {
            self.active = tab;
            return Ok(());
        }
        let entry = &self.entries[index];
        let pkg = &self.project.packages[entry.package];
        let (comp, files) = self
            .project
            .load_component_snapshot(pkg, &entry.id)
            .map_err(|e| e.to_string())?;
        // 这些元素的位置不能只由 xy 表示，避免拖拽写入无效或错误的坐标。
        let fixed = Document::fixed_indices(&comp);
        let controllers = Document::controllers_for(&comp);
        let pages = controllers
            .iter()
            // FairyGUI opens the editor on the first page, independently of the
            // serialized default. Keep the authored default for explicit reset/export.
            .map(|c| {
                let page = if self.buffered {
                    &c.choices[0].0
                } else {
                    &c.default
                };
                (c.name.clone(), page.clone())
            })
            .collect();
        let base = if self.buffered {
            self.project
                .component_base(&comp.path, &files)
                .map_err(|e| e.to_string())?
        } else {
            String::new()
        };
        self.tabs.push(Document {
            path: comp.path.clone(),
            base,
            dirty: false,
            motion_names: comp
                .doc
                .root
                .elems()
                .filter(|e| e.name == "transition")
                .map(|e| e.attr("name").unwrap_or("未命名").to_owned())
                .collect(),
            item_preview: None,
            root_size: comp.doc.root.attr("size").unwrap_or_default().to_string(),
            bottom_target: Document::bottom_target(&comp),
            controllers,
            pages,
            property_clip: Default::default(),
            extra: Default::default(),
            selection_order: Vec::new(),
            fixed,
            edit_revision: 0,
            revision: 0,
            pending: Vec::new(),
            entry: index,
            elements: comp.display_elements(),
            files,
            node: 0,
            opened_groups: Vec::new(),
            isolation: None,
            #[cfg(feature = "desktop")]
            guide_lines: self.load_guides(index),
            #[cfg(not(feature = "desktop"))]
            guide_lines: Default::default(),
            vertex_locks: Default::default(),
            vertex_focus: None,
            undo: vec![],
            redo: vec![],
        });
        self.active = self.tabs.len() - 1;
        if self.buffered {
            self.clear_selection();
        }
        Ok(())
    }
    /// Only after explicit discard or a successful save of the entire selection.
    pub fn discard_tab(&mut self, index: usize) {
        let doc = self.tabs.remove(index);
        self.project.discard_component_draft(&doc.path);
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
    }
    pub fn close(&mut self) {
        if self.doc().is_some_and(|d| !d.dirty) {
            self.tabs.remove(self.active);
            self.active = self.active.min(self.tabs.len().saturating_sub(1));
        }
    }
    pub fn writable(&self) -> bool {
        self.doc().is_some_and(|d| {
            let e = &self.entries[d.entry];
            self.project.branch.is_none()
                || self.project.packages[e.package].info.resources[e.resource].branch_owned
        })
    }
    pub fn select_only(&mut self, row: usize) {
        if let Some(doc) = self.tabs.get_mut(self.active) {
            doc.extra.clear();
            doc.node = row;
            doc.selection_order.clear();
            doc.selection_order.push(row);
        }
    }
    pub fn toggle_selection(&mut self, index: usize) {
        let Some(doc) = self.tabs.get_mut(self.active) else {
            return;
        };
        let index = doc.group_index(index).unwrap_or(index);
        let Some(row) = doc.row(index) else {
            return;
        };
        if row == doc.node {
            if let Some(next) = doc.extra.pop_first() {
                doc.selection_order.retain(|&r| r != row);
                doc.node = next;
            }
        } else if doc.extra.remove(&row) {
            doc.selection_order.retain(|&r| r != row);
        } else {
            if doc.elements.get(doc.node).is_some_and(|e| e.depth == 1) {
                doc.extra.insert(doc.node);
            }
            doc.selection_order.push(row);
            doc.node = row;
        }
    }
    pub fn begin_canvas_transform(
        &mut self,
        index: usize,
        edge: [i32; 2],
        hits: &fgui_render::HitMap,
    ) -> Result<MoveStart, String> {
        let mut start = self.begin_move_with_hits(index, Some(hits))?;
        if edge != [0, 0]
            && start.selection == [index]
            && start.targets.len() == 1
            && start.targets[0].size.is_none()
        {
            let target = self
                .doc()
                .and_then(|doc| doc.instance_target(index, hits))
                .ok_or("该实例无法调整尺寸")?;
            if target.id != start.targets[0].id {
                return Err("缩放目标已经改变".into());
            }
            start.targets[0] = target;
        }
        Ok(start)
    }
    pub fn begin_move(&mut self, index: usize) -> Result<MoveStart, String> {
        self.begin_move_with_hits(index, None)
    }
    fn begin_move_with_hits(
        &mut self,
        index: usize,
        hits: Option<&fgui_render::HitMap>,
    ) -> Result<MoveStart, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let index = doc.group_index(index).unwrap_or(index);
        let row = doc.row(index).ok_or("找不到元素")?;
        if !doc.selected(row) {
            self.select_only(row);
        }
        if !self.writable() {
            return Err("当前分支只读".into());
        }
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let selection = doc.selection();
        let moving = doc.move_indices()?;
        let targets =
            if moving.len() == 1 && doc.fixed.contains(&index) && doc.elements[row].kind != "group"
            {
                let origin = doc.gear_origin().ok_or("选区包含不可移动元素")?;
                vec![Target {
                    id: doc.elements[row].id.clone(),
                    origin,
                    size: None,
                }]
            } else {
                moving
                    .iter()
                    .map(|i| doc.transform_target(*i, true))
                    .collect::<Option<Vec<_>>>()
                    .ok_or("选区包含不可移动元素")?
            };
        Ok(MoveStart {
            entry: doc.entry,
            node: doc.node,
            revision: doc.revision,
            selection,
            targets,
            groups: doc.group_bounds(hits)?,
            package: self.project.packages[entry.package].info.dir.clone(),
            component: entry.id.clone(),
        })
    }
    pub fn finish_transform(
        &mut self,
        start: &MoveStart,
        delta: [i32; 2],
        edge: [i32; 2],
    ) -> Result<bool, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        if (doc.entry, doc.node, doc.revision) != (start.entry, start.node, start.revision)
            || doc.selection() != start.selection
        {
            return Err("文档或选区已改变，已取消操作".into());
        }
        let mut commands: Vec<_> = start
            .target_changes(delta, edge)?
            .into_iter()
            .map(Command::Set)
            .collect();
        if commands.is_empty() {
            return Ok(false);
        }
        if start.selection.len() == 1 && doc.fixed.contains(&start.selection[0]) {
            let Command::Set(op) = &commands[0] else {
                unreachable!()
            };
            self.save_gear("gearXY", op.attrs.get("xy").ok_or("仅支持按页移动")?)?;
        } else {
            // Relation reflow expects just the edited target. Include any moved siblings
            // in the final bounds before submitting the whole transaction.
            self.linked_transform(&mut commands)?;
            self.apply_transform(start, commands)?;
        }
        Ok(true)
    }
    fn apply_transform(&mut self, start: &MoveStart, commands: Vec<Command>) -> Result<(), String> {
        if start.groups.is_empty() {
            return self.apply(commands, None);
        }
        let edits = commands
            .into_iter()
            .map(|command| match command {
                Command::Set(op) => Ok(op),
                _ => Err("组尺寸联动仅支持属性修改"),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let edits = start.update_groups(edits)?;
        self.apply(edits.into_iter().map(Command::Set).collect(), None)
    }
    pub fn renameable_layer(&self) -> Option<&str> {
        let doc = self.doc()?;
        let node = doc.elements.get(doc.node)?;
        let name = node.attrs.get("name")?;
        (self.writable()
            && doc.selection().len() == 1
            && doc.selected(doc.node)
            && node.depth == 1
            && !node.id.is_empty()
            && !node
                .attrs
                .get("locked")
                .is_some_and(|v| matches!(v.as_str(), "true" | "1"))
            && editable("name", name))
        .then_some(name.as_str())
    }
    pub fn toggle_vertex_lock(&mut self) -> Result<bool, String> {
        let doc = self.tabs.get_mut(self.active).ok_or("请打开组件")?;
        let n = doc.elements.get(doc.node).ok_or("请选择多边形")?;
        if n.kind != "graph"
            || n.id.is_empty()
            || n.attrs.get("type").map(String::as_str) != Some("polygon")
            || doc.selection().len() != 1
            || !doc.pending.is_empty()
        {
            return Err("请单选多边形并先处理暂存修改".into());
        }
        if doc.vertex_locks.remove(&n.id) {
            Ok(false)
        } else {
            doc.vertex_locks.insert(n.id.clone());
            Ok(true)
        }
    }
    pub fn set_vertex_axis(
        &mut self,
        index: usize,
        axis: usize,
        value: &str,
    ) -> Result<(), String> {
        let doc = self.doc().ok_or("请打开组件")?;
        let raw = doc
            .elements
            .get(doc.node)
            .and_then(|n| n.attrs.get("points"))
            .ok_or("请选择多边形")?;
        let mut fields = raw.split(',').collect::<Vec<_>>();
        if axis > 1 || index >= fields.len() / 2 || value.contains(',') {
            return Err("请输入单个顶点坐标".into());
        }
        fields[2 * index + axis] = value.trim();
        self.set_vertex_xy(index + 1, &fields[index * 2..index * 2 + 2].join(","))
    }
    pub fn set_vertex_xy(&mut self, number: usize, xy: &str) -> Result<(), String> {
        let doc = self.doc().ok_or("请打开组件")?;
        let node = doc.elements.get(doc.node).ok_or("请选择多边形")?;
        if doc.selection().len() != 1
            || node.attrs.get("type").map(String::as_str) != Some("polygon")
        {
            return Err("请单选多边形".into());
        }
        let mut fields = node
            .attrs
            .get("points")
            .ok_or("没有顶点")?
            .split(',')
            .collect::<Vec<_>>();
        if number == 0 || number > fields.len() / 2 || xy.split(',').count() != 2 {
            return Err("请输入顶点坐标 x,y".into());
        }
        fields.splice(2 * (number - 1)..2 * number, xy.split(',').map(str::trim));
        self.save("points", &fields.join(","))
    }
    pub fn loader3d_resource(&self, url: &str) -> Result<String, String> {
        self.skeleton_source(url).map(|(label, _, _)| label)
    }
    pub fn skeleton_source(&self, url: &str) -> Result<(String, std::path::PathBuf, &str), String> {
        for pkg in &self.project.packages {
            let Some(id) = url
                .strip_prefix("ui://")
                .and_then(|v| v.strip_prefix(&pkg.info.id))
            else {
                continue;
            };
            let Some(res) = pkg.resource_by_id(id) else {
                continue;
            };
            if !matches!(res.kind.as_str(), "spine" | "dragonbones") {
                return Err("仅支持 Spine 或 DragonBones 资源".into());
            }
            if !pkg.resource_file(res).is_file() {
                return Err(format!("骨骼文件缺失：{}", res.name));
            }
            for id in &res.require {
                let dep = pkg
                    .resource_by_id(id)
                    .ok_or_else(|| format!("{} 缺少依赖：{id}", res.name))?;
                if !pkg.resource_file(dep).is_file() {
                    return Err(format!("{} 缺少依赖文件：{}", res.name, dep.name));
                }
            }
            return Ok((
                format!("{}{}{}", pkg.info.dir, res.path, res.name),
                pkg.resource_file(res),
                res.kind.as_str(),
            ));
        }
        Err(format!("找不到骨骼资源：{url}"))
    }
    pub fn loader_option(&mut self, key: &str, value: &str) -> Result<(), String> {
        let doc = self.doc().ok_or("请先打开组件")?;
        let node = doc.elements.get(doc.node).ok_or("请选择装载器")?;
        if !self.writable()
            || doc.selection().len() != 1
            || !matches!(node.kind.as_str(), "loader" | "loader3D")
            || node.depth != 1
            || node.id.is_empty()
            || locked(node)
        {
            return Err("请选择未锁定的装载器".into());
        }
        let is_3d = node.kind == "loader3D";
        let ok = match key {
            "playing" | "loop" | "autoSize" if is_3d => matches!(value, "true" | "false"),
            "frame" if is_3d => value.parse::<u32>().is_ok_and(|v| v <= i32::MAX as u32),
            "animationName" | "skinName" if is_3d => !value.chars().any(char::is_control),
            "color" if is_3d => value
                .strip_prefix('#')
                .is_some_and(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit())),
            "url" if is_3d => {
                if !value.is_empty() {
                    self.loader3d_resource(value)?;
                }
                true
            }
            "url" if !is_3d => {
                value.is_empty()
                    || self.project.packages.iter().any(|pkg| {
                        pkg.info.resources.iter().any(|res| {
                            res.kind == "image"
                                && format!("ui://{}{}", pkg.info.id, res.id) == value
                                && pkg.resource_file(res).is_file()
                        })
                    })
            }
            "fill" => matches!(
                value,
                "none"
                    | "scale"
                    | "scaleFree"
                    | "scaleMatchWidth"
                    | "scaleMatchHeight"
                    | "scaleNoBorder"
            ),
            "align" => matches!(value, "left" | "center" | "right"),
            "vAlign" => matches!(value, "top" | "middle" | "bottom"),
            "shrinkOnly" => matches!(value, "true" | "false"),
            _ => false,
        };
        if !ok {
            return Err(if is_3d {
                "请检查 3D 装载器选项：帧为非负整数，颜色为 #RRGGBB"
            } else {
                "图片不存在或装载器选项无效"
            }
            .into());
        }
        let entry = &self.entries[doc.entry];
        let clear = matches!(key, "url" | "animationName" | "skinName") && value.is_empty();
        let op = SetOp {
            package: self.project.packages[entry.package].info.dir.clone(),
            component: entry.id.clone(),
            element: node.id.clone(),
            attrs: if clear {
                BTreeMap::new()
            } else {
                BTreeMap::from([(key.into(), value.into())])
            },
            remove: {
                let mut remove = if clear { vec![key.into()] } else { vec![] };
                if is_3d && key == "url" && node.attrs.contains_key("icon") {
                    remove.push("icon".into());
                }
                remove
            },
        };
        self.apply_validated(vec![Command::Set(op)], None)
    }
    fn layer_flag(&self, row: usize, key: &str) -> Result<bool, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let node = doc.elements.get(row).ok_or("未找到对象")?;
        let default = match key {
            "visible" | "touchable" => true,
            "grayed" | "locked" => false,
            _ => return Err("无效状态".into()),
        };
        if node.depth != 1
            || node.id.is_empty()
            || (key != "locked" && locked(node))
            || doc.elements.iter().filter(|e| e.id == node.id).count() != 1
            || (doc.opened_group().is_some() && !doc.opened_member(node))
        {
            return Err("对象不可编辑或已锁定".into());
        }
        match node.attrs.get(key).map(String::as_str) {
            None => Ok(default),
            Some("true" | "1") => Ok(true),
            Some("false" | "0") => Ok(false),
            _ => Err("无效布尔值".into()),
        }
    }
    fn set_layer_flag(&self, row: usize, key: &str, value: bool) -> Command {
        let doc = self.doc().expect("validated layer");
        let entry = &self.entries[doc.entry];
        Command::Set(SetOp {
            package: self.project.packages[entry.package].info.dir.clone(),
            component: entry.id.clone(),
            element: doc.elements[row].id.clone(),
            attrs: BTreeMap::from([(key.into(), value.to_string())]),
            remove: vec![],
        })
    }
    pub fn toggle_layer(&mut self, row: usize, key: &str) -> Result<(), String> {
        let value = !self.layer_flag(row, key)?;
        self.apply(vec![self.set_layer_flag(row, key, value)], None)
    }
    pub fn selection_flag(&self, key: &str) -> Option<bool> {
        let doc = self.doc()?;
        if !self.writable() || !doc.pending.is_empty() {
            return None;
        }
        let values = doc
            .selection()
            .into_iter()
            .map(|i| self.layer_flag(doc.row(i)?, key).ok())
            .collect::<Option<Vec<_>>>()?;
        if values.is_empty() {
            return None;
        }
        // Mixed selections converge on locked/hidden before offering unlock/show.
        Some(if key == "locked" {
            !values.iter().all(|v| *v)
        } else {
            !values.iter().any(|v| *v)
        })
    }
    pub fn toggle_selection_flag(&mut self, key: &str) -> Result<bool, String> {
        let value = self.selection_flag(key).ok_or("选区不可编辑")?;
        let doc = self.doc().unwrap();
        let mut commands = Vec::new();
        for i in doc.selection() {
            let row = doc.row(i).ok_or("找不到图层")?;
            if self.layer_flag(row, key)? != value {
                commands.push(self.set_layer_flag(row, key, value));
            }
        }
        self.apply(commands, None)?;
        Ok(value)
    }
    pub fn saved_status(&self) -> Result<(), String> {
        self.doc().ok_or("没有打开的文档")?;
        self.check_disk(self.active)
    }
    pub fn instance_pages(&self) -> Result<Vec<(String, Vec<(String, String)>)>, String> {
        let doc = self.doc().ok_or("请打开组件")?;
        let node = doc
            .elements
            .get(doc.node)
            .filter(|e| e.depth == 1 && e.kind == "component" && doc.extra.is_empty())
            .ok_or("请单选组件实例")?;
        if node.attrs.contains_key("controllers") {
            return Err("请先核对旧版 controllers 覆盖".into());
        }
        let owner = &self.project.packages[self.entries[doc.entry].package];
        let pkg_id = node
            .attrs
            .get("pkg")
            .filter(|s| !s.is_empty())
            .unwrap_or(&owner.info.id);
        let pkg = self
            .project
            .packages
            .iter()
            .find(|p| p.info.id == *pkg_id)
            .ok_or("找不到组件包")?;
        let child = self
            .project
            .load_component(pkg, node.attrs.get("src").ok_or("未绑定组件")?)
            .map_err(|e| e.to_string())?;
        let mut result = vec![];
        let mut names = HashSet::new();
        for controller in child.doc.root.elems().filter(|e| e.name == "controller") {
            let name = controller.attr("name").unwrap_or_default();
            if name.is_empty() || name.contains(',') || !names.insert(name) {
                return Err("控制器名称重复或无效".into());
            }
            let Some(raw) = controller.attr("pages").filter(|s| !s.is_empty()) else {
                continue;
            };
            let fields: Vec<_> = raw.split(',').collect();
            let mut pages = vec![];
            let mut ids = HashSet::new();
            for pair in fields.chunks(2) {
                if pair.len() != 2 || pair[0].is_empty() || !ids.insert(pair[0]) {
                    return Err("子组件页面定义无效".into());
                }
                pages.push((pair[0].to_string(), pair[1].to_string()));
            }
            result.push((name.to_owned(), pages));
        }
        Ok(result)
    }
    pub fn set_instance_page(&mut self, name: &str, page: Option<&str>) -> Result<(), String> {
        let defs = self.instance_pages()?;
        if !defs
            .iter()
            .any(|(n, pages)| n == name && page.is_none_or(|v| pages.iter().any(|(id, _)| id == v)))
        {
            return Err("子组件页面已变化，请刷新".into());
        }
        let doc = self.doc().ok_or("请打开组件")?;
        let node = &doc.elements[doc.node];
        if node.id.is_empty() || locked(node) || !self.writable() {
            return Err("实例只读或已锁定".into());
        }
        let mut values = vec![];
        let mut seen = HashSet::new();
        if let Some(raw) = node.attrs.get("controller").filter(|s| !s.is_empty()) {
            let tokens: Vec<_> = raw.split(',').collect();
            for pair in tokens.chunks(2) {
                if pair.len() != 2 || pair[0].is_empty() || !seen.insert(pair[0]) {
                    return Err("实例页面覆盖格式异常，请先核对".into());
                }
                if pair[0] != name {
                    values.extend_from_slice(pair);
                }
            }
        }
        if let Some(id) = page {
            values.extend([name, id]);
        }
        let entry = &self.entries[doc.entry];
        let mut op = SetOp {
            package: self.project.packages[entry.package].info.dir.clone(),
            component: entry.id.clone(),
            element: node.id.clone(),
            attrs: BTreeMap::new(),
            remove: vec![],
        };
        if values.is_empty() {
            op.remove.push("controller".into());
        } else {
            op.attrs.insert("controller".into(), values.join(","));
        }
        self.apply(vec![Command::Set(op)], None)
    }
    pub fn supports_paging(&self, node: &ElementInfo) -> bool {
        let paging = |overflow: Option<&str>, flags: Option<&str>| {
            overflow == Some("scroll")
                && flags
                    .and_then(|v| v.parse::<u32>().ok())
                    .is_some_and(|v| v & 8 != 0)
        };
        if matches!(node.kind.as_str(), "list" | "tree") {
            return paging(
                node.attrs.get("overflow").map(String::as_str),
                node.attrs.get("scrollBarFlags").map(String::as_str),
            );
        }
        if node.kind != "component" {
            return false;
        }
        let Some(doc) = self.doc() else { return false };
        let Some(id) = node.attrs.get("src") else {
            return false;
        };
        let owner = &self.project.packages[self.entries[doc.entry].package];
        let Some(pkg) = self.project.packages.iter().find(|pkg| {
            pkg.info.id
                == *node
                    .attrs
                    .get("pkg")
                    .filter(|p| !p.is_empty())
                    .unwrap_or(&owner.info.id)
        }) else {
            return false;
        };
        self.project.load_component(pkg, id).is_ok_and(|c| {
            paging(
                c.doc.root.attr("overflow"),
                c.doc.root.attr("scrollBarFlags"),
            )
        })
    }
    fn property_command(&self, key: &str, value: &str) -> Result<Command, String> {
        if key == "name" && self.renameable_layer().is_none() {
            return Err("请单选可重命名的未锁定图层".into());
        }
        let row = self.doc().ok_or("未打开组件")?.node;
        self.property_for(row, key, value)
    }
    fn property_for(&self, row: usize, key: &str, value: &str) -> Result<Command, String> {
        self.checked_property(row, key, value, false)
    }
    fn checked_property(
        &self,
        row: usize,
        key: &str,
        value: &str,
        in_group: bool,
    ) -> Result<Command, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let node = doc.elements.get(row).ok_or("请选择元素")?;
        if in_group && matches!(key, "xy" | "size") && doc.opened_group().is_some() {
            if !doc.member_editable(node)
                || doc.elements.iter().filter(|e| e.id == node.id).count() != 1
            {
                return Err("只能调整当前组内标识唯一的直接成员".into());
            }
            if doc.elements[row + 1..]
                .iter()
                .take_while(|e| e.depth > 1)
                .any(|e| matches!(e.kind.as_str(), "gearXY" | "gearSize"))
            {
                return Err("成员的位置或尺寸受控制器控制，请修改页值".into());
            }
            if pair(value).is_none_or(|v| key == "size" && v.iter().any(|&n| n < 1.)) {
                return Err("坐标绝对值不能超过 65536，宽高须在 1 到 65536 之间".into());
            }
        } else if (node.kind == "group" || node.attrs.contains_key("group"))
            && matches!(key, "xy" | "size" | "rotation" | "scale" | "pivot")
        {
            return Err("请通过组布局或整组拖动调整；单独编辑请先解组".into());
        }
        let old = node.attrs.get(key).map(String::as_str);
        if node.id.is_empty()
            || node.depth != 1
            || locked(node)
            || !editable(key, old.unwrap_or_default())
            || (old.is_none()
                && !matches!(
                    key,
                    "skew"
                        | "scale"
                        | "pivot"
                        | "alpha"
                        | "rotation"
                        | "lineSize"
                        | "flip"
                        | "fillMethod"
                        | "fillAmount"
                        | "fillOrigin"
                        | "fillClockwise"
                        | "pageController"
                        | "corner"
                        | "cornerRadius"
                        | "points"
                        | "sides"
                        | "startAngle"
                        | "distances"
                        | "fillColor"
                        | "lineColor"
                        | "fontSize"
                        | "color"
                        | "font"
                        | "tooltips"
                        | "align"
                        | "vAlign"
                        | "leading"
                        | "letterSpacing"
                        | "strokeSize"
                        | "strokeColor"
                        | "shadowColor"
                        | "shadowOffset"
                        | "singleLine"
                        | "autoSize"
                        | "bold"
                        | "italic"
                        | "underline"
                ))
        {
            return Err("该属性只读".into());
        }
        if matches!(
            key,
            "strokeSize"
                | "strokeColor"
                | "shadowColor"
                | "shadowOffset"
                | "singleLine"
                | "autoSize"
        ) {
            if !matches!(node.kind.as_str(), "text" | "richtext" | "inputtext") {
                return Err("请选择文本对象".into());
            }
            if matches!(key, "strokeSize" | "strokeColor")
                && doc.elements[row + 1..]
                    .iter()
                    .take_while(|e| e.depth > 1)
                    .any(|e| e.kind == "gearColor")
            {
                return Err("描边受颜色控制器管理，请修改页值".into());
            }
            let valid = match key {
                "autoSize" => matches!(value, "both" | "none" | "height" | "shrink"),
                "singleLine" => matches!(value, "true" | "false"),
                "strokeSize" => value.parse::<u8>().is_ok_and(|n| (1..=16).contains(&n)),
                "shadowOffset" => value.split_once(',').is_some_and(|(x, y)| {
                    [x, y].iter().all(|n| {
                        n.trim()
                            .parse::<i32>()
                            .is_ok_and(|v| (-4096..=4096).contains(&v))
                    })
                }),
                _ => {
                    value.is_empty()
                        || value.strip_prefix('#').is_some_and(|v| {
                            matches!(v.len(), 6 | 8) && v.bytes().all(|x| x.is_ascii_hexdigit())
                        })
                }
            };
            if !valid {
                return Err(match key {
                    "strokeSize" => "描边宽度须为 1–16 的整数",
                    "shadowOffset" => "阴影偏移须为 -4096 至 4096 的整数",
                    _ => "无效的文字效果参数",
                }
                .into());
            }
            // A disabled effect must not leave half a pair behind in the package.
            let mut attrs = BTreeMap::new();
            let mut remove = Vec::new();
            let paired = match key {
                "strokeColor" => Some(("strokeSize", "1")),
                "shadowColor" => Some(("shadowOffset", "1,1")),
                _ => None,
            };
            if key == "autoSize" && value == "both" {
                remove.push(key.into());
            } else if let Some((other, default)) = paired {
                if value.is_empty() {
                    for k in [key, other] {
                        if node.attrs.contains_key(k) {
                            remove.push(k.to_string());
                        }
                    }
                } else {
                    attrs.insert(key.to_string(), value.to_string());
                    if !node.attrs.contains_key(other) {
                        attrs.insert(other.to_owned(), default.to_owned());
                    }
                }
            } else {
                attrs.insert(key.to_string(), value.to_string());
            }
            return Ok(Command::Set(SetOp {
                package: self.project.packages[entry.package].info.dir.clone(),
                component: entry.id.clone(),
                element: node.id.clone(),
                attrs,
                remove,
            }));
        }
        if matches!(
            key,
            "align" | "vAlign" | "leading" | "letterSpacing" | "bold" | "italic" | "underline"
        ) {
            if !matches!(node.kind.as_str(), "text" | "richtext" | "inputtext") {
                return Err("请选择文本对象".into());
            }
            let ok = match key {
                "align" => matches!(value, "left" | "center" | "right"),
                "vAlign" => matches!(value, "top" | "middle" | "bottom"),
                "leading" | "letterSpacing" => value.parse::<i16>().is_ok(),
                _ => matches!(value, "true" | "false"),
            };
            if !ok {
                return Err("无效文本属性值".into());
            }
        }
        if matches!(
            key,
            "flip" | "fillMethod" | "fillAmount" | "fillOrigin" | "fillClockwise"
        ) {
            if node.kind != "image" {
                return Err("请选择图片对象".into());
            }
            let method = node
                .attrs
                .get("fillMethod")
                .map(String::as_str)
                .unwrap_or("none");
            let radial = |v: &str| matches!(v, "radial90" | "radial180" | "radial360");
            let linear = |v: &str| matches!(v, "horizontal" | "vertical");
            let origin_ok = |mode: &str, v: &str| {
                matches!(v, "0" | "1") || radial(mode) && matches!(v, "2" | "3")
            };
            let valid = match key {
                "flip" => matches!(
                    value,
                    "none" | "hz" | "vt" | "both" | "horizontal" | "vertical"
                ),
                "fillMethod" => {
                    value == "none"
                        || radial(value)
                        || linear(value)
                            && node
                                .attrs
                                .get("fillOrigin")
                                .is_none_or(|v| origin_ok(value, v))
                }
                "fillAmount" => {
                    (linear(method) || radial(method))
                        && value.parse::<f64>().is_ok_and(|n| (0.0..=1.0).contains(&n))
                }
                "fillClockwise" => radial(method) && matches!(value, "true" | "false"),
                _ => (linear(method) || radial(method)) && origin_ok(method, value),
            };
            if !valid {
                return Err("请检查填充方式、方向、原点（线性 0–1、径向 0–3）及比例（0–1）".into());
            }
        }
        if key == "pageController" {
            if !matches!(node.kind.as_str(), "component" | "list" | "tree") {
                return Err("请选择滚动组件或列表".into());
            }
            if value.is_empty() {
                if old.is_none() {
                    return Err("未绑定分页控制器".into());
                }
                return Ok(Command::Set(SetOp {
                    package: self.project.packages[entry.package].info.dir.clone(),
                    component: entry.id.clone(),
                    element: node.id.clone(),
                    attrs: BTreeMap::new(),
                    remove: vec![key.into()],
                }));
            }
            if doc.controllers.iter().filter(|c| c.name == value).count() != 1 {
                return Err("请从当前组件选择分页控制器".into());
            }
            if !self.supports_paging(node) {
                return Err("目标需要启用滚动和分页模式".into());
            }
        }
        if old == Some(value) {
            return Err("属性值未变化".into());
        }
        if matches!(key, "lineColor" | "fillColor" | "color")
            && !value.strip_prefix('#').is_some_and(|hex| {
                matches!(hex.len(), 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
            })
        {
            return Err("颜色格式为 #RRGGBB 或 #AARRGGBB".into());
        }
        if key == "lineSize" && value.parse::<u16>().is_err() {
            return Err("线宽必须为非负整数".into());
        }
        if key == "fontSize" && !value.parse::<u16>().is_ok_and(|n| n > 0) {
            return Err("字号必须为正整数".into());
        }
        if matches!(key, "sides" | "startAngle" | "distances") {
            if node.kind != "graph"
                || !matches!(
                    node.attrs.get("type").map(String::as_str),
                    Some("regular" | "regular_polygon")
                )
            {
                return Err("请选择正多边形".into());
            }
            if key == "distances" {
                if value.trim().is_empty() {
                    if old.is_none() {
                        return Err("当前已使用默认半径".into());
                    }
                    return Ok(Command::Set(SetOp {
                        package: self.project.packages[entry.package].info.dir.clone(),
                        component: entry.id.clone(),
                        element: node.id.clone(),
                        attrs: BTreeMap::new(),
                        remove: vec![key.into()],
                    }));
                }
                let sides = node
                    .attrs
                    .get("sides")
                    .map_or(Some(3), |s| s.parse::<usize>().ok())
                    .filter(|n| (3..=1024).contains(n))
                    .ok_or("请先修正边数")?;
                if value.split(',').count() != sides
                    || !value.split(',').all(|v| {
                        v.trim()
                            .parse::<f64>()
                            .is_ok_and(|v| (0.0..=1.0).contains(&v))
                    })
                {
                    return Err(format!(
                        "请输入 {sides} 个 0 到 1 的半径倍率，用英文逗号分隔"
                    ));
                }
            } else if key == "sides" {
                if node.attrs.get("distances").is_some_and(|s| !s.is_empty()) {
                    return Err("存在逐顶点半径，不能改变边数".into());
                }
                if !value
                    .parse::<usize>()
                    .is_ok_and(|v| (3..=1024).contains(&v))
                {
                    return Err("边数请输入 3 到 1024 的整数".into());
                }
            } else if !value.parse::<f32>().is_ok_and(f32::is_finite) {
                return Err("起始角请输入有效度数".into());
            }
        }
        if key == "type"
            && (node.kind != "graph"
                || !matches!(
                    old,
                    Some(
                        "rect" | "eclipse" | "ellipse" | "polygon" | "regular" | "regular_polygon"
                    )
                )
                || !matches!(value, "rect" | "eclipse" | "ellipse" | "regular"))
        {
            return Err("请选择支持的图形类型".into());
        }
        if key == "points" && doc.vertex_locks.contains(&node.id) {
            return Err("顶点已锁定，请先解锁".into());
        }
        if key == "points"
            && (node.kind != "graph"
                || node.attrs.get("type").map(String::as_str) != Some("polygon")
                || fgui_render::polygon_points(value).is_none())
        {
            return Err("请输入 3 到 1024 个不全共线的顶点，格式 x1,y1,x2,y2,…".into());
        }
        if matches!(key, "corner" | "cornerRadius")
            && (node.kind != "graph" || node.attrs.get("type").map(String::as_str) != Some("rect"))
        {
            return Err("只有矩形支持圆角".into());
        }
        if matches!(key, "corner" | "cornerRadius")
            && (!matches!(value.split(',').count(), 1 | 4)
                || !value.split(',').all(|s| s.trim().parse::<u16>().is_ok()))
        {
            return Err("圆角请输入一个或四个非负整数".into());
        }
        if value.chars().any(char::is_control) {
            return Err("仅支持单行文本".into());
        }
        if matches!(key, "xy" | "size" | "scale" | "pivot" | "skew") {
            let pair: Vec<_> = value.split(',').collect();
            if pair.len() != 2
                || !pair.iter().all(|v| {
                    v.trim()
                        .parse::<f64>()
                        .is_ok_and(|v| v.is_finite() && (key != "size" || v >= 0.))
                })
            {
                return Err("请输入两个逗号分隔的有效数字".into());
            }
        }
        if key == "alpha" && !value.parse::<f64>().is_ok_and(|n| (0.0..=1.0).contains(&n)) {
            return Err("透明度范围为 0 到 1".into());
        }
        if key == "rotation" && !value.parse::<f64>().is_ok_and(f64::is_finite) {
            return Err("旋转角度必须是数字".into());
        }
        let cmd = Command::Set(SetOp {
            package: self.project.packages[entry.package].info.dir.clone(),
            component: entry.id.clone(),
            element: node.id.clone(),
            attrs: BTreeMap::from([(key.into(), value.into())]),
            remove: vec![],
        });
        Ok(cmd)
    }
    pub fn set_graph_shape(&mut self, kind: &str) -> Result<(), String> {
        let doc = self.doc().ok_or("请打开组件")?;
        if doc.selection().len() != 1 {
            return Err("请单选图形".into());
        }
        if kind != "polygon" {
            return self.save("type", kind);
        }
        let node = doc.elements.get(doc.node).ok_or("请选择图形")?;
        if node.kind != "graph"
            || !matches!(
                node.attrs.get("type").map(String::as_str),
                Some("rect" | "ellipse" | "eclipse" | "regular" | "regular_polygon")
            )
            || locked(node)
            || node.id.is_empty()
            || !self.writable()
        {
            return Err("请选择可编辑的矩形、椭圆或正多边形".into());
        }
        let mut attrs = BTreeMap::from([("type".into(), kind.into())]);
        if let Some(old) = node.attrs.get("points") {
            fgui_render::polygon_points(old).ok_or("已有顶点坐标无效")?;
        } else {
            let [w, h] = node
                .attrs
                .get("size")
                .and_then(|s| pair(s))
                .filter(|[w, h]| *w > 0. && *h > 0.)
                .ok_or("创建多边形需要正数宽高")?;
            let points = format!("{},0,{w},{h},0,{h}", w / 2.);
            fgui_render::polygon_points(&points).ok_or("图形尺寸无效")?;
            attrs.insert("points".into(), points);
        }
        let entry = &self.entries[doc.entry];
        self.apply(
            vec![Command::Set(SetOp {
                package: self.project.packages[entry.package].info.dir.clone(),
                component: entry.id.clone(),
                element: node.id.clone(),
                attrs,
                remove: vec![],
            })],
            None,
        )
    }
    pub fn save(&mut self, key: &str, value: &str) -> Result<(), String> {
        if matches!(key, "xy" | "size") && self.doc().is_some_and(|d| d.opened_group().is_some()) {
            let changes = self.attribute_changes(key, value)?;
            if changes.is_empty() {
                return Ok(());
            }
            return self.apply(self.change_commands(&changes)?, None);
        }
        let cmd = self.property_command(key, value)?;
        self.apply(vec![cmd], None)
    }
    pub fn check_clean_tabs(&self) -> Result<(), String> {
        (0..self.tabs.len()).try_for_each(|i| self.check_disk(i))
    }
    pub fn history(&mut self, redo: bool) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let stack = if redo { &doc.redo } else { &doc.undo };
        self.apply(
            stack.last().ok_or("没有可用的历史记录")?.commands.clone(),
            Some(redo),
        )
    }
    fn apply(&mut self, commands: Vec<Command>, history: Option<bool>) -> Result<(), String> {
        if self.doc().is_some_and(|doc| !doc.pending.is_empty()) {
            return Err("请先保存或放弃当前文档的暂存属性".into());
        }
        self.apply_validated(commands, history)
    }
    fn apply_validated(
        &mut self,
        commands: Vec<Command>,
        history: Option<bool>,
    ) -> Result<(), String> {
        if !self.writable() {
            return Err("当前分支没有该组件副本，主干只读".into());
        }
        // Keep editing the in-memory document after a conflict; disk checks belong to save.
        if self.buffered && !self.tabs[self.active].dirty {
            self.check_disk(self.active)?;
        }
        let doc = &mut self.tabs[self.active];
        let report = if self.buffered {
            self.project
                .stage_component_commands(&doc.path, &commands, &doc.base)
        } else {
            self.project
                .apply_commands_checked(&commands, false, Some(&doc.files))
        }
        .map_err(|e| e.to_string())?;
        if report.rolled_back || (!self.buffered && !report.written) {
            return Err("未写入：校验失败或操作已回滚".into());
        }
        let structural = commands.iter().any(|c| matches!(c, Command::Struct(_)));
        if structural {
            let mut ids = report.created_ids.clone();
            // Preserve the group for layout edits, and select its former members on ungroup.
            for command in &commands {
                if let Command::Struct(op) = command {
                    match op.op.as_str() {
                        "ungroup" => ids.extend(
                            doc.elements
                                .iter()
                                .filter(|e| {
                                    e.depth == 1 && e.attrs.get("group") == Some(&op.element)
                                })
                                .map(|e| e.id.clone()),
                        ),
                        "group_layout" | "list_edit" | "button_override" => {
                            ids.push(op.element.clone())
                        }
                        _ => {}
                    }
                }
            }
            ids.extend(commands.iter().filter_map(|c| match c {
                Command::Struct(op)
                    if matches!(
                        op.op.as_str(),
                        "move" | "gear" | "bind_gear" | "unbind_gear"
                    ) =>
                {
                    Some(op.element.clone())
                }
                _ => None,
            }));
            let e = &self.entries[doc.entry];
            let pkg = &self.project.packages[e.package];
            let (component, hashes) = self
                .project
                .load_component_snapshot(pkg, &e.id)
                .map_err(|e| format!("已写入，请重新打开组件：{e}"))?;
            if hashes != report.files {
                return Err("写入后文件又被修改，请重新打开组件".into());
            }
            if commands.iter().any(|op|matches!(op,Command::Struct(s) if matches!(s.op.as_str(),"controller"|"restore_controller"))){
                ids.extend(doc.elements.iter().enumerate().filter(|(row,e)|e.depth==1&&doc.selected(*row)&&!e.id.is_empty()).map(|(_,e)|e.id.clone()));
                doc.controllers=Document::controllers_for(&component);
                doc.pages=doc.controllers.iter().map(|c|{let page=doc.pages.get(&c.name).filter(|id|c.choices.iter().any(|(v,_)|v==*id)).unwrap_or(&c.default);(c.name.clone(),page.clone())}).collect();
                if self.clipboard.as_ref().is_some_and(|clip| clip.source == doc.path) { self.clipboard = None; }
                doc.property_clip=Default::default();
            }
            if commands.iter().any(|c| matches!(c,Command::Struct(op) if matches!(op.op.as_str(),"motion"|"relation"|"unrelate"|"resize_layout"|"restore_layout"))){
                doc.root_size=component.doc.root.attr("size").unwrap_or_default().to_string();
                ids.extend(doc.elements.iter().enumerate().filter(|(i,e)|e.depth==1&&doc.selected(*i)&&!e.id.is_empty()).map(|(_,e)|e.id.clone()));
            }
            doc.motion_names = component
                .doc
                .root
                .elems()
                .filter(|e| e.name == "transition")
                .map(|e| e.attr("name").unwrap_or("未命名").to_owned())
                .collect();
            doc.update_structure(&component, &ids);
            if history.is_some() {
                doc.item_preview = None;
            }
        } else {
            let locks_changed = commands.iter().any(|c| matches!(c, Command::Set(op) if op.attrs.contains_key("locked") || op.remove.iter().any(|k| k == "locked")));
            // 同步新增和撤销移除的属性，不重新读取外部文件。
            for command in commands {
                let Command::Set(op) = command else {
                    unreachable!()
                };
                for element in &mut doc.elements {
                    if element.id == op.element {
                        for key in &op.remove {
                            element.attrs.remove(key);
                        }
                        element.attrs.extend(op.attrs.clone());
                        if op.attrs.contains_key("name") || op.remove.iter().any(|s| s == "name") {
                            element.name = element.attrs.get("name").cloned().unwrap_or_default();
                        }
                    }
                }
            }
            if locks_changed {
                doc.fixed.clear();
                let mut index = 0;
                for node in &doc.elements {
                    if node.depth == 1 {
                        if locked(node) {
                            doc.fixed.insert(index);
                        }
                        index += 1;
                    } else if node.depth == 2 && node.kind == "gearXY" && index > 0 {
                        doc.fixed.insert(index - 1);
                    }
                }
            }
        }
        doc.dirty = self.project.draft_text(&doc.path).is_some();
        doc.files = report.files;
        doc.edit_revision += 1;
        doc.revision += 1;
        let mut selection = match history {
            Some(false) => doc.undo.pop(),
            Some(true) => doc.redo.pop(),
            None => {
                doc.redo.clear();
                None
            }
        }
        .and_then(|step| step.selection);
        if let Some(order) = &mut selection {
            // A layout undo outside its original group changes geometry only.
            if doc.opened_group() == order.group.as_deref() {
                let mut ids = order.ids.as_slice();
                if order.keep_first {
                    let current = doc
                        .selection_order
                        .first()
                        .and_then(|&row| doc.elements.get(row))
                        .map(|e| e.id.as_str());
                    // Retain the reference only for the original selection. After a
                    // repick, replay the affected targets in history order.
                    let unchanged = current == Some(ids[0].as_str())
                        && doc.selection_order.len() == ids.len()
                        && doc
                            .selection_order
                            .iter()
                            .all(|&row| ids.contains(&doc.elements[row].id));
                    if !unchanged {
                        ids = &ids[1..];
                        if ids.len() > 1 && current == Some(ids[0].as_str()) {
                            ids = &ids[1..];
                        }
                    }
                }
                doc.select_ids(ids);
            }
            order.reverse();
        }
        let inverse = HistoryStep {
            commands: report.inverse,
            selection,
        };
        if history == Some(false) {
            doc.redo.push(inverse);
        } else {
            doc.undo.push(inverse);
        }
        Ok(())
    }
}
pub fn locked(node: &ElementInfo) -> bool {
    node.attrs
        .get("locked")
        .is_some_and(|s| matches!(s.as_str(), "true" | "1"))
}
pub fn editable(key: &str, value: &str) -> bool {
    matches!(
        key,
        "name"
            | "align"
            | "vAlign"
            | "leading"
            | "letterSpacing"
            | "bold"
            | "strokeSize"
            | "strokeColor"
            | "shadowColor"
            | "shadowOffset"
            | "singleLine"
            | "autoSize"
            | "italic"
            | "underline"
            | "skew"
            | "lineColor"
            | "fillColor"
            | "color"
            | "lineSize"
            | "flip"
            | "fillMethod"
            | "fillAmount"
            | "fillOrigin"
            | "fillClockwise"
            | "pageController"
            | "type"
            | "corner"
            | "cornerRadius"
            | "points"
            | "sides"
            | "startAngle"
            | "distances"
            | "fontSize"
            | "font"
            | "text"
            | "title"
            | "tooltips"
            | "prompt"
            | "xy"
            | "size"
            | "scale"
            | "pivot"
            | "alpha"
            | "rotation"
    ) && !value.chars().any(char::is_control)
}

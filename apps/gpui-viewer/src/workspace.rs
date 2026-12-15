use fgui_model::{Command, ElementInfo, Project, SetOp};
use std::collections::{BTreeMap, HashSet};
#[cfg(test)]
mod tests;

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
pub struct MoveStart {
    entry: usize,
    node: usize,
    revision: u64,
    origin: [f64; 2],
}
pub struct Document {
    fixed: HashSet<usize>,
    pub revision: u64,
    pub entry: usize,
    pub elements: Vec<ElementInfo>,
    pub node: usize,
    pub undo: Vec<Vec<Command>>,
    pub redo: Vec<Vec<Command>>,
    files: BTreeMap<String, String>,
}
pub struct Workspace {
    pub project: Project,
    pub entries: Vec<Entry>,
    pub rows: Vec<Row>,
    pub tabs: Vec<Document>,
    pub active: usize,
    closed: HashSet<String>,
    query: String,
}
impl Workspace {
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
        let mut ws = Self {
            project,
            entries,
            rows: vec![],
            tabs: vec![],
            active: 0,
            closed: HashSet::new(),
            query: String::new(),
        };
        ws.filter("");
        ws
    }
    pub fn filter(&mut self, query: &str) {
        self.query = query.trim().to_lowercase();
        self.rebuild();
    }
    pub fn toggle(&mut self, key: &str) {
        if !self.closed.remove(key) {
            self.closed.insert(key.to_string());
        }
        self.rebuild();
    }
    fn rebuild(&mut self) {
        self.rows.clear();
        let mut seen = HashSet::new();
        'item: for (i, e) in self.entries.iter().enumerate() {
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
        let fixed = comp
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .into_iter()
            .flat_map(|d| d.elems())
            .enumerate()
            .filter_map(|(i, e)| {
                (matches!(e.attr("locked"), Some("true" | "1"))
                    || e.elems().any(|child| child.name == "gearXY")
                    || e.attr("rotation").is_some_and(|v| v != "0")
                    || e.attr("scale").is_some_and(|v| v != "1,1"))
                .then_some(i)
            })
            .collect();
        self.tabs.push(Document {
            fixed,
            revision: 0,
            entry: index,
            elements: comp.display_elements(),
            files,
            node: 0,
            undo: vec![],
            redo: vec![],
        });
        self.active = self.tabs.len() - 1;
        Ok(())
    }
    pub fn close(&mut self) {
        if self.doc().is_some() {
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
    pub fn begin_move(&mut self, index: usize) -> Result<MoveStart, String> {
        let writable = self.writable();
        let doc = self.tabs.get_mut(self.active).ok_or("未打开组件")?;
        let (node, element) = doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .nth(index)
            .ok_or("找不到元素")?;
        doc.node = node;
        if !writable {
            return Err("当前分支只读".into());
        }
        if element.id.is_empty()
            || doc.fixed.contains(&index)
            || doc.elements.iter().filter(|e| e.id == element.id).count() != 1
        {
            return Err("该元素仅支持点选".into());
        }
        let coord = |v: &str| {
            v.trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.abs() <= 65536.)
                .ok_or("无效坐标")
        };
        let (x, y) = element
            .attrs
            .get("xy")
            .and_then(|s| s.split_once(','))
            .ok_or("元素未声明 xy，仅支持点选")?;
        Ok(MoveStart {
            entry: doc.entry,
            node,
            revision: doc.revision,
            origin: [coord(x)?, coord(y)?],
        })
    }
    pub fn finish_move(&mut self, start: &MoveStart, delta: [i32; 2]) -> Result<bool, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        if (doc.entry, doc.node, doc.revision) != (start.entry, start.node, start.revision) {
            return Err("文档或选区已改变，移动已取消".into());
        }
        if delta == [0, 0] {
            return Ok(false);
        }
        let [x, y] = start.origin;
        let [x, y] = [x + f64::from(delta[0]), y + f64::from(delta[1])];
        if x.abs() > 65536. || y.abs() > 65536. {
            return Err("移动超出画布坐标范围".into());
        }
        self.save("xy", &format!("{x},{y}"))?;
        Ok(true)
    }
    pub fn save(&mut self, key: &str, value: &str) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let entry = &self.entries[doc.entry];
        let node = doc.elements.get(doc.node).ok_or("请选择元素")?;
        let old = node.attrs.get(key).ok_or("属性不存在")?;
        if node.id.is_empty() || !editable(key, old) {
            return Err("该属性只读".into());
        }
        if old == value {
            return Err("属性值未变化".into());
        }
        if value.chars().any(char::is_control) {
            return Err("仅支持单行文本".into());
        }
        if matches!(key, "xy" | "size" | "scale" | "pivot") {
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
        self.apply(vec![cmd], None)
    }
    pub fn history(&mut self, redo: bool) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let stack = if redo { &doc.redo } else { &doc.undo };
        self.apply(
            stack.last().ok_or("没有可用的历史记录")?.clone(),
            Some(redo),
        )
    }
    fn apply(&mut self, commands: Vec<Command>, history: Option<bool>) -> Result<(), String> {
        if !self.writable() {
            return Err("当前分支没有该组件副本，主干只读".into());
        }
        let doc = &mut self.tabs[self.active];
        let report = self
            .project
            .apply_commands_checked(&commands, false, Some(&doc.files))
            .map_err(|e| e.to_string())?;
        if report.rolled_back || !report.written {
            return Err("未写入：校验失败或操作已回滚".into());
        }
        // 仅处理单元素的 Set；从命令同步内存，避免二次读盘把外部修改纳入撤销基线。
        for command in commands {
            let Command::Set(op) = command else {
                unreachable!()
            };
            for element in &mut doc.elements {
                if element.id == op.element {
                    element.attrs.extend(op.attrs.clone());
                }
            }
        }
        doc.files = report.files;
        doc.revision += 1;
        match history {
            Some(false) => {
                doc.undo.pop();
                doc.redo.push(report.inverse);
            }
            Some(true) => {
                doc.redo.pop();
                doc.undo.push(report.inverse);
            }
            None => {
                doc.redo.clear();
                doc.undo.push(report.inverse);
            }
        }
        Ok(())
    }
}
pub fn editable(key: &str, value: &str) -> bool {
    matches!(
        key,
        "text"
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

use super::*;

pub struct RenameBatch {
    entry: usize,
    revision: u64,
    selection: Vec<usize>,
    group: Option<String>,
    targets: Vec<RenameTarget>,
    reserved: HashSet<String>,
}
struct RenameTarget {
    id: String,
    name: String,
    position: Option<[i32; 2]>,
}
pub struct RenameLine<'a> {
    pub id: &'a str,
    pub old: &'a str,
    pub new: String,
    pub conflict: bool,
}
impl RenameBatch {
    pub fn current(&self, ws: &Workspace) -> bool {
        ws.writable()
            && ws.doc().is_some_and(|d| {
                d.entry == self.entry
                    && d.revision == self.revision
                    && d.pending.is_empty()
                    && d.selection() == self.selection
                    && d.opened_group() == self.group.as_deref()
            })
    }
    pub fn spatial_available(&self) -> bool {
        self.targets.iter().all(|t| t.position.is_some())
    }
    pub fn preview(
        &self,
        [prefix, suffix, start, width]: [&str; 4],
        spatial: bool,
    ) -> Result<Vec<RenameLine<'_>>, String> {
        let first = start
            .trim()
            .parse::<u32>()
            .map_err(|_| "起始编号须为非负整数")?;
        let width = width
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|v| (1..=10).contains(v))
            .ok_or("编号位数须为 1–10")?;
        if prefix.len() + suffix.len() > 1024
            || prefix.trim_start() != prefix
            || suffix.trim_end() != suffix
            || prefix.chars().chain(suffix.chars()).any(char::is_control)
        {
            return Err("请检查前后缀长度、首尾空白和控制字符".into());
        }
        let mut order: Vec<_> = self.targets.iter().collect();
        if spatial {
            if !self.spatial_available() {
                return Err("选区含不可见对象，请按图层顺序编号".into());
            }
            // Stable sort preserves layer order when the top-left corners coincide.
            order.sort_by_key(|t| t.position);
        }
        order
            .into_iter()
            .enumerate()
            .map(|(i, target)| {
                let n = first.checked_add(i as u32).ok_or("编号超出范围")?;
                let new = format!("{prefix}{n:0width$}{suffix}");
                if !editable("name", &new) {
                    return Err("生成的名称无效".into());
                }
                Ok(RenameLine {
                    id: &target.id,
                    old: &target.name,
                    conflict: self.reserved.contains(&new),
                    new,
                })
            })
            .collect()
    }
}
impl Workspace {
    pub fn begin_rename_batch(&self, hits: &fgui_render::HitMap) -> Result<RenameBatch, String> {
        self.rename_targets(Some(hits))
    }
    pub fn can_rename_serial(&self) -> bool {
        self.rename_targets(None).is_ok()
    }
    pub fn rename_serial(&mut self, pattern: &str) -> Result<usize, String> {
        let (prefix, suffix) = pattern
            .split_once('#')
            .filter(|(_, suffix)| !suffix.contains('#'))
            .ok_or("多选名称请使用一个 #，例如 a# → a0、a1、a2")?;
        let mut batch = self.rename_targets(None)?;
        let doc = self.doc().ok_or("请先打开组件")?;
        let ranks: std::collections::HashMap<_, _> = doc
            .selection_order
            .iter()
            .enumerate()
            .filter_map(|(i, &row)| Some((doc.elements.get(row)?.id.as_str(), i)))
            .collect();
        batch
            .targets
            .sort_by_key(|t| ranks.get(t.id.as_str()).copied().unwrap_or(usize::MAX));
        self.finish_rename_batch(&batch, [prefix, suffix, "0", "1"], false)
    }
    fn rename_targets(&self, hits: Option<&fgui_render::HitMap>) -> Result<RenameBatch, String> {
        let doc = self.doc().ok_or("请先打开组件")?;
        let selection = doc.selection();
        if !self.writable() || !doc.pending.is_empty() || selection.len() < 2 {
            return Err("请先处理暂存属性，并选择至少两个可编辑对象".into());
        }
        let mut ids = HashSet::new();
        let mut ambiguous = HashSet::new();
        for el in &doc.elements {
            if !ids.insert(&el.id) {
                ambiguous.insert(&el.id);
            }
        }
        let mut targets = Vec::new();
        let mut reserved = HashSet::new();
        for (index, (row, el)) in doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .enumerate()
        {
            if !doc.selected(row) {
                reserved.insert(el.name.clone());
                continue;
            }
            if locked(el)
                || el.id.is_empty()
                || ambiguous.contains(&el.id)
                || el.attrs.get("group").map(String::as_str) != doc.opened_group()
            {
                return Err("选区含锁定、标识不唯一或不在当前组内的对象".into());
            }
            let mut position = None;
            let mut include = |i| {
                if let Some([x, y, _, _]) = hits.and_then(|map| map.rect(i)) {
                    let [top, left] = position.unwrap_or([y, x]);
                    position = Some([top.min(y), left.min(x)]);
                }
            };
            if el.kind == "group" {
                for member in doc.visual_indices(&[index]) {
                    include(member);
                }
            } else {
                include(index);
            }
            targets.push(RenameTarget {
                id: el.id.clone(),
                name: el.name.clone(),
                position,
            });
        }
        if targets.len() != selection.len() {
            return Err("选区包含非直接子对象".into());
        }
        Ok(RenameBatch {
            entry: doc.entry,
            revision: doc.revision,
            selection,
            group: doc.opened_group().map(str::to_owned),
            targets,
            reserved,
        })
    }
    pub fn finish_rename_batch(
        &mut self,
        batch: &RenameBatch,
        fields: [&str; 4],
        spatial: bool,
    ) -> Result<usize, String> {
        if !batch.current(self) {
            return Err("文档或选区已变化，请重新打开批量重命名".into());
        }
        let lines = batch.preview(fields, spatial)?;
        let entry = &self.entries[batch.entry];
        let mut commands = Vec::new();
        for line in lines {
            if line.conflict {
                return Err(format!("名称已被占用：{}", line.new));
            }
            if line.old != line.new {
                commands.push(Command::Set(SetOp {
                    package: self.project.packages[entry.package].info.dir.clone(),
                    component: entry.id.clone(),
                    element: line.id.to_owned(),
                    attrs: BTreeMap::from([("name".into(), line.new)]),
                    remove: vec![],
                }));
            }
        }
        let count = commands.len();
        if count > 0 {
            self.apply(commands, None)?;
        }
        Ok(count)
    }
}

use super::*;
use fgui_model::StructOp;

#[derive(Clone, Copy)]
pub enum Insert {
    Text,
    RichText,
    InputText,
    List,
    Loader,
    Loader3D,
    Graph,
    Resource(usize),
}

impl Document {
    // Fast menu preflight; remove_selected checks the full XML again at execution.
    pub fn can_remove_selection(&self) -> bool {
        let selected: HashSet<_> = self
            .elements
            .iter()
            .enumerate()
            .filter_map(|(row, e)| (e.depth == 1 && self.selected(row)).then_some(e.id.as_str()))
            .collect();
        !selected.is_empty()
            && !self.elements.iter().any(|e| {
                REFERENCE_ATTRIBUTES.iter().any(|key| {
                    e.attrs
                        .get(*key)
                        .is_some_and(|s| s.split(',').any(|id| selected.contains(id)))
                })
            })
    }
}
pub(super) const REFERENCE_ATTRIBUTES: [&str; 5] =
    ["target", "group", "mask", "hitTest", "targetId"];
impl Workspace {
    pub(super) fn structural_op(&self, op: &str) -> Result<StructOp, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        if !self.writable() {
            return Err("该分支只读".into());
        }
        let entry = &self.entries[doc.entry];
        Ok(StructOp {
            op: op.into(),
            package: self.project.packages[entry.package].info.dir.clone(),
            component: entry.id.clone(),
            ..Default::default()
        })
    }
    // 跟随实际包和组件路径，分支别名也不能绕过自引用检查。
    pub(super) fn check_nested(&self, source: &Entry) -> Result<(), String> {
        let current = &self.entries[self.doc().ok_or("未打开组件")?.entry];
        let dest = self
            .project
            .component_path(&self.project.packages[current.package], &current.id)
            .map_err(|e| e.to_string())?
            .1;
        let mut pending = vec![(&self.project.packages[source.package], source.id.clone())];
        let mut seen = HashSet::new();
        while let Some((pkg, id)) = pending.pop() {
            let comp = self
                .project
                .load_component(pkg, &id)
                .map_err(|e| e.to_string())?;
            if comp.path == dest {
                return Err("不能形成组件循环引用".into());
            }
            if !seen.insert(comp.path.clone()) {
                continue;
            }
            for el in comp.display_elements() {
                if el.kind == "component" {
                    let Some(src) = el.attrs.get("src") else {
                        continue;
                    };
                    let child = match el.attrs.get("pkg") {
                        Some(pid) => self.project.package_by_id(pid).ok_or("找不到引用包")?,
                        None => pkg,
                    };
                    pending.push((child, src.clone()));
                }
                for name in ["url", "defaultItem", "icon"] {
                    if let Some((pid, key)) = el
                        .attrs
                        .get(name)
                        .and_then(|u| u.strip_prefix("ui://"))
                        .and_then(|u| u.split_at_checked(8))
                    {
                        if let Some(child) = self.project.package_by_id(pid) {
                            if child
                                .resource_by_id(key)
                                .is_some_and(|r| r.kind == "component")
                            {
                                pending.push((child, key.to_owned()));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub fn insert(&mut self, item: Insert, [x, y]: [i32; 2]) -> Result<(), String> {
        self.insert_at(item, [x, y], None)
    }
    pub(super) fn insert_at(
        &mut self,
        item: Insert,
        [x, y]: [i32; 2],
        index: Option<usize>,
    ) -> Result<(), String> {
        let mut op = self.structural_op("add")?;
        op.index = index;
        let mut attrs = BTreeMap::from([("xy".to_owned(), format!("{x},{y}"))]);
        let (kind, size) = match item {
            Insert::Text | Insert::RichText | Insert::InputText => {
                attrs.insert("text".into(), "文本".into());
                attrs.insert("fontSize".into(), "14".into());
                attrs.insert("color".into(), "#ffffff".into());
                attrs.insert("autoSize".into(), "none".into());
                let tag = match item {
                    Insert::RichText => "richtext",
                    Insert::InputText => {
                        attrs.insert("input".into(), "true".into());
                        "text"
                    }
                    _ => "text",
                };
                (tag, "80,22".to_owned())
            }
            Insert::List => ("list", "64,40".to_owned()),
            Insert::Loader => ("loader", "64,40".to_owned()),
            Insert::Loader3D => ("loader3D", "64,40".to_owned()),
            Insert::Graph => {
                attrs.insert("type".into(), "rect".into());
                attrs.insert("lineSize".into(), "0".into());
                attrs.insert("fillColor".into(), "#ff368ace".into());
                ("graph", "64,40".to_owned())
            }
            Insert::Resource(index) => {
                let entry = self.entries.get(index).ok_or("资源不存在")?;
                let pkg = &self.project.packages[entry.package];
                let res = &pkg.info.resources[entry.resource];
                attrs.insert("src".into(), res.id.clone());
                attrs.insert(
                    "fileName".into(),
                    format!("{}{}", res.path.trim_start_matches('/'), res.name),
                );
                if pkg.info.dir != op.package {
                    attrs.insert("pkg".into(), pkg.info.id.clone());
                }
                match res.kind.as_str() {
                    "image" => {
                        let path = pkg.resource_file(res);
                        if !path.is_file() {
                            return Err("找不到图片文件".into());
                        }
                        let (w, h) = match (res.width, res.height) {
                            (Some(w), Some(h)) if w > 0 && h > 0 => (w as u32, h as u32),
                            _ => image::image_dimensions(path).map_err(|e| e.to_string())?,
                        };
                        ("image", format!("{w},{h}"))
                    }
                    "component" => {
                        self.check_nested(entry)?;
                        let child = self
                            .project
                            .load_component(pkg, &entry.id)
                            .map_err(|e| e.to_string())?;
                        let size = child.doc.root.attr("size").ok_or("组件缺少尺寸")?;
                        ("component", size.to_owned())
                    }
                    _ => return Err("只能拖入图片和组件".into()),
                }
            }
        };
        if !pair(&size).is_some_and(|a| a.iter().all(|v| *v > 0.)) {
            return Err("资源尺寸无效".into());
        }
        attrs.insert("size".into(), size);
        op.kind = Some(kind.into());
        op.attrs = Some(attrs);
        self.apply(vec![Command::Struct(op)], None)
    }
    pub fn button_override(&self, key: &str) -> Option<String> {
        let doc = self.doc()?;
        let node = doc.elements.get(doc.node)?;
        if !matches!(key, "title" | "icon")
            || node.kind != "component"
            || node.depth != 1
            || !self.can_edit_structure()
            || doc.selection().len() != 1
            || locked(node)
            || node.id.is_empty()
        {
            return None;
        }
        let id = node.attrs.get("src")?;
        let owner = &self.project.packages[self.entries[doc.entry].package];
        let pkg = node
            .attrs
            .get("pkg")
            .filter(|s| !s.is_empty())
            .unwrap_or(&owner.info.id);
        let mut sources = self.entries.iter().filter(|e| {
            e.component && e.id == *id && self.project.packages[e.package].info.id == *pkg
        });
        let source = sources.next()?;
        if sources.next().is_some() {
            return None;
        }
        let source = self
            .project
            .load_component(&self.project.packages[source.package], id)
            .ok()?;
        if source
            .doc
            .root
            .attr("extention")
            .or_else(|| source.doc.root.attr("extension"))
            != Some("Button")
        {
            return None;
        }
        let gear = if key == "title" {
            "gearText"
        } else {
            "gearIcon"
        };
        let mut found = None;
        for e in doc.elements[doc.node + 1..]
            .iter()
            .take_while(|e| e.depth > 1)
            .filter(|e| e.depth == 2)
        {
            if e.kind == gear {
                return None;
            }
            if e.kind == "Button" {
                if found.is_some() {
                    return None;
                }
                found = Some(e);
            }
        }
        Some(
            found
                .and_then(|e| e.attrs.get(key))
                .cloned()
                .unwrap_or_default(),
        )
    }
    pub fn change_button_override(&mut self, key: &str, value: &str) -> Result<(), String> {
        let old = self
            .button_override(key)
            .ok_or("请单选可编辑按钮实例，受控属性请修改控制器页值")?;
        if old == value {
            return Ok(());
        }
        if key == "icon"
            && !value.is_empty()
            && self
                .entries
                .iter()
                .filter(|e| {
                    self.resource_url(e) == value
                        && self.project.packages[e.package].info.resources[e.resource].kind
                            == "image"
                })
                .count()
                != 1
        {
            return Err("请选择唯一的工程图片".into());
        }
        let mut op = self.structural_op("button_override")?;
        let doc = self.doc().unwrap();
        op.element = doc.elements[doc.node].id.clone();
        op.kind = Some(key.into());
        op.name = Some(value.into());
        self.apply(vec![Command::Struct(op)], None)
    }
    fn replace_target(&self) -> Option<&ElementInfo> {
        let doc = self.doc()?;
        if doc.selection().len() != 1 || !self.can_edit_structure() {
            return None;
        }
        let node = doc.elements.get(doc.node)?;
        if node.depth != 1
            || node.kind != "component"
            || !node.attrs.contains_key("src")
            || node.attrs.get("controller").is_some_and(|v| !matches!(v.split_once(','),Some((name,page)) if !name.is_empty() && page.parse::<usize>().is_ok()))
            || node.attrs.contains_key("group")
            || doc.elements[doc.node + 1..]
                .iter()
                .take_while(|child| child.depth > 1)
                .any(|child| {
                    // The reference is the only part we rewrite. Keep instance-local
                    // relations and button labels intact; leave unverified bindings alone.
                    child.depth != 2
                        || match child.kind.as_str() {
                            "relation" => false,
                            "Button" => child.attrs.keys().any(|k| !matches!(k.as_str(), "title" | "icon")),
                            _ => true,
                        }
                })
        {
            return None;
        }
        Some(node)
    }
    pub fn can_replace_instance(&self) -> bool {
        self.replace_target().is_some()
    }
    pub fn replace_instance(&mut self, index: usize) -> Result<(), String> {
        let node = self
            .replace_target()
            .ok_or("请选择可独立编辑的组件实例，暂不支持多重控制器绑定或复杂覆盖")?;
        let doc = self.doc().unwrap();
        let owner = &self.entries[doc.entry];
        let entry = self
            .entries
            .get(index)
            .filter(|e| e.component)
            .ok_or("请选择组件资源")?;
        let pkg = &self.project.packages[entry.package];
        let current = &self.project.packages[owner.package];
        let old_pkg = node
            .attrs
            .get("pkg")
            .filter(|id| !id.is_empty())
            .unwrap_or(&current.info.id);
        if old_pkg == &pkg.info.id && node.attrs["src"] == entry.id {
            return Ok(());
        }

        self.check_nested(entry)?;
        let button = doc.elements[doc.node + 1..]
            .iter()
            .take_while(|e| e.depth > 1)
            .any(|e| e.kind == "Button");
        let binding = node.attrs.get("controller");
        if button || binding.is_some() {
            let target = self
                .project
                .load_component(pkg, &entry.id)
                .map_err(|e| e.to_string())?;
            if let Some(spec) = binding {
                let (name, page) = spec.split_once(',').ok_or("无法识别控制器绑定")?;
                let index = page.parse::<usize>().map_err(|_| "无效控制器页索引")?;
                let compatible = target.controllers().iter().any(|c| {
                    c.get("name").is_some_and(|v| v == name)
                        && c.get("pages")
                            .is_some_and(|pages| index < pages.split(',').count() / 2)
                });
                if !compatible {
                    return Err(format!(
                        "目标组件缺少控制器 {name} 或页面 {page}，已取消替换"
                    ));
                }
            }
            if button && target.doc.root.attr("extention") != Some("Button") {
                return Err("目标不是按钮，替换会丢失按钮属性，已取消替换".into());
            }
        }
        let r = &pkg.info.resources[entry.resource];
        let mut attrs = BTreeMap::from([
            ("src".into(), entry.id.clone()),
            (
                "fileName".into(),
                format!("{}{}", r.path.trim_start_matches('/'), r.name),
            ),
        ]);
        let mut remove = vec![];
        if entry.package != owner.package {
            attrs.insert("pkg".into(), pkg.info.id.clone());
        } else if node.attrs.contains_key("pkg") {
            remove.push("pkg".into());
        }
        let op = Command::Set(SetOp {
            package: current.info.dir.clone(),
            component: owner.id.clone(),
            element: node.id.clone(),
            attrs,
            remove,
        });
        self.apply(vec![op], None)
    }
    pub(super) fn structure_selection(&self) -> Result<Vec<(usize, String)>, String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let mut selected = vec![];
        for i in doc.selection() {
            let row = doc.row(i).ok_or("找不到元素")?;
            let el = &doc.elements[row];
            if el.attrs.contains_key("group") && !doc.opened_member(el) {
                return Err("请先解组再操作成员".into());
            }
            if el.id.is_empty()
                || doc.fixed.contains(&i)
                || doc
                    .elements
                    .iter()
                    .filter(|e| e.depth == 1 && (e.id == el.id || e.name == el.id))
                    .count()
                    != 1
            {
                return Err("选区含锁定、受控或标识不明确的元素".into());
            }
            selected.push((i, el.id.clone()));
        }
        if selected.is_empty() {
            return Err("请先选择元素".into());
        }
        Ok(selected)
    }
    pub fn layer(&mut self, forward: bool) -> Result<(), String> {
        self.move_layer(forward, false)
    }
    // Step past one unselected neighbour per run, or stably partition at an edge.
    // Keep group-external slots untouched, just as for drag reordering.
    fn layer_plan(
        &self,
        forward: bool,
        to_edge: bool,
    ) -> Result<(Vec<usize>, Vec<String>), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let selected = self.structure_selection()?;
        let mut rows = std::collections::HashSet::new();
        for &(index, _) in &selected {
            let row = doc.row(index).ok_or("找不到图层")?;
            self.reorder_layer_check(row)?;
            rows.insert(row);
        }
        let mut order: Vec<usize> = doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, n)| {
                n.depth == 1
                    && doc
                        .opened_group()
                        .is_none_or(|id| n.attrs.get("group").map(String::as_str) == Some(id))
            })
            .map(|(i, _)| i)
            .collect();
        if rows.is_empty() || order.iter().filter(|i| rows.contains(*i)).count() != rows.len() {
            return Err("请先选择当前层级的对象".into());
        }
        let ids = doc
            .selection_order
            .iter()
            .filter(|row| rows.contains(*row))
            .map(|&row| doc.elements[row].id.clone())
            .collect::<Vec<_>>();
        if ids.len() != rows.len() {
            return Err("选区已变化，请重新选择".into());
        }
        if forward {
            order.reverse();
        }
        // A one-step move must shift the whole selection. Sending to an edge
        // can still close gaps even if the outermost layer is selected.
        if !to_edge && order.first().is_some_and(|row| rows.contains(row)) {
            return Err("已到图层边界".into());
        }
        if !order
            .windows(2)
            .any(|pair| !rows.contains(&pair[0]) && rows.contains(&pair[1]))
        {
            return Err("已到图层边界".into());
        }
        if to_edge {
            order.sort_by_key(|row| !rows.contains(row));
        } else {
            for i in 1..order.len() {
                if rows.contains(&order[i]) && !rows.contains(&order[i - 1]) {
                    order.swap(i - 1, i);
                }
            }
        }
        if forward {
            order.reverse();
        }
        Ok((order, ids))
    }
    pub fn can_move_layers(&self, forward: bool) -> bool {
        // The context menu keeps both commands enabled for a split selection.
        self.layer_plan(forward, true).is_ok()
    }
    pub fn move_layer(&mut self, forward: bool, to_edge: bool) -> Result<(), String> {
        let (order, ids) = self.layer_plan(forward, to_edge)?;
        self.apply_layer_order(order, ids)
    }
    fn reorder_layer_check(&self, row: usize) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        if !self.writable() || !doc.pending.is_empty() {
            return Err("当前文档不可调整图层".into());
        }
        let node = doc.elements.get(row).ok_or("找不到图层")?;
        if node.depth != 1 {
            return Err("只能调整根级图层".into());
        }
        if doc.opened_group().is_some() {
            if !doc.opened_member(node) {
                return Err("只能调整当前组内的成员".into());
            }
        } else if node.kind == "group" || node.attrs.contains_key("group") {
            return Err("请先解组再调整组成员".into());
        }
        if node.id.is_empty() || crate::workspace::locked(node) {
            return Err("图层已锁定或无效".into());
        }
        if doc
            .elements
            .iter()
            .filter(|e| e.depth == 1 && (e.id == node.id || e.name == node.id))
            .count()
            != 1
        {
            return Err("图层标识不明确".into());
        }
        let display = doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .position(|(r, _)| r == row)
            .ok_or("找不到图层")?;
        if doc.fixed.contains(&display) {
            return Err("图层已锁定或受控".into());
        }
        Ok(())
    }
    pub fn layer_movable(&self, row: usize) -> bool {
        self.reorder_layer_check(row).is_ok()
    }
    /// 拖动显示列表行到目标行（两参数均为根级元素的 XML 行号）。
    #[cfg(test)]
    pub fn reorder_layer(&mut self, source: usize, target: usize) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let depth1: Vec<usize> = doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .map(|(row, _)| row)
            .collect();
        let from = depth1
            .iter()
            .position(|&row| row == source)
            .ok_or("找不到图层")?;
        let to = depth1
            .iter()
            .position(|&row| row == target)
            .ok_or("找不到目标图层")?;
        if from == to {
            return Ok(());
        }
        self.reorder_layer_check(source)?;
        let element = doc.elements[source].id.clone();
        let mut op = self.structural_op("move")?;
        op.element = element;
        op.index = Some(to);
        self.apply(vec![Command::Struct(op)], None)
    }
    /// 把多行图层作为一个整块拖到目标行之前/之后（行号均为根级元素的 XML 行号）。
    /// 在组内编辑时只重排当前组的成员槽位，不改变组外元素的顺序。
    pub fn reorder_layers(
        &mut self,
        sources: &[usize],
        target: usize,
        after: bool,
    ) -> Result<(), String> {
        if sources.is_empty() {
            return Err("请先选择图层".into());
        }
        let doc = self.doc().ok_or("未打开组件")?;
        let order: Vec<usize> = doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 1)
            .map(|(row, _)| row)
            .collect();
        let opened = doc.opened_group().map(str::to_owned);
        let in_scope = |row: usize| {
            opened.as_deref().is_none_or(|group| {
                doc.elements[row].attrs.get("group").map(String::as_str) == Some(group)
            })
        };
        let context_rows: Vec<usize> = order.iter().copied().filter(|&row| in_scope(row)).collect();
        let target = if context_rows.contains(&target) {
            target
        } else {
            return Err("找不到目标图层".into());
        };
        let mut source_set = std::collections::BTreeSet::new();
        for &row in sources {
            self.reorder_layer_check(row)?;
            source_set.insert(row);
        }
        let ordered: Vec<usize> = context_rows
            .iter()
            .copied()
            .filter(|row| source_set.contains(row))
            .collect();
        let source_ids: Vec<String> = ordered
            .iter()
            .map(|&row| doc.elements[row].id.clone())
            .collect();
        if source_set.contains(&target) {
            return Ok(());
        }
        let mut remaining: Vec<usize> = context_rows
            .iter()
            .copied()
            .filter(|row| !source_set.contains(row))
            .collect();
        let pos = remaining
            .iter()
            .position(|&row| row == target)
            .ok_or("找不到目标图层")?;
        let slot = pos + usize::from(after);
        for (offset, &row) in ordered.iter().enumerate() {
            remaining.insert(slot + offset, row);
        }
        self.apply_layer_order(remaining, source_ids)
    }
    fn apply_layer_order(
        &mut self,
        remaining: Vec<usize>,
        source_ids: Vec<String>,
    ) -> Result<(), String> {
        let doc = self.doc().ok_or("未打开组件")?;
        let order: Vec<usize> = doc
            .elements
            .iter()
            .enumerate()
            .filter_map(|(i, n)| (n.depth == 1).then_some(i))
            .collect();
        let opened = doc.opened_group().map(str::to_owned);
        let in_scope = |row: usize| {
            opened.as_deref().is_none_or(|group| {
                doc.elements[row].attrs.get("group").map(String::as_str) == Some(group)
            })
        };
        let desired = if opened.is_none() {
            remaining
        } else {
            // 只替换当前组成员原来占据的槽位，组外元素保持原索引。
            let slots: Vec<usize> = order
                .iter()
                .enumerate()
                .filter(|(_, &row)| in_scope(row))
                .map(|(index, _)| index)
                .collect();
            let mut next = order.clone();
            for (slot, &row) in slots.into_iter().zip(remaining.iter()) {
                next[slot] = row;
            }
            next
        };
        if desired == order {
            if let Some(doc) = self.tabs.get_mut(self.active) {
                doc.select_ids(&source_ids);
            }
            return Ok(());
        }
        let mut current = order;
        let base = self.structural_op("move")?;
        let mut commands = Vec::new();
        for (index, want) in desired.iter().enumerate() {
            if current[index] == *want {
                continue;
            }
            let pos = current
                .iter()
                .position(|row| row == want)
                .expect("desired is a permutation");
            current.remove(pos);
            current.insert(index, *want);
            commands.push(Command::Struct(StructOp {
                element: doc.elements[*want].id.clone(),
                index: Some(index),
                ..base.clone()
            }));
        }
        self.apply(commands, None)?;
        if let Some(doc) = self.tabs.get_mut(self.active) {
            doc.select_ids(&source_ids);
        }
        Ok(())
    }
    pub(super) fn check_selection_references(
        &self,
        selection: &[(usize, String)],
    ) -> Result<(), String> {
        let base = self.structural_op("remove")?;
        let pkg = self
            .project
            .package(&base.package)
            .map_err(|e| e.to_string())?;
        let comp = self
            .project
            .load_component(pkg, &base.component)
            .map_err(|e| e.to_string())?;
        let ids: HashSet<_> = selection.iter().map(|(_, id)| id.as_str()).collect();
        fn referenced(el: &fgui_xml::Element, ids: &HashSet<&str>) -> bool {
            REFERENCE_ATTRIBUTES.iter().any(|k| {
                el.attr(k)
                    .is_some_and(|s| s.split(',').any(|v| ids.contains(v)))
            }) || el.elems().any(|child| referenced(child, ids))
        }
        if referenced(&comp.doc.root, &ids) {
            return Err("选中元素仍被引用，请先解除关联".into());
        }
        Ok(())
    }
    pub fn remove_selected(&mut self) -> Result<(), String> {
        let base = self.structural_op("remove")?;
        let selection = self.structure_selection()?;
        self.check_selection_references(&selection)?;
        let commands = selection
            .into_iter()
            .rev()
            .map(|(_, element)| {
                Command::Struct(StructOp {
                    element,
                    ..base.clone()
                })
            })
            .collect();
        self.apply(commands, None)
    }
}

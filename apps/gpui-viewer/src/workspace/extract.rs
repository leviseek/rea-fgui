use super::*;
use fgui_model::StructOp;

struct Extraction {
    items: Vec<(usize, String)>,
    origin: [i32; 2],
    size: [i32; 2],
}
fn integer_pair(raw: &str) -> Option<[i32; 2]> {
    let (x, y) = raw.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}
// Only a direct relation between two moved siblings survives reparenting.
// Validate the direction as well as the target: an unselected owner must not
// retain a reference to a child that is about to leave its display list.
fn check_extraction_links(nodes: &[ElementInfo], items: &[(usize, String)]) -> Result<(), String> {
    use super::structure::REFERENCE_ATTRIBUTES;
    let selected: HashSet<&str> = items.iter().map(|(_, id)| id.as_str()).collect();
    let mut owner = None;
    for node in nodes {
        if node.depth <= 1 {
            owner = (node.depth == 1 && selected.contains(node.id.as_str()))
                .then_some(node.id.as_str());
        }
        let relation = node.kind == "relation" && owner.is_some();
        if relation {
            let target = node.attrs.get("target").map(String::as_str).unwrap_or("");
            if node.depth != 2 || !selected.contains(target) || Some(target) == owner {
                return Err("选中对象关联到选区外或父组件，请先调整关联".into());
            }
        }
        for key in REFERENCE_ATTRIBUTES {
            // A moved sibling keeps its group attribute only when the whole
            // group is included. No exception for references from outside.
            if key == "group"
                && node.depth == 1
                && owner.is_some()
                && node
                    .attrs
                    .get(key)
                    .is_some_and(|g| selected.contains(g.as_str()))
            {
                continue;
            }
            if relation && key == "target" {
                continue;
            }
            if node
                .attrs
                .get(key)
                .is_some_and(|s| s.split(',').any(|v| selected.contains(v.trim())))
            {
                return Err("选区外仍有对象引用所选元素，请一并选择关联对象".into());
            }
        }
    }
    Ok(())
}
impl Workspace {
    // Resolve the source only for omitted dimensions. Never infer a size from
    // a transformed hit rectangle or serialize an override onto the instance.
    fn extraction_size(&self, doc: &Document, item: &ElementInfo) -> Option<[i32; 2]> {
        if let Some(size) = item.attrs.get("size") {
            return integer_pair(size);
        }
        if item.kind != "component" {
            return None;
        }
        let pkg = match item.attrs.get("pkg").filter(|id| !id.is_empty()) {
            Some(id) => self.project.package_by_id(id)?,
            None => &self.project.packages[self.entries[doc.entry].package],
        };
        let source = pkg.resource_by_id(item.attrs.get("src")?)?;
        if source.kind != "component" {
            return None;
        }
        let comp = self.project.load_component(pkg, &source.id).ok()?;
        integer_pair(comp.doc.root.attr("size")?)
    }

    fn extraction(&self) -> Result<Extraction, String> {
        self.require_main()?;
        let doc = self.doc().ok_or("未打开组件")?;
        if !self.buffered || !self.can_edit_structure() {
            return Err("请先处理锁定、引用或暂存属性".into());
        }
        let mut items = self.structure_selection()?;
        if items
            .iter()
            .any(|(i, _)| doc.row(*i).is_some_and(|r| doc.elements[r].kind == "group"))
        {
            // Resolve the complete subtree first: members can precede their groups.
            let indices = doc.move_indices()?;
            let mut groups = HashSet::new();
            let mut populated = HashSet::new();
            let mut expanded = Vec::with_capacity(indices.len());
            for i in indices {
                let row = doc.row(i).ok_or("找不到组成员")?;
                let node = &doc.elements[row];
                if node.kind == "group" {
                    let layout = node
                        .attrs
                        .get("layout")
                        .map(String::as_str)
                        .unwrap_or("none");
                    if !matches!(layout, "none" | "0")
                        && !(matches!(layout, "hz" | "vt")
                            && matches!(
                                node.attrs.get("advanced").map(String::as_str),
                                Some("true" | "1")
                            ))
                    {
                        return Err("不支持的组布局".into());
                    }
                    groups.insert(node.id.as_str());
                }
                if let Some(parent) = node.attrs.get("group") {
                    if locked(node)
                        || doc.fixed.contains(&i)
                        || node.id.is_empty()
                        || doc
                            .elements
                            .iter()
                            .filter(|e| e.depth == 1 && (e.id == node.id || e.name == node.id))
                            .count()
                            != 1
                    {
                        return Err("组成员锁定、受控或标识不明确，无法转换".into());
                    }
                    populated.insert(parent.as_str());
                }
                expanded.push((i, node.id.clone()));
            }
            if groups != populated {
                return Err("组为空或组层级不完整".into());
            }
            items = expanded;
        }
        items.sort_by_key(|v| v.0);
        check_extraction_links(&doc.elements, &items)?;
        let mut min = [i32::MAX; 2];
        let mut max = [i32::MIN; 2];
        for (i, _) in &items {
            let row = doc.row(*i).ok_or("选区已变化")?;
            let item = &doc.elements[row];
            // FairyEditor uses the untransformed design box and preserves
            // rotation and scale on the child. Pivots need separate handling.
            if item
                .attrs
                .get("rotation")
                .is_some_and(|v| !v.parse::<f64>().is_ok_and(f64::is_finite))
                || item.attrs.get("scale").is_some_and(|v| {
                    !pair(v).is_some_and(|s| s.iter().all(|v| v.is_finite() && *v > 0.))
                })
                || ["skew", "pivot", "anchor"]
                    .iter()
                    .any(|k| item.attrs.contains_key(*k))
                || doc.elements[row + 1..]
                    .iter()
                    .take_while(|e| e.depth > 1)
                    .any(|e| e.kind.starts_with("gear"))
            {
                return Err("暂不支持斜切、锚点、非正缩放或受控对象".into());
            }
            let pos = item
                .attrs
                .get("xy")
                .and_then(|v| integer_pair(v))
                .ok_or("需要整数坐标")?;
            let size = self
                .extraction_size(doc, item)
                .ok_or("无法确定对象的整数尺寸")?;
            for axis in 0..2 {
                if size[axis] <= 0 {
                    return Err("尺寸必须大于零".into());
                }
                min[axis] = min[axis].min(pos[axis]);
                max[axis] = max[axis].max(pos[axis].checked_add(size[axis]).ok_or("坐标超出范围")?);
            }
        }
        let size = [
            max[0].checked_sub(min[0]).ok_or("宽度超出范围")?,
            max[1].checked_sub(min[1]).ok_or("高度超出范围")?,
        ];
        Ok(Extraction {
            items,
            origin: min,
            size,
        })
    }
    pub fn can_extract_component(&self) -> bool {
        self.extraction().is_ok()
    }
    pub fn extraction_preview(&self) -> Result<(String, String, [i32; 2]), String> {
        let plan = self.extraction()?;
        let entry = &self.entries[self.doc().unwrap().entry];
        let pkg = &self.project.packages[entry.package];
        let path = &pkg.info.resources[entry.resource].path;
        let folder = format!("/{}{}", pkg.info.dir, path);
        let name = (1..)
            .map(|i| format!("Component{i}"))
            .find(|n| {
                !pkg.info
                    .resources
                    .iter()
                    .any(|r| r.name.eq_ignore_ascii_case(&format!("{n}.xml")))
            })
            .unwrap();
        Ok((name, folder, plan.size))
    }
    pub fn extract_component(&mut self, name: &str) -> Result<String, String> {
        let plan = self.extraction()?;
        // The display list does not include masks or transitions on the root.
        // Recheck the actual draft tree before publishing any new resource.
        let current_doc = self.doc().unwrap();
        let current_entry = &self.entries[current_doc.entry];
        let component = self
            .project
            .load_component(
                &self.project.packages[current_entry.package],
                &current_entry.id,
            )
            .map_err(|e| e.to_string())?;
        check_extraction_links(&component.display_elements(), &plan.items)?;
        let ids: HashSet<_> = plan.items.iter().map(|(_, id)| id.as_str()).collect();
        fn other_reference(node: &fgui_xml::Element, ids: &HashSet<&str>, root: bool) -> bool {
            super::structure::REFERENCE_ATTRIBUTES.iter().any(|k| {
                node.attr(k)
                    .is_some_and(|s| s.split(',').any(|v| ids.contains(v.trim())))
            }) || node
                .elems()
                .any(|e| !(root && e.name == "displayList") && other_reference(e, ids, false))
        }
        if other_reference(&component.doc.root, &ids, true) {
            return Err("组件根节点或动效仍引用选区，无法转换".into());
        }
        let doc = self.doc().unwrap();
        let entry = &self.entries[doc.entry];
        let package = self.project.packages[entry.package].info.dir.clone();
        let parent = entry.id.clone();
        let first = plan.items[0].clone();
        let first_name = doc.elements[doc.row(first.0).unwrap()].name.clone();
        let mut current = self.checked_project()?;
        current.inherit_drafts(&self.project);
        self.check_disk(self.active)?;
        let path = doc.path.clone();
        let base = doc.base.clone();
        let ids: Vec<_> = plan.items.iter().map(|(_, id)| id.clone()).collect();
        let root = StructOp {
            package: package.clone(),
            component: parent.clone(),
            ..Default::default()
        };
        let mut result = String::new();
        current
            .create_extracted_component(
                &package,
                &parent,
                name,
                plan.origin,
                plan.size,
                &ids,
                |id, file| {
                    if std::fs::read_to_string(&path).map_err(|e| e.to_string())? != base {
                        return Err("父组件已在外部修改".into());
                    }
                    let mut commands: Vec<_> = ids
                        .iter()
                        .rev()
                        .map(|key| {
                            Command::Struct(StructOp {
                                op: "remove".into(),
                                element: key.clone(),
                                ..root.clone()
                            })
                        })
                        .collect();
                    commands.push(Command::Struct(StructOp {
                        op: "add".into(),
                        index: Some(first.0),
                        new_id: Some(first.1),
                        name: Some(first_name),
                        kind: Some("component".into()),
                        attrs: Some(BTreeMap::from([
                            ("src".into(), id.to_string()),
                            ("fileName".into(), file.to_string()),
                            (
                                "xy".into(),
                                format!("{},{}", plan.origin[0], plan.origin[1]),
                            ),
                        ])),
                        ..root
                    }));
                    // Validate against the newly registered child, keeping the original
                    // catalog and all its draft overlays available for rollback.
                    let mut updated =
                        Project::open(&self.project.root).map_err(|e| e.to_string())?;
                    updated.inherit_drafts(&self.project);
                    updated.journal_dir = self.project.journal_dir.clone();
                    let previous = std::mem::replace(&mut self.project, updated);
                    if let Err(err) = self.apply(commands, None) {
                        self.project = previous;
                        return Err(err);
                    }
                    let mut original = previous;
                    original.copy_draft_from(&self.project, &path);
                    self.project = original;
                    result = file.to_string();
                    Ok(())
                },
            )
            .map_err(|e| e.to_string())?;
        self.refresh_added()
            .map_err(|e| format!("已创建 {result}，请刷新资源库：{e}"))?;
        Ok(result)
    }
}

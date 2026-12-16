use super::*;
use fgui_model::StructOp;

struct Extraction {
    items: Vec<(usize, String)>,
    origin: [i32; 2],
    size: [i32; 2],
}
impl Workspace {
    fn extraction(&self) -> Result<Extraction, String> {
        self.require_main()?;
        let doc = self.doc().ok_or("未打开组件")?;
        if !self.buffered || !self.can_edit_structure() || !doc.can_remove_selection() {
            return Err("请先处理锁定、引用或暂存属性".into());
        }
        let mut items = self.structure_selection()?;
        items.sort_by_key(|v| v.0);
        let mut min = [i32::MAX; 2];
        let mut max = [i32::MIN; 2];
        for (i, _) in &items {
            let row = doc.row(*i).ok_or("选区已变化")?;
            let item = &doc.elements[row];
            if item.kind == "group"
                || ["rotation", "scale", "skew", "pivot", "anchor", "group"]
                    .iter()
                    .any(|k| item.attrs.contains_key(*k))
                || doc.elements[row + 1..]
                    .iter()
                    .take_while(|e| e.depth > 1)
                    .any(|e| e.kind.starts_with("gear") || e.kind == "relation")
            {
                return Err("暂不支持转换组、变换、控制器或关联对象".into());
            }
            let pair = |key: &str| -> Option<[i32; 2]> {
                let (x, y) = item.attrs.get(key)?.split_once(',')?;
                Some([x.parse().ok()?, y.parse().ok()?])
            };
            let pos = pair("xy").ok_or("需要整数坐标")?;
            let size = pair("size").ok_or("需要显式尺寸")?;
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
        self.check_selection_references(&plan.items)?;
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

use super::*;
#[derive(Clone, Debug, PartialEq)]
pub struct BranchDifference {
    pub object: String,
    pub field: String,
    pub main: Option<String>,
    pub branch: Option<String>,
    pub eligible: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BranchReview {
    entry: usize,
    revision: u64,
    main: Vec<u8>,
    branch: Vec<u8>,
    pub rows: Vec<BranchDifference>,
}
fn objects(src: &[u8]) -> Result<BTreeMap<String, (String, BTreeMap<String, String>)>, String> {
    let doc = fgui_xml::parse(std::str::from_utf8(src).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let mut result = BTreeMap::new();
    if let Some(list) = doc.root.elems().find(|e| e.name == "displayList") {
        for el in list.elems() {
            let Some(id) = el.attr("id").filter(|id| !id.is_empty()) else {
                continue;
            };
            let attrs = el
                .attrs
                .iter()
                .filter(|a| a.name != "id")
                .map(|a| (a.name.clone(), a.value.clone()))
                .collect();
            if result
                .insert(id.to_owned(), (el.name.clone(), attrs))
                .is_some()
            {
                return Err(format!("对象 ID 重复：{id}"));
            }
        }
    }
    Ok(result)
}
impl Workspace {
    pub fn branch_review(&self) -> Result<BranchReview, String> {
        let doc = self.doc().ok_or("请打开分支组件副本")?;
        if !self.buffered
            || !self.writable()
            || self.project.branch.is_none()
            || doc.dirty
            || !doc.pending.is_empty()
        {
            return Err("请打开并保存分支组件副本后再对照".into());
        }
        let entry = &self.entries[doc.entry];
        let pkg = &self.project.packages[entry.package];
        let (_, main, branch) = self.branch_files(&pkg.info.dir, &entry.id)?;
        if branch != doc.base.as_bytes() {
            return Err("分支文件已在外部修改，请重新加载".into());
        }
        let a = objects(&main)?;
        let b = objects(&branch)?;
        let mut rows = Vec::new();
        for id in a
            .keys()
            .chain(b.keys())
            .collect::<std::collections::BTreeSet<_>>()
        {
            match (a.get(id), b.get(id)) {
                (Some((kind, x)), Some((other, y))) if kind == other => {
                    for key in x
                        .keys()
                        .chain(y.keys())
                        .collect::<std::collections::BTreeSet<_>>()
                    {
                        if x.get(key) == y.get(key) {
                            continue;
                        }
                        let eligible = x.contains_key(key)
                            && matches!(
                                key.as_str(),
                                "text"
                                    | "fontSize"
                                    | "color"
                                    | "fillColor"
                                    | "xy"
                                    | "size"
                                    | "alpha"
                                    | "rotation"
                                    | "scale"
                                    | "skew"
                                    | "pivot"
                            )
                            && doc
                                .elements
                                .iter()
                                .any(|e| e.depth == 1 && e.id == *id && !locked(e));
                        rows.push(BranchDifference {
                            object: id.clone(),
                            field: key.clone(),
                            main: x.get(key).cloned(),
                            branch: y.get(key).cloned(),
                            eligible,
                        });
                    }
                }
                (left, right) => rows.push(BranchDifference {
                    object: id.clone(),
                    field: match (left, right) {
                        (None, _) => "仅分支",
                        (_, None) => "仅主干",
                        _ => "类型变化",
                    }
                    .into(),
                    main: left.map(|v| v.0.clone()),
                    branch: right.map(|v| v.0.clone()),
                    eligible: false,
                }),
            }
        }
        Ok(BranchReview {
            entry: doc.entry,
            revision: doc.edit_revision,
            main,
            branch,
            rows,
        })
    }
    pub fn sync_branch_fields(
        &mut self,
        review: &BranchReview,
        chosen: &std::collections::BTreeSet<usize>,
    ) -> Result<(), String> {
        if chosen.is_empty() {
            return Err("请先选择同步属性".into());
        }
        if &self.branch_review()? != review {
            return Err("对照内容已变化，请重新对照".into());
        }
        let doc = self.doc().ok_or("文档已关闭")?;
        let mut changes = Vec::new();
        for i in chosen {
            let field = review
                .rows
                .get(*i)
                .filter(|f| f.eligible)
                .ok_or("该项不能同步")?;
            let row = doc
                .elements
                .iter()
                .position(|e| e.depth == 1 && e.id == field.object)
                .ok_or("对象已变化")?;
            changes.push(AttributeChange {
                row,
                id: field.object.clone(),
                key: field.field.clone(),
                value: field.main.clone().ok_or("缺少主干属性")?,
            });
        }
        self.save_changes(&changes)
    }
}

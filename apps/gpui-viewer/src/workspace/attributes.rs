use super::*;

#[derive(Clone)]
pub struct AttributeChange {
    pub row: usize,
    pub id: String,
    pub key: String,
    pub value: String,
}
impl Workspace {
    pub fn attribute_changes(
        &self,
        key: &str,
        value: &str,
    ) -> Result<Vec<AttributeChange>, String> {
        let doc = self.doc().ok_or("未打开文档")?;
        let rows = doc.selection();
        if rows.is_empty() {
            return Err("请选择对象".into());
        }
        if rows.len() > 1
            && !matches!(
                key,
                "alpha"
                    | "rotation"
                    | "scale"
                    | "skew"
                    | "pivot"
                    | "color"
                    | "fontSize"
                    | "fillColor"
                    | "lineColor"
                    | "lineSize"
            )
        {
            return Err("该属性不支持多选".into());
        }
        let mut out = Vec::new();
        for i in rows {
            let row = doc.row(i).ok_or("选区已变化")?;
            let el = &doc.elements[row];
            if locked(el) || el.id.is_empty() {
                return Err("选区包含锁定或无 ID 的对象".into());
            }
            if el.attrs.get(key).is_some_and(|old| old == value) {
                continue;
            }
            out.push(AttributeChange {
                row,
                id: el.id.clone(),
                key: key.into(),
                value: value.into(),
            });
        }
        Ok(out)
    }
    fn change_commands(&self, changes: &[AttributeChange]) -> Result<Vec<Command>, String> {
        let doc = self.doc().ok_or("未打开文档")?;
        changes
            .iter()
            .map(|c| {
                let el = doc
                    .elements
                    .get(c.row)
                    .filter(|el| el.id == c.id)
                    .ok_or("草稿目标已变化")?;
                if matches!(c.key.as_str(), "fillColor" | "lineColor" | "lineSize")
                    && el.kind != "graph"
                    || c.key == "fontSize"
                        && !matches!(el.kind.as_str(), "text" | "richtext" | "inputtext")
                {
                    return Err("选区不支持该属性".into());
                }
                self.property_for(c.row, &c.key, &c.value)
            })
            .collect()
    }
    pub fn preview_changes(
        &self,
        changes: &[AttributeChange],
    ) -> Result<Vec<fgui_model::SetOp>, String> {
        self.change_commands(changes)?
            .into_iter()
            .map(|cmd| match cmd {
                Command::Set(op) => Ok(op),
                _ => Err("不是普通属性".into()),
            })
            .collect()
    }
    pub fn validate_changes(&self, changes: &[AttributeChange]) -> Result<(), String> {
        if !self.writable() {
            return Err("当前组件只读".into());
        }
        self.change_commands(changes)?;
        let doc = self.doc().ok_or("未打开组件")?;
        let e = &self.entries[doc.entry];
        let (_, files) = self
            .project
            .load_component_snapshot(&self.project.packages[e.package], &e.id)
            .map_err(|e| e.to_string())?;
        if files != doc.files {
            return Err("文件已在外部修改，请先核对磁盘版本".into());
        }
        Ok(())
    }
    pub fn save_changes(&mut self, changes: &[AttributeChange]) -> Result<(), String> {
        let commands = self.change_commands(changes)?;
        self.apply_validated(commands, None)?;
        self.tabs[self.active].pending.clear();
        Ok(())
    }
}

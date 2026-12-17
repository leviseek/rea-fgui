use super::*;

#[derive(Clone)]
pub struct AttributeChange {
    pub row: usize,
    pub id: String,
    pub key: String,
    pub value: String,
}
// A style snapshot contains presentation values only. A target must accept every
// enabled field; validate the whole set before changing the document.
const STYLE_FIELDS: [(&str, &str); 6] = [
    ("color", "颜色"),
    ("fontSize", "字号"),
    ("fillColor", "填充色"),
    ("lineColor", "描边色"),
    ("lineSize", "线宽"),
    ("alpha", "不透明度"),
];
#[cfg(feature = "desktop")]
impl StyleBrush {
    pub fn from_values(source: String, values: &BTreeMap<String, String>) -> Result<Self, String> {
        let mut fields = vec![];
        for (key, label) in STYLE_FIELDS {
            let Some(value) = values.get(key) else {
                continue;
            };
            let valid = match key {
                "alpha" => value.parse::<f64>().is_ok_and(|n| (0.0..=1.0).contains(&n)),
                "lineSize" => value.parse::<u16>().is_ok(),
                "fontSize" => value.parse::<u16>().is_ok_and(|n| n > 0),
                _ => value.strip_prefix('#').is_some_and(|hex| {
                    matches!(hex.len(), 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
                }),
            };
            if !valid || value.len() > 32 {
                return Err(format!("{label}的值无效"));
            }
            fields.push(StyleField {
                key,
                label,
                value: value.clone(),
                enabled: true,
            });
        }
        if fields.is_empty() || fields.len() != values.len() {
            return Err("样式为空或包含未知属性".into());
        }
        Ok(Self { source, fields })
    }
}
pub struct StyleBrush {
    pub source: String,
    pub fields: Vec<StyleField>,
}
pub struct StyleField {
    pub key: &'static str,
    pub label: &'static str,
    pub value: String,
    pub enabled: bool,
}
impl Document {
    pub fn pick_style(&self) -> Option<StyleBrush> {
        if self.selection().len() != 1 || !self.pending.is_empty() {
            return None;
        }
        let source = self.elements.get(self.node)?;
        if self.elements.iter().filter(|el| el.id == source.id).count() != 1 {
            return None;
        }
        let fields: Vec<_> = STYLE_FIELDS
            .into_iter()
            .filter_map(|(key, label)| {
                let value = self.batch_value(self.node, key, None)?;
                Some(StyleField {
                    key,
                    label,
                    value: value.to_owned(),
                    enabled: true,
                })
            })
            .collect();
        if fields.is_empty() {
            return None;
        }
        Some(StyleBrush {
            source: if source.name.is_empty() {
                source.id.clone()
            } else {
                source.name.clone()
            },
            fields,
        })
    }
}
impl Workspace {
    pub fn paint_style(
        &mut self,
        brush: &StyleBrush,
        target: Option<usize>,
    ) -> Result<usize, String> {
        let doc = self.doc().ok_or("请先打开组件")?;
        if !self.writable() || !doc.pending.is_empty() {
            return Err("请先处理暂存属性或切换到可写组件".into());
        }
        if !brush.fields.iter().any(|f| f.enabled) {
            return Err("请至少勾选一项样式".into());
        }
        let rows = if let Some(row) = target {
            vec![row]
        } else {
            doc.selection()
                .into_iter()
                .map(|i| doc.row(i).ok_or("选区已变化"))
                .collect::<Result<Vec<_>, _>>()?
        };
        if rows.is_empty() {
            return Err("请先选择目标对象".into());
        }
        let mut changes = vec![];
        let mut count = 0;
        for row in rows {
            let el = doc.elements.get(row).ok_or("目标已变化")?;
            let before = changes.len();
            for field in brush.fields.iter().filter(|f| f.enabled) {
                let current = doc.batch_value(row, field.key, None).ok_or_else(|| {
                    format!("{} 无法修改{}，请调整勾选项或目标", el.id, field.label)
                })?;
                if current != field.value {
                    changes.push(AttributeChange {
                        row,
                        id: el.id.clone(),
                        key: field.key.into(),
                        value: field.value.clone(),
                    });
                }
            }
            count += usize::from(changes.len() != before);
        }
        if !changes.is_empty() {
            let commands = self.change_commands(&changes)?;
            self.apply(commands, None)?;
        }
        Ok(count)
    }
}
impl Document {
    // Share eligibility and effective defaults between the inspector and the write path.
    pub fn batch_value<'a>(
        &'a self,
        row: usize,
        key: &str,
        staged: Option<&'a str>,
    ) -> Option<&'a str> {
        let el = self.elements.get(row)?;
        if el.depth != 1
            || locked(el)
            || el.id.is_empty()
            || el.kind == "group"
            || el.attrs.get("group").map(String::as_str) != self.opened_group()
        {
            return None;
        }
        let text = matches!(el.kind.as_str(), "text" | "richtext" | "inputtext");
        let (default, gear) = match key {
            "batchWidth" | "batchHeight" | "size" => ("", "gearSize"),
            "alpha" => ("1", "gearLook"),
            "rotation" if self.opened_group().is_none() => ("0", "gearLook"),
            "scale" if self.opened_group().is_none() => ("1,1", "gearSize"),
            "skew" | "pivot" if self.opened_group().is_none() => ("0,0", ""),
            "fontSize" if text => ("12", "gearFontSize"),
            "color" if text => ("#000000", "gearColor"),
            "color" if matches!(el.kind.as_str(), "image" | "loader") => ("#ffffff", "gearColor"),
            "lineSize" if el.kind == "graph" => ("1", ""),
            "lineColor" if el.kind == "graph" => ("#000000", "gearColor"),
            "fillColor" if el.kind == "graph" => ("#ffffff", "gearColor"),
            _ => return None,
        };
        if !gear.is_empty()
            && self.elements[row + 1..]
                .iter()
                .take_while(|e| e.depth > 1)
                .any(|e| e.depth == 2 && e.kind == gear)
        {
            return None;
        }
        let attr = if matches!(key, "batchWidth" | "batchHeight") {
            "size"
        } else {
            key
        };
        let raw = staged
            .or_else(|| el.attrs.get(attr).map(String::as_str))
            .unwrap_or(default);
        if attr == "size" {
            pair(raw)?;
            let (width, height) = raw.split_once(',')?;
            return Some(match key {
                "batchWidth" => width.trim(),
                "batchHeight" => height.trim(),
                _ => raw,
            });
        }
        Some(raw)
    }
}
impl Workspace {
    pub fn batch_axis_changes(
        &self,
        key: &str,
        value: &str,
        staged: &[AttributeChange],
    ) -> Result<Vec<AttributeChange>, String> {
        let doc = self.doc().ok_or("未打开文档")?;
        let number = value
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| (1.0..=65536.0).contains(v))
            .ok_or("宽高须在 1 到 65536 之间")?;
        let mut out = vec![];
        for index in doc.selection() {
            let row = doc.row(index).ok_or("选区已变化")?;
            let el = &doc.elements[row];
            let pending = staged
                .iter()
                .find(|c| c.row == row && c.id == el.id && c.key == "size")
                .map(|c| c.value.as_str());
            let raw = doc
                .batch_value(row, "size", pending)
                .ok_or("选区中有对象无法调整尺寸")?;
            let (width, height) = raw.split_once(',').ok_or("无效尺寸")?;
            let size = match key {
                "batchWidth" => format!("{number},{height}"),
                "batchHeight" => format!("{width},{number}"),
                _ => return Err("无效尺寸轴".into()),
            };
            if el.attrs.get("size").and_then(|s| pair(s)) != pair(&size) {
                out.push(AttributeChange {
                    row,
                    id: el.id.clone(),
                    key: "size".into(),
                    value: size,
                });
            }
        }
        Ok(out)
    }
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
        let batch = rows.len() > 1;
        if batch && matches!(key, "batchWidth" | "batchHeight") {
            return self.batch_axis_changes(key, value, &[]);
        }
        if batch && key == "size" && pair(value).is_none_or(|v| v.iter().any(|x| *x < 1.)) {
            return Err("宽高须在 1 到 65536 之间".into());
        }
        let mut out = Vec::new();
        for i in rows {
            let row = doc.row(i).ok_or("选区已变化")?;
            let el = &doc.elements[row];
            if batch && doc.batch_value(row, key, None).is_none() {
                return Err("选区包含不支持该属性、已锁定或受控的对象".into());
            }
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
    pub(super) fn change_commands(
        &self,
        changes: &[AttributeChange],
    ) -> Result<Vec<Command>, String> {
        Ok(self
            .preview_changes(changes)?
            .into_iter()
            .map(Command::Set)
            .collect())
    }
    pub fn preview_changes(&self, changes: &[AttributeChange]) -> Result<Vec<SetOp>, String> {
        let doc = self.doc().ok_or("未打开文档")?;
        let ops = changes
            .iter()
            .map(|c| {
                let el = doc
                    .elements
                    .get(c.row)
                    .filter(|el| el.id == c.id)
                    .ok_or("草稿目标已变化")?;
                if doc.elements.iter().filter(|node| node.id == el.id).count() != 1 {
                    return Err("属性目标标识不唯一".into());
                }
                if matches!(c.key.as_str(), "fillColor" | "lineColor" | "lineSize")
                    && el.kind != "graph"
                    || c.key == "fontSize"
                        && !matches!(el.kind.as_str(), "text" | "richtext" | "inputtext")
                {
                    return Err("选区不支持该属性".into());
                }
                match self.checked_property(c.row, &c.key, &c.value, true)? {
                    Command::Set(op) => Ok(op),
                    _ => Err("不是普通属性".into()),
                }
            })
            .collect::<Result<Vec<_>, String>>()?;
        if doc.opened_group().is_some()
            && changes
                .iter()
                .any(|c| matches!(c.key.as_str(), "xy" | "size"))
        {
            return groups::update_bounds(&doc.group_bounds(None)?, ops);
        }
        Ok(ops)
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

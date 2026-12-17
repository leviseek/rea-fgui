//! Optional v1 hints are descriptive only. Never resolve a filesystem path from imported JSON.
use super::{
    div, exceptions, json, rgb, Context, Div, Editor, Incoming, Pack, ThemeException, Value,
};
use crate::workspace::{ThemeExceptions, Workspace};
use gpui::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
pub(super) type Hints = BTreeMap<ThemeException, Hint>;
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Hint {
    path: String,
    name: String,
    kind: String,
}
impl Hint {
    pub(super) fn parse(item: &Value) -> Result<Option<Self>, String> {
        if item.get("componentPath").is_none() {
            return Ok(None);
        }
        let text = |k: &str| -> Result<String, String> {
            let s = item[k].as_str().ok_or("映射信息不完整")?;
            if s.len() > 4096 || s.chars().any(char::is_control) {
                return Err("映射信息无效".into());
            }
            Ok(s.to_owned())
        };
        let h = Self {
            path: text("componentPath")?,
            name: text("objectName")?,
            kind: text("objectKind")?,
        };
        if h.path.is_empty() || h.kind.is_empty() {
            return Err("缺少组件路径或对象类型".into());
        }
        Ok(Some(h))
    }
}
fn relative(path: &str) -> &str {
    path.split_once('/').map_or(path, |(_, rest)| rest)
}
// Index only components referenced by ID or by an exact package-relative path.
fn index(ws: &Workspace, keys: &[ThemeException], hints: &Hints) -> Hints {
    let ids: BTreeSet<_> = keys.iter().map(|k| (k.0.as_str(), k.1.as_str())).collect();
    let paths: BTreeSet<_> = hints.values().map(|h| relative(&h.path)).collect();
    let mut records = Hints::new();
    let mut duplicates = BTreeSet::new();
    for (i, e) in ws.entries.iter().enumerate().filter(|(_, e)| e.component) {
        let pkg = &ws.project.packages[e.package];
        if !ids.contains(&(pkg.info.id.as_str(), e.id.as_str()))
            && !paths.contains(relative(&e.path))
        {
            continue;
        }
        let Ok(doc) = ws.project.load_component(pkg, &e.id) else {
            continue;
        };
        let elements = doc.display_elements();
        let mut counts = BTreeMap::new();
        for el in elements.iter().filter(|el| el.depth == 1) {
            *counts.entry(&el.id).or_insert(0usize) += 1;
        }
        for el in elements
            .iter()
            .filter(|el| el.depth == 1 && !el.id.is_empty() && counts[&el.id] == 1)
        {
            for (attr, _) in super::KEYS {
                if !el.attrs.contains_key(attr) {
                    continue;
                }
                let key = ThemeExceptions::key(ws, i, &el.id, attr);
                if records
                    .insert(
                        key.clone(),
                        Hint {
                            path: e.path.clone(),
                            name: el.name.clone(),
                            kind: el.kind.clone(),
                        },
                    )
                    .is_some()
                {
                    duplicates.insert(key);
                }
            }
        }
    }
    for k in duplicates {
        records.remove(&k);
    }
    records
}
pub(super) fn describe<'a>(
    ws: &Workspace,
    keys: impl Iterator<Item = &'a ThemeException>,
) -> Vec<Value> {
    let keys: Vec<_> = keys.cloned().collect();
    let records = index(ws, &keys, &Hints::new());
    keys.iter()
        .map(|k| {
            let mut row = json!({"package":k.0,"component":k.1,"object":k.2,"attribute":k.3});
            if let Some(h) = records.get(k) {
                row["componentPath"] = json!(h.path);
                row["objectName"] = json!(h.name);
                row["objectKind"] = json!(h.kind);
            }
            row
        })
        .collect()
}
#[derive(PartialEq, Eq)]
struct Target {
    key: ThemeException,
    hint: Hint,
}
pub(super) struct Proposal {
    source: String,
    options: Vec<Target>,
    pub(super) choice: Option<usize>,
}
impl Proposal {
    pub(super) fn row(&self, i: usize, cx: &mut Context<Editor>) -> Div {
        let mut row = div()
            .flex()
            .flex_col()
            .gap_1()
            .py_1()
            .child(self.source.clone());
        for (j, item) in self.options.iter().enumerate() {
            let on = self.choice == Some(j);
            let h = &item.hint;
            let k = &item.key;
            row = row.child(
                div()
                    .id(("mapping", i * 33 + j))
                    .debug_selector(move || format!("map-{i}-{j}"))
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .bg(rgb(if on { 0x2f6452 } else { 0x344355 }))
                    .hover(|s| s.bg(rgb(0x426688)))
                    .child(format!(
                        "{} {} · {} [{}] · {}",
                        if on { "已确认" } else { "映射到" },
                        h.path,
                        h.name,
                        k.2,
                        k.3
                    ))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if let Some(scan) = v.preview.stage.scan.as_mut() {
                            if let Some(p) = scan
                                .library
                                .as_mut()
                                .and_then(|l| l.incoming.as_mut())
                                .and_then(|p| p.matches.get_mut(i))
                            {
                                p.choice = if on { None } else { Some(j) };
                                scan.error.clear();
                                cx.notify();
                            }
                        }
                    })),
            );
        }
        row
    }
}
pub(super) fn review(
    ws: &Workspace,
    pack: &Pack,
) -> (Vec<ThemeException>, Vec<String>, Vec<Proposal>) {
    if pack.hints.is_empty() {
        let (valid, warnings) = exceptions::inspect_import(ws, &pack.name, &pack.keys);
        return (valid, warnings, Vec::new());
    }
    let records = index(ws, &pack.keys, &pack.hints);
    let mut valid = Vec::new();
    let mut warnings = Vec::new();
    let mut proposals = Vec::new();
    let mut paths: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (k, h) in &records {
        paths
            .entry((relative(&h.path), k.3.as_str(), h.kind.as_str()))
            .or_default()
            .push((k, h));
    }
    for k in &pack.keys {
        let hint = pack.hints.get(k);
        if records
            .get(k)
            .is_some_and(|actual| hint.is_none_or(|expected| expected == actual))
        {
            valid.push(k.clone());
            continue;
        }
        let Some(h) = hint else {
            warnings.push(format!(
                "{}/{} [{}] · {}：无匹配 ID 或映射信息",
                k.0, k.1, k.2, k.3
            ));
            continue;
        };
        let source = format!("{} · {} [{}] · {}", h.path, h.name, k.2, k.3);
        let mut options = Vec::new();
        if let Some(rows) = paths.get(&(relative(&h.path), k.3.as_str(), h.kind.as_str())) {
            for &(target, desc) in rows {
                if (!h.name.trim().is_empty() && h.name == desc.name)
                    || (h.name.is_empty() && target.2 == k.2)
                {
                    options.push(Target {
                        key: target.clone(),
                        hint: desc.clone(),
                    });
                }
                if options.len() > 32 {
                    break;
                }
            }
        }
        if options.is_empty() {
            warnings.push(format!("{source}：路径、对象或属性不匹配"));
        } else if options.len() > 32 {
            warnings.push(format!("{source}：候选过多"));
        } else {
            options.sort_by_key(|o| o.hint.path != h.path);
            proposals.push(Proposal {
                source,
                options,
                choice: None,
            });
        }
    }
    (valid, warnings, proposals)
}
pub(super) fn confirmed(ws: &Workspace, p: &Incoming) -> Result<Vec<ThemeException>, String> {
    let (valid, _, proposals) = review(ws, &p.pack);
    let stale = "目标组件有变化，请重新导入";
    if valid != p.valid || proposals.len() != p.matches.len() {
        return Err(stale.into());
    }
    let mut keys: BTreeSet<_> = valid.into_iter().collect();
    for (shown, current) in p.matches.iter().zip(&proposals) {
        if current.source != shown.source || current.options != shown.options {
            return Err(stale.into());
        }
        if let Some(j) = shown.choice {
            let key = current.options.get(j).ok_or(stale)?.key.clone();
            if !keys.insert(key) {
                return Err("多个例外指向同一目标，请取消重复映射".into());
            }
        }
    }
    Ok(keys.into_iter().collect())
}

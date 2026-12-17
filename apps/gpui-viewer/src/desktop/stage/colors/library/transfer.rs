//! Portable JSON contains only a named theme, color rules and stable exception IDs.
mod mapping;
use super::{
    div, exceptions, palette, px, rgb, Context, Div, Editor, Entity, Library, Scan, TextInput,
    ThemeRules, KEYS,
};
use crate::{desktop::stage::button, workspace::ThemeException};
use gpui::prelude::*;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    path::{Path, PathBuf},
};
const FORMAT: &str = "rea.theme.v1";
const LIMIT: usize = 1024 * 1024;
struct Pack {
    name: String,
    rules: ThemeRules,
    hints: mapping::Hints,
    keys: Vec<ThemeException>,
}
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    v.get(k)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty() && !s.chars().any(char::is_control))
        .ok_or_else(|| format!("无效字段：{k}"))
}
fn parse(bytes: &[u8]) -> Result<Pack, String> {
    if bytes.len() > LIMIT {
        return Err("主题文件不能超过 1 MiB".into());
    }
    let doc: Value = serde_json::from_slice(bytes).map_err(|e| format!("JSON 无效：{e}"))?;
    if field(&doc, "format")? != FORMAT {
        return Err("不支持的主题文件版本".into());
    }
    let name = field(&doc, "name")?.to_owned();
    let rows = doc["rules"]
        .as_array()
        .filter(|r| (1..=512).contains(&r.len()))
        .ok_or("主题需包含 1–512 条规则")?;
    let mut rules = Vec::new();
    let mut seen = BTreeSet::new();
    for row in rows {
        let color = |k: &str| -> Result<[u8; 4], String> {
            let raw = field(row, k)?;
            if !raw.starts_with('#')
                || !matches!(raw.len(), 7 | 9)
                || !raw[1..].bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err("规则需使用 #RRGGBB 或 #AARRGGBB".into());
            }
            palette::parse(raw).ok_or_else(|| "颜色无效".into())
        };
        let from = color("from")?;
        let to = color("to")?;
        let attr = field(row, "attribute")?;
        let scope = match attr {
            "*" => None,
            "color" | "fillColor" | "lineColor" => Some(attr.to_string()),
            _ => return Err("未知颜色属性".into()),
        };
        if from == to || !seen.insert((from, scope.clone())) {
            return Err("规则重复或原色与目标色相同".into());
        }
        rules.push((from, scope, to));
    }
    let mut hints = mapping::Hints::new();
    let mut keys = BTreeSet::new();
    if let Some(array) = doc.get("exceptions") {
        for item in array.as_array().ok_or("例外列表格式无效")? {
            let attr = field(item, "attribute")?;
            if !KEYS.iter().any(|(k, _)| *k == attr) {
                return Err("例外属性无效".into());
            }
            let id = |k: &str| -> Result<String, String> {
                let s = field(item, k)?;
                if s.len() > 256 {
                    return Err("例外标识过长".into());
                }
                Ok(s.into())
            };
            let key = (
                id("package")?,
                id("component")?,
                id("object")?,
                attr.to_owned(),
            );
            if !keys.insert(key.clone()) {
                return Err("例外标识重复".into());
            }
            if let Some(hint) = mapping::Hint::parse(item)? {
                hints.insert(key, hint);
            }
        }
    }
    Ok(Pack {
        name,
        rules,
        hints,
        keys: keys.into_iter().collect(),
    })
}
fn export(ws: &crate::workspace::Workspace, lib: &Library, name: &str) -> Result<Vec<u8>, String> {
    let (_, rules) = lib
        .saved
        .entries()
        .find(|(n, _)| n.as_str() == name)
        .ok_or("方案不存在")?;
    let rules:Vec<_>=rules.iter().map(|(a,k,b)|json!({"from":palette::hex(*a),"attribute":k.as_deref().unwrap_or("*"),"to":palette::hex(*b)})).collect();
    let exceptions = mapping::describe(
        ws,
        lib.exceptions
            .entries()
            .filter(|(n, _)| *n == name)
            .map(|(_, k)| k),
    );
    let bytes = serde_json::to_vec_pretty(
        &json!({"format":FORMAT,"name":name,"rules":rules,"exceptions":exceptions}),
    )
    .map_err(|e| e.to_string())?;
    parse(&bytes)?;
    Ok(bytes)
}
fn write(folder: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    let mut file = tempfile::NamedTempFile::new_in(folder).map_err(|e| e.to_string())?;
    file.write_all(bytes)
        .and_then(|_| file.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    for i in 1..=999 {
        let dest = folder.join(if i == 1 {
            "theme.json".to_owned()
        } else {
            format!("theme-{i}.json")
        });
        match file.persist_noclobber(&dest) {
            Ok(_) => return Ok(dest),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => file = e.file,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("目录中的同名文件过多".into())
}
fn load(path: &Path) -> Result<Pack, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take((LIMIT + 1) as u64).read_to_end(&mut bytes))
        .map_err(|e| format!("读取主题失败：{e}"))?;
    parse(&bytes)
}
pub(super) struct Incoming {
    matches: Vec<mapping::Proposal>,
    pub(super) name: Entity<TextInput>,
    pack: Pack,
    valid: Vec<ThemeException>,
    warnings: Vec<String>,
    include: bool,
}
impl Editor {
    fn review_pack(&mut self, pack: Pack, cx: &mut Context<Self>) {
        let Some(scan) = self.preview.stage.scan.as_mut() else {
            return;
        };
        let Some(lib) = scan.library.as_mut() else {
            return;
        };
        let (valid, warnings, matches) = mapping::review(&self.ws, &pack);
        let name = cx.new(|cx| TextInput::new("导入后的方案名", cx));
        name.update(cx, |f, cx| f.set(pack.name.clone(), cx));
        cx.observe(&name, |v, _, cx| {
            if let Some(scan) = v.preview.stage.scan.as_mut() {
                scan.error.clear();
            }
            cx.notify();
        })
        .detach();
        scan.error.clear();
        lib.incoming = Some(Incoming {
            name,
            pack,
            valid,
            warnings,
            matches,
            include: true,
        });
        cx.notify();
    }
    pub(super) fn theme_file(&mut self, theme: Option<&str>, cx: &mut Context<Self>) {
        let Some(scan) = &mut self.preview.stage.scan else {
            return;
        };
        let Some(lib) = scan.library.as_ref() else {
            return;
        };
        let token = lib.name.clone();
        let bytes = match theme.map(|name| export(&self.ws, lib, name)).transpose() {
            Ok(data) => data,
            Err(e) => {
                scan.error = e;
                cx.notify();
                return;
            }
        };
        let saving = bytes.is_some();
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: !saving,
            directories: saving,
            multiple: false,
            prompt: Some(
                if saving {
                    "导出到此目录"
                } else {
                    "选择主题 JSON"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let outcome = match paths.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => {
                    cx.background_executor()
                        .spawn(async move {
                            if let Some(bytes) = bytes {
                                write(&paths[0], &bytes).map(Ok)
                            } else {
                                load(&paths[0]).map(Err)
                            }
                        })
                        .await
                }
                Ok(Ok(_)) => return,
                Ok(Err(e)) => Err(e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let _ = this.update(cx, |v, cx| {
                let Some(scan) = v.preview.stage.scan.as_mut().filter(|s| {
                    s.library.as_ref().is_some_and(|l| {
                        l.name == token && l.manager.is_none() && l.incoming.is_none()
                    })
                }) else {
                    return;
                };
                match outcome {
                    Ok(Ok(dest)) => {
                        v.status = format!("已导出 {}", dest.display());
                        scan.error.clear();
                    }
                    Ok(Err(pack)) => v.review_pack(pack, cx),
                    Err(e) => scan.error = e,
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn confirm_import(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = self.preview.stage.scan.as_mut() else {
            return;
        };
        let Some(lib) = scan.library.as_mut() else {
            return;
        };
        let Some(incoming) = &lib.incoming else {
            return;
        };
        let name = incoming.name.read(cx).content.trim().to_string();
        let keys = if incoming.include {
            match mapping::confirmed(&self.ws, incoming) {
                Ok(keys) => keys,
                Err(e) => {
                    scan.error = e;
                    cx.notify();
                    return;
                }
            }
        } else {
            Vec::new()
        };
        match lib.saved.import(
            &self.ws,
            &mut lib.exceptions,
            &name,
            incoming.pack.rules.clone(),
            keys,
        ) {
            Ok(()) => {
                lib.incoming = None;
                scan.error.clear();
                self.status = format!("已导入「{name}」");
            }
            Err(e) => scan.error = e,
        }
        cx.notify();
    }
}
pub(super) fn panel(scan: &Scan, lib: &Library, p: &Incoming, cx: &mut Context<Editor>) -> Div {
    let name = p.name.read(cx).content.trim();
    let check = lib.saved.check_import(&lib.exceptions, name, &p.pack.rules);
    let mut head = div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap_2()
        .child("导入预览")
        .child(div().w(px(170.)).child(p.name.clone()))
        .child(format!(
            "{} 条 · 有效例外 {} · 映射 {}/{} · 跳过 {}",
            p.pack.rules.len(),
            p.valid.len(),
            p.matches.iter().filter(|r| r.choice.is_some()).count(),
            p.matches.len(),
            p.warnings.len()
        ));
    if !p.valid.is_empty() || !p.matches.is_empty() {
        head = head.child(
            button(if p.include {
                "含有效例外"
            } else {
                "仅导入规则"
            })
            .debug_selector(|| "import-toggle".into())
            .on_click(cx.listener(|v, _, _, cx| {
                if let Some(p) = v
                    .preview
                    .stage
                    .scan
                    .as_mut()
                    .and_then(|s| s.library.as_mut())
                    .and_then(|l| l.incoming.as_mut())
                {
                    p.include = !p.include;
                    cx.notify();
                }
            })),
        );
    }
    let mut list = div()
        .id("theme-import-preview")
        .max_h(px(160.))
        .overflow_y_scroll();
    if p.include && !p.matches.is_empty() {
        list = list.child("点选目标确认映射，再点取消；未选项跳过");
        for (i, proposal) in p.matches.iter().enumerate() {
            list = list.child(proposal.row(i, cx));
        }
    }
    for warning in &p.warnings {
        list = list.child(
            div()
                .text_color(rgb(0xffbc89))
                .child(format!("跳过：{warning}")),
        );
    }
    for (a, k, b) in &p.pack.rules {
        list = list.child(
            div()
                .flex()
                .gap_2()
                .items_center()
                .child(palette::chip(*a))
                .child(format!(
                    "{} → {} · {}",
                    palette::hex(*a),
                    palette::hex(*b),
                    k.as_deref().unwrap_or("全部")
                ))
                .child(palette::chip(*b)),
        );
    }
    for (pkg, id, obj, key) in &p.valid {
        list = list.child(format!("例外：{pkg}/{id} · {obj} · {key}"));
    }
    let mut footer = div().flex().items_center().gap_2().flex_wrap().child(
        button("取消导入")
            .debug_selector(|| "import-cancel".into())
            .on_click(cx.listener(|v, _, w, cx| v.toggle_theme_library(w, cx))),
    );
    match check {
        Ok(()) => {
            footer = footer.child(
                button("确认导入")
                    .debug_selector(|| "import-confirm".into())
                    .on_click(cx.listener(|v, _, _, cx| v.confirm_import(cx))),
            )
        }
        Err(e) => footer = footer.child(div().text_color(rgb(0xffbc89)).child(e)),
    }
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .p_2()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a))
        .child(head)
        .child(list)
        .child(footer)
        .child(scan.error.clone())
        .on_key_down(cx.listener(|v, e: &gpui::KeyDownEvent, w, cx| {
            if e.keystroke.key == "escape" {
                v.toggle_theme_library(w, cx);
                cx.stop_propagation();
            }
        }))
}
#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn review_theme_file(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.review_pack(load(path).unwrap(), cx);
    }
    pub(in crate::desktop) fn test_theme_transfer(
        &mut self,
        folder: &Path,
        cx: &mut Context<Self>,
    ) -> Entity<TextInput> {
        let lib = self
            .preview
            .stage
            .scan
            .as_ref()
            .unwrap()
            .library
            .as_ref()
            .unwrap();
        let bytes = export(&self.ws, lib, "暮蓝").unwrap();
        let parsed = parse(&bytes).unwrap();
        assert_eq!(parsed.hints.len(), 1);
        let path = write(folder, &bytes).unwrap();
        assert_ne!(path, write(folder, &bytes).unwrap());
        let pack = load(&path).unwrap();
        self.review_pack(pack, cx);
        let p = self
            .preview
            .stage
            .scan
            .as_ref()
            .unwrap()
            .library
            .as_ref()
            .unwrap()
            .incoming
            .as_ref()
            .unwrap();
        assert_eq!((p.valid.len(), p.warnings.len()), (1, 1));
        p.name.clone()
    }
}
#[test]
fn theme_transfer_rejects_malformed() {
    assert!(parse(&vec![b' '; LIMIT + 1]).is_err());
    let row = json!({"from":"#80FF0000","attribute":"*","to":"#FFFFFF"});
    let mut doc = json!({"format":FORMAT,"name":"test","rules":[row.clone()]});
    assert_eq!(
        parse(doc.to_string().as_bytes()).unwrap().rules[0].0,
        [255, 0, 0, 128]
    );
    doc["rules"] = json!([row.clone(), row]);
    assert!(parse(doc.to_string().as_bytes()).is_err());
    doc["rules"] = json!([{"from":"#FFFFFFFF","attribute":"fillColor","to":"#FFFFFF"}]);
    assert!(parse(doc.to_string().as_bytes()).is_err());
}

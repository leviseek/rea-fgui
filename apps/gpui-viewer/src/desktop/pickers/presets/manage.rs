//! All mutations go through NineLibrary's snapshot check. Exports carry only a name and geometry.
use super::*;
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};
const FORMAT: &str = "rea.nine.v1";
const LIMIT: usize = 16 * 1024;
struct Pack {
    name: String,
    preset: NinePreset,
}
fn parse(bytes: &[u8]) -> Result<Pack, String> {
    if bytes.len() > LIMIT {
        return Err("预设文件不能超过 16 KiB".into());
    }
    let obj: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("预设 JSON 格式错误：{e}"))?;
    if obj["format"] != FORMAT {
        return Err("不支持的九宫格预设格式".into());
    }
    let name = obj["name"].as_str().ok_or("缺少预设名")?.to_owned();
    NineLibrary::check_name(&name)?;
    let insets = serde_json::from_value(obj["insets"].clone())
        .map_err(|_| "边距需要左、上、右、下四个整数")?;
    let reference = match obj["mode"].as_str() {
        Some("fixed") if obj["reference"].is_null() => None,
        Some("relative") => Some(
            serde_json::from_value(obj["reference"].clone())
                .map_err(|_| "比例预设缺少有效的原图宽高")?,
        ),
        _ => return Err("预设模式与基准尺寸不匹配".into()),
    };
    let preset = NinePreset { insets, reference };
    preset.validate()?;
    Ok(Pack { name, preset })
}
fn load(file: &Path) -> Result<Pack, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(file)
        .and_then(|f| f.take((LIMIT + 1) as u64).read_to_end(&mut bytes))
        .map_err(|e| format!("读取预设失败：{e}"))?;
    parse(&bytes)
}
fn export(dir: &Path, pack: Pack) -> Result<PathBuf, String> {
    let p = pack.preset;
    let mode = if p.reference.is_some() {
        "relative"
    } else {
        "fixed"
    };
    let bytes=serde_json::to_vec_pretty(&json!({"format":FORMAT,"name":pack.name,"mode":mode,"insets":p.insets,"reference":p.reference})).map_err(|e|e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    temp.write_all(&bytes)
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    for i in 1..=999 {
        let path = dir.join(if i == 1 {
            "nine-preset.json".into()
        } else {
            format!("nine-preset-{i}.json")
        });
        match temp.persist_noclobber(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => temp = e.file,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("目录中的同名文件过多".into())
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Rename,
    Replace,
    Remove,
    Import,
}
impl Action {
    fn title(self) -> &'static str {
        match self {
            Self::Rename => "确认改名",
            Self::Replace => "确认更新",
            Self::Remove => "确认删除",
            Self::Import => "确认导入",
        }
    }
    fn uses_name(self) -> bool {
        matches!(self, Self::Rename | Self::Import)
    }
}
pub(super) struct Review {
    action: Action,
    pack: Pack,
    input: Entity<TextInput>,
}
impl Panel {
    fn current(&self) -> Option<NinePreset> {
        let (insets, base) = self.source?;
        Some(NinePreset {
            insets,
            reference: if self.relative { base } else { None },
        })
    }
    fn review(&mut self, action: Action, pack: Pack, cx: &mut Context<Editor>) {
        let input = cx.new(|cx| TextInput::new("输入新名称", cx));
        input.update(cx, |v, cx| v.set(pack.name.clone(), cx));
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        self.review = Some(Review {
            action,
            pack,
            input,
        });
        self.message.clear();
        cx.notify();
    }
    fn commit(&mut self, ws: &Workspace, cx: &App) -> Result<String, String> {
        let r = self.review.as_ref().ok_or("请重新选择预设")?;
        let old = r.pack.name.as_str();
        let name = r.input.read(cx).content.to_string();
        match r.action {
            Action::Rename => {
                if name == old {
                    return Err("请输入不同的名称".into());
                }
                self.library
                    .change(ws, Some(old), Some((&name, r.pack.preset)))?;
                Ok(format!("已改名为「{name}」"))
            }
            Action::Replace => {
                self.library
                    .change(ws, Some(old), Some((old, r.pack.preset)))?;
                Ok(format!("已更新「{old}」"))
            }
            Action::Remove => {
                self.library.change(ws, Some(old), None)?;
                Ok(format!("已删除「{old}」"))
            }
            Action::Import => {
                self.library.save(ws, &name, r.pack.preset)?;
                Ok(format!("已导入「{name}」"))
            }
        }
    }
    pub(super) fn actions(&self, i: usize, name: &str, cx: &mut Context<Editor>) -> Div {
        let mut actions = div().flex().gap_1().items_center().flex_wrap();
        for (key, label, action) in [
            ("rename", "改名", Action::Rename),
            ("replace", "用当前参数更新", Action::Replace),
            ("delete", "删除", Action::Remove),
        ] {
            if action == Action::Replace && self.current().is_none() {
                continue;
            }
            let name = name.to_owned();
            actions = actions.child(
                button(label)
                    .id((key, i))
                    .debug_selector(move || format!("nine-{key}-{i}"))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        let Some(p) = s.pickers.presets.as_mut() else {
                            return;
                        };
                        let preset = if action == Action::Replace {
                            p.current()
                        } else {
                            p.library.0.get(&name).copied()
                        };
                        if let Some(preset) = preset {
                            p.review(
                                action,
                                Pack {
                                    name: name.clone(),
                                    preset,
                                },
                                cx,
                            );
                            w.focus(&p.review.as_ref().unwrap().input.focus_handle(cx));
                        }
                    })),
            );
        }
        let name = name.to_owned();
        actions.child(
            button("导出 JSON")
                .id(("nine-export", i))
                .debug_selector(move || format!("nine-export-{i}"))
                .on_click(cx.listener(move |s, _, _, cx| s.nine_file(Some(&name), cx))),
        )
    }
    pub(super) fn review_view(&self, editor: &Editor, cx: &mut Context<Editor>) -> Div {
        let r = self.review.as_ref().unwrap();
        let action = r.action;
        let name = &r.pack.name;
        let mut panel = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x292c32))
            .text_color(rgb(0xe2e6eb))
            .text_sm()
            .capture_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    s.end_nine_review(false, w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(format!("九宫格预设库   /   {}  ·  {name}", action.title()));
        let original = self.library.0.get(name);
        if action == Action::Replace {
            if let Some(old) = original {
                panel = panel.child(format!("原参数：{}", description(*old)));
            }
        }
        panel = panel.child(format!("左、上、右、下：{}", description(r.pack.preset)));
        if action == Action::Remove {
            panel = panel.child(
                div()
                    .text_color(rgb(0xffbd83))
                    .child("删除后无法撤销。已经保存到图片的九宫格不受影响。"),
            );
        }
        if action == Action::Import {
            if let Some((_, size)) = editor.pickers.image.as_ref().filter(|_| editor.grid_open()) {
                let display = r
                    .pack
                    .preset
                    .grid(*size)
                    .map(nine::describe)
                    .unwrap_or_else(|e| e.into());
                panel = panel.child(format!("当前图片中心区：{display}"));
            }
            panel = panel.child("导入后可在本工程的预设库中载入。");
        }
        if action.uses_name() {
            panel = panel.child(div().w(px(320.)).child(r.input.clone()));
            let input = r.input.read(cx).content.as_ref();
            if self.library.0.contains_key(input) && (action == Action::Import || input != name) {
                panel = panel.child(
                    div()
                        .text_color(rgb(0xffbc7b))
                        .child("已有同名预设，请修改名称后确认。"),
                );
            }
        } else {
            panel = panel.track_focus(&r.input.focus_handle(cx));
        }
        panel
            .child(div().text_color(rgb(0xffbc7b)).child(self.message.clone()))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        button("取消")
                            .debug_selector(|| "nine-review-cancel".into())
                            .on_click(cx.listener(|s, _, w, cx| s.end_nine_review(false, w, cx))),
                    )
                    .child(
                        primary(action.title())
                            .debug_selector(|| "nine-confirm".into())
                            .on_click(cx.listener(|s, _, w, cx| s.end_nine_review(true, w, cx))),
                    ),
            )
    }
}
impl Editor {
    fn end_nine_review(&mut self, accept: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.pickers.presets.as_mut() else {
            return;
        };
        if accept {
            match p.commit(&self.ws, cx) {
                Ok(msg) => p.message = msg,
                Err(e) => {
                    p.message = e;
                    cx.notify();
                    return;
                }
            }
        } else {
            p.message.clear();
        }
        p.review = None;
        w.focus(&p.name.focus_handle(cx));
        cx.notify();
    }
    pub(super) fn nine_file(&mut self, export_name: Option<&str>, cx: &mut Context<Self>) {
        let Some(p) = self.pickers.presets.as_mut() else {
            return;
        };
        if p.busy || p.review.is_some() {
            return;
        }
        let token = p.name.clone();
        let pack = export_name.and_then(|name| {
            p.library.0.get(name).map(|v| Pack {
                name: name.into(),
                preset: *v,
            })
        });
        if export_name.is_some() && pack.is_none() {
            return;
        }
        let saving = pack.is_some();
        p.busy = true;
        p.message = if saving {
            "选择导出目录…"
        } else {
            "选择预设文件…"
        }
        .into();
        cx.notify();
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: !saving,
            directories: saving,
            multiple: false,
            prompt: Some(
                if saving {
                    "导出到此目录"
                } else {
                    "选择九宫格 JSON"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            enum Outcome {
                Saved(PathBuf),
                Read(Pack),
                Cancel,
            }
            let result = match paths.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => {
                    cx.background_executor()
                        .spawn(async move {
                            match pack {
                                Some(p) => export(&paths[0], p).map(Outcome::Saved),
                                None => load(&paths[0]).map(Outcome::Read),
                            }
                        })
                        .await
                }
                Ok(Ok(_)) => Ok(Outcome::Cancel),
                Ok(Err(e)) => Err(e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let _ = this.update(cx, |s, cx| {
                let Some(p) = s.pickers.presets.as_mut().filter(|p| p.name == token) else {
                    return;
                };
                p.busy = false;
                if p.review.is_some() {
                    return;
                }
                match result {
                    Ok(Outcome::Saved(path)) => p.message = format!("已导出 {}", path.display()),
                    Ok(Outcome::Read(pack)) => p.review(Action::Import, pack, cx),
                    Ok(Outcome::Cancel) => p.message.clear(),
                    Err(e) => p.message = e,
                }
                cx.notify();
            });
        })
        .detach();
    }
    #[cfg(test)]
    pub(in crate::desktop) fn nine_review_name(&self) -> Entity<TextInput> {
        self.pickers
            .presets
            .as_ref()
            .unwrap()
            .review
            .as_ref()
            .unwrap()
            .input
            .clone()
    }
    #[cfg(test)]
    pub(in crate::desktop) fn nine_import_path(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.pickers
            .presets
            .as_mut()
            .unwrap()
            .review(Action::Import, load(path).unwrap(), cx);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nine_preset_json_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let value = NinePreset {
            insets: [2, 3, 4, 1],
            reference: Some([10, 8]),
        };
        for reference in [value.reference, None] {
            let preset = NinePreset { reference, ..value };
            let file = export(
                dir.path(),
                Pack {
                    name: "边框".into(),
                    preset,
                },
            )
            .unwrap();
            let decoded = load(&file).unwrap();
            assert_eq!(decoded.name, "边框");
            assert_eq!(decoded.preset, preset);
        }
        assert_eq!(
            load(&dir.path().join("nine-preset.json")).unwrap().preset,
            value
        );
        assert!(parse(&vec![b' '; LIMIT + 1]).is_err());
        for invalid in [
            json!({"format":FORMAT,"mode":"fixed","insets":[-1,0,0,0],"name":"a"}),
            json!({"format":FORMAT,"mode":"relative","insets":[3,1,3,1],"reference":[6,9],"name":"a"}),
            json!({"format":"unknown","mode":"fixed","insets":[0,1,0,1],"name":"a"}),
        ] {
            assert!(parse(invalid.to_string().as_bytes()).is_err());
        }
    }
}

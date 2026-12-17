//! Local checkpoint for a single selection. Rebuild derived matches on verified frames;
//! never treat a path from JSON as a filesystem path.
use super::*;
use crate::workspace::NinePreset;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Read;
mod autosave;
mod manager;
pub(in crate::desktop) use manager::Manager;

// Non-security content stamp, consistent with the canvas settings identity scheme.
fn stamp(path: &std::path::Path) -> Result<u64, String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 32768];
    let mut h = 0xcbf29ce484222325u64;
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(h);
        }
        for &x in &buf[..n] {
            h = (h ^ u64::from(x)).wrapping_mul(0x100000001b3);
        }
    }
}
#[derive(Default)]
pub(super) struct Slot {
    automatic: autosave::Auto,
    partial: Option<manager::Partial>,
    pub(super) resume_on_load: bool,
    scope: String,
    package: String,
    registry: PathBuf,
    manifest: Option<u64>,
    saved: Option<Value>,
    confirm: bool,
    error: Option<String>,
    task: Option<gpui::Task<()>>,
}
impl Slot {
    pub(super) fn open(ws: &Workspace, package: usize, sources: &[Source]) -> Self {
        let pkg = &ws.project.packages[package];
        let mut ids = sources.iter().map(|s| s.id.as_str()).collect::<Vec<_>>();
        ids.sort_unstable();
        let scope = json!(ids).to_string();
        let package = pkg.info.id.clone();
        let registry = pkg.dir().join("package.xml");
        let mut slot = Self {
            scope,
            package,
            registry,
            ..Default::default()
        };
        if ids.windows(2).any(|w| w[0] == w[1]) {
            slot.error = Some("资源 ID 重复，不能暂存".into());
            return slot;
        }
        match stamp(&slot.registry) {
            Ok(n) => slot.manifest = Some(n),
            Err(e) => slot.error = Some(format!("读取清单失败：{e}")),
        }
        match ws.grid_draft(&slot.package, &slot.scope) {
            Ok(v) => slot.saved = v,
            Err(e) => slot.error = Some(e),
        }
        slot
    }
    pub(super) fn busy(&self) -> bool {
        self.task.is_some()
    }
}
type Signature = (String, String, [i32; 2], Option<Grid>, u64);
type Item = (Signature, bool, Option<Grid>);
fn library_value(lib: &NineLibrary) -> Value {
    json!(lib
        .0
        .iter()
        .map(|(n, p)| (n, (p.insets, p.reference)))
        .collect::<BTreeMap<_, _>>())
}
struct Resume {
    text: String,
    auto: bool,
    preset: Option<(String, NinePreset)>,
    rows: Vec<(bool, Option<Grid>)>,
    library: Option<NineLibrary>,
}
impl Batch {
    fn draft_data(&self, ws: &Workspace, cx: &App) -> Result<Value, String> {
        let text = self.input.read(cx).content.to_string();
        if text.len() > 256 {
            return Err("统一边距输入过长".into());
        }
        let items = self
            .rows
            .iter()
            .map(|r| {
                let hash = r
                    .stamp
                    .ok_or_else(|| format!("无法验证源图：{}", r.source.label))?;
                Ok((
                    (
                        r.source.id.clone(),
                        r.source.label.clone(),
                        r.size,
                        r.source.old,
                        hash,
                    ),
                    r.checked,
                    r.custom,
                ))
            })
            .collect::<Result<Vec<Item>, String>>()?;
        let pad = margins(&text);
        let resolved = (0..self.rows.len())
            .map(|j| self.proposal(j, pad).ok())
            .collect::<Vec<_>>();
        let preset = self
            .preset
            .as_ref()
            .map(|(name, p)| (name, p.insets, p.reference));
        let lib = if let Some(m) = &self.matches {
            if NineLibrary::load(ws)? != m.0 {
                return Err("预设库已更新，请重新匹配后暂存".into());
            }
            Some(library_value(&m.0))
        } else {
            None
        };
        let mut value = json!({"format":"rea.grid-draft.v1","manifest":self.slot.manifest,"text":text,"auto":self.auto,"preset":preset,"library":lib,"rows":items,"resolved":resolved});
        if let Some(name) = self.slot.saved.as_ref().and_then(|v| v.get("title")) {
            value["title"] = name.clone();
        }
        Ok(value)
    }
    fn read_resume(&self, ws: &Workspace, value: &Value) -> Result<Resume, String> {
        let invalid = "九宫格草稿格式错误";
        if value["format"] != "rea.grid-draft.v1" {
            return Err(invalid.into());
        }
        if value["manifest"].as_u64() != self.slot.manifest {
            return Err("资源清单已变化，无法恢复原草稿".into());
        }
        let text = value["text"]
            .as_str()
            .filter(|v| v.len() <= 256)
            .ok_or(invalid)?
            .to_string();
        let auto = value["auto"].as_bool().ok_or(invalid)?;
        let raw: Option<(String, Grid, Option<[i32; 2]>)> =
            serde_json::from_value(value.get("preset").ok_or(invalid)?.clone())
                .map_err(|_| invalid)?;
        let preset = if let Some((name, insets, reference)) = raw {
            let pr = NinePreset { insets, reference };
            pr.validate()?;
            NineLibrary::check_name(&name)?;
            Some((name, pr))
        } else {
            None
        };
        let library = if !value.get("library").ok_or(invalid)?.is_null() {
            let lib = NineLibrary::load(ws)?;
            if lib.0.is_empty() || library_value(&lib) != value["library"] {
                return Err("预设库已变化，无法恢复逐图匹配".into());
            }
            Some(lib)
        } else {
            None
        };
        if auto as u8 + preset.is_some() as u8 + library.is_some() as u8 > 1 {
            return Err(invalid.into());
        }
        let items: Vec<Item> =
            serde_json::from_value(value["rows"].clone()).map_err(|_| invalid)?;
        if items.len() != self.rows.len() {
            return Err("草稿图片数量不一致".into());
        }
        let mut rows = Vec::new();
        for r in &self.rows {
            let ((_, label, size, old, hash), checked, custom) = items
                .iter()
                .find(|((id, ..), ..)| *id == r.source.id)
                .ok_or("草稿图片标识不一致")?;
            if label != &r.source.label
                || *size != r.size
                || *old != r.source.old
                || Some(*hash) != r.stamp
            {
                return Err(format!("源图或资源信息已变化：{}", r.source.label));
            }
            if let Some(g) = custom {
                if r.image.is_none() || valid_edges(&nine::describe(*g), *size).is_none() {
                    return Err("草稿中心区越界".into());
                }
            }
            rows.push((*checked, *custom));
        }
        Ok(Resume {
            text,
            auto,
            preset,
            rows,
            library,
        })
    }
}
pub(super) fn image_stamp(path: &std::path::Path) -> Option<u64> {
    stamp(path).ok()
}
impl Editor {
    pub(super) fn grid_checkpoint(&mut self, restore: bool, cx: &mut Context<Self>) {
        let Some(b) = self.batch_grids.as_mut().filter(|b| {
            !b.loading
                && !b.slot.busy()
                && b.editing.is_none()
                && b.audit.is_none()
                && b.matching.is_none()
        }) else {
            return;
        };

        if !restore && b.slot.saved.is_some() && !b.slot.confirm {
            b.slot.confirm = true;
            b.error = "当前选择已有草稿，请确认替换".into();
            cx.notify();
            return;
        }
        b.slot.confirm = false;
        let result = (|| -> Result<_, String> {
            if let Some(e) = &b.slot.error {
                return Err(e.clone());
            }
            let saved = self.ws.grid_draft(&b.slot.package, &b.slot.scope)?;
            if saved != b.slot.saved {
                return Err("草稿已在其他窗口更新，请重新打开批量编辑".into());
            }
            let value = if let Some(partial) = &b.slot.partial {
                partial.current(&self.ws)?;
                partial.projected.clone()
            } else if restore {
                saved.ok_or("没有草稿")?
            } else {
                b.draft_data(&self.ws, cx)?
            };
            let resume = b.read_resume(&self.ws, &value)?;
            Ok((value, resume))
        })();
        let (value, resume) = match result {
            Ok(v) => v,
            Err(e) => {
                if b.slot.partial.take().is_some() {
                    for row in &mut b.rows {
                        row.checked = false;
                    }
                    b.remember("恢复失败", cx);
                }
                b.error = e;
                cx.notify();
                return;
            }
        };
        let token = b.input.clone();
        let registry = b.slot.registry.clone();
        let manifest = b.slot.manifest;
        let sources = b
            .rows
            .iter()
            .map(|r| {
                (
                    r.source.path.clone(),
                    r.stamp,
                    r.image.clone(),
                    r.size,
                    r.analysis,
                    r.source.label.clone(),
                )
            })
            .collect::<Vec<_>>();
        let library = resume.library.clone();
        b.error.clear();
        b.slot.task = Some(cx.spawn(async move |this, cx| {
            let checked = cx
                .background_executor()
                .spawn(async move {
                    if Some(stamp(&registry)?) != manifest {
                        return Err("资源清单已变化，请重新打开批量编辑".to_owned());
                    }
                    for (path, hash, _, _, _, label) in &sources {
                        if hash.is_none() || stamp(path).ok() != *hash {
                            return Err(format!("源图已变化：{label}，请重新打开"));
                        }
                    }
                    let matches = library.map(|lib| {
                        let list = sources
                            .into_iter()
                            .map(|(_, _, img, size, a, _)| {
                                img.map(|frame| match_image(&frame, size, a, &lib))
                            })
                            .collect::<Vec<_>>();
                        (lib, list)
                    });
                    Ok(matches)
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                let Some(b) = s
                    .batch_grids
                    .as_mut()
                    .filter(|b| b.input == token && b.slot.busy())
                else {
                    return;
                };
                b.slot.task = None;
                let partial_request = b.slot.partial.is_some();
                let outcome = (|| -> Result<&'static str, String> {
                    let recovery = b
                        .slot
                        .partial
                        .as_ref()
                        .filter(|p| {
                            autosave::selection(&p.scope) == b.slot.scope
                                && p.scope != b.slot.scope
                                && p.projected == p.original
                        })
                        .map(|p| (p.scope.clone(), p.original.clone()));
                    if let Some(partial) = b.slot.partial.take() {
                        partial.current(&s.ws)?;
                    }
                    let matches = checked?;
                    if s.ws.grid_draft(&b.slot.package, &b.slot.scope)? != b.slot.saved {
                        return Err("草稿已更新，请重新打开".into());
                    }
                    if let Some(lib) = &resume.library {
                        if &NineLibrary::load(&s.ws)? != lib {
                            return Err("预设库已更新，请重新打开".into());
                        }
                    }
                    if !restore {
                        s.ws.store_grid_draft(
                            &b.slot.package,
                            &b.slot.scope,
                            &b.slot.saved,
                            &value,
                        )?;
                        b.slot.saved = Some(value);
                        return Ok("已暂存到本机，可重新选择同一批图片恢复");
                    }
                    b.auto = resume.auto;
                    b.preset = resume.preset;
                    b.matches = matches.map(Rc::new);
                    b.review_only = false;
                    for (row, (checked, custom)) in b.rows.iter_mut().zip(resume.rows) {
                        row.checked = checked;
                        row.custom = custom;
                    }
                    b.input.update(cx, |v, cx| v.set(resume.text, cx));
                    if let Some((key, value)) = recovery {
                        b.slot.automatic.key = key;
                        b.slot.automatic.last = Some(value);
                    }
                    b.remember("恢复草稿", cx);
                    Ok("草稿已恢复，可撤销；保存勾选后才写入工程")
                })();
                if partial_request && outcome.is_err() {
                    for row in &mut b.rows {
                        row.checked = false;
                    }
                    b.remember("恢复失败", cx);
                }
                b.error = match outcome {
                    Ok(msg) => msg.into(),
                    Err(e) => e,
                };
                cx.notify();
            });
        }));
        cx.notify();
    }
    pub(super) fn draft_buttons(&self, b: &Batch, cx: &mut Context<Self>) -> Div {
        let mut bar = div().flex().gap_2().items_center();
        if b.loading {
            return bar;
        }
        bar = bar.child(
            button(if b.slot.confirm {
                "确认替换草稿"
            } else {
                "暂存草稿"
            })
            .debug_selector(|| "grids-stash".into())
            .on_click(cx.listener(|s, _, w, cx| {
                w.focus(&s.canvas_focus);
                s.grid_checkpoint(false, cx)
            })),
        );
        if b.slot.confirm {
            bar = bar.child(
                button("取消替换")
                    .debug_selector(|| "grids-stash-cancel".into())
                    .on_click(cx.listener(|s, _, _, cx| {
                        if let Some(b) = &mut s.batch_grids {
                            b.slot.confirm = false;
                            b.error.clear();
                            cx.notify();
                        }
                    })),
            );
        } else if b.slot.saved.is_some() {
            bar = bar.child(
                button("恢复草稿")
                    .debug_selector(|| "grids-resume".into())
                    .on_click(cx.listener(|s, _, w, cx| {
                        w.focus(&s.canvas_focus);
                        s.grid_checkpoint(true, cx)
                    })),
            );
        }
        bar
    }
    #[cfg(test)]
    pub(in crate::desktop) fn checkpoint_message(&self) -> &str {
        &self.batch_grids.as_ref().unwrap().error
    }
}

//! Browse checkpoints without depending on the active resource selection.
mod conflicts;
mod organize;
use super::*;
pub(super) use conflicts::Partial;
use std::collections::HashMap;
struct TaskRow {
    modified: Option<std::time::SystemTime>,
    search: String,
    package: String,
    scope: String,
    value: Value,
    summary: String,
    label: String,
    indices: Vec<usize>,
    conflict: Option<String>,
}
struct Check {
    manifest: PathBuf,
    hash: u64,
    images: Vec<(PathBuf, u64, String)>,
}
impl Check {
    fn verify(self, cache: &mut HashMap<PathBuf, Option<u64>>) -> Result<(), String> {
        let mut hash = |p: PathBuf| *cache.entry(p.clone()).or_insert_with(|| stamp(&p).ok());
        if hash(self.manifest) != Some(self.hash) {
            return Err("资源清单已变化或不可读".into());
        }
        for (path, expected, name) in self.images {
            if hash(path) != Some(expected) {
                return Err(format!("源图已变化或不可读：{name}"));
            }
        }
        Ok(())
    }
}
impl TaskRow {
    fn resolve(&mut self, s: &Editor, lib: &Result<NineLibrary, String>) -> Result<Check, String> {
        let v = &self.value;
        let items: Vec<Item> =
            serde_json::from_value(v["rows"].clone()).map_err(|_| "图片记录损坏")?;
        let mut ids = items.iter().map(|it| it.0 .0.as_str()).collect::<Vec<_>>();
        ids.sort_unstable();
        if items.is_empty()
            || items.len() > 128
            || ids.windows(2).any(|pair| pair[0] == pair[1])
            || json!(ids).to_string() != autosave::selection(&self.scope)
        {
            return Err("图片集合标识不一致".into());
        }
        let kind = if self.scope.starts_with("auto-") {
            "自动恢复"
        } else {
            "手动草稿"
        };
        self.label = format!("[{kind}] {}", items[0].0 .1);
        let chosen = items.iter().filter(|v| v.1).count();
        let adjusted = items.iter().filter(|v| v.1 && v.2.is_some()).count();
        let mode = if !v["library"].is_null() {
            "逐图匹配"
        } else if !v["preset"].is_null() {
            "预设"
        } else if v["auto"] == true {
            "逐图推荐"
        } else {
            "统一边距"
        };
        self.summary = format!(
            "{mode}   ·   共 {} 张   ·   已勾选 {chosen} 张   ·   勾选中已微调 {adjusted} 张",
            items.len()
        );
        if v["format"] != "rea.grid-draft.v1" || !v["auto"].is_boolean() || !v["text"].is_string() {
            return Err("草稿格式不支持".into());
        }
        if !v["library"].is_null()
            && library_value(lib.as_ref().map_err(|e| e.clone())?) != v["library"]
        {
            return Err("逐图匹配的预设库已变化".into());
        }
        let mut packages =
            s.ws.project
                .packages
                .iter()
                .enumerate()
                .filter(|(_, p)| p.info.id == self.package);
        let (pi, pkg) = packages.next().ok_or("资源包缺失")?;
        if packages.next().is_some() {
            return Err("包标识重复".into());
        }
        let mut check = Check {
            manifest: pkg.dir().join("package.xml"),
            hash: v["manifest"].as_u64().ok_or("缺少清单校验值")?,
            images: Vec::new(),
        };
        let mut index = HashMap::new();
        for (i, e) in
            s.ws.entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.package == pi)
        {
            index
                .entry(e.id.as_str())
                .and_modify(|n| *n = None)
                .or_insert(Some(i));
        }
        for ((id, label, size, old, hash), _, custom) in items {
            let i = index
                .get(id.as_str())
                .copied()
                .flatten()
                .ok_or_else(|| format!("资源缺失或 ID 重复：{label}"))?;
            let e = &s.ws.entries[i];
            let res = &pkg.info.resources[e.resource];
            if e.path != label || res.kind != "image" || res.scale9 != old {
                return Err(format!("资源信息已变化：{label}"));
            }
            if custom.is_some_and(|g| valid_edges(&nine::describe(g), size).is_none()) {
                return Err(format!("无效切线：{label}"));
            }
            check.images.push((pkg.resource_file(res), hash, label));
            self.indices.push(i);
        }
        Ok(check)
    }
}
pub(in crate::desktop) struct Manager {
    tools: organize::Tools,
    review: Option<conflicts::Review>,
    rows: Vec<TaskRow>,
    message: String,
    worker: Option<gpui::Task<()>>,
}
impl Editor {
    pub(in crate::desktop) fn open_grid_manager(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.batch_grids.is_some() || !self.leave(cx) {
            return;
        }
        let mut rows = Vec::new();
        let mut checks = Vec::new();
        let mut message = String::new();
        let lib = NineLibrary::load(&self.ws);
        match self.ws.grid_draft_list() {
            Err(e) => message = e,
            Ok(values) => {
                for (modified, package, scope, value) in values {
                    let mut row = TaskRow {
                        modified,
                        search: String::new(),
                        label: package.clone(),
                        package,
                        scope,
                        value,
                        summary: String::new(),
                        indices: Vec::new(),
                        conflict: None,
                    };
                    match row.resolve(self, &lib) {
                        Ok(check) => checks.push((rows.len(), check)),
                        Err(e) => row.conflict = Some(e),
                    }
                    row.index_task();
                    rows.push(row);
                }
            }
        }
        if rows.is_empty() && message.is_empty() {
            message = "当前工程和分支没有九宫格草稿。可在批量九宫格中点击「暂存草稿」。".into();
        }
        let worker = (!checks.is_empty()).then(|| {
            cx.spawn(async move |this, cx| {
                let results = cx
                    .background_executor()
                    .spawn(async move {
                        let mut cache = HashMap::new();
                        checks
                            .into_iter()
                            .map(|(i, c)| (i, c.verify(&mut cache)))
                            .collect::<Vec<_>>()
                    })
                    .await;
                let _ = this.update(cx, |s, cx| {
                    if let Some(m) = s.grid_manager.as_mut() {
                        for (i, result) in results {
                            if let Some(r) = m.rows.get_mut(i) {
                                r.conflict = result.err();
                            }
                        }
                        m.worker = None;
                        cx.notify();
                    }
                });
            })
        });
        self.grid_recoveries = rows.iter().filter(|r| r.scope.starts_with("auto-")).count();
        let tools = self
            .grid_manager
            .take()
            .map(|m| m.tools)
            .unwrap_or_else(|| organize::Tools::new(cx));
        self.grid_manager = Some(Manager {
            tools,
            rows,
            review: None,
            message,
            worker,
        });
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn resume_grid_task(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.grid_manager.as_ref().filter(|m| m.worker.is_none()) else {
            return;
        };
        let Some(r) = m.rows.get(i).filter(|r| r.conflict.is_none()) else {
            return;
        };
        let mut fresh = TaskRow {
            modified: r.modified,
            search: String::new(),
            package: r.package.clone(),
            scope: r.scope.clone(),
            value: r.value.clone(),
            summary: String::new(),
            label: String::new(),
            indices: Vec::new(),
            conflict: None,
        };
        let checked = (|| -> Result<(), String> {
            if self.ws.grid_draft(&r.package, &r.scope)?.as_ref() != Some(&r.value) {
                return Err("草稿已更新，请刷新列表".into());
            }
            fresh.resolve(self, &NineLibrary::load(&self.ws))?;
            Ok(())
        })();
        if let Err(e) = checked {
            self.grid_manager.as_mut().unwrap().rows[i].conflict = Some(e);
            cx.notify();
            return;
        }
        self.begin_grids(fresh.indices, w, cx);
        if let Some(b) = &mut self.batch_grids {
            if fresh.scope.starts_with("auto-") {
                b.slot.partial = Some(Partial {
                    package: fresh.package,
                    scope: fresh.scope,
                    projected: fresh.value.clone(),
                    original: fresh.value,
                });
                b.slot.resume_on_load = true;
            } else if b.slot.saved.as_ref() == Some(&fresh.value) {
                b.slot.resume_on_load = true;
            } else {
                b.error = "草稿已更新，请重新打开草稿管理器".into();
            }
            self.grid_manager = None;
        } else {
            self.grid_manager.as_mut().unwrap().message = self.status.clone();
        }
        cx.notify();
    }
    pub(in crate::desktop) fn grid_manager_view(&self, cx: &mut Context<Self>) -> Div {
        let m = self.grid_manager.as_ref().unwrap();
        if let Some(view) = self.task_action_view(m, cx) {
            return view;
        }
        if let Some(r) = &m.review {
            return self.conflict_view(r, cx);
        }
        let busy = m.worker.is_some();
        let mut list = div()
            .id("nine-draft-tasks")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        let conflicts = m.rows.iter().filter(|r| r.conflict.is_some()).count();
        let mut visible = 0;
        for (i, r) in m.rows.iter().enumerate() {
            if !m.tools.visible(r, cx) {
                continue;
            }
            visible += 1;
            let mut line = div()
                .flex()
                .flex_none()
                .items_center()
                .gap_3()
                .bg(rgb(0x242930))
                .rounded_sm()
                .p_3()
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .flex_col()
                        .gap_2()
                        .child(div().truncate().child(r.title()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(0xbfd4e4))
                                .child(r.modified_label()),
                        )
                        .child(div().text_color(rgb(0xbfd4e4)).child(r.summary.clone())),
                );
            if let Some(e) = &r.conflict {
                if !busy {
                    line = line.child(
                        button("处理冲突")
                            .id(("resolve-draft", i))
                            .debug_selector(move || format!("resolve-draft-{i}"))
                            .on_click(cx.listener(move |s, _, _, cx| s.inspect_conflicts(i, cx))),
                    );
                }
                line = line.child(
                    div()
                        .max_w(px(460.))
                        .text_color(rgb(0xffbd82))
                        .child(e.clone()),
                );
            } else if busy {
                line = line.child("核对中…");
            } else {
                line = line.child(
                    primary("恢复编辑")
                        .id(("resume-task", i))
                        .debug_selector(move || format!("grid-resume-task-{i}"))
                        .on_click(cx.listener(move |s, _, w, cx| s.resume_grid_task(i, w, cx))),
                );
            }
            if !busy {
                line = line.child(r.actions(i, cx));
            }
            list = list.child(line);
        }
        if visible == 0 && !m.rows.is_empty() {
            list = list.child("没有符合筛选条件的草稿");
        }
        div()
            .size_full()
            .track_focus(&self.canvas_focus)
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .text_sm()
            .bg(rgb(0x292c32))
            .text_color(rgb(0xe2e6eb))
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" {
                    s.grid_manager = None;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(div().flex_1().child(format!(
                        "九宫格草稿   /   共 {} 个任务 · {conflicts} 个冲突",
                        m.rows.len()
                    )))
                    .child(
                        button("刷新")
                            .debug_selector(|| "grid-drafts-refresh".into())
                            .on_click(cx.listener(|s, _, w, cx| s.open_grid_manager(w, cx))),
                    )
                    .child(
                        button("返回")
                            .debug_selector(|| "grid-drafts-back".into())
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.grid_manager = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(m.tools.bar(cx))
            .child(list)
            .child(if m.message.is_empty() {
                "恢复后可撤销，点击「保存勾选」才写入工程。".to_owned()
            } else {
                m.message.clone()
            })
    }
    #[cfg(test)]
    pub(in crate::desktop) fn grid_task_info(&self) -> Vec<(String, Option<String>)> {
        self.grid_manager
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .map(|r| (r.summary.clone(), r.conflict.clone()))
            .collect()
    }
}

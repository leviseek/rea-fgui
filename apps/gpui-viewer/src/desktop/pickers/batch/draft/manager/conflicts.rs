//! Recover a verified subset in memory. Only catalog identities resolve to paths.
use super::*;
mod migration;
#[derive(Clone)]
pub(in crate::desktop::pickers::batch::draft) struct Partial {
    pub(in crate::desktop::pickers::batch::draft) package: String,
    pub(in crate::desktop::pickers::batch::draft) scope: String,
    pub(in crate::desktop::pickers::batch::draft) original: Value,
    pub(in crate::desktop::pickers::batch::draft) projected: Value,
}
impl Partial {
    pub(in crate::desktop::pickers::batch::draft) fn current(
        &self,
        ws: &Workspace,
    ) -> Result<(), String> {
        if ws.grid_draft(&self.package, &self.scope)?.as_ref() != Some(&self.original) {
            return Err("原草稿已更新，请刷新后重新处理".into());
        }
        Ok(())
    }
}
struct Line {
    advice: Option<migration::Advice>,
    original_size: [i32; 2],
    original_custom: Option<Grid>,
    migrated: bool,
    old: String,
    now: String,
    reason: String,
    entry: Option<(usize, Item)>,
    chosen: bool,
}
pub(super) struct Review {
    only_risky: bool,
    preview: Option<migration::Preview>,
    task: usize,
    manifest: u64,
    lines: Vec<Line>,
    error: String,
}
impl Line {
    fn resized(&self) -> bool {
        self.entry
            .as_ref()
            .is_some_and(|(_, ((_, _, size, _, _), _, _))| *size != self.original_size)
    }
    fn needs_migration(&self) -> bool {
        self.resized() && !self.migrated
    }
}
struct Probe {
    item: Item,
    index: Option<usize>,
    label: String,
    path: Option<PathBuf>,
    grid: Option<Grid>,
    error: String,
}
impl Probe {
    fn inspect(self) -> Line {
        let ((id, old, size, previous, hash), checked, custom) = self.item;
        let mut line = Line {
            advice: None,
            original_size: size,
            original_custom: custom,
            migrated: false,
            old,
            now: self.label,
            reason: self.error,
            entry: None,
            chosen: false,
        };
        let (Some(index), Some(path)) = (self.index, self.path) else {
            return line;
        };
        let (Ok(current), Ok((width, height))) = (stamp(&path), image::image_dimensions(&path))
        else {
            line.reason = "图片缺失或不可读".into();
            return line;
        };
        if width == 0 || height == 0 || u64::from(width) * u64::from(height) > 32 * 1024 * 1024 {
            line.reason = "图片超过预览上限".into();
            return line;
        }
        let dims = [width as i32, height as i32];
        if dims == size && custom.is_some_and(|g| valid_edges(&nine::describe(g), dims).is_none()) {
            line.reason = "原切线超出新图，请手动配置".into();
            return line;
        }
        let mut reasons = Vec::new();
        if line.old != line.now {
            reasons.push("位置或名称变化");
        }
        if previous != self.grid {
            reasons.push("原九宫格已变化");
        }
        if dims != size {
            reasons.push("尺寸变化");
        } else if hash != current {
            reasons.push("源图已替换");
        }
        line.chosen = reasons.is_empty();
        line.reason = if line.chosen {
            "核对通过".into()
        } else {
            reasons.join("、")
        };
        line.entry = Some((
            index,
            (
                (id, line.now.clone(), dims, self.grid, current),
                checked,
                custom,
            ),
        ));
        line
    }
}
fn prepare(s: &Editor, r: &TaskRow) -> Result<(PathBuf, Vec<Probe>), String> {
    if s.ws.grid_draft(&r.package, &r.scope)?.as_ref() != Some(&r.value) {
        return Err("原草稿已更新，请刷新".into());
    }
    let v = &r.value;
    if v["format"] != "rea.grid-draft.v1" || v["manifest"].as_u64().is_none() {
        return Err("草稿格式异常".into());
    }
    if !v["library"].is_null() && library_value(&NineLibrary::load(&s.ws)?) != v["library"] {
        return Err("逐图匹配依赖的预设库已变化，请先还原预设库".into());
    }
    let items: Vec<Item> = serde_json::from_value(v["rows"].clone()).map_err(|_| "草稿记录损坏")?;
    let mut ids = items.iter().map(|it| it.0 .0.as_str()).collect::<Vec<_>>();
    ids.sort_unstable();
    if ids.is_empty()
        || ids.len() > 128
        || ids.iter().any(|id| id.is_empty())
        || ids.windows(2).any(|w| w[0] == w[1])
        || json!(ids).to_string() != autosave::selection(&r.scope)
    {
        return Err("图片集合标识异常".into());
    }
    let mut packages =
        s.ws.project
            .packages
            .iter()
            .enumerate()
            .filter(|(_, p)| p.info.id == r.package);
    let (pi, pkg) = packages.next().ok_or("原资源包缺失")?;
    if packages.next().is_some() {
        return Err("资源包 ID 重复".into());
    }
    let current = s.ws.checked_project()?;
    let fresh = current
        .packages
        .get(pi)
        .filter(|p| p.info.id == r.package)
        .ok_or("请刷新工程后重试")?;
    let mut probes = Vec::new();
    for item in items {
        let mut entries =
            s.ws.entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.package == pi && e.id == item.0 .0);
        let found = entries.next();
        let ambiguous = entries.next().is_some();
        let mut probe = Probe {
            item,
            index: None,
            label: String::new(),
            path: None,
            grid: None,
            error: "资源缺失，已跳过".into(),
        };
        if let Some((index, e)) = found {
            let resource = &pkg.info.resources[e.resource];
            let live = fresh.info.resources.get(e.resource).ok_or("请刷新资源库")?;
            if ambiguous || resource.kind != "image" {
                probe.error = "资源 ID 重复或类型不符".into();
            } else if resource.scale9 != live.scale9
                || resource.scale != live.scale
                || pkg.resource_file(resource) != fresh.resource_file(live)
            {
                probe.error = "资源信息已变化，请刷新工程".into();
            } else {
                probe.label = e.path.clone();
                probe.index = Some(index);
                probe.path = Some(pkg.resource_file(resource));
                probe.grid = resource.scale9;
            }
        }
        probes.push(probe);
    }
    Ok((pkg.dir().join("package.xml"), probes))
}
impl Editor {
    pub(super) fn inspect_conflicts(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(r) = self
            .grid_manager
            .as_ref()
            .filter(|m| m.worker.is_none())
            .and_then(|m| m.rows.get(i))
        else {
            return;
        };
        let (path, probes) = match prepare(self, r) {
            Ok(v) => v,
            Err(e) => {
                self.grid_manager.as_mut().unwrap().message = e;
                cx.notify();
                return;
            }
        };
        let manager = self.grid_manager.as_mut().unwrap();
        manager.message = "正在逐张核对…".into();
        manager.worker = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let manifest = stamp(&path)?;
                    let lines = probes.into_iter().map(Probe::inspect).collect();
                    if stamp(&path)? != manifest {
                        return Err("清单在核对期间发生变化，请刷新".to_owned());
                    }
                    Ok(Review {
                        only_risky: false,
                        preview: None,
                        task: i,
                        manifest,
                        lines,
                        error: String::new(),
                    })
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if let Some(m) = &mut s.grid_manager {
                    m.worker = None;
                    m.message.clear();
                    match result {
                        Ok(review) => m.review = Some(review),
                        Err(e) => m.message = e,
                    }
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }
    fn recover_subset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.grid_manager.as_ref() else {
            return;
        };
        let Some(review) = m.review.as_ref() else {
            return;
        };
        let r = &m.rows[review.task];
        let (indices, items): (Vec<_>, Vec<_>) = review
            .lines
            .iter()
            .filter(|l| l.chosen && !l.needs_migration())
            .filter_map(|l| l.entry.clone())
            .unzip();
        if indices.is_empty() {
            return;
        }
        let mut projected = r.value.clone();
        projected["rows"] = json!(items);
        projected["manifest"] = json!(review.manifest);
        let partial = Partial {
            package: r.package.clone(),
            scope: r.scope.clone(),
            original: r.value.clone(),
            projected,
        };
        let check = (|| -> Result<(), String> {
            partial.current(&self.ws)?;
            let (path, probes) = prepare(self, r)?;
            if stamp(&path)? != review.manifest {
                return Err("清单已变化，请重新核对".into());
            }
            for (line, p) in review.lines.iter().zip(probes) {
                if line.chosen
                    && (line.entry.as_ref().map(|v| v.0) != p.index || line.now != p.label)
                {
                    return Err("资源已变化，请重新核对".into());
                }
            }
            Ok(())
        })();
        if let Err(e) = check {
            self.grid_manager
                .as_mut()
                .unwrap()
                .review
                .as_mut()
                .unwrap()
                .error = e;
            cx.notify();
            return;
        }
        self.begin_grids(indices, w, cx);
        if let Some(b) = &mut self.batch_grids {
            b.slot.partial = Some(partial);
            b.slot.resume_on_load = true;
            self.grid_manager = None;
        } else {
            self.grid_manager
                .as_mut()
                .unwrap()
                .review
                .as_mut()
                .unwrap()
                .error = self.status.clone();
        }
        cx.notify();
    }
    pub(super) fn conflict_view(&self, review: &Review, cx: &mut Context<Self>) -> Div {
        if let Some(view) = &review.preview {
            return self.migration_view(review, view, cx);
        }
        if self
            .grid_manager
            .as_ref()
            .is_some_and(|m| m.worker.is_some())
        {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(0x292c32))
                .text_color(rgb(0xe2e6eb))
                .child(review.error.clone());
        }
        let count = review.lines.iter().filter(|l| l.chosen).count();
        let mut rows = div()
            .id("conflict-rows")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        for (j, l) in review.lines.iter().enumerate() {
            if review.only_risky && !l.unresolved() {
                continue;
            }
            let mut line = div()
                .flex()
                .flex_none()
                .items_center()
                .gap_3()
                .p_3()
                .bg(rgb(0x242930));
            let mut info = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(l.old.clone());
            if !l.now.is_empty() && l.now != l.old {
                info = info.child(format!("现位置：{}", l.now));
            }
            if let Some((_, ((_, _, [width, height], _, _), checked, custom))) = &l.entry {
                let params = custom
                    .map(nine::describe)
                    .unwrap_or_else(|| "跟随批量".into());
                info = info.child(format!(
                    "{width} × {height}   ·   {params}   ·   {}",
                    if *checked {
                        "原已勾选"
                    } else {
                        "原未勾选"
                    }
                ));
            }
            if let Some(reason) = l.recommendation() {
                info = info.child(div().text_xs().text_color(rgb(0xbfd4e4)).child(reason));
            }
            line = line.child(info).child(
                div()
                    .text_color(rgb(if l.reason == "核对通过" {
                        0x87dac5
                    } else {
                        0xffbd82
                    }))
                    .child(l.reason.clone()),
            );
            if l.resized() {
                line = line.child(
                    button(if l.migrated {
                        "重选方案"
                    } else {
                        "迁移切线"
                    })
                    .id(("migrate", j))
                    .debug_selector(move || format!("migrate-{j}"))
                    .on_click(cx.listener(move |s, _, _, cx| s.open_migration(j, cx))),
                );
            }
            if l.entry.is_some() && !l.needs_migration() {
                line = line.child(
                    button(if l.chosen {
                        "已纳入"
                    } else {
                        "纳入恢复"
                    })
                    .id(("recover-item", j))
                    .debug_selector(move || format!("recover-item-{j}"))
                    .when(l.chosen, |v| v.bg(rgb(0x37668c)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Some(r) = s.grid_manager.as_mut().and_then(|m| m.review.as_mut()) {
                            r.lines[j].chosen = !r.lines[j].chosen;
                            cx.notify();
                        }
                    })),
                );
            }
            rows = rows.child(line);
        }
        div()
            .size_full()
            .track_focus(&self.canvas_focus)
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" {
                    if let Some(m) = &mut s.grid_manager {
                        m.review = None;
                        cx.notify();
                        cx.stop_propagation();
                    }
                }
            }))
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .text_sm()
            .bg(rgb(0x292c32))
            .text_color(rgb(0xe2e6eb))
            .child(format!(
                "处理草稿冲突   /   纳入 {count} 张 · 跳过 {} 张",
                review.lines.len() - count
            ))
            .child("默认纳入核对通过的图片。尺寸变化时，请先迁移切线。原勾选状态保留。")
            .child(self.bulk_controls(review, cx))
            .when(
                review.only_risky && !review.lines.iter().any(Line::unresolved),
                |v| v.child("已完成复核，点击显示全部查看纳入结果。"),
            )
            .child(rows)
            .child(div().text_color(rgb(0xffbd82)).child(review.error.clone()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        button("返回草稿列表")
                            .debug_selector(|| "recover-back".into())
                            .on_click(cx.listener(|s, _, _, cx| {
                                if let Some(m) = &mut s.grid_manager {
                                    m.review = None;
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        primary("恢复所选")
                            .debug_selector(|| "recover-apply".into())
                            .when(count == 0, |v| v.opacity(0.4))
                            .on_click(cx.listener(|s, _, w, cx| s.recover_subset(w, cx))),
                    )
                    .child("恢复仅生成批量预览，原草稿保留。"),
            )
    }
}

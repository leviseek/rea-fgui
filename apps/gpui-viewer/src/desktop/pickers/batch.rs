//! One main-package selection, one manifest transaction. Images are read on a worker.
use super::presets::visual::{match_image, Match};
use super::*;
use crate::desktop::pointer::Target;
use crate::workspace::NineLibrary;
pub(in crate::desktop) use draft::Manager;
use std::path::PathBuf;
mod draft;
mod history;
mod quality;
type Resolved = Rc<(NineLibrary, Vec<Option<Match>>)>;
type Grid = [i32; 4];
struct Source {
    index: usize,
    path: PathBuf,
    label: String,
    id: String,
    old: Option<Grid>,
}
struct Row {
    stamp: Option<u64>,
    source: Source,
    image: Option<Arc<RenderImage>>,
    size: [i32; 2],
    analysis: Option<assist::Analysis>,
    checked: bool,
    custom: Option<Grid>,
}
pub(in crate::desktop) struct Batch {
    input: Entity<TextInput>,
    rows: Vec<Row>,
    auto: bool,
    matching: Option<gpui::Task<()>>,
    audit: Option<quality::Audit>,
    matches: Option<Resolved>,
    history: history::History,
    slot: draft::Slot,
    review_only: bool,
    preset: Option<(String, crate::workspace::NinePreset)>,
    loading: bool,
    editing: Option<usize>,
    pending_only: bool,
    scroll: gpui::ScrollHandle,
    pub(super) error: String,
}
fn margins(text: &str) -> Option<Grid> {
    let parts = text
        .split(',')
        .map(|s| s.trim().parse::<i32>().ok())
        .collect::<Option<Vec<_>>>()?;
    let g: Grid = parts.try_into().ok()?;
    g.iter().all(|n| (0..=65536).contains(n)).then_some(g)
}
impl Row {
    fn proposal(&self, pad: Option<Grid>, auto: bool) -> Result<Grid, &'static str> {
        if let Some(custom) = self.custom {
            return Ok(custom);
        }
        let [w, h] = self.size;
        let g = if auto {
            nine::center(self.analysis.ok_or("全透明，无推荐")?.suggestion)
        } else {
            let [l, t, r, b] = pad.ok_or("请输入四个非负整数")?;
            if l + r >= w || t + b >= h {
                return Err("边距超出原图");
            }
            [l, t, w - l - r, h - t - b]
        };
        Ok(g)
    }
    fn load(source: Source, budget: &mut u64) -> Self {
        let mut row = Self {
            stamp: None,
            source,
            image: None,
            size: [0, 0],
            analysis: None,
            checked: true,
            custom: None,
        };
        row.stamp = draft::image_stamp(&row.source.path);
        let Ok((w, h)) = image::image_dimensions(&row.source.path) else {
            return row;
        };
        let count = u64::from(w) * u64::from(h);
        if count == 0 || count > *budget {
            return row;
        }
        if let Some(pixels) = fgui_render::decode_image(&row.source.path, [None, None]) {
            if pixels.dimensions() != (w, h) {
                return row;
            }
            *budget -= count;
            row.size = [w as i32, h as i32];
            row.analysis = assist::analyze(pixels.as_raw(), row.size);
            row.image = Some(render_image(pixels));
        }
        row
    }
}
impl Batch {
    fn clear_matching(&mut self) {
        self.matching = None;
        self.matches = None;
        self.review_only = false;
    }
    fn matched(&self, j: usize) -> Option<&Match> {
        self.matches.as_ref()?.1.get(j)?.as_ref()
    }
    fn review(&self, j: usize) -> bool {
        let r = &self.rows[j];
        Self::eligible(r)
            && r.custom.is_none()
            && matches!(self.matched(j), Some(Match::Review(..)))
    }
    fn next_review(&self, j: usize) -> Option<usize> {
        let len = self.rows.len();
        (1..len)
            .map(|step| (j + step) % len)
            .find(|&k| self.review(k))
    }
    fn reviews(&self) -> usize {
        (0..self.rows.len()).filter(|&j| self.review(j)).count()
    }
    fn proposal(&self, j: usize, pad: Option<Grid>) -> Result<Grid, &'static str> {
        let row = &self.rows[j];
        if row.image.is_none() {
            return Err("无法读取或超出预览上限");
        }
        if let Some(g) = row.custom {
            return Ok(g);
        }
        if self.matches.is_some() {
            return match self.matched(j) {
                Some(Match::Ready(_, g)) => Ok(*g),
                Some(Match::Review(reason, _)) => Err(reason),
                None => Err("无匹配结果"),
            };
        }
        let pad = self.for_row(row, pad);
        if pad.is_none() && self.preset.is_some() {
            return Err("预设边距过大，无法保留中心区");
        }
        row.proposal(pad, self.auto)
    }
    fn change(&self, j: usize, pad: Option<Grid>) -> Result<Grid, &'static str> {
        let g = self.proposal(j, pad)?;
        if self.rows[j].source.old == Some(g) {
            return Err("配置相同");
        }
        Ok(g)
    }

    pub(super) fn preset_images(
        &self,
    ) -> impl Iterator<Item = (&Arc<RenderImage>, [i32; 2], &str, Option<assist::Analysis>)> {
        self.rows
            .iter()
            .filter(|r| r.checked && r.custom.is_none())
            .filter_map(|r| {
                Some((
                    r.image.as_ref()?,
                    r.size,
                    r.source.label.as_str(),
                    r.analysis,
                ))
            })
    }
    pub(super) fn preset_source(&self, cx: &App) -> Option<([i32; 4], Option<[i32; 2]>)> {
        if let Some((_, v)) = &self.preset {
            return Some((v.insets, v.reference));
        }
        if self.auto || self.matches.is_some() {
            return None;
        }
        let pad = margins(self.input.read(cx).content.as_ref())?;
        let base = self
            .rows
            .iter()
            .find(|r| {
                Self::eligible(r) && r.custom.is_none() && r.proposal(Some(pad), false).is_ok()
            })
            .map(|r| r.size);
        Some((pad, base))
    }
    pub(super) fn use_preset(
        &mut self,
        name: String,
        preset: crate::workspace::NinePreset,
        cx: &mut Context<Editor>,
    ) {
        self.error.clear();
        self.clear_matching();
        self.auto = false;
        self.input
            .update(cx, |v, cx| v.set(nine::describe(preset.insets), cx));
        self.preset = Some((name, preset));
        self.remember("载入预设", cx);
    }
    fn for_row(&self, row: &Row, pad: Option<Grid>) -> Option<Grid> {
        let Some((_, preset)) = &self.preset else {
            return pad;
        };
        let [l, t, w, h] = preset.grid(row.size).ok()?;
        Some([l, t, row.size[0] - l - w, row.size[1] - t - h])
    }

    // Progress counts selected, readable images. A custom grid marks a reviewed row,
    // including one that was confirmed unchanged. Invalid proposals can be repaired manually.
    fn eligible(row: &Row) -> bool {
        row.checked && row.image.is_some()
    }
    fn progress(&self) -> (usize, usize) {
        let mut total = 0;
        let mut done = 0;
        for row in self.rows.iter().filter(|r| Self::eligible(r)) {
            total += 1;
            done += usize::from(row.custom.is_some());
        }
        (done, total)
    }
    fn neighbor(&self, forward: bool) -> Option<usize> {
        let current = self.editing?;
        if let Some(a) = &self.audit {
            return a.neighbor(current, forward);
        }
        let len = self.rows.len();
        (1..len)
            .map(|step| {
                if forward {
                    (current + step) % len
                } else {
                    (current + len - step) % len
                }
            })
            .find(|&j| {
                let row = &self.rows[j];
                Self::eligible(row)
                    && (!self.pending_only || row.custom.is_none())
                    && (!self.review_only || self.review(j))
            })
    }

    fn changes(&self, cx: &App) -> Vec<(usize, Grid)> {
        let pad = margins(self.input.read(cx).content.as_ref());
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.checked)
            .filter_map(|(j, r)| Some((r.source.index, self.change(j, pad).ok()?)))
            .collect()
    }
}
impl Editor {
    fn match_grids(&mut self, cx: &mut Context<Self>) {
        let Some(b) = self
            .batch_grids
            .as_mut()
            .filter(|b| !b.loading && b.matching.is_none() && b.editing.is_none())
        else {
            return;
        };
        let library = match NineLibrary::load(&self.ws) {
            Ok(lib) if !lib.0.is_empty() => lib,
            Ok(_) => {
                b.error = "请先在预设库保存或导入九宫格预设".into();
                cx.notify();
                return;
            }
            Err(e) => {
                b.error = e;
                cx.notify();
                return;
            }
        };
        // Cache all readable rows so rechecking and resetting a manual edit are immediate.
        let images = b
            .rows
            .iter()
            .map(|r| (r.image.clone(), r.size, r.analysis))
            .collect::<Vec<_>>();
        let token = b.input.clone();
        b.error.clear();
        b.matching = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let matches = images
                        .into_iter()
                        .map(|(img, size, a)| {
                            img.map(|frame| match_image(&frame, size, a, &library))
                        })
                        .collect::<Vec<_>>();
                    (library, matches)
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                let Some(b) = s
                    .batch_grids
                    .as_mut()
                    .filter(|b| b.input == token && b.matching.is_some())
                else {
                    return;
                };
                b.auto = false;
                b.preset = None;
                b.matches = Some(Rc::new(result));
                b.remember("逐图匹配预设", cx);
                b.review_only = false;
                b.matching = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(in crate::desktop) fn grid_targets(&self, t: &Target) -> Vec<usize> {
        let mut out = match t {
            Target::Resource(i) if self.resource_kind(*i) == "image" => self
                .ws
                .split_library
                .as_ref()
                .filter(|l| l.marked.contains(i) && l.files.contains(i))
                .map(|l| {
                    l.files
                        .iter()
                        .copied()
                        .filter(|j| l.marked.contains(j) && self.resource_kind(*j) == "image")
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
            Target::Folder(folder) => {
                let prefix = format!("{folder}/");
                self.ws
                    .entries
                    .iter()
                    .enumerate()
                    .filter_map(|(i, e)| {
                        (e.path.starts_with(&prefix) && self.resource_kind(i) == "image")
                            .then_some(i)
                    })
                    .collect()
            }
            _ => vec![],
        };
        out.sort_by_key(|&i| &self.ws.entries[i].path);
        out.dedup();
        out
    }
    pub(in crate::desktop) fn begin_grids(
        &mut self,
        indices: Vec<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.leave(cx) {
            return;
        }
        if indices.is_empty() || indices.len() > 128 || self.ws.require_main().is_err() {
            self.status = "请在主干选择同包的 1–128 张图片".into();
            cx.notify();
            return;
        }
        let mut sources = Vec::new();
        let package = self.ws.entries[indices[0]].package;
        for index in indices {
            let e = &self.ws.entries[index];
            if e.package != package || self.resource_kind(index) != "image" {
                self.status = "请选择同一包内的图片".into();
                cx.notify();
                return;
            }
            let pkg = &self.ws.project.packages[e.package];
            let item = &pkg.info.resources[e.resource];
            sources.push(Source {
                index,
                path: pkg.resource_file(item),
                label: e.path.clone(),
                id: e.id.clone(),
                old: item.scale9,
            });
        }
        let input = cx.new(|cx| TextInput::new("左,上,右,下", cx));
        let initial = self.pickers.copied.unwrap_or([2; 4]);
        input.update(cx, |v, cx| v.set(nine::describe(initial), cx));
        cx.observe(&input, |s, field, cx| {
            if let Some(b) = s.batch_grids.as_mut().filter(|b| b.input == field) {
                b.observe_margins(cx);
                cx.notify();
            }
        })
        .detach();
        self.batch_grids = Some(Batch {
            input: input.clone(),
            rows: Vec::new(),
            auto: false,
            matching: None,
            audit: None,
            matches: None,
            history: Default::default(),
            slot: draft::Slot::open(&self.ws, package, &sources),
            review_only: false,
            preset: None,
            loading: true,
            editing: None,
            pending_only: false,
            scroll: Default::default(),
            error: String::new(),
        });
        window.focus(&self.canvas_focus);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let rows = cx
                .background_executor()
                .spawn(async move {
                    let mut remaining = 32 * 1024 * 1024;
                    sources
                        .into_iter()
                        .map(|s| Row::load(s, &mut remaining))
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if let Some(b) = s.batch_grids.as_mut().filter(|b| b.input == input) {
                    b.rows = rows;
                    b.loading = false;
                    b.remember("初始", cx);
                    if std::mem::take(&mut b.slot.resume_on_load) {
                        s.grid_checkpoint(true, cx);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub(in crate::desktop) fn adjusting_grid(&self) -> bool {
        self.batch_grids
            .as_ref()
            .is_some_and(|b| b.editing.is_some())
    }
    fn adjust_grid(&mut self, j: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(b) = self.batch_grids.as_mut() else {
            return;
        };
        if b.loading || b.editing.is_some() {
            return;
        }
        let Some(row) = b.rows.get(j) else {
            return;
        };
        let Some(frame) = row.image.clone() else {
            return;
        };
        // Reuse the approved snapshot; the final batch transaction checks the file again.
        let size = row.size;
        let pad = margins(b.input.read(cx).content.as_ref());
        let g = b
            .proposal(j, pad)
            .ok()
            .or(row.source.old)
            .unwrap_or_else(|| nine::center(edges("", size)));
        let raw = nine::describe(g);
        let quality_target = b.audit.as_ref().and_then(|a| a.target(j, size));
        b.editing = Some(j);
        self.pickers.target = Some(row.source.index);
        self.pickers.drag = None;
        if let Some((old, _)) = self.pickers.image.replace((frame, size)) {
            cx.drop_image(old, Some(w));
        }
        self.editing = Some(("图片缩放".into(), raw.clone()));
        self.value.update(cx, |v, cx| v.set(raw, cx));
        self.status.clear();
        self.start_assist(cx);
        if let Some(target) = quality_target {
            self.set_target(target, cx);
        }
        w.focus(&self.value.focus_handle(cx));
        cx.notify();
    }
    pub(in crate::desktop) fn return_grid(
        &mut self,
        accept: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(batch) = self.batch_grids.as_mut() else {
            return;
        };
        let Some(j) = batch.editing else {
            return;
        };
        let row = &mut batch.rows[j];
        if accept {
            let Some(e) = valid_edges(self.value.read(cx).content.trim(), row.size) else {
                self.status = "请输入有效的九宫格中心区".into();
                cx.notify();
                return;
            };
            row.custom = Some(nine::center(e));
            if let Some(a) = &mut batch.audit {
                a.update(j, row);
            }
        }
        batch.editing = None;
        if accept {
            batch.remember("单图微调", cx);
        }
        if batch.review_only && batch.reviews() == 0 {
            batch.review_only = false;
        }
        // The row retains its image until the batch closes.
        self.pickers.image = None;
        self.pickers.target = None;
        self.pickers.drag = None;
        self.pickers.assist = Default::default();
        self.editing = None;
        self.status.clear();
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn step_grid(&mut self, forward: bool, accept: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(b) = self.batch_grids.as_ref().filter(|b| b.editing.is_some()) else {
            return;
        };
        let target = b.neighbor(forward);
        if !accept {
            if target.is_none() {
                self.status = "当前范围没有其他可切换的图片".into();
                cx.notify();
                return;
            }
            if self
                .editing
                .as_ref()
                .is_some_and(|(_, original)| original != self.value.read(cx).content.as_ref())
            {
                self.status = "本张切线有改动，请先应用，或取消后返回列表".into();
                cx.notify();
                return;
            }
        }
        self.return_grid(accept, w, cx);
        if self.adjusting_grid() {
            return;
        }
        if let Some(j) = target {
            self.adjust_grid(j, w, cx);
        }
    }
    pub(super) fn grid_step_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.adjusting_grid() {
            return;
        }
        let k = &e.keystroke;
        let m = k.modifiers;
        if m.alt || m.platform || m.shift {
            return;
        }
        let (forward, accept) = match (k.key.as_str(), m.control) {
            ("pageup", false) => (false, false),
            ("pagedown", false) => (true, false),
            ("enter", true) => (true, true),
            _ => return,
        };
        self.step_grid(forward, accept, w, cx);
        cx.stop_propagation();
    }
    pub(super) fn apply_grid_candidate(
        &mut self,
        j: usize,
        rank: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(batch) = self
            .batch_grids
            .as_ref()
            .filter(|b| b.editing == Some(j) && b.review(j))
        else {
            return;
        };
        let Some(Match::Review(_, choices)) = batch.matched(j) else {
            return;
        };
        let Some((_, grid)) = choices.get(rank) else {
            return;
        };
        let raw = nine::describe(*grid);
        let input = self.value.read(cx).content.trim();
        if self
            .editing
            .as_ref()
            .is_some_and(|(_, old)| input != old && input != raw)
        {
            self.status = "切线已修改，请先应用本张，或取消后重新复核".into();
            cx.notify();
            return;
        }
        let next = batch.next_review(j);
        self.value.update(cx, |v, cx| v.set(raw, cx));
        self.return_grid(true, w, cx);
        if !self.adjusting_grid() {
            if let Some(k) = next {
                self.adjust_grid(k, w, cx);
            }
        }
    }
    pub(super) fn grid_candidates(&self, cx: &mut Context<Self>) -> Option<Div> {
        let b = self.batch_grids.as_ref()?;
        let j = b.editing?;
        let Some(Match::Review(reason, choices)) = b.matched(j) else {
            return None;
        };
        if b.rows[j].custom.is_some() {
            return None;
        }
        let mut panel = div().flex().flex_col().flex_none().gap_1().text_xs();
        let enabled = b.review(j);
        let action = if choices.is_empty() {
            "无可比较的切法，请手动微调"
        } else if !enabled {
            "未勾选，仅预览"
        } else if b.next_review(j).is_some() {
            "点击候选应用并复核下一张"
        } else {
            "点击候选应用并返回列表"
        };
        panel = panel.child(
            div()
                .text_color(rgb(0xffcf94))
                .child(format!("{reason}   ·   {action}")),
        );
        if choices.is_empty() {
            return Some(panel);
        }
        panel = panel.child(
            div().flex().child(
                button("大图对比")
                    .debug_selector(|| "grid-compare".into())
                    .on_click(cx.listener(|s, _, w, cx| s.toggle_comparison(true, w, cx))),
            ),
        );
        let sample = super::presets::visual::Sample::new(self);
        let mut cards = div()
            .id(("grid-comparison", j))
            .flex()
            .gap_2()
            .overflow_x_scroll();
        for (rank, (name, grid)) in choices.iter().enumerate() {
            let card = div()
                .id(("review-card", rank))
                .debug_selector(move || format!("grid-choice-{rank}"))
                .flex()
                .flex_col()
                .flex_none()
                .gap_1()
                .p_1()
                .bg(rgb(0x212832))
                .rounded_sm()
                .child(
                    div()
                        .w(px(248.))
                        .truncate()
                        .child(format!("{}. {name}", rank + 1)),
                )
                .child(sample.pair(rank, Some(*grid)))
                .child(
                    div()
                        .text_color(rgb(0xbfd4e4))
                        .child(format!("中心区 {}   ·   横向 2×", nine::describe(*grid))),
                );
            cards = cards.child(if enabled {
                card.cursor_pointer()
                    .hover(|v| v.bg(rgb(0x34546a)))
                    .on_click(
                        cx.listener(move |s, _, w, cx| s.apply_grid_candidate(j, rank, w, cx)),
                    )
            } else {
                card.opacity(0.65)
            });
        }
        Some(panel.child(cards))
    }
    pub(super) fn grid_navigation(&self, cx: &mut Context<Self>) -> Div {
        let Some(b) = self.batch_grids.as_ref() else {
            return div();
        };
        let Some(j) = b.editing else {
            return div();
        };
        let (done, total) = b.progress();
        let more = b.neighbor(true).is_some();
        let pending = b.pending_only;
        let hint = if let Some(a) = &b.audit {
            a.hint()
        } else if b.review_only {
            format!("仅待复核 · 剩余 {} 张", b.reviews())
        } else {
            format!(
                "第 {} / {} 张   ·   已微调 {done}/{total}   ·   待处理 {}",
                j + 1,
                b.rows.len(),
                total - done
            )
        };
        let label = if more {
            "应用并下一张"
        } else {
            "应用并返回列表"
        };
        let mut bar = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .items_center()
            .child(div().text_color(rgb(0xbfd4e4)).child(hint))
            .when(b.audit.is_none(), |v| {
                v.child(
                    button(if pending {
                        "仅待处理 ✓"
                    } else {
                        "仅待处理"
                    })
                    .debug_selector(|| "grid-pending".into())
                    .when(pending, |v| v.bg(rgb(0x37668c)))
                    .on_click(cx.listener(|s, _, _, cx| {
                        if let Some(b) = s.batch_grids.as_mut() {
                            b.pending_only = !b.pending_only;
                            s.status.clear();
                            cx.notify();
                        }
                    })),
                )
            });
        for (id, title, forward) in [
            ("grid-prev", "上一张", false),
            ("grid-next", "下一张", true),
        ] {
            let action = button(title).debug_selector(move || id.into());
            bar = bar.child(if more {
                action.on_click(cx.listener(move |s, _, w, cx| s.step_grid(forward, false, w, cx)))
            } else {
                action.opacity(0.4)
            });
        }
        bar.child(
            primary(label)
                .debug_selector(|| "grid-apply-next".into())
                .on_click(cx.listener(|s, _, w, cx| s.step_grid(true, true, w, cx))),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(0xbfd4e4))
                .child("PgUp / PgDn 切换勾选图 · Ctrl+Enter 应用并继续"),
        )
    }
    fn close_grids(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(mut b) = self.batch_grids.take() {
            if let Err(e) = b.end_autosave(&self.ws) {
                self.status = e;
            }
            self.grid_recoveries = self.ws.grid_recovery_count();
            for row in b.rows {
                if let Some(image) = row.image {
                    cx.drop_image(image, Some(w));
                }
            }
        }
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn save_batch_grids(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(batch) = &self.batch_grids else {
            return;
        };
        if batch.matching.is_some() || batch.review_only || batch.audit.is_some() {
            return;
        }
        let changes = batch.changes(cx);
        if changes.is_empty() {
            return;
        }
        let result = (|| -> Result<(), String> {
            if let Some((snapshot, _)) = batch.matches.as_deref() {
                if &NineLibrary::load(&self.ws)? != snapshot {
                    return Err("预设库已更新，请重新点击逐图匹配预设".into());
                }
            }
            for &(index, _) in &changes {
                let row = batch
                    .rows
                    .iter()
                    .find(|r| r.source.index == index)
                    .ok_or("选择已变化")?;
                let e = self
                    .ws
                    .entries
                    .get(index)
                    .filter(|e| e.id == row.source.id && e.path == row.source.label)
                    .ok_or("资源已变化，请重新打开")?;
                let pkg = &self.ws.project.packages[e.package];
                let path = pkg.resource_file(&pkg.info.resources[e.resource]);
                let preview = row
                    .image
                    .as_ref()
                    .and_then(|i| i.as_bytes(0))
                    .ok_or("预览已失效")?;
                let equal = path == row.source.path
                    && fgui_render::decode_image(&path, [None, None]).is_some_and(|pixels| {
                        [pixels.width() as i32, pixels.height() as i32] == row.size
                            && pixels
                                .pixels()
                                .zip(preview.chunks_exact(4))
                                .all(|(p, b)| [p[2], p[1], p[0], p[3]] == b)
                    });
                if !equal {
                    return Err(format!("源图已变化：{}，请重新打开", row.source.label));
                }
            }
            self.ws.save_grids(&changes)
        })();
        match result {
            Ok(()) => {
                self.preview.key = None;
                self.preview.renderer = Default::default();
                self.status = format!("已保存 {} 张图片的九宫格", changes.len());
                self.close_grids(w, cx);
            }
            Err(err) => {
                self.batch_grids.as_mut().unwrap().error = err;
                cx.notify();
            }
        }
    }
    pub(in crate::desktop) fn batch_grids_view(&self, cx: &mut Context<Self>) -> Div {
        if self.adjusting_grid() {
            let b = self.batch_grids.as_ref().unwrap();
            if let Some(j) = b.editing {
                if let Some(Match::Review(_, choices)) = b.matched(j) {
                    if let Some(view) = self.comparison_view(j, choices, b.review(j), cx) {
                        return view;
                    }
                }
            }
            return self.grid_editor(cx);
        }
        let b = self.batch_grids.as_ref().unwrap();
        if let Some(a) = &b.audit {
            return self.quality_view(b, a, cx);
        }
        if b.slot.busy() {
            return div()
                .size_full()
                .bg(rgb(0x292c32))
                .text_color(rgb(0xe2e6eb))
                .flex()
                .items_center()
                .justify_center()
                .child("正在核对草稿、资源清单和源图…");
        }
        if b.matching.is_some() {
            return div()
                .size_full()
                .bg(rgb(0x292c32))
                .text_color(rgb(0xe2e6eb))
                .flex()
                .items_center()
                .justify_center()
                .gap_3()
                .child("正在逐图匹配预设…")
                .child(button("取消匹配").on_click(cx.listener(|s, _, _, cx| {
                    if let Some(b) = &mut s.batch_grids {
                        b.matching = None;
                        cx.notify();
                    }
                })));
        }
        let reviews = b.reviews();
        let pad = margins(b.input.read(cx).content.as_ref());
        let count = b.changes(cx).len();
        let mut bar = div().flex().items_center().flex_wrap().gap_2();
        for (label, auto) in [("统一边距", false), ("逐图推荐", true)] {
            bar = bar.child(
                button(label)
                    .debug_selector(move || format!("grids-{auto}"))
                    .when(
                        b.matches.is_none() && b.preset.is_none() && b.auto == auto,
                        |v| v.bg(rgb(0x37668c)),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Some(b) = &mut s.batch_grids {
                            b.clear_matching();
                            b.auto = auto;
                            b.preset = None;
                            b.error.clear();
                            b.remember(label, cx);
                            cx.notify();
                        }
                    })),
            );
        }
        bar = bar
            .child(
                button("逐图匹配预设")
                    .debug_selector(|| "grids-match".into())
                    .when(b.matches.is_some(), |v| v.bg(rgb(0x37668c)))
                    .on_click(cx.listener(|s, _, _, cx| s.match_grids(cx))),
            )
            .child(self.preset_button(cx));
        if b.matches.is_some() {
            bar = bar
                .child(
                    button(if b.review_only {
                        "显示全部"
                    } else {
                        "仅待复核"
                    })
                    .debug_selector(|| "grids-review".into())
                    .when(b.review_only, |v| v.bg(rgb(0x37668c)))
                    .on_click(cx.listener(|s, _, _, cx| {
                        if let Some(b) = s.batch_grids.as_mut() {
                            if b.review_only || b.reviews() > 0 {
                                b.review_only = !b.review_only;
                                b.scroll.set_offset(Default::default());
                                cx.notify();
                            }
                        }
                    })),
                )
                .child(format!("待复核 {reviews} 张 · 未确认跳过"));
        }
        if let Some((name, pr)) = &b.preset {
            bar = bar.child(
                div()
                    .max_w(px(320.))
                    .truncate()
                    .text_color(rgb(0x8edac8))
                    .child(format!(
                        "{} · {}",
                        name,
                        if pr.reference.is_some() {
                            "比例边距"
                        } else {
                            "像素边距"
                        }
                    )),
            );
        } else if !b.auto && b.matches.is_none() {
            bar = bar
                .child("左,上,右,下")
                .child(div().w(px(160.)).child(b.input.clone()));
        }
        for (label, on) in [("全选", true), ("全不选", false)] {
            if b.review_only {
                break;
            }
            bar = bar.child(button(label).on_click(cx.listener(move |s, _, _, cx| {
                if let Some(b) = &mut s.batch_grids {
                    for r in &mut b.rows {
                        r.checked = on;
                    }
                    b.remember(label, cx);
                    cx.notify();
                }
            })));
        }
        if !b.review_only && !b.loading {
            bar = bar.child(
                button("质量检查")
                    .debug_selector(|| "grids-quality".into())
                    .on_click(cx.listener(|s, _, w, cx| {
                        w.focus(&s.canvas_focus);
                        s.start_quality(cx);
                    })),
            );
        }
        let mut list = div()
            .id("grid-rows")
            .track_scroll(&b.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        for (j, row) in b.rows.iter().enumerate() {
            if b.review_only && !b.review(j) {
                continue;
            }
            let grid = b.change(j, pad);
            let review = row.custom.is_none() && matches!(b.matched(j), Some(Match::Review(..)));
            let chosen = row.checked && grid.is_ok();
            let mut line = div()
                .flex()
                .flex_none()
                .gap_3()
                .items_center()
                .h(px(134.))
                .bg(rgb(if chosen { 0x263847 } else { 0x25292e }))
                .rounded_sm()
                .p_2();
            let mut check = button(if review && row.checked {
                "待复核"
            } else if chosen {
                "已勾选"
            } else if grid.is_ok() || review {
                "勾选"
            } else {
                "跳过"
            })
            .id(("grid-mark", j))
            .debug_selector(move || format!("grid-mark-{j}"));
            if grid.is_ok() || review {
                check = check.on_click(cx.listener(move |s, _, _, cx| {
                    if let Some(b) = s.batch_grids.as_mut() {
                        b.rows[j].checked = !b.rows[j].checked;
                        b.remember("图片勾选", cx);
                        if b.review_only && b.reviews() == 0 {
                            b.review_only = false;
                        }
                        cx.notify();
                    }
                }));
            } else {
                check = check.opacity(0.45);
            }
            let caption = grid.map(nine::describe).unwrap_or_else(|e| e.into());
            let caption = if row.custom.is_some() {
                format!("已微调 · {caption}")
            } else if review {
                format!("待复核 · {caption}")
            } else {
                caption
            };
            line = line.child(check).child(
                div()
                    .w(px(236.))
                    .min_w_0()
                    .child(div().truncate().child(row.source.label.clone()))
                    .child(format!("{} × {}", row.size[0], row.size[1]))
                    .when(row.custom.is_none(), |v| {
                        if let Some(Match::Ready(name, _)) = b.matched(j) {
                            v.child(
                                div()
                                    .truncate()
                                    .text_color(rgb(0xbfd4e4))
                                    .child(format!("匹配：{name}")),
                            )
                        } else {
                            v
                        }
                    })
                    .child(
                        div()
                            .text_color(rgb(if grid.is_ok() { 0x8edac8 } else { 0xffc788 }))
                            .child(caption),
                    ),
            );
            if let Some(img) = &row.image {
                let mut actions = div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .flex_none()
                    .w(px(78.))
                    .child(
                        button(if review { "复核" } else { "微调" })
                            .id(("grid-adjust", j))
                            .debug_selector(move || format!("grid-adjust-{j}"))
                            .on_click(cx.listener(move |s, _, w, cx| s.adjust_grid(j, w, cx))),
                    );
                if row.custom.is_some() {
                    actions = actions.child(
                        button("跟随批量")
                            .id(("grid-reset", j))
                            .debug_selector(move || format!("grid-reset-{j}"))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if let Some(b) = s.batch_grids.as_mut() {
                                    b.rows[j].custom = None;
                                    b.remember("跟随批量", cx);
                                    cx.notify();
                                }
                            })),
                    );
                }
                line = line.child(actions);

                let frame = img.clone();
                let src = row.size;
                let target = [src[0] * 2, src[1]];
                line = line.child(
                    div()
                        .id(("grid-original", j))
                        .debug_selector(move || format!("grid-original-{j}"))
                        .cursor_pointer()
                        .on_click(cx.listener(move |s, _, w, cx| s.adjust_grid(j, w, cx)))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .bg(rgb(0x181c20))
                        .child(
                            gpui::canvas(
                                |_, _, _| (),
                                move |a, _, w, _| {
                                    let _ = w.paint_image(
                                        nine::fit(a, src),
                                        Default::default(),
                                        frame,
                                        0,
                                        false,
                                    );
                                },
                            )
                            .size_full(),
                        ),
                );
                let frame = img.clone();
                line = line.child(
                    div()
                        .id(("grid-stretched", j))
                        .debug_selector(move || format!("grid-stretched-{j}"))
                        .cursor_pointer()
                        .on_click(cx.listener(move |s, _, w, cx| s.adjust_grid(j, w, cx)))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .bg(rgb(0x181c20))
                        .child(
                            gpui::canvas(
                                |_, _, _| (),
                                move |a, _, w, _| {
                                    if let Ok(g) = grid {
                                        nine::paint_slices(
                                            w,
                                            nine::fit(a, target),
                                            &frame,
                                            src,
                                            target,
                                            g,
                                        );
                                    }
                                },
                            )
                            .size_full(),
                        ),
                );
            }
            list = list.child(line);
        }
        div()
            .size_full()
            .track_focus(&self.canvas_focus)
            .capture_key_down(
                cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| s.history_key(e, w, cx)),
            )
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    s.close_grids(w, cx);
                    cx.stop_propagation();
                }
            }))
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .bg(rgb(0x292c32))
            .text_sm()
            .text_color(rgb(0xe2e6eb))
            .child("批量九宫格   /   点击原图或拉伸图微调，已微调项优先于批量设置")
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .child(self.history_bar(b, cx))
                    .child(self.draft_buttons(b, cx))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xbfd4e4))
                            .child(b.auto_message()),
                    ),
            )
            .child(bar)
            .child(list)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(if b.loading {
                        "正在分析图片…".to_owned()
                    } else if !b.error.is_empty() {
                        b.error.clone()
                    } else if b.review_only {
                        "点击复核并应用，或显示全部后保存。未复核项不写入。".into()
                    } else {
                        format!(
                            "共 {} 张 · 将写入 {} 张 · 仅保存勾选且有效的变更到 package.xml",
                            b.rows.len(),
                            count
                        )
                    }))
                    .child(
                        button("取消")
                            .debug_selector(|| "grids-cancel".into())
                            .on_click(cx.listener(|s, _, w, cx| s.close_grids(w, cx))),
                    )
                    .child(
                        primary(if b.review_only {
                            "返回全部"
                        } else {
                            "保存勾选"
                        })
                        .debug_selector(|| "grids-save".into())
                        .when(count == 0 && !b.review_only, |d| d.opacity(0.4))
                        .on_click(cx.listener(|s, _, w, cx| {
                            if let Some(b) = s.batch_grids.as_mut().filter(|b| b.review_only) {
                                b.review_only = false;
                                cx.notify();
                            } else {
                                s.save_batch_grids(w, cx);
                            }
                        })),
                    ),
            )
    }
    #[cfg(test)]
    pub(in crate::desktop) fn grid_changes(&self, cx: &App) -> Vec<(usize, Grid)> {
        self.batch_grids.as_ref().unwrap().changes(cx)
    }
}

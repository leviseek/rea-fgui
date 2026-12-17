//! Stream one replacement at a time and retain only scores and grids.
use super::*;
use crate::desktop::pickers::assist::compare::seams::counts;
#[derive(Clone, Copy)]
struct Candidate {
    mode: usize,
    grid: Grid,
    risks: [usize; 3],
}
impl Candidate {
    fn total(self) -> usize {
        self.risks.iter().sum()
    }
}
pub(in crate::desktop::pickers::batch::draft::manager::conflicts) struct Advice {
    best: Option<Candidate>,
    reason: &'static str,
    eligible: bool,
    detail: String,
}
impl Advice {
    fn skip(reason: &'static str) -> Self {
        Self {
            best: None,
            reason,
            eligible: false,
            detail: String::new(),
        }
    }
    fn describe(&self) -> String {
        if let Some(best) = self.best {
            format!(
                "{} · {} {} · {}",
                self.reason,
                LABELS[best.mode],
                nine::describe(best.grid),
                self.detail
            )
        } else {
            self.reason.into()
        }
    }
}
struct Job {
    path: PathBuf,
    hash: u64,
    old: [i32; 2],
    size: [i32; 2],
    src: Option<Grid>,
    protected: bool,
}
impl Job {
    fn run(self) -> Advice {
        if stamp(&self.path).ok() != Some(self.hash) {
            return Advice::skip("源图已变化，请重新核对");
        }
        let Some(pixels) = fgui_render::decode_image(&self.path, [None, None]) else {
            return Advice::skip("新图不可读");
        };
        let [w, h] = self.size;
        if pixels.dimensions() != (w as u32, h as u32) || stamp(&self.path).ok() != Some(self.hash)
        {
            return Advice::skip("图片已变化，请重新核对");
        }
        let bytes = pixels.as_raw();
        let Some(a) = assist::analyze(bytes, self.size) else {
            return Advice::skip("全透明，需人工复核");
        };
        let opts = options(
            self.old,
            self.src,
            self.size,
            Some(nine::center(a.suggestion)),
        );
        let mut ranks = Vec::new();
        let mut labels = Vec::new();
        for (mode, opt) in opts.into_iter().enumerate() {
            let Some(grid) = opt.ok().filter(|g| g[2] < w && g[3] < h) else {
                labels.push(format!("{} 不适用", LABELS[mode]));
                continue;
            };
            let risks = [[w * 2, h], [w, h * 2], [w * 2, h * 2]]
                .map(|dst| counts(bytes, self.size, dst, grid).iter().sum());
            let candidate = Candidate { mode, grid, risks };
            labels.push(format!("{} {}", LABELS[mode], candidate.total()));
            ranks.push(candidate);
        }
        let [ow, oh] = self.old;
        let proportional =
            ow > 0 && oh > 0 && i64::from(ow) * i64::from(h) == i64::from(oh) * i64::from(w);
        ranks.sort_by_key(|v| (v.total(), !(proportional && v.mode == 1), v.mode));
        let Some(&best) = ranks.first() else {
            return Advice::skip("无可检测方案，请手动复核");
        };
        let tie = ranks
            .iter()
            .any(|v| v.grid != best.grid && v.total() == best.total());
        let why = if self.protected {
            Some("原有微调或其他冲突，请复核")
        } else if best.total() != 0 {
            Some("仍有疑似接缝，请复核")
        } else if self.src.is_none() {
            Some("缺少原切线，请复核")
        } else if tie && !(proportional && best.mode == 1) {
            Some("不同切法同分，请复核")
        } else {
            None
        };
        Advice {
            best: Some(best),
            eligible: why.is_none(),
            reason: why.unwrap_or("推荐"),
            detail: labels.join(" / "),
        }
    }
}
impl Line {
    fn ready(&self) -> bool {
        self.needs_migration() && self.advice.as_ref().is_some_and(|v| v.eligible)
    }
    pub(in crate::desktop::pickers::batch::draft::manager::conflicts) fn unresolved(&self) -> bool {
        self.needs_migration() && !self.ready()
    }
    pub(in crate::desktop::pickers::batch::draft::manager::conflicts) fn recommendation(
        &self,
    ) -> Option<String> {
        self.advice
            .as_ref()
            .filter(|_| self.needs_migration())
            .map(Advice::describe)
    }
}
impl Editor {
    fn assess_migrations(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.grid_manager.as_ref().filter(|m| m.worker.is_none()) else {
            return;
        };
        let Some(r) = m.review.as_ref() else {
            return;
        };
        let saved = &m.rows[r.task].value;
        let mut jobs = Vec::new();
        for (j, line) in r
            .lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.needs_migration())
        {
            let Some((index, ((id, _, size, _, hash), _, _))) = &line.entry else {
                continue;
            };
            let Some(e) = self
                .ws
                .entries
                .get(*index)
                .filter(|e| e.path == line.now && e.id == *id)
            else {
                continue;
            };
            let pkg = &self.ws.project.packages[e.package];
            jobs.push((
                j,
                Job {
                    path: pkg.resource_file(&pkg.info.resources[e.resource]),
                    hash: *hash,
                    size: *size,
                    old: line.original_size,
                    src: original(saved, j, line.original_size, line.original_custom),
                    protected: line.original_custom.is_some() || line.reason != "尺寸变化",
                },
            ));
        }
        if jobs.is_empty() {
            return;
        }
        let m = self.grid_manager.as_mut().unwrap();
        m.review.as_mut().unwrap().error = format!("正在比较 {} 张图片的三向拉伸效果…", jobs.len());
        m.worker = Some(cx.spawn(async move |this, cx| {
            let results = cx
                .background_executor()
                .spawn(async move {
                    jobs.into_iter()
                        .map(|(j, job)| (j, job.run()))
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if let Some(m) = &mut s.grid_manager {
                    m.worker = None;
                    if let Some(r) = &mut m.review {
                        r.error.clear();
                        r.only_risky = false;
                        for line in &mut r.lines {
                            line.advice = None;
                        }
                        for (j, result) in results {
                            r.lines[j].advice = Some(result);
                        }
                        cx.notify();
                    }
                }
            });
        }));
        cx.notify();
    }
    pub(in crate::desktop::pickers::batch::draft::manager::conflicts) fn bulk_controls(
        &self,
        r: &Review,
        cx: &mut Context<Self>,
    ) -> Div {
        let ready = r.lines.iter().filter(|l| l.ready()).count();
        let pending = r.lines.iter().filter(|l| l.unresolved()).count();
        let analyzed = r.lines.iter().any(|l| l.advice.is_some());
        let mut bar = div().flex().items_center().flex_wrap().gap_2();
        if ready + pending > 0 {
            bar = bar.child(
                button("批量评估迁移")
                    .debug_selector(|| "migration-assess".into())
                    .on_click(cx.listener(|s, _, _, cx| s.assess_migrations(cx))),
            );
        }
        if analyzed {
            bar = bar.child(format!("可批量采用 {ready} 张 · 待复核 {pending} 张"));
            if ready > 0 && !r.only_risky {
                bar = bar.child(
                    primary("采用推荐")
                        .debug_selector(|| "migration-accept".into())
                        .on_click(cx.listener(|s, _, _, cx| {
                            if let Some(r) = s.grid_manager.as_mut().and_then(|m| m.review.as_mut())
                            {
                                for l in r.lines.iter_mut().filter(|l| l.ready()) {
                                    if let (Some(v), Some((_, (_, _, custom)))) =
                                        (l.advice.as_ref().and_then(|a| a.best), l.entry.as_mut())
                                    {
                                        *custom = Some(v.grid);
                                        l.migrated = true;
                                        l.chosen = true;
                                        l.reason = format!("已采用{}", LABELS[v.mode]);
                                    }
                                }
                                cx.notify();
                            }
                        })),
                );
            }
            if pending > 0 || r.only_risky {
                bar = bar.child(
                    button(if r.only_risky {
                        "显示全部"
                    } else {
                        "仅待复核"
                    })
                    .debug_selector(|| "migration-filter".into())
                    .on_click(cx.listener(|s, _, _, cx| {
                        if let Some(r) = s.grid_manager.as_mut().and_then(|m| m.review.as_mut()) {
                            r.only_risky = !r.only_risky;
                            cx.notify();
                        }
                    })),
                );
            }
            bar = bar.child(
                div()
                    .text_xs()
                    .text_color(rgb(0xbfd4e4))
                    .child("数字为三向疑似接缝总数。同比例换图且零接缝同分时优先等比例。"),
            );
        }
        bar
    }
    #[cfg(test)]
    pub(in crate::desktop) fn migration_counts(&self) -> (usize, usize, usize) {
        let r = self.grid_manager.as_ref().unwrap().review.as_ref().unwrap();
        (
            r.lines.iter().filter(|l| l.ready()).count(),
            r.lines.iter().filter(|l| l.unresolved()).count(),
            r.lines.iter().filter(|l| l.chosen).count(),
        )
    }
}

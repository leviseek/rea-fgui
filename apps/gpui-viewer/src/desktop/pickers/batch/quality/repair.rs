//! Local search over the four cut lines. A plan is isolated from the batch until
//! accepted; reports and candidate grids refer to the immutable batch image snapshot.
use super::*;

#[derive(Clone, Copy)]
struct Fix {
    index: usize,
    original: Grid,
    proposed: Grid,
    before: Report,
    after: Report,
    manual: bool,
}
impl Fix {
    fn bulk(self) -> bool {
        !self.manual
            && self.after.score().0 == 0
            && self.distance() <= 2
            && margins_shift(self.original, self.proposed)
                .iter()
                .all(|&v| v <= 1)
    }
    fn distance(self) -> i32 {
        margins_shift(self.original, self.proposed).iter().sum()
    }
}
fn margins_shift([x, y, w, h]: Grid, [l, t, u, v]: Grid) -> Grid {
    [l - x, t - y, x + w - l - u, y + h - t - v]
}
fn improves(before: Report, after: Report) -> bool {
    after.score().0 < before.score().0
        && after
            .modes
            .iter()
            .zip(before.modes)
            .all(|(new, old)| new[0] <= old[0] && new[1] <= old[1])
}
// Keep the fixed borders intact. Move each edge inward by at most three pixels,
// preserving at least half of the original stretchable span on each axis.
fn search(mut best: Fix, mut measure: impl FnMut(Grid) -> Option<Report>) -> Option<Fix> {
    let original = best.original;
    for _ in 0..4 {
        let start = best;
        let shift = margins_shift(original, start.proposed);
        for side in 0..4 {
            if shift[side] != 0 {
                continue;
            }
            let axis = side % 2;
            for n in 1..=3 {
                let mut g = start.proposed;
                if side < 2 {
                    g[side] += n;
                }
                g[axis + 2] -= n;
                if g[axis + 2] < (original[axis + 2] + 1) / 2 {
                    break;
                }
                let Some(after) = measure(g) else {
                    continue;
                };
                if !improves(start.after, after) {
                    continue;
                }
                let option = Fix {
                    proposed: g,
                    after,
                    ..start
                };
                if (after.score(), option.distance()) < (best.after.score(), best.distance()) {
                    best = option;
                }
                if after.score().0 == 0 {
                    break;
                }
            }
        }
        if best.proposed == start.proposed || best.after.score().0 == 0 {
            break;
        }
    }
    (best.proposed != original).then_some(best)
}
#[derive(Default)]
pub(super) struct Plan {
    task: Option<gpui::Task<()>>,
    fixes: Vec<Fix>,
    inspected: usize,
    error: String,
}
impl Plan {
    fn ready(&self) -> usize {
        self.fixes.iter().filter(|f| f.bulk()).count()
    }
}
impl Editor {
    pub(super) fn start_repair(&mut self, cx: &mut Context<Self>) {
        let Some(b) = self.batch_grids.as_ref() else {
            return;
        };
        let Some(a) = b
            .audit
            .as_ref()
            .filter(|a| a.task.is_none() && a.plan.is_none())
        else {
            return;
        };
        let pad = margins(b.input.read(cx).content.as_ref());
        let work = a
            .rows
            .iter()
            .filter(|e| e.risk())
            .filter_map(|e| {
                let index = e.index;
                let row = &b.rows[index];
                let before = e.result.ok()?;
                let original = b.proposal(index, pad).ok()?;
                Some((
                    Fix {
                        index,
                        original,
                        proposed: original,
                        before,
                        after: before,
                        manual: row.custom.is_some(),
                    },
                    row.image.clone()?,
                    row.size,
                ))
            })
            .collect::<Vec<_>>();
        if work.is_empty() {
            return;
        }
        let inspected = work.len();
        let token = b.input.clone();
        let task = cx.spawn(async move |this, cx| {
            let fixes = cx
                .background_executor()
                .spawn(async move {
                    work.into_iter()
                        .filter_map(|(seed, img, size)| {
                            search(seed, |g| Report::measure(&img, size, g).ok())
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if let Some(plan) = s
                    .batch_grids
                    .as_mut()
                    .filter(|b| b.input == token)
                    .and_then(|b| b.audit.as_mut())
                    .and_then(|a| a.plan.as_mut())
                {
                    plan.fixes = fixes;
                    plan.task = None;
                    cx.notify();
                }
            });
        });
        self.batch_grids
            .as_mut()
            .unwrap()
            .audit
            .as_mut()
            .unwrap()
            .plan = Some(Plan {
            task: Some(task),
            inspected,
            ..Default::default()
        });
        cx.notify();
    }
    fn end_repair(&mut self, cx: &mut Context<Self>) {
        if let Some(a) = self.batch_grids.as_mut().and_then(|b| b.audit.as_mut()) {
            a.plan = None;
            cx.notify();
        }
    }
    fn adopt_repair(&mut self, single: Option<usize>, cx: &mut Context<Self>) {
        let Some(b) = self.batch_grids.as_mut() else {
            return;
        };
        let Some(plan) = b
            .audit
            .as_ref()
            .and_then(|a| a.plan.as_ref())
            .filter(|p| p.task.is_none())
        else {
            return;
        };
        let selected = plan
            .fixes
            .iter()
            .copied()
            .filter(|f| single.map_or_else(|| f.bulk(), |j| f.index == j))
            .collect::<Vec<_>>();
        if selected.is_empty() {
            return;
        }
        let pad = margins(b.input.read(cx).content.as_ref());
        if selected.iter().any(|f| {
            !b.rows[f.index].checked
                || b.proposal(f.index, pad) != Ok(f.original)
                || b.rows[f.index].custom.is_some() != f.manual
        }) {
            b.audit.as_mut().unwrap().plan.as_mut().unwrap().error =
                "切线或勾选已变化，请返回后重新检查".into();
            cx.notify();
            return;
        }
        let audit = b.audit.as_mut().unwrap();
        for f in &selected {
            b.rows[f.index].custom = Some(f.proposed);
            if let Some(row) = audit.rows.iter_mut().find(|r| r.index == f.index) {
                row.result = Ok(f.after);
            }
        }
        audit.sort();
        let plan = audit.plan.as_mut().unwrap();
        plan.fixes
            .retain(|f| !selected.iter().any(|v| v.index == f.index));
        plan.inspected -= selected.len();
        if plan.fixes.is_empty() {
            audit.plan = None;
        }
        b.remember(
            if single.is_some() {
                "单张修复"
            } else {
                "批量修复"
            },
            cx,
        );
        cx.notify();
    }
    pub(super) fn repair_view(&self, b: &Batch, plan: &Plan, cx: &mut Context<Self>) -> Div {
        let busy = plan.task.is_some();
        let ready = plan.ready();
        let mut bar = div().flex().flex_wrap().gap_2().items_center().child(
            button(if busy {
                "取消搜索"
            } else {
                "返回质量检查"
            })
            .debug_selector(|| "repair-back".into())
            .on_click(cx.listener(|s, _, _, cx| s.end_repair(cx))),
        );
        if !busy {
            bar = bar.child(format!(
                "可改善 {} 张 · 未找到更优切线 {} 张",
                plan.fixes.len(),
                plan.inspected - plan.fixes.len()
            ));
            if ready > 0 {
                bar = bar
                    .child(
                        primary("批量采用")
                            .debug_selector(|| "repair-bulk".into())
                            .on_click(cx.listener(|s, _, _, cx| s.adopt_repair(None, cx))),
                    )
                    .child(format!("符合条件 {ready} 张"));
            }
        }
        let mut list = div()
            .id("repair-rows")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_3();
        if busy {
            list = list.child("正在检查原切线附近的拉伸效果…");
        } else if plan.fixes.is_empty() {
            list = list
                .child("附近没有找到能减少接缝且各方向都不变差的切法。可返回质量检查手动修正。");
        }
        for f in &plan.fixes {
            let j = f.index;
            let row = &b.rows[j];
            let Some(frame) = row.image.as_ref() else {
                continue;
            };
            let src = row.size;
            let old = f.before.score().0;
            let new = f.after.score().0;
            let mut item = div()
                .flex_none()
                .flex()
                .flex_col()
                .gap_1()
                .bg(rgb(0x242930))
                .p_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(row.source.label.clone()),
                        )
                        .child(div().text_color(rgb(0x87dac5)).child(format!(
                            "疑似接缝 {old} → {new}  ·  减少 {:.0}%",
                            100. * (old - new) as f64 / old as f64
                        )))
                        .child(if f.manual {
                            "已微调 · 仅单张采用"
                        } else if f.bulk() {
                            "可批量采用"
                        } else {
                            "请逐张确认"
                        })
                        .child(
                            button("采用本张")
                                .id(("repair-one", j))
                                .debug_selector(move || format!("repair-one-{j}"))
                                .on_click(
                                    cx.listener(move |s, _, _, cx| s.adopt_repair(Some(j), cx)),
                                ),
                        ),
                );
            for (label, g, r) in [
                ("当前", f.original, f.before),
                ("建议", f.proposed, f.after),
            ] {
                let mut line = div().flex().items_center().gap_2().h(px(112.)).child(
                    div()
                        .flex()
                        .flex_col()
                        .w(px(196.))
                        .child(format!("{label} · {}", nine::describe(g)))
                        .child(r.label()),
                );
                for dst in targets(src) {
                    let image = frame.clone();
                    line = line.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .bg(rgb(0x171c22))
                            .child(
                                gpui::canvas(
                                    |_, _, _| (),
                                    move |area, _, w, _| {
                                        nine::paint_slices(
                                            w,
                                            nine::fit(area, dst),
                                            &image,
                                            src,
                                            dst,
                                            g,
                                        )
                                    },
                                )
                                .size_full(),
                            ),
                    );
                }
                item = item.child(line);
            }
            list = list.child(item);
        }
        div()
            .size_full()
            .track_focus(&self.canvas_focus)
            .capture_key_down(
                cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| s.history_key(e, w, cx)),
            )
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" {
                    s.end_repair(cx);
                    cx.stop_propagation();
                }
            }))
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .text_sm()
            .text_color(rgb(0xe2e6eb))
            .bg(rgb(0x292c32))
            .child("智能修复   /   对比横向、纵向、双向 2× 拉伸   ·   中心区 X,Y,宽,高")
            .child(self.history_bar(b, cx))
            .child(bar)
            .child("批量采用：三种预览均无疑似接缝，最多两条切线各内移 1 像素，跳过已微调图片。")
            .child(list)
            .child(if plan.error.is_empty() {
                "采用仅更新批量预览。返回列表后点击「保存勾选」写入资源清单。".to_owned()
            } else {
                plan.error.clone()
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn report(x: usize, y: usize) -> Report {
        Report {
            modes: [[x, 0], [0, y], [0, 0]],
        }
    }
    #[test]
    fn repair_does_not_trade_one_direction_for_another() {
        let original = [1, 1, 8, 8];
        let before = report(3, 0);
        let f = Fix {
            index: 0,
            original,
            proposed: original,
            before,
            after: before,
            manual: false,
        };
        assert!(search(f, |_| Some(report(0, 1))).is_none());
        let partial = search(f, |_| Some(report(1, 0))).unwrap();
        assert!(!partial.bulk());
        let far = search(f, |g| (g[0] == 4).then_some(report(0, 0))).unwrap();
        assert!(!far.bulk());
        let close = search(f, |_| Some(report(0, 0))).unwrap();
        assert!(close.bulk());
        assert!(!Fix {
            manual: true,
            ..close
        }
        .bulk());
    }
}

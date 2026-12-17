//! A read-only inspection of the checked proposals. The batch owns the source frames;
//! only an explicit per-image adjustment can change a proposal while this view is open.
mod repair;
use super::*;
use crate::desktop::pickers::assist::compare::seams::counts;
use std::cmp::Reverse;

#[derive(Clone, Copy, Default)]
struct Report {
    modes: [[usize; 2]; 3],
}
fn targets([w, h]: [i32; 2]) -> [[i32; 2]; 3] {
    [[2 * w, h], [w, 2 * h], [2 * w, 2 * h]]
}
impl Report {
    fn measure(frame: &RenderImage, src: [i32; 2], g: Grid) -> Result<Self, &'static str> {
        if g[2] == src[0] || g[3] == src[1] {
            return Err("中心区占满一轴，整图缩放");
        }
        let pixels = frame.as_bytes(0).ok_or("像素不可用")?;
        Ok(Self {
            modes: targets(src).map(|target| counts(pixels, src, target, g)),
        })
    }
    fn totals(self) -> [usize; 3] {
        self.modes.map(|[alpha, color]| alpha + color)
    }
    fn score(self) -> (usize, usize) {
        (
            self.totals().iter().sum(),
            self.modes.iter().map(|m| m[0]).sum(),
        )
    }
    fn worst(self) -> usize {
        let n = self.totals();
        (0..3)
            .max_by_key(|&i| (n[i], self.modes[i][0], Reverse(i)))
            .unwrap()
    }
    fn label(self) -> String {
        let [x, y, xy] = self.totals();
        format!("横 {x}  ·  纵 {y}  ·  双向 {xy}")
    }
}
struct Entry {
    index: usize,
    result: Result<Report, &'static str>,
}
impl Entry {
    fn risk(&self) -> bool {
        self.result.is_ok_and(|r| r.score().0 > 0)
    }
}
#[derive(Default)]
pub(super) struct Audit {
    plan: Option<repair::Plan>,
    pub(super) task: Option<gpui::Task<()>>,
    rows: Vec<Entry>,
    only: bool,
    by_risk: bool,
}
impl Audit {
    fn sort(&mut self) {
        if self.by_risk {
            self.rows.sort_by_key(|e| {
                (
                    Reverse(e.result.map_or((0, 0), Report::score)),
                    e.result.is_err(),
                    e.index,
                )
            });
        } else {
            self.rows.sort_by_key(|e| e.index);
        }
    }
    fn visible(&self) -> impl Iterator<Item = &Entry> {
        self.rows.iter().filter(|e| !self.only || e.risk())
    }
    pub(super) fn neighbor(&self, j: usize, forward: bool) -> Option<usize> {
        let order: Vec<_> = self
            .visible()
            .filter(|e| e.risk())
            .map(|e| e.index)
            .collect();
        let i = order.iter().position(|&v| v == j)?;
        let len = order.len();
        (len > 1).then(|| {
            order[if forward {
                (i + 1) % len
            } else {
                (i + len - 1) % len
            }]
        })
    }
    pub(super) fn update(&mut self, j: usize, row: &Row) {
        if let (Some(g), Some(frame), Some(e)) = (
            row.custom,
            row.image.as_ref(),
            self.rows.iter_mut().find(|e| e.index == j),
        ) {
            e.result = Report::measure(frame, row.size, g);
            self.sort();
        }
    }
    pub(super) fn target(&self, j: usize, size: [i32; 2]) -> Option<[i32; 2]> {
        let r = self.rows.iter().find(|e| e.index == j)?.result.ok()?;
        Some(targets(size)[r.worst()].map(|v| v.min(65536)))
    }
    pub(super) fn hint(&self) -> String {
        format!(
            "质量检查 · 尚有 {} 张疑似异常",
            self.rows.iter().filter(|e| e.risk()).count()
        )
    }
}
impl Editor {
    pub(super) fn start_quality(&mut self, cx: &mut Context<Self>) {
        let Some(b) = self.batch_grids.as_mut().filter(|b| {
            !b.loading
                && b.matching.is_none()
                && b.audit.is_none()
                && !b.review_only
                && b.editing.is_none()
        }) else {
            return;
        };
        let pad = margins(b.input.read(cx).content.as_ref());
        let token = b.input.clone();
        let tasks = b
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.checked)
            .map(|(i, row)| (i, row.size, row.image.clone(), b.proposal(i, pad)))
            .collect::<Vec<_>>();
        if tasks.is_empty() {
            b.error = "请先勾选需要检查的图片".into();
            cx.notify();
            return;
        }
        b.error.clear();
        let task = cx.spawn(async move |this, cx| {
            let rows = cx
                .background_executor()
                .spawn(async move {
                    tasks
                        .into_iter()
                        .map(|(index, size, image, proposal)| {
                            let result = proposal.and_then(|g| {
                                Report::measure(image.as_deref().ok_or("图片不可用")?, size, g)
                            });
                            Entry { index, result }
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if let Some(a) = s
                    .batch_grids
                    .as_mut()
                    .filter(|b| b.input == token)
                    .and_then(|b| b.audit.as_mut())
                {
                    a.rows = rows;
                    a.sort();
                    a.task = None;
                    cx.notify();
                }
            });
        });
        b.audit = Some(Audit {
            task: Some(task),
            by_risk: true,
            ..Default::default()
        });
        cx.notify();
    }
    pub(in crate::desktop::pickers) fn checking_grid(&self) -> bool {
        self.batch_grids.as_ref().is_some_and(|b| b.audit.is_some())
    }
    pub(super) fn quality_view(&self, b: &Batch, a: &Audit, cx: &mut Context<Self>) -> Div {
        if let Some(plan) = &a.plan {
            return self.repair_view(b, plan, cx);
        }
        let busy = a.task.is_some();
        let mut bar = div().flex().flex_wrap().gap_2().items_center().child(
            button(if busy {
                "取消检查"
            } else {
                "返回批量列表"
            })
            .debug_selector(|| "quality-back".into())
            .on_click(cx.listener(|s, _, w, cx| {
                if let Some(b) = &mut s.batch_grids {
                    b.audit = None;
                    w.focus(&s.canvas_focus);
                    cx.notify();
                }
            })),
        );
        let checked = a.rows.iter().filter(|e| e.result.is_ok()).count();
        let risk = a.rows.iter().filter(|e| e.risk()).count();
        if !busy {
            bar = bar.child(format!(
                "勾选 {} 张  ·  疑似异常 {risk}  ·  未见明显接缝 {}  ·  未检测 {}",
                a.rows.len(),
                checked - risk,
                a.rows.len() - checked
            ));
            for (id, label, active) in [
                ("quality-risk", "仅看异常", a.only),
                ("quality-sort", "风险优先", a.by_risk),
            ] {
                bar = bar.child(
                    button(label)
                        .debug_selector(move || id.into())
                        .when(active, |v| v.bg(rgb(0x37668c)))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if let Some(a) = s.batch_grids.as_mut().and_then(|b| b.audit.as_mut()) {
                                if id == "quality-risk" {
                                    a.only = !a.only;
                                } else {
                                    a.by_risk = !a.by_risk;
                                    a.sort();
                                }
                                cx.notify();
                            }
                        })),
                );
            }
        }
        if !busy && risk > 0 {
            bar = bar.child(
                primary("智能修复")
                    .debug_selector(|| "quality-repair".into())
                    .on_click(cx.listener(|s, _, _, cx| s.start_repair(cx))),
            );
        }
        let mut list = div()
            .id("quality-results")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        if busy {
            list = list.child("正在检查横向、纵向和双向两倍拉伸…");
        } else if a.only && risk == 0 {
            list = list.child("没有检测到疑似接缝。关闭「仅看异常」可查看全部结果。");
        }
        let pad = margins(b.input.read(cx).content.as_ref());
        for entry in a.visible() {
            let j = entry.index;
            let row = &b.rows[j];
            let danger = entry.risk();
            let mut line = div()
                .flex()
                .flex_none()
                .items_center()
                .gap_3()
                .p_2()
                .h(px(108.))
                .bg(rgb(if danger { 0x3b2e28 } else { 0x242930 }));
            let mut info = div()
                .w(px(222.))
                .flex_none()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().truncate().child(row.source.label.clone()));
            if let (Ok(r), Some(frame), Ok(g)) = (entry.result, &row.image, b.proposal(j, pad)) {
                let (total, alpha) = r.score();
                info = info.child(r.label()).child(
                    div()
                        .text_color(rgb(if danger { 0xffbd82 } else { 0x87dac5 }))
                        .child(if danger {
                            format!("透明 {alpha}  ·  纹理 {}", total - alpha)
                        } else {
                            "未见明显接缝".to_owned()
                        }),
                );
                line = line.child(info);
                for target in targets(row.size) {
                    let img = frame.clone();
                    let src = row.size;
                    line = line.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .bg(rgb(0x191d22))
                            .child(
                                gpui::canvas(
                                    |_, _, _| (),
                                    move |area, _, w, _| {
                                        nine::paint_slices(
                                            w,
                                            nine::fit(area, target),
                                            &img,
                                            src,
                                            target,
                                            g,
                                        );
                                    },
                                )
                                .size_full(),
                            ),
                    );
                }
                if danger {
                    line = line.child(
                        button("修正")
                            .id(("quality-fix", j))
                            .debug_selector(move || format!("quality-fix-{j}"))
                            .on_click(cx.listener(move |s, _, w, cx| s.adjust_grid(j, w, cx))),
                    );
                } else {
                    line = line.child(div().w(px(54.)));
                }
            } else {
                line = line.child(info).child(format!(
                    "未检测 · {}",
                    entry.result.err().unwrap_or("请返回列表检查参数")
                ));
            }
            list = list.child(line);
        }
        div().size_full().track_focus(&self.canvas_focus).capture_key_down(cx.listener(|s,e:&gpui::KeyDownEvent,w,cx|s.history_key(e,w,cx))).on_key_down(cx.listener(|s,e:&gpui::KeyDownEvent,_,cx|{if e.keystroke.key=="escape"{if let Some(b)=&mut s.batch_grids{b.audit=None;cx.stop_propagation();cx.notify();}}})).flex().flex_col().p_4().gap_3().text_sm().bg(rgb(0x292c32)).text_color(rgb(0xe2e6eb))
            .child("九宫格质量检查   /   横向、纵向、双向 2×   ·   按三种预览的疑似接缝总数排序，同数时透明接缝优先")
            .child(self.history_bar(b,cx)).child(bar).child(list).child("应用修正后自动复查。采样结果仅供参考，返回批量列表后统一保存。")
    }
    #[cfg(test)]
    pub(in crate::desktop) fn quality_rows(&self) -> Vec<(usize, Option<[usize; 3]>)> {
        self.batch_grids
            .as_ref()
            .unwrap()
            .audit
            .as_ref()
            .unwrap()
            .visible()
            .map(|e| (e.index, e.result.ok().map(Report::totals)))
            .collect()
    }
}

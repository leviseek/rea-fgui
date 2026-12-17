//! Inspect only the selected replacement. Saved paths are labels, never read targets.
use super::*;
mod bulk;
pub(super) use bulk::Advice;

pub(super) struct Preview {
    index: usize,
    frame: Arc<RenderImage>,
    size: [i32; 2],
    options: [Result<Grid, &'static str>; 3],
}
fn options(
    old: [i32; 2],
    src: Option<Grid>,
    new: [i32; 2],
    suggestion: Option<Grid>,
) -> [Result<Grid, &'static str>; 3] {
    let convert = |relative: bool| {
        let grid = src.ok_or("原草稿没有记录有效切线")?;
        let [x, y, r, b] = valid_edges(&nine::describe(grid), old).ok_or("旧图切线无效")?;
        NinePreset {
            insets: [x, y, old[0] - r, old[1] - b],
            reference: relative.then_some(old),
        }
        .grid(new)
    };
    [
        convert(false),
        convert(true),
        suggestion.ok_or("全透明或没有可用推荐"),
    ]
}
// v1 checkpoints originally stored only overrides. Recover deterministic modes from
// their saved parameters; pixel-derived modes require the saved resolved rectangle.
fn original(value: &Value, j: usize, size: [i32; 2], custom: Option<Grid>) -> Option<Grid> {
    if custom.is_some() {
        return custom;
    }
    if let Some(row) = value.get("resolved").and_then(|v| v.get(j)) {
        return serde_json::from_value(row.clone()).ok();
    }
    if value["auto"] == true || !value["library"].is_null() {
        return None;
    }
    let (insets, reference) = if value["preset"].is_null() {
        (margins(value["text"].as_str()?)?, None)
    } else {
        let (_, pad, base): (String, Grid, Option<[i32; 2]>) =
            serde_json::from_value(value["preset"].clone()).ok()?;
        (pad, base)
    };
    NinePreset { insets, reference }.grid(size).ok()
}
impl Editor {
    pub(super) fn open_migration(&mut self, j: usize, cx: &mut Context<Self>) {
        let Some(m) = self.grid_manager.as_ref().filter(|m| m.worker.is_none()) else {
            return;
        };
        let Some(review) = m.review.as_ref() else {
            return;
        };
        let Some(line) = review.lines.get(j) else {
            return;
        };
        let Some((index, ((_, _, size, _, hash), _, _))) = line.entry.as_ref() else {
            return;
        };
        let (size, hash) = (*size, *hash);
        let Some(e) = self.ws.entries.get(*index).filter(|e| e.path == line.now) else {
            return;
        };
        let pkg = &self.ws.project.packages[e.package];
        let path = pkg.resource_file(&pkg.info.resources[e.resource]);
        let old = line.original_size;
        let grid = original(&m.rows[review.task].value, j, old, line.original_custom);
        let m = self.grid_manager.as_mut().unwrap();
        m.review.as_mut().unwrap().error = "加载新图并分析切线…".into();
        m.worker = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    if stamp(&path)? != hash {
                        return Err("源图已变化，请返回后重新核对".to_owned());
                    }
                    let pixels =
                        fgui_render::decode_image(&path, [None, None]).ok_or("无法解码替换图片")?;
                    if pixels.dimensions() != (size[0] as u32, size[1] as u32)
                        || stamp(&path)? != hash
                    {
                        return Err("源图已变化，请重新核对".to_owned());
                    }
                    let suggestion =
                        assist::analyze(pixels.as_raw(), size).map(|a| nine::center(a.suggestion));
                    Ok(Preview {
                        index: j,
                        frame: render_image(pixels),
                        size,
                        options: options(old, grid, size, suggestion),
                    })
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                if let Some(m) = s.grid_manager.as_mut() {
                    m.worker = None;
                    if let Some(r) = m.review.as_mut() {
                        r.error.clear();
                        match result {
                            Ok(view) => r.preview = Some(view),
                            Err(e) => r.error = e,
                        }
                        cx.notify();
                    }
                }
            });
        }));
        cx.notify();
    }
    fn exit_migration(&mut self, choice: Option<usize>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(review) = self.grid_manager.as_mut().and_then(|m| m.review.as_mut()) else {
            return;
        };
        let Some(view) = review.preview.take() else {
            return;
        };
        let line = &mut review.lines[view.index];
        if let Some((k, g)) =
            choice.and_then(|k| view.options.get(k)?.as_ref().ok().map(|g| (k, *g)))
        {
            if let Some((_, (_, _, custom))) = line.entry.as_mut() {
                *custom = Some(g);
                line.chosen = true;
                line.migrated = true;
                line.reason = format!("已选{}", LABELS[k]);
            }
        }
        cx.drop_image(view.frame, Some(w));
        cx.notify();
    }
    pub(super) fn migration_view(&self, r: &Review, view: &Preview, cx: &mut Context<Self>) -> Div {
        let row = &r.lines[view.index];
        let [ow, oh] = row.original_size;
        let [nw, nh] = view.size;
        let mut cards = div().flex().flex_1().min_h_0().gap_3();
        for (k, label) in LABELS.iter().copied().enumerate() {
            let mut card = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .bg(rgb(0x242930))
                .p_3()
                .gap_2()
                .child(label);
            match view.options[k] {
                Err(reason) => card = card.child(div().text_color(rgb(0xffbe84)).child(reason)),
                Ok(grid) => {
                    card = card.child(format!("中心区 {}", nine::describe(grid)));
                    for (mode, caption) in ["新图切线", "横向 2×", "纵向 2×", "双向 2×"]
                        .into_iter()
                        .enumerate()
                    {
                        let target = [
                            if mode & 1 != 0 { nw * 2 } else { nw },
                            if mode & 2 != 0 { nh * 2 } else { nh },
                        ];
                        let frame = view.frame.clone();
                        let src = view.size;
                        card = card
                            .child(div().text_xs().text_color(rgb(0xbfd4e4)).child(caption))
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_hidden()
                                    .bg(rgb(0x161b21))
                                    .debug_selector(move || format!("migration-preview-{k}-{mode}"))
                                    .child(
                                        gpui::canvas(
                                            |_, _, _| (),
                                            move |area, _, w, _| {
                                                let rect = nine::fit(area, target);
                                                if mode == 0 {
                                                    let _ = w.paint_image(
                                                        rect,
                                                        Default::default(),
                                                        frame,
                                                        0,
                                                        false,
                                                    );
                                                    let [x, y, width, height] = grid;
                                                    nine::lines(
                                                        w,
                                                        rect,
                                                        src,
                                                        [x, y, x + width, y + height],
                                                        None,
                                                    );
                                                } else {
                                                    nine::paint_slices(
                                                        w, rect, &frame, src, target, grid,
                                                    );
                                                }
                                            },
                                        )
                                        .size_full(),
                                    ),
                            );
                    }
                    card = card.child(
                        primary("采用并纳入恢复")
                            .id(("migrate-use", k))
                            .debug_selector(move || format!("migrate-use-{k}"))
                            .on_click(
                                cx.listener(move |s, _, w, cx| s.exit_migration(Some(k), w, cx)),
                            ),
                    );
                }
            }
            cards = cards.child(card);
        }
        div()
            .size_full()
            .track_focus(&self.canvas_focus)
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .bg(rgb(0x292c32))
            .text_color(rgb(0xe2e6eb))
            .text_sm()
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    s.exit_migration(None, w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        button("返回冲突列表")
                            .debug_selector(|| "migrate-back".into())
                            .on_click(cx.listener(|s, _, w, cx| s.exit_migration(None, w, cx))),
                    )
                    .child(div().flex_1().truncate().child(format!(
                        "切线迁移   /   {}    {ow} × {oh} → {nw} × {nh}",
                        row.now
                    ))),
            )
            .child(cards)
            .child("采用后返回冲突列表，确认「恢复所选」后可继续微调。")
    }
}
const LABELS: [&str; 3] = ["固定边距", "等比例换算", "智能推荐"];
#[test]
fn migration_preserves_edges_and_skips_unavailable_modes() {
    let g = Some([3, 3, 7, 7]);
    let m = options([16, 16], g, [32, 24], None);
    assert_eq!(m[0], Ok([3, 3, 23, 15]));
    assert_eq!(m[1], Ok([6, 5, 14, 10]));
    assert!(m[2].is_err());
    let small = options([16, 16], g, [8, 8], Some([4, 4, 1, 1]));
    assert!(small[0].is_err());
    assert_eq!(small[1], Ok([2, 2, 3, 3]));
    assert_eq!(small[2], Ok([4, 4, 1, 1]));
}

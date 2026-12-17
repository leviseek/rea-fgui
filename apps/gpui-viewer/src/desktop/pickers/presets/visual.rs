//! Preset comparisons use a single shared source texture. Keep the list in name order
//! even when the image worker publishes a new alpha analysis mid-interaction.
use super::*;
type Grid = [i32; 4];
pub(in crate::desktop::pickers) struct Sample<'a> {
    frame: Option<&'a Arc<RenderImage>>,
    size: [i32; 2],
    analysis: Option<Option<assist::Analysis>>,
    label: Option<&'a str>,
    batch: Option<Vec<[i32; 2]>>,
}
pub(super) struct Choice<'a> {
    pub(super) name: &'a str,
    preset: NinePreset,
    pub(super) grid: Option<Grid>,
    fit: usize,
    total: usize,
    quality: Quality,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Quality {
    Missing,
    Pending,
    Empty,
    Outside,
    Whole,
    Contrast,
    Good(u32),
}
impl Sample<'_> {
    pub(in crate::desktop::pickers) fn new(editor: &Editor) -> Sample<'_> {
        if let Some(b) = editor
            .batch_grids
            .as_ref()
            .filter(|_| !editor.adjusting_grid())
        {
            let first = b.preset_images().next();
            return Sample {
                frame: first.map(|v| v.0),
                size: first.map_or([0; 2], |v| v.1),
                label: first.map(|v| v.2),
                analysis: first.map(|v| v.3),
                batch: Some(b.preset_images().map(|v| v.1).collect()),
            };
        }
        let img = editor.pickers.image.as_ref();
        Sample {
            frame: img.map(|v| &v.0),
            size: img.map_or([0; 2], |v| v.1),
            analysis: editor.pickers.assist.analysis,
            label: None,
            batch: None,
        }
    }
    pub(super) fn caption(&self) -> String {
        let [w, h] = self.size;
        if self.frame.is_none() {
            return "暂无参考图，请勾选可读且未微调的图片".into();
        }
        let label = self.label.map_or_else(
            || "当前图片".to_owned(),
            |v| format!("参考图：{v} · 切线 / 横向 2×"),
        );
        let info = match self.analysis {
            None => "正在分析…".into(),
            Some(None) => "全透明，无推荐".into(),
            Some(Some(a)) => format!("透明边距 {} px", nine::describe(a.margins)),
        };
        format!("{label}   {w} × {h}   ·   {info}")
    }
    pub(super) fn choices<'a>(&self, library: &'a NineLibrary) -> Vec<Choice<'a>> {
        library
            .0
            .iter()
            .map(|(name, &preset)| {
                let grid = preset.grid(self.size).ok();
                let total = self.batch.as_ref().map_or(1, Vec::len);
                let fit = self.batch.as_ref().map_or_else(
                    || usize::from(grid.is_some()),
                    |sizes| sizes.iter().filter(|&&sz| preset.grid(sz).is_ok()).count(),
                );
                let quality = match (grid, self.analysis, self.frame) {
                    (None, _, _) | (_, _, None) => Quality::Missing,
                    (_, None, _) => Quality::Pending,
                    (_, Some(None), _) => Quality::Empty,
                    (Some(g), Some(Some(a)), Some(frame)) => {
                        quality(frame.as_bytes(0).unwrap_or_default(), self.size, g, a)
                    }
                };
                Choice {
                    name,
                    preset,
                    grid,
                    fit,
                    total,
                    quality,
                }
            })
            .collect()
    }
    pub(in crate::desktop::pickers) fn pair(&self, i: usize, grid: Option<Grid>) -> Div {
        let mut pair = div().flex().flex_none().gap_1().items_center();
        let src = self.size;
        for stretch in [false, true] {
            let mut cell = div()
                .w(px(if stretch { 142. } else { 102. }))
                .h(px(90.))
                .bg(rgb(0x161b21))
                .flex()
                .items_center()
                .justify_center();
            if let Some(frame) = self.frame.filter(|_| !stretch || grid.is_some()) {
                let frame = frame.clone();
                cell = cell.child(
                    div()
                        .id((
                            if stretch {
                                "preset-result"
                            } else {
                                "preset-cuts"
                            },
                            i,
                        ))
                        .debug_selector(move || format!("nine-thumb-{i}-{stretch}"))
                        .size_full()
                        .child(
                            gpui::canvas(
                                |_, _, _| (),
                                move |area, _, w, _| {
                                    if stretch {
                                        if let Some(g) = grid {
                                            let target = [src[0] * 2, src[1]];
                                            nine::paint_slices(
                                                w,
                                                nine::fit(area, target),
                                                &frame,
                                                src,
                                                target,
                                                g,
                                            );
                                        }
                                    } else {
                                        let dst = nine::fit(area, src);
                                        let _ =
                                            w.paint_image(dst, Default::default(), frame, 0, false);
                                        if let Some([x, y, width, height]) = grid {
                                            nine::lines(
                                                w,
                                                dst,
                                                src,
                                                [x, y, x + width, y + height],
                                                None,
                                            );
                                        }
                                    }
                                },
                            )
                            .size_full(),
                        ),
                );
            } else {
                cell = cell.child(if self.frame.is_none() {
                    "无参考图"
                } else {
                    "无法拉伸"
                });
            }
            pair = pair.child(cell);
        }
        pair
    }
}
// Probe a bounded number of pixels just inside each cut. A sharp transition exactly
// outside the stretch region is fine: that is often the border we want to preserve.
fn quality(bytes: &[u8], size: [i32; 2], grid: Grid, a: assist::Analysis) -> Quality {
    let [w, h] = size;
    let [x, y, gw, gh] = grid;
    let cuts = [x, y, x + gw, y + gh];
    if gw == w || gh == h {
        return Quality::Whole;
    }
    let [l, t, r, b] = a.margins;
    if x < l || y < t || x + gw > w - r || y + gh > h - b {
        return Quality::Outside;
    }
    if bytes.len() != w as usize * h as usize * 4 {
        return Quality::Missing;
    }
    let mut penalty = 0;
    for axis in 0..2 {
        let span = grid[axis + 2];
        let other = axis ^ 1;
        let start = a.margins[other];
        let len = size[other] - start - a.margins[other + 2];
        let count = len.min(24);
        let anchor = a.suggestion[axis];
        let distance = (grid[axis] - anchor)
            .max(anchor - cuts[axis + 2] + 1)
            .max(0);
        penalty += ((distance as i64 * 100) / size[axis] as i64) as u32;
        let pixel = |u: i32, v: i32| {
            let (x, y) = if axis == 0 { (u, v) } else { (v, u) };
            let offset = (y as usize * w as usize + x as usize) * 4;
            &bytes[offset..offset + 4]
        };
        for (edge, dir) in [(grid[axis], 1), (cuts[axis + 2] - 1, -1)] {
            let mut sum = 0u32;
            let mut seen = 0;
            for j in 0..count {
                let v = start + ((2 * j + 1) as i64 * len as i64 / (2 * count) as i64) as i32;
                let u = pixel(edge, v);
                let q = pixel(edge + dir * (span - 1).min(1), v);
                if u[3] == 0 && q[3] == 0 {
                    continue;
                }
                seen += 1;
                sum += u[3].abs_diff(q[3]) as u32;
                for k in 0..3 {
                    sum += (u[k] as u32 * u[3] as u32).abs_diff(q[k] as u32 * q[3] as u32) / 255;
                }
            }
            if seen == 0 {
                return Quality::Outside;
            }
            let contrast = sum / seen;
            if contrast > 96 {
                return Quality::Contrast;
            }
            penalty += contrast;
        }
    }
    Quality::Good(penalty)
}
// Compare distinct output rectangles, not preset names: aliases may round to identical cuts.
const MAX_PENALTY: u32 = 96;
const CLOSE_CALL: u32 = 12;
#[derive(PartialEq, Eq)]
pub(in crate::desktop::pickers) enum Match {
    Ready(String, Grid),
    Review(&'static str, Vec<(String, Grid)>),
}
pub(in crate::desktop::pickers) fn match_image(
    frame: &RenderImage,
    size: [i32; 2],
    analysis: Option<assist::Analysis>,
    library: &NineLibrary,
) -> Match {
    let Some(a) = analysis else {
        return Match::Review("全透明", Vec::new());
    };
    let Some(bytes) = frame.as_bytes(0) else {
        return Match::Review("像素不可用", Vec::new());
    };
    let mut ranked = Vec::new();
    let mut fits = false;
    for (name, preset) in &library.0 {
        let Ok(grid) = preset.grid(size) else {
            continue;
        };
        fits = true;
        if let Quality::Good(score) = quality(bytes, size, grid, a) {
            ranked.push((score, name, grid));
        }
    }
    ranked.sort_unstable();
    let Some(&(score, name, grid)) = ranked.first() else {
        return Match::Review(
            if fits {
                "切线或边框不合适"
            } else {
                "没有适合尺寸的预设"
            },
            Vec::new(),
        );
    };
    let reason = if score > MAX_PENALTY {
        "切线附近变化较大"
    } else if ranked
        .iter()
        .any(|&(other, _, g)| g != grid && other <= score + CLOSE_CALL)
    {
        "多个预设得分接近"
    } else {
        return Match::Ready(name.clone(), grid);
    };
    let mut choices = Vec::with_capacity(3);
    for (_, key, g) in ranked {
        if !choices.iter().any(|(_, existing)| *existing == g) {
            choices.push((key.clone(), g));
        }
        if choices.len() == 3 {
            break;
        }
    }
    Match::Review(reason, choices)
}
pub(super) fn recommended(choices: &[Choice<'_>]) -> Option<usize> {
    choices
        .iter()
        .enumerate()
        .filter_map(|(i, c)| match c.quality {
            Quality::Good(n) if n <= MAX_PENALTY => Some((c.total - c.fit, n, i)),
            _ => None,
        })
        .min()
        .map(|v| v.2)
}
impl Choice<'_> {
    pub(super) fn details(&self) -> String {
        let mut s = description(self.preset);
        if let Some(g) = self.grid {
            s.push_str(&format!(" → {}", nine::describe(g)));
        }
        s
    }
    pub(super) fn reason(&self, best: bool) -> String {
        let msg = match self.quality {
            Quality::Missing => {
                if self.total == 0 {
                    "无参考图"
                } else {
                    "参考图边距过大"
                }
            }
            Quality::Pending => "分析中…",
            Quality::Empty => "全透明，无推荐",
            Quality::Outside => "切线穿过透明区",
            Quality::Whole => "中心区占满一轴，将整图缩放",
            Quality::Contrast => "切线附近色差大",
            Quality::Good(_) if best => "推荐 · 避开透明边，切线内侧变化小",
            Quality::Good(n) if n > MAX_PENALTY => "请检查边框与纹理",
            Quality::Good(_) => "切线内侧变化小",
        };
        if self.total > 1 {
            format!("尺寸适用 {}/{} · {msg}", self.fit, self.total)
        } else {
            msg.to_owned()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nine_preset_visual_border_and_coverage() {
        let size = [18, 14];
        let mut bytes = vec![0u8; 18 * 14 * 4];
        for y in 1..13 {
            for x in 2..16 {
                let i = (y * 18 + x) * 4;
                let c = if x == 2 || x == 15 || y == 1 || y == 12 {
                    240
                } else {
                    10
                };
                bytes[i..i + 4].copy_from_slice(&[c, c, c, 255]);
            }
        }
        let a = assist::analyze(&bytes, size).unwrap();
        let inspect = |g| quality(&bytes, size, g, a);
        assert_eq!(inspect([1, 2, 14, 10]), Quality::Outside);
        assert_eq!(inspect([2, 1, 14, 12]), Quality::Contrast);
        assert_eq!(inspect([3, 2, 12, 10]), Quality::Good(0));
        let choice = |quality, fit| Choice {
            name: "test",
            preset: NinePreset {
                insets: [2; 4],
                reference: None,
            },
            fit,
            total: 3,
            grid: None,
            quality,
        };
        assert_eq!(
            recommended(&[choice(Quality::Empty, 3), choice(Quality::Outside, 3)]),
            None
        );
        assert_eq!(
            recommended(&[
                choice(Quality::Good(0), 2),
                choice(Quality::Good(4), 3),
                choice(Quality::Contrast, 3)
            ]),
            Some(1)
        );
    }
}

use super::import::Batch;
use super::*;
use image::RgbaImage;

const LABELS: [&str; 6] = ["列数", "行数", "左右边距", "上下边距", "列间距", "行间距"];
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Grid {
    columns: u32,
    count: usize,
    x: u32,
    y: u32,
    dx: u32,
    dy: u32,
    w: u32,
    h: u32,
}
impl Grid {
    pub fn new(
        (width, height): (u32, u32),
        [cols, rows, mx, my, gx, gy]: [u32; 6],
    ) -> Result<Self, String> {
        let count = cols
            .checked_mul(rows)
            .filter(|n| (1..=32767).contains(n))
            .ok_or("行列数必须为正，总帧数不能超过 32767")?;
        let axis = |length: u32, n: u32, margin: u32, gap: u32, axis: &str| {
            let reserved = 2 * u64::from(margin) + u64::from(n - 1) * u64::from(gap);
            if reserved >= u64::from(length) {
                return Err(format!("{axis}边距和间距过大"));
            }
            let pixels = length - reserved as u32;
            if pixels % n != 0 {
                return Err(format!("{axis}剩余 {pixels} 像素，无法均分为 {n} 格"));
            }
            Ok(pixels / n)
        };
        let w = axis(width, cols, mx, gx, "横向")?;
        let h = axis(height, rows, my, gy, "纵向")?;
        Ok(Self {
            columns: cols,
            count: count as usize,
            x: mx,
            y: my,
            dx: if cols > 1 { w + gx } else { 0 },
            dy: if rows > 1 { h + gy } else { 0 },
            w,
            h,
        })
    }
    pub fn cell(&self, img: &RgbaImage, i: usize) -> RgbaImage {
        let x = self.x + i as u32 % self.columns * self.dx;
        let y = self.y + i as u32 / self.columns * self.dy;
        image::imageops::crop_imm(img, x, y, self.w, self.h).to_image()
    }
    pub fn batch(&self, img: &RgbaImage) -> Result<Batch, String> {
        let mut images = Vec::with_capacity(self.count);
        let mut total = 0;
        for i in 0..self.count {
            let mut out = std::io::Cursor::new(Vec::new());
            self.cell(img, i)
                .write_to(&mut out, image::ImageFormat::Png)
                .map_err(|e| format!("第 {} 帧：{e}", i + 1))?;
            total += out.get_ref().len();
            if total > 128 << 20 {
                return Err("切帧结果超过 128 MiB".into());
            }
            images.push((Arc::new(out.into_inner()), self.w as i32, self.h as i32));
        }
        Ok(Batch {
            replace: false,
            images,
        })
    }
}

pub(super) struct Sheet {
    source: Arc<RgbaImage>,
    fields: [Entity<TextInput>; 6],
    index: usize,
    painted: Option<(Grid, usize)>,
}
impl Sheet {
    fn grid(&self, cx: &App) -> Result<Grid, String> {
        let mut values = [0; 6];
        for (i, f) in self.fields.iter().enumerate() {
            values[i] = f
                .read(cx)
                .content
                .trim()
                .parse::<u32>()
                .map_err(|_| format!("{}请输入非负整数", LABELS[i]))?;
        }
        Grid::new(self.source.dimensions(), values)
    }
}
impl Editor {
    pub(super) fn pick_sheet(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.movie.as_mut() else { return };
        if p.busy || p.draft.readonly.is_some() {
            return;
        }
        p.pause(Instant::now());
        p.busy = true;
        p.notice.clear();
        cx.notify();
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择精灵图".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = match paths.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => Some(
                    cx.background_executor()
                        .spawn(async move {
                            let mut limit = 128u64 << 20;
                            super::import::read_image(&paths[0], &mut limit)
                                .map(|(_, image)| image.into_rgba8())
                        })
                        .await,
                ),
                Ok(Ok(_)) => None,
                Ok(Err(e)) => Some(Err(e.to_string())),
                Err(e) => Some(Err(e.to_string())),
            };
            let _ = this.update(cx, |this, cx| {
                let Some(p) = this.movie.as_mut().filter(|p| p.busy) else {
                    return;
                };
                p.busy = false;
                match result {
                    Some(Ok(img)) => this.begin_sheet(img, cx),
                    Some(Err(e)) => p.notice = e,
                    None => {}
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(in crate::desktop) fn begin_sheet(&mut self, img: RgbaImage, cx: &mut Context<Self>) {
        let p = self.movie.as_mut().unwrap();
        p.pause(Instant::now());
        p.painted = None;
        p.notice.clear();
        let fields = std::array::from_fn(|i| {
            let field = cx.new(|cx| {
                let mut input = TextInput::new(LABELS[i], cx);
                input.set(if i < 2 { "1" } else { "0" }.into(), cx);
                input
            });
            cx.observe(&field, |_, _, cx| cx.notify()).detach();
            field
        });
        p.sheet = Some(Sheet {
            source: Arc::new(img),
            fields,
            index: 0,
            painted: None,
        });
        cx.notify();
    }
    fn apply_sheet(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.movie.as_mut().filter(|p| !p.busy) else {
            return;
        };
        let Some(sheet) = &p.sheet else { return };
        let Ok(grid) = sheet.grid(cx) else { return };
        if sheet.painted != Some((grid, sheet.index)) {
            return;
        }
        let source = sheet.source.clone();
        p.busy = true;
        p.notice.clear();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { grid.batch(&source) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(p) = this.movie.as_mut().filter(|p| p.busy && p.sheet.is_some()) {
                    p.busy = false;
                    match result {
                        Ok(batch) => {
                            p.change(Change::Images(batch));
                            if p.notice.is_empty() {
                                p.sheet = None;
                            }
                        }
                        Err(e) => p.notice = e,
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub(in crate::desktop) fn cancel_sheet(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.movie.as_mut().filter(|p| !p.busy) {
            p.sheet = None;
            p.notice.clear();
            cx.notify();
        }
    }
    pub(super) fn sheet_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = self.movie.as_mut().unwrap();
        let sheet = p.sheet.as_mut().unwrap();
        let mut root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x10151d))
            .text_color(rgb(0xd7e1ed))
            .text_sm()
            .child(heading(format!(
                "精灵图  {} × {} px    从左到右，逐行切帧    边距与间距单位：像素",
                sheet.source.width(),
                sheet.source.height()
            )));
        if p.busy {
            return root.child(div().p_4().child("正在编码切帧…"));
        }
        let mut form = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .p_2()
            .items_center()
            .bg(rgb(0x182435));
        for (label, field) in LABELS.iter().zip(&sheet.fields) {
            form = form.child(div().w(px(94.)).child(*label).child(field.clone()));
        }
        form = form.child(
            button("取消切帧").on_click(cx.listener(|this, _, _, cx| this.cancel_sheet(cx))),
        );
        root = root.child(form);
        let grid = match sheet.grid(cx) {
            Ok(g) => g,
            Err(e) => return root.child(div().p_4().text_color(rgb(0xffbf82)).child(e)),
        };
        if sheet.painted.is_some_and(|(prev, _)| prev != grid) {
            sheet.index = 0;
        }
        sheet.index = sheet.index.min(grid.count - 1);
        if sheet.painted != Some((grid, sheet.index)) {
            if let Some(old) = self.motion_image.take() {
                cx.drop_image(old, Some(window));
            }
            self.motion_image = Some(render_image(grid.cell(&sheet.source, sheet.index)));
            sheet.painted = Some((grid, sheet.index));
        }
        let mut bar = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .p_2()
            .items_center()
            .child(format!(
                "第 {} / {} 帧    {} × {} px",
                sheet.index + 1,
                grid.count,
                grid.w,
                grid.h
            ));
        if grid.count > 1 {
            for (label, step) in [("上一格", grid.count - 1), ("下一格", 1)] {
                bar = bar.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(s) = this.movie.as_mut().and_then(|p| p.sheet.as_mut()) {
                        s.index = (s.index + step) % grid.count;
                        cx.notify();
                    }
                })));
            }
        }
        if grid.count + p.draft.clip.frame_count() > 32767 {
            bar = bar.child("插入后超过 32767 帧，请减少行列数");
        } else {
            bar = bar.child(
                button("插入当前帧之后")
                    .bg(rgb(0x226452))
                    .on_click(cx.listener(|this, _, _, cx| this.apply_sheet(cx))),
            );
        }
        if !p.notice.is_empty() {
            bar = bar.child(div().text_color(rgb(0xffbf82)).child(p.notice.clone()));
        }
        root.child(bar).child(
            div().flex_1().min_h_0().p_4().child(
                gpui::img(self.motion_image.as_ref().unwrap().clone())
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain),
            ),
        )
    }
}

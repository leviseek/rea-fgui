use super::*;
use fgui_model::fontedit::{FontEdit, FontFile};
use std::collections::BTreeMap;

struct Change {
    index: usize,
    before: fgui_model::fontedit::FontGlyph,
    after: fgui_model::fontedit::FontGlyph,
}
struct Book {
    file: FontFile,
    index: usize,
    history: Vec<Change>,
    cursor: usize,
    saved: Option<usize>,
}
impl Book {
    fn open(ws: &Workspace, entry: usize) -> Result<Self, String> {
        ws.require_main()?;
        let e = ws.entries.get(entry).ok_or("字体资源已变化")?;
        let package = &ws.project.packages[e.package];
        let file = ws
            .project
            .read_font(&package.info.dir, &e.id)
            .map_err(|e| e.to_string())?;
        if file.state.glyphs.is_empty()
            || file
                .state
                .glyphs
                .iter()
                .any(|g| g.img.as_deref().is_none_or(str::is_empty))
        {
            return Err("目前可编辑含独立字形图片的 UIBuilder 位图字体".into());
        }
        Ok(Self {
            file,
            index: 0,
            history: vec![],
            cursor: 0,
            saved: Some(0),
        })
    }
    fn dirty(&self) -> bool {
        self.saved != Some(self.cursor)
    }
    fn change(&mut self, g: fgui_model::fontedit::FontGlyph) {
        let old = &self.file.state.glyphs[self.index];
        if old.img == g.img
            && old.xoffset == g.xoffset
            && old.yoffset == g.yoffset
            && old.xadvance == g.xadvance
        {
            return;
        }
        if self.saved.is_some_and(|p| p > self.cursor) {
            self.saved = None;
        }
        self.history.truncate(self.cursor);
        self.history.push(Change {
            index: self.index,
            before: old.clone(),
            after: g.clone(),
        });
        self.cursor += 1;
        self.file.state.glyphs[self.index] = g;
    }
    fn undo(&mut self, redo: bool) {
        let slot = if redo {
            self.cursor
        } else {
            let Some(i) = self.cursor.checked_sub(1) else {
                return;
            };
            i
        };
        let Some(op) = self.history.get(slot) else {
            return;
        };
        self.index = op.index;
        self.file.state.glyphs[op.index] = if redo {
            op.after.clone()
        } else {
            op.before.clone()
        };
        self.cursor = slot + usize::from(redo);
    }
    fn save(&mut self, ws: &Workspace) -> Result<(), String> {
        ws.require_main()?;
        let current = ws.checked_project()?;
        let pkg = current
            .package(&self.file.package)
            .map_err(|e| e.to_string())?;
        let location = pkg
            .resource_path(&self.file.id)
            .map_err(|e| e.to_string())?;
        if !location.symlink_metadata().is_ok_and(|m| m.is_file())
            || !location
                .canonicalize()
                .map_err(|e| e.to_string())?
                .starts_with(pkg.dir().canonicalize().map_err(|e| e.to_string())?)
        {
            return Err("字体文件路径异常，未保存".into());
        }
        for glyph in &self.file.state.glyphs {
            let image = glyph
                .img
                .as_deref()
                .and_then(|id| pkg.resource_by_id(id))
                .filter(|res| res.kind == "image")
                .ok_or("字形图片登记已变化")?;
            if !pkg.resource_file(image).is_file() {
                return Err(format!("缺少图片 {}，未保存", image.name));
            }
        }
        let s = &self.file.state;
        let edit = FontEdit {
            size: s.size,
            line_height: s.line_height,
            default_advance: s.default_advance,
            resizable: s.resizable,
            colored: s.colored,
            glyphs: s.glyphs.clone(),
        };
        let report = current
            .save_font(
                &self.file.package,
                &self.file.id,
                &edit,
                Some(&self.file.hash),
                false,
            )
            .map_err(|e| e.to_string())?;
        self.file.hash = report.hash;
        self.saved = Some(self.cursor);
        Ok(())
    }
}

pub(super) struct Panel {
    book: Book,
    sample: Entity<TextInput>,
    filter: Entity<TextInput>,
    images: BTreeMap<String, Arc<RenderImage>>,
    notice: String,
    confirm: bool,
}
impl Panel {
    fn texture(&mut self, ws: &Workspace, id: &str) -> Result<Arc<RenderImage>, String> {
        if let Some(pic) = self.images.get(id) {
            return Ok(pic.clone());
        }
        let pkg = ws
            .project
            .package(&self.book.file.package)
            .map_err(|e| e.to_string())?;
        let res = pkg
            .resource_by_id(id)
            .filter(|r| r.kind == "image")
            .ok_or("找不到图片资源")?;
        let file = pkg.resource_file(res);
        if !file
            .canonicalize()
            .map_err(|e| e.to_string())?
            .starts_with(pkg.dir().canonicalize().map_err(|e| e.to_string())?)
        {
            return Err("字形图片不在包内".into());
        }
        let image =
            fgui_render::decode_image(&file, [res.width, res.height]).ok_or("字形图片无法解码")?;
        let total: usize = self
            .images
            .values()
            .filter_map(|v| v.as_bytes(0))
            .map(|v| v.len())
            .sum();
        if total + image.as_raw().len() > 64 << 20 {
            return Err("字形预览已达到 64 MiB".into());
        }
        let pic = render_image(image);
        self.images.insert(id.to_owned(), pic.clone());
        Ok(pic)
    }
    fn preview(&mut self, ws: &Workspace, cx: &App) -> Div {
        let mut out = div()
            .relative()
            .h(px(130.))
            .w_full()
            .overflow_hidden()
            .bg(rgb(0x24272b));
        let mut pen = 16.;
        let text = self.sample.read(cx).content.to_string();
        let state = &self.book.file.state;
        let selected = state.glyphs[self.book.index].ch.clone();
        let value = if text.is_empty() { selected } else { text };
        let mut missing = 0;
        for ch in value.chars().take(128) {
            let Some(g) = self
                .book
                .file
                .state
                .glyphs
                .iter()
                .find(|g| g.id == ch as i64)
                .cloned()
            else {
                missing += 1;
                continue;
            };
            let Some(id) = g.img else {
                continue;
            };
            match self.texture(ws, &id) {
                Ok(pic) => {
                    let size = pic.size(0);
                    out = out.child(
                        gpui::img(pic)
                            .absolute()
                            .left(px(pen + g.xoffset as f32))
                            .top(px(18. + g.yoffset as f32))
                            .w(px(size.width.0 as f32))
                            .h(px(size.height.0 as f32)),
                    );
                    pen += if g.xadvance != 0 {
                        g.xadvance
                    } else if self.book.file.state.default_advance != 0 {
                        self.book.file.state.default_advance
                    } else {
                        size.width.0 as i32 + g.xoffset
                    } as f32;
                }
                Err(e) => {
                    self.notice = e;
                    missing += 1;
                }
            }
        }
        if missing > 0 {
            out = out.child(
                div()
                    .absolute()
                    .bottom_1()
                    .left_2()
                    .text_color(rgb(0xffbd8a))
                    .child(format!("缺少 {missing} 个字形")),
            );
        }
        out
    }
}
#[test]
fn glyph_history_preview_source_and_external_conflict() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/Glyph");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.xml"),r#"<packageDescription id="glyph001"><resources><font id="font" name="digits.fnt" path="/"/><image id="zero" name="0.png" path="/"/><image id="one" name="1.png" path="/"/></resources></packageDescription>"#).unwrap();
    for (name, w) in [("0.png", 5), ("1.png", 7)] {
        image::RgbaImage::from_pixel(w, 8, image::Rgba([128, 80, 20, 255]))
            .save(dir.join(name))
            .unwrap();
    }
    let path = dir.join("digits.fnt");
    let original="info creator=UIBuilder size=8 colored=true\ncommon lineHeight=8\nchar id=48 img=zero x=0 y=0 width=5 height=8 xadvance=5 xoffset=0 yoffset=0\n";
    std::fs::write(&path, original).unwrap();
    let ws = Workspace::editor(Project::open(tmp.path()).unwrap());
    let index = ws.entries.iter().position(|e| e.id == "font").unwrap();
    let mut book = Book::open(&ws, index).unwrap();
    let mut glyph = book.file.state.glyphs[0].clone();
    glyph.xoffset = -2;
    glyph.yoffset = 3;
    glyph.xadvance = 11;
    glyph.img = Some("one".into());
    glyph.width = 7;
    book.change(glyph);
    assert!(book.dirty());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    book.undo(false);
    assert!(!book.dirty());
    book.undo(true);
    book.save(&ws).unwrap();
    assert!(!book.dirty());
    let got = Book::open(&ws, index).unwrap();
    let g = &got.file.state.glyphs[0];
    assert_eq!((g.xoffset, g.yoffset, g.xadvance), (-2, 3, 11));
    assert_eq!(g.img.as_deref(), Some("one"));
    assert_eq!(g.width, 7);
    book.undo(false);
    let mut g = book.file.state.glyphs[0].clone();
    g.xadvance = 7;
    book.change(g);
    assert!(book.dirty());
    std::fs::write(&path, original).unwrap();
    assert!(book.save(&ws).is_err());
    assert_eq!(std::fs::read_to_string(path).unwrap(), original);
}
impl Editor {
    pub(super) fn open_font(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        let book = match Book::open(&self.ws, index) {
            Ok(book) => book,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        self.stop_audition();
        self.cancel_drag(cx);
        let sample = cx.new(|cx| TextInput::new("输入预览文字，留空显示当前字形", cx));
        let filter = cx.new(|cx| TextInput::new("筛选包内图片", cx));
        for input in [&sample, &filter] {
            cx.observe(input, |_, _, cx| cx.notify()).detach();
        }
        self.font_panel = Some(Panel {
            book,
            sample,
            filter,
            images: Default::default(),
            notice: String::new(),
            confirm: false,
        });
        cx.notify();
    }
    #[cfg(test)]
    pub(super) fn probe_glyph_edit(&mut self, cx: &mut Context<Self>) {
        let p = self.font_panel.as_mut().unwrap();
        p.sample.update(cx, |field, cx| field.set("00".into(), cx));
        let mut g = p.book.file.state.glyphs[0].clone();
        g.xoffset = 2;
        p.book.change(g);
        assert!(self.font_blocks_close(cx));
    }
    #[cfg(test)]
    pub(super) fn probe_glyph_return(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let p = self.font_panel.as_mut().unwrap();
        assert!(!p.images.is_empty() && p.confirm);
        p.book.undo(false);
        self.close_font(false, w, cx);
        assert!(self.font_panel.is_none());
    }
    pub(super) fn font_blocks_close(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(panel) = &mut self.font_panel {
            if panel.book.dirty() {
                panel.confirm = true;
                cx.notify();
                return true;
            }
        }
        false
    }
    fn close_font(&mut self, discard: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !discard && self.font_blocks_close(cx) {
            return;
        }
        if let Some(panel) = self.font_panel.take() {
            for pic in panel.images.into_values() {
                cx.drop_image(pic, Some(w));
            }
        }
        cx.notify();
    }
    pub(super) fn font_view(&mut self, cx: &mut Context<Self>) -> Div {
        let p = self.font_panel.as_mut().unwrap();
        let text = p.book.file.name.clone();
        let preview = p.preview(&self.ws, cx);
        let book = &p.book;
        let glyph = book.file.state.glyphs[book.index].clone();
        let mut top = div().flex().items_center().gap_2().child(format!(
            "位图字体 · {text}{}",
            if book.dirty() { " *" } else { "" }
        ));
        for (label, redo, enabled) in [
            ("撤销", false, book.cursor > 0),
            ("重做", true, book.cursor < book.history.len()),
        ] {
            if enabled {
                top = top.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(p) = &mut this.font_panel {
                        p.book.undo(redo);
                        p.notice.clear();
                    }
                    cx.notify();
                })));
            }
        }
        if book.dirty() {
            top = top.child(primary("保存字体").on_click(cx.listener(|this, _, _, cx| {
                if let Some(p) = &mut this.font_panel {
                    p.notice = match p.book.save(&this.ws) {
                        Ok(()) => {
                            p.confirm = false;
                            "已保存字体".into()
                        }
                        Err(e) => e,
                    };
                }
                cx.notify();
            })));
        }
        top = top.child(
            button("返回工作台")
                .on_click(cx.listener(|this, _, w, cx| this.close_font(false, w, cx))),
        );
        if p.confirm {
            top = top
                .child("有未保存的字形修改")
                .child(
                    button("放弃并返回")
                        .on_click(cx.listener(|this, _, w, cx| this.close_font(true, w, cx))),
                )
                .child(button("继续编辑").on_click(cx.listener(|this, _, _, cx| {
                    if let Some(p) = &mut this.font_panel {
                        p.confirm = false;
                    }
                    cx.notify();
                })));
        }
        let mut glyphs = div()
            .id("glyph-list")
            .flex()
            .flex_col()
            .gap_1()
            .w(px(200.))
            .h_full()
            .overflow_y_scroll();
        for (i, g) in book.file.state.glyphs.iter().enumerate() {
            glyphs = glyphs.child(
                div()
                    .id(("glyph", i))
                    .flex_none()
                    .p_2()
                    .cursor_pointer()
                    .bg(rgb(if i == book.index { 0x385d81 } else { 0x373a40 }))
                    .hover(|s| s.bg(rgb(0x48647d)))
                    .child(format!("{}     U+{:04X}", g.ch, g.id))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = &mut this.font_panel {
                            p.book.index = i;
                            p.notice.clear();
                        }
                        cx.notify();
                    })),
            );
        }
        let mut controls = div().flex().flex_col().gap_2().child(format!(
            "当前字形：{}   U+{:04X}  ·  {}",
            glyph.ch,
            glyph.id,
            glyph.img.as_deref().unwrap_or("无图")
        ));
        for (k, label, value) in [
            (0, "水平偏移", glyph.xoffset),
            (1, "垂直偏移", glyph.yoffset),
            (2, "字符步进", glyph.xadvance),
        ] {
            let mut row = div()
                .flex()
                .items_center()
                .gap_2()
                .child(format!("{label}    {value} px"));
            for (name, delta) in [("减 10", -10), ("减 1", -1), ("加 1", 1), ("加 10", 10)] {
                row = row.child(button(name).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(p) = &mut this.font_panel {
                        let mut g = p.book.file.state.glyphs[p.book.index].clone();
                        let v = match k {
                            0 => &mut g.xoffset,
                            1 => &mut g.yoffset,
                            _ => &mut g.xadvance,
                        };
                        *v = v.saturating_add(delta).clamp(-8192, 8192);
                        p.book.change(g);
                        p.notice.clear();
                    }
                    cx.notify();
                })));
            }
            controls = controls.child(row);
        }
        let mut images = div()
            .id("font-images")
            .w(px(260.))
            .flex()
            .flex_col()
            .gap_1()
            .h_full()
            .overflow_y_scroll()
            .child("替换字形图片")
            .child(p.filter.clone());
        let filter = p.filter.read(cx).content.to_lowercase();
        if let Ok(pkg) = self.ws.project.package(&book.file.package) {
            for (index, image) in pkg
                .info
                .resources
                .iter()
                .enumerate()
                .filter(|(_, r)| r.kind == "image" && r.name.to_lowercase().contains(&filter))
                .take(150)
            {
                let id = image.id.clone();
                let selected = glyph.img.as_ref() == Some(&id);
                images = images.child(
                    div()
                        .id(("font-image", index))
                        .flex_none()
                        .p_2()
                        .bg(rgb(if selected { 0x385d81 } else { 0x373a40 }))
                        .hover(|s| s.bg(rgb(0x48647d)))
                        .cursor_pointer()
                        .child(format!("{}{}", image.path, image.name))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(p) = &mut this.font_panel {
                                match p.texture(&this.ws, &id) {
                                    Ok(pic) => {
                                        let mut g = p.book.file.state.glyphs[p.book.index].clone();
                                        g.img = Some(id.clone());
                                        g.width = pic.size(0).width.0 as i32;
                                        g.height = pic.size(0).height.0 as i32;
                                        p.book.change(g);
                                        p.notice.clear();
                                    }
                                    Err(e) => p.notice = e,
                                }
                            }
                            cx.notify();
                        })),
                );
            }
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x292b30))
            .text_sm()
            .text_color(rgb(0xdfe5ec))
            .child(top)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap_3()
                    .child(glyphs)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child("文字预览")
                            .child(p.sample.clone())
                            .child(preview)
                            .child(controls)
                            .child(p.notice.clone()),
                    )
                    .child(images),
            )
    }
}

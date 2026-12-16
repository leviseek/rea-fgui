use super::*;
use fgui_model::fontedit::{FontEdit, FontFile, FontGlyph};
use std::collections::BTreeMap;

struct Change {
    index: usize,
    before: Option<FontGlyph>,
    after: Option<FontGlyph>,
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
        let state = &file.state;
        if state.glyphs.is_empty() {
            return Err("字体没有可预览的字形".into());
        }
        if state.format == "bmfont" {
            let atlas = state.atlas.as_deref().ok_or("BMFont 缺少图集文件名")?;
            if state.atlas_image.is_none()
                || package
                    .info
                    .resources
                    .iter()
                    .filter(|r| r.kind == "image" && r.name == atlas)
                    .count()
                    != 1
                || state.glyphs.iter().any(|g| g.page != 0)
            {
                return Err("预览需要同包唯一的已登记单页图集".into());
            }
        } else if state
            .glyphs
            .iter()
            .any(|g| g.img.as_deref().is_none_or(str::is_empty))
        {
            return Err("缺少字形图片".into());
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
        self.record(Change {
            index: self.index,
            before: Some(old.clone()),
            after: Some(g),
        });
    }
    fn append(&mut self, value: &str) -> Result<(), String> {
        let Some(ch) = value
            .chars()
            .next()
            .filter(|c| c.len_utf8() == value.len() && !c.is_control() && (*c as u32) <= 65535)
        else {
            return Err("输入一个 BMP 字符".into());
        };
        let state = &self.file.state;
        if state.format != "uibuilder"
            || state.glyphs.len() >= 32767
            || state.glyphs.iter().any(|g| g.id == ch as i64)
        {
            return Err("字形重复、超出上限或字体只读".into());
        }
        let mut g = state.glyphs[self.index].clone();
        g.id = ch as i64;
        g.ch = ch.to_string();
        self.record(Change {
            index: state.glyphs.len(),
            before: None,
            after: Some(g),
        });
        Ok(())
    }
    fn remove(&mut self) -> Result<(), String> {
        let state = &self.file.state;
        if state.format != "uibuilder" || state.glyphs.len() < 2 {
            return Err("请至少保留一个独立图片字形".into());
        }
        self.record(Change {
            index: self.index,
            before: Some(state.glyphs[self.index].clone()),
            after: None,
        });
        Ok(())
    }
    fn record(&mut self, op: Change) {
        if self.saved.is_some_and(|p| p > self.cursor) {
            self.saved = None;
        }
        self.history.truncate(self.cursor);
        self.history.push(op);
        self.undo(true);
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
        let (from, to) = if redo {
            (&op.before, &op.after)
        } else {
            (&op.after, &op.before)
        };
        let glyphs = &mut self.file.state.glyphs;
        match (from, to) {
            (Some(_), Some(g)) => glyphs[op.index] = g.clone(),
            (None, Some(g)) => glyphs.insert(op.index, g.clone()),
            (Some(_), None) => {
                glyphs.remove(op.index);
            }
            _ => unreachable!(),
        }
        self.index = op.index.min(glyphs.len() - 1);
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
        let state = &self.file.state;
        if state.format == "bmfont" {
            let image = state
                .atlas_image
                .as_deref()
                .and_then(|id| pkg.resource_by_id(id))
                .filter(|r| r.kind == "image" && Some(&r.name) == state.atlas.as_ref())
                .ok_or("图集登记已变化，请重新打开字体")?;
            let path = pkg.resource_file(image);
            if !path
                .canonicalize()
                .map_err(|e| e.to_string())?
                .starts_with(pkg.dir().canonicalize().map_err(|e| e.to_string())?)
            {
                return Err("图集路径不在当前包内".into());
            }
            let (w, h) = image::image_dimensions(path).map_err(|e| format!("无法读取图集：{e}"))?;
            if state.glyphs.iter().any(|g| {
                g.page != 0
                    || g.x < 0
                    || g.y < 0
                    || g.width < 0
                    || g.height < 0
                    || i64::from(g.x) + i64::from(g.width) > i64::from(w)
                    || i64::from(g.y) + i64::from(g.height) > i64::from(h)
            }) {
                return Err("字形超出图集范围，未保存".into());
            }
        } else {
            for glyph in &state.glyphs {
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
    character: Entity<TextInput>,
    deleting: Option<i64>,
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
            let atlas = g.img.is_none();
            let Some(id) = g.img.or_else(|| self.book.file.state.atlas_image.clone()) else {
                missing += 1;
                continue;
            };
            match self.texture(ws, &id) {
                Ok(pic) => {
                    let size = pic.size(0);
                    let (x, y, w, h) = if atlas {
                        (g.x, g.y, g.width, g.height)
                    } else {
                        (0, 0, size.width.0 as i32, size.height.0 as i32)
                    };
                    if x < 0
                        || y < 0
                        || w < 0
                        || h < 0
                        || x.saturating_add(w) > size.width.0 as i32
                        || y.saturating_add(h) > size.height.0 as i32
                    {
                        missing += 1;
                        continue;
                    }
                    if w > 0 && h > 0 {
                        out = out.child(
                            div()
                                .absolute()
                                .left(px(pen + g.xoffset as f32))
                                .top(px(18. + g.yoffset as f32))
                                .w(px(w as f32))
                                .h(px(h as f32))
                                .overflow_hidden()
                                .child(
                                    gpui::img(pic)
                                        .absolute()
                                        .left(px(-(x as f32)))
                                        .top(px(-(y as f32)))
                                        .w(px(size.width.0 as f32))
                                        .h(px(size.height.0 as f32)),
                                ),
                        );
                    }
                    pen += if g.xadvance != 0 {
                        g.xadvance
                    } else if self.book.file.state.default_advance != 0 {
                        self.book.file.state.default_advance
                    } else {
                        w + g.xoffset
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
fn single_page_atlas_metrics_roundtrip_and_conflicts() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/Atlas");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.xml"),r#"<packageDescription id="atlas001"><resources><font id="font" name="abc.fnt" path="/"/><image id="sheet" name="abc.png" path="/"/></resources></packageDescription>"#).unwrap();
    let file = dir.join("abc.fnt");
    let src="info face=ABC size=8\ncommon lineHeight=8\npage id=0 file=\"abc.png\"\nchars count=1\nchar id=65 x=2 y=1 width=4 height=6 xadvance=5 page=0 chnl=15 extra=keep\n";
    std::fs::write(&file, src).unwrap();
    image::RgbaImage::new(8, 8)
        .save(dir.join("abc.png"))
        .unwrap();
    let ws = Workspace::editor(Project::open(tmp.path()).unwrap());
    let idx = ws.entries.iter().position(|e| e.id == "font").unwrap();
    let mut book = Book::open(&ws, idx).unwrap();
    assert_eq!(book.file.state.atlas_image.as_deref(), Some("sheet"));
    assert!(book.append("B").is_err());
    assert!(book.remove().is_err());
    let mut glyph = book.file.state.glyphs[0].clone();
    glyph.xoffset = -2;
    glyph.yoffset = 3;
    glyph.xadvance = 7;
    book.change(glyph);
    assert!(book.dirty());
    book.undo(false);
    assert!(!book.dirty());
    book.undo(true);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), src);
    book.save(&ws).unwrap();
    assert!(std::fs::read_to_string(&file)
        .unwrap()
        .contains("extra=keep"));
    let reopened = Book::open(&ws, idx).unwrap();
    let g = &reopened.file.state.glyphs[0];
    assert_eq!((g.xoffset, g.yoffset, g.xadvance), (-2, 3, 7));
    assert_eq!(
        (g.x, g.y, g.width, g.height, g.page, g.chnl),
        (2, 1, 4, 6, 0, 15)
    );
    book.undo(false);
    let saved = std::fs::read(&file).unwrap();
    image::RgbaImage::new(2, 2)
        .save(dir.join("abc.png"))
        .unwrap();
    assert!(book.save(&ws).unwrap_err().contains("超出图集"));
    assert_eq!(std::fs::read(&file).unwrap(), saved);
    image::RgbaImage::new(8, 8)
        .save(dir.join("abc.png"))
        .unwrap();
    std::fs::write(&file, src).unwrap();
    assert!(book.save(&ws).is_err());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), src);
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
    assert!(book.remove().is_err());
    assert!(book.append("0").is_err());
    assert!(book.append("ab").is_err());
    book.append("新").unwrap();
    book.remove().unwrap();
    book.undo(false);
    assert_eq!(book.file.state.glyphs[1].ch, "新");
    book.undo(false);
    assert!(!book.dirty());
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
    book.append("字").unwrap();
    book.save(&ws).unwrap();
    let reopened = Book::open(&ws, index).unwrap();
    assert_eq!(reopened.file.state.glyphs[1].width, 7);
    book.remove().unwrap();
    book.save(&ws).unwrap();
    assert_eq!(Book::open(&ws, index).unwrap().file.state.glyphs.len(), 1);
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
            character: cx.new(|cx| TextInput::new("输入新字符，沿用当前图片", cx)),
            deleting: None,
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
                        p.deleting = None;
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
                            p.deleting = None;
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
            glyph
                .img
                .as_deref()
                .or(book.file.state.atlas.as_deref())
                .unwrap_or("无图")
        ));
        let atlas = book.file.state.format == "bmfont";
        if atlas {
            controls = controls.child(format!(
                "单页 BMFont · 图集坐标 {},{}    尺寸 {} × {}",
                glyph.x, glyph.y, glyph.width, glyph.height
            ));
        } else {
            let mut actions = div()
                .flex()
                .gap_2()
                .child(button("新增字形").on_click(cx.listener(|this, _, _, cx| {
                    if let Some(p) = &mut this.font_panel {
                        let value = p.character.read(cx).content.to_string();
                        p.deleting = None;
                        p.notice = match p.book.append(&value) {
                            Ok(()) => {
                                p.character.update(cx, |v, cx| v.set(String::new(), cx));
                                "已新增，可在右侧换图".into()
                            }
                            Err(e) => e,
                        };
                    }
                    cx.notify();
                })));
            if book.file.state.glyphs.len() > 1 {
                let target = glyph.id;
                let confirm = p.deleting == Some(target);
                actions = actions.child(
                    button(if confirm {
                        "确认移除当前字形"
                    } else {
                        "移除字形"
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = &mut this.font_panel {
                            if confirm
                                && p.deleting == Some(target)
                                && p.book.file.state.glyphs[p.book.index].id == target
                            {
                                p.notice = p.book.remove().err().unwrap_or_default();
                                p.deleting = None;
                            } else {
                                p.deleting = Some(target);
                            }
                        }
                        cx.notify();
                    })),
                );
                if confirm {
                    actions =
                        actions.child(button("取消").on_click(cx.listener(|this, _, _, cx| {
                            if let Some(p) = &mut this.font_panel {
                                p.deleting = None;
                            }
                            cx.notify();
                        })));
                }
            }
            controls = controls.child(p.character.clone()).child(actions);
        }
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
        if atlas {
            images = div().id("font-atlas").w(px(230.)).child(format!(
                "图集 · {}",
                book.file.state.atlas.as_deref().unwrap_or_default()
            ));
            if let Some(pic) = book
                .file
                .state
                .atlas_image
                .as_ref()
                .and_then(|id| p.images.get(id))
            {
                images = images.child(
                    gpui::img(pic.clone())
                        .w_full()
                        .h(px(210.))
                        .object_fit(gpui::ObjectFit::Contain),
                );
            }
        } else if let Ok(pkg) = self.ws.project.package(&book.file.package) {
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

//! Runtime host for FairyGUI's editor project. Never modify the skin project on disk.
mod captions;
mod chrome;
mod parts;
use super::*;
pub(crate) use chrome::surface;
use std::path::{Path, PathBuf};

use super::stage::Tool;
use crate::workspace::{Insert, Layout};
use std::collections::BTreeMap;

// Each toolbar command creates an empty FairyGUI component in the active
// document's folder. Extension spelling follows the FairyGUI XML contract.
pub(super) const CREATE_COMPONENTS: &[(&str, &str, Option<&str>, [i32; 2])] = &[
    ("tbCreateCom", "新建组件", None, [300, 200]),
    ("tbCreateButton", "新建按钮", Some("Button"), [100, 36]),
    ("tbCreateLabel", "新建标签", Some("Label"), [120, 30]),
    (
        "tbCreateComboBox",
        "新建下拉框",
        Some("ComboBox"),
        [160, 30],
    ),
    (
        "tbCreateProgressBar",
        "新建进度条",
        Some("ProgressBar"),
        [200, 20],
    ),
    ("tbCreateSlider", "新建滑动条", Some("Slider"), [200, 20]),
];
const ALIGN: [(&str, Layout); 11] = [
    ("n33", Layout::Align(0, 0)),
    ("n34", Layout::Align(0, 1)),
    ("n35", Layout::Align(0, 2)),
    ("n36", Layout::Align(1, 0)),
    ("n37", Layout::Align(1, 1)),
    ("n38", Layout::Align(1, 2)),
    ("n39", Layout::SameSize(0)),
    ("n40", Layout::SameSize(1)),
    ("n97", Layout::Grid),
    ("n41", Layout::Gap(1, 0)),
    ("n96", Layout::Gap(0, 0)),
];
pub(super) struct View {
    image: Arc<RenderImage>,
    pub size: [i32; 2],
    rects: BTreeMap<String, [i32; 4]>,
    #[cfg(test)]
    pixels: image::RgbaImage,
}
// Builder stretches a narrow gradient vertically, then paints the separator.
// Sample texel centres and resolve half-channel ties toward the lower value.
fn menu_gradient(project: &Project, target: &mut image::RgbaImage, separator: i32) {
    let Ok(pkg) = project.package("Builder") else {
        return;
    };
    let Some(res) = pkg.resource_by_name("menubar_bg.png") else {
        return;
    };
    let Some(source) = fgui_render::decode_image(&pkg.resource_file(res), [res.width, res.height])
    else {
        return;
    };
    let h = target.height();
    if h == 0
        || source.width() == 0
        || source.height() == 0
        || !source.rows().all(|mut row| {
            let first = row.next().unwrap();
            first[3] == 255 && row.all(|p| p == first)
        })
    {
        return;
    }
    for (y, row) in target
        .rows_mut()
        .take(separator.max(0) as usize)
        .enumerate()
    {
        let sy = ((y as f64 + 0.5) * source.height() as f64 / h as f64 - 0.5).max(0.);
        let mut pixel = *source.get_pixel(0, sy as u32);
        let next = source.get_pixel(0, (sy as u32 + 1).min(source.height() - 1));
        for k in 0..3 {
            let v = f64::from(pixel[k]);
            pixel[k] = (v + (f64::from(next[k]) - v) * sy.fract() - 0.5).ceil() as u8;
        }
        for out in row {
            *out = pixel;
        }
    }
}
impl View {
    fn build(
        project: &Project,
        renderer: &mut fgui_render::Renderer,
        name: &str,
    ) -> Result<Self, String> {
        Self::render(project, renderer, "Builder", name, false)
    }
    fn render(
        project: &Project,
        renderer: &mut fgui_render::Renderer,
        package: &str,
        name: &str,
        active: bool,
    ) -> Result<Self, String> {
        let pkg = project.package(package).map_err(|e| e.to_string())?;
        let mut comp = project
            .load_component(pkg, name)
            .map_err(|e| e.to_string())?;
        let selected = parts::prepare(&mut comp, name, active)?;
        let labels = captions::take_labels(&mut comp, name);
        let mut frame = renderer
            .render_component(project, pkg, &comp, &selected)
            .map_err(|e| format!("{name}: {e}"))?;
        // Builder uses the subdued desktop selection rather than Basic's saturated blue.
        if active && matches!(name, "EditableTreeItem.xml" | "HierarchyView_item.xml") {
            for p in frame.pixels.pixels_mut() {
                if p.0 == [62, 95, 150, 255] {
                    p.0 = [59, 75, 103, 255];
                }
            }
        }
        let size = [frame.pixels.width() as i32, frame.pixels.height() as i32];
        let mut rects = BTreeMap::new();
        for (index, el) in comp
            .display_elements()
            .iter()
            .filter(|el| el.depth == 1)
            .enumerate()
        {
            if let Some([x, y, w, h]) = frame.hits.rect(index) {
                if !el.name.is_empty()
                    && w > 0
                    && h > 0
                    && x >= 0
                    && y >= 0
                    && x <= size[0] - w
                    && y <= size[1] - h
                    && rects.insert(el.name.clone(), [x, y, w, h]).is_some()
                {
                    return Err(format!("{name}: 控件重名 {}", el.name));
                }
            }
        }
        // Builder rounds the centered strokes of these odd-size glyphs up.
        let shifts: &[(&str, i32, i32)] = match name {
            "AlignToolbar.xml" => &[("n34", 1, 0), ("n37", 0, 1)],
            "GraphPropsPanel.xml" => &[("lineColor", 1, 0), ("fillColor", 1, 0)],
            _ => &[],
        };
        for &(key, dx, dy) in shifts {
            if let Some(&[x, y, w, h]) = rects.get(key) {
                let inset = if name == "GraphPropsPanel.xml" { 33 } else { 0 };
                if w > inset + dx && h > dy {
                    let glyph = image::imageops::crop_imm(
                        &frame.pixels,
                        (x + inset) as u32,
                        y as u32,
                        (w - inset - dx) as u32,
                        (h - dy) as u32,
                    )
                    .to_image();
                    image::imageops::replace(
                        &mut frame.pixels,
                        &glyph,
                        (x + inset + dx) as i64,
                        (y + dy) as i64,
                    );
                }
            }
        }
        if name == "BasicPropsPanel.xml" {
            captions::axis_labels(&mut frame.pixels, &rects);
            // The unchecked box in the property panel has a lighter outline than the base skin.
            if let Some(&[x, y, w, h]) = rects.get("useSourceSize") {
                for j in y..y + h {
                    for i in x..x + w.min(16) {
                        let p = frame.pixels.get_pixel_mut(i as u32, j as u32);
                        if p.0 == [41, 40, 40, 255] {
                            p.0 = [85, 85, 85, 255];
                        }
                    }
                }
            }
        }
        for (key, bitmap) in labels {
            if let Some(&[x, y, w, h]) = rects.get(&key) {
                let left = if captions::is_check(&key) {
                    // The checkbox glyph occupies the first 15 pixels. Repaint
                    // only the caption surface, preserving its measured slot.
                    let Ok(x0) = u32::try_from(x) else { continue };
                    let Ok(y0) = u32::try_from(y) else { continue };
                    let Some(&bg) = frame.pixels.get_pixel_checked(x0, y0) else {
                        continue;
                    };
                    let xmax = x0.saturating_add(w.max(0) as u32).min(frame.pixels.width());
                    let ymax = y0
                        .saturating_add(h.max(0) as u32)
                        .min(frame.pixels.height());
                    for yy in y0..ymax {
                        for xx in x0 + 15..xmax {
                            frame.pixels.put_pixel(xx, yy, bg);
                        }
                    }
                    x + 17
                } else {
                    x + (w - bitmap.width() as i32) / 2
                };
                captions::paint_label(&mut frame.pixels, &bitmap, left, y + 4);
            }
        }
        if name == "MenuBar.xml" {
            if let Some([_, y, _, _]) = rects.get("n4") {
                menu_gradient(project, &mut frame.pixels, *y);
            }
        }
        Ok(Self {
            size,
            rects,
            #[cfg(test)]
            pixels: frame.pixels.clone(),
            image: render_image(frame.pixels),
        })
    }
    fn rect(&self, name: &str) -> Result<[i32; 4], String> {
        self.rects
            .get(name)
            .copied()
            .ok_or_else(|| format!("缺少可见控件 {name}：{:?}", self.rects.keys()))
    }
    pub(super) fn layer(&self) -> Div {
        div()
            .relative()
            .flex_none()
            .w(px(self.size[0] as f32))
            .h(px(self.size[1] as f32))
            .child(
                gpui::img(self.image.clone())
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
    }
    fn target(&self, name: &'static str) -> Stateful<Div> {
        let [x, y, w, h] = self.rects[name];
        div()
            .id(name)
            .absolute()
            .left(px(x as f32))
            .top(px(y as f32))
            .w(px(w as f32))
            .h(px(h as f32))
            .cursor_pointer()
            .hover(|d| d.bg(gpui::rgba(0x82bcff45)))
            .active(|d| d.bg(gpui::rgba(0x82bcff85)))
    }
    // Render unavailable controls subdued. Several controller pages share a rectangle.
    fn dim(&self, mut layer: Div, enabled: &[&str]) -> Div {
        for (key, &[x, y, w, h]) in &self.rects {
            if !enabled.contains(&key.as_str())
                && !enabled
                    .iter()
                    .any(|n| self.rects.get(*n) == Some(&[x, y, w, h]))
                && w >= 16
                && h >= 16
            {
                layer = layer.child(
                    div()
                        .absolute()
                        .left(px(x as f32))
                        .top(px(y as f32))
                        .w(px(w as f32))
                        .h(px(h as f32))
                        .bg(gpui::rgba(0x383838c0)),
                );
            }
        }
        layer
    }
}
pub(super) struct Skin {
    labels: captions::Labels,
    root: PathBuf,
    toolbar: View,
    profile: Arc<RenderImage>,
    objects: View,
    align: View,
    props: View,
    parts: BTreeMap<(&'static str, bool), View>,
    icons: BTreeMap<String, View>,
    pub left: f32,
    pub right: f32,
    pub rail: f32,
    pub top: f32,
    pub background: u32,
    prop_height: i32,
    align_y: i32,
    object_y: i32,
}
fn dimensions(c: &fgui_model::Component) -> Result<[i32; 2], String> {
    parse_size(c.doc.root.attr("size").unwrap_or_default())
}
fn pos(c: &fgui_model::Component, name: &str) -> Result<[i32; 2], String> {
    let e = c.element(name).map_err(|e| e.to_string())?;
    let (x, y) = e
        .attr("xy")
        .unwrap_or_default()
        .split_once(',')
        .ok_or("缺少组件位置")?;
    Ok([
        x.parse().map_err(|_| "无效 X")?,
        y.parse().map_err(|_| "无效 Y")?,
    ])
}
pub(super) fn transport(skin: Option<&Skin>, label: &'static str) -> Stateful<Div> {
    let key = match label {
        "暂停" | "播放" => "play",
        "下一帧" => "nextFrame",
        "上一帧" => "prevFrame",
        _ => return button(label),
    };
    let Some(skin) = skin else {
        return if key == "play" {
            primary(label)
        } else {
            button(label)
        };
    };
    let v = skin.part("movie", label == "暂停");
    div()
        .id(label)
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .px_1()
        .h(px(28.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x535353)))
        .active(|s| s.bg(rgb(0x282828)))
        .child(v.region(v.rects[key]))
        .child(label)
}
impl Skin {
    // Dock widths follow the desktop layout, not the intrinsic size of individual widgets.
    pub(super) fn dock_widths(&self, width: f32) -> (f32, f32) {
        const CENTER_WITH_GUTTERS: f32 = 438.;
        let target_left = self.left.max(449.);
        let target_right = self.right.max(433.);
        let growth = target_left + target_right - self.left - self.right;
        let extra = (width - self.left - self.right - CENTER_WITH_GUTTERS).clamp(0., growth);
        let left = (extra * (target_left - self.left) / growth.max(1.)).round();
        (self.left + left, self.right + extra - left)
    }
    pub(super) fn track_origin(&self) -> f32 {
        self.part("timeline", false)
            .rects
            .get("n17777")
            .map_or(162., |r| (r[0] + r[2]) as f32)
    }
    pub(super) fn movie_values(&self, fps: String, repeat: String, delay: String) -> Div {
        let v = self.part("movie", false);
        let mut panel = div().flex().flex_col().gap_1().w_full();
        for (field, title, value) in [
            ("fps", "n81", fps),
            ("repeatDelay", "n62", repeat),
            ("frameDelay", "n64", delay),
        ] {
            let r = v.rects[field];
            if let Some(&label) = v.rects.get(title) {
                panel = panel.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(v.region(label))
                        .child(
                            v.region(r)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(value),
                        ),
                );
            }
        }
        panel
    }
    pub(super) fn load(root: &Path) -> Result<Self, String> {
        let project = Project::open(root).map_err(|e| e.to_string())?;
        let pkg = project.package("Builder").map_err(|e| e.to_string())?;
        let component = |name: &str| project.load_component(pkg, name).map_err(|e| e.to_string());
        let main = component("MainView.xml")?;
        let doc = component("DocumentView.xml")?;
        let background = main
            .doc
            .root
            .attr("bgColor")
            .and_then(|v| u32::from_str_radix(v.trim_start_matches('#'), 16).ok())
            .unwrap_or(0x383838)
            & 0xffffff;
        let top = pos(&main, "holder")?[1].clamp(40, 100) as f32;
        let left = dimensions(&component("LibraryView.xml")?)?[0].clamp(180, 360) as f32;
        let right = dimensions(&component("InspectorView.xml")?)?[0].clamp(280, 380) as f32;
        let rail = pos(&doc, "docContainer")?[0].clamp(32, 64) as f32;
        let origin = pos(&doc, "docContainer")?[1];
        let object_y = pos(&doc, "objToolbar")?[1]
            .saturating_sub(origin)
            .clamp(0, 8192);
        let align_y = pos(&doc, "alignToolbar")?[1]
            .saturating_sub(origin)
            .clamp(0, 8192);
        let mut renderer = fgui_render::Renderer::default();
        renderer.backdrop = Some([
            (background >> 16) as u8,
            (background >> 8) as u8,
            background as u8,
        ]);
        let mut view = |key| View::build(&project, &mut renderer, key);
        let toolbar = view("Toolbar.xml")?;
        let objects = view("ObjectToolbar.xml")?;
        let align = view("AlignToolbar.xml")?;
        let props = view("BasicPropsPanel.xml")?;
        for name in [
            "text",
            "richtext",
            "inputtext",
            "graph",
            "list",
            "loader",
            "group",
            "ungroup",
        ] {
            objects.rect(name)?;
        }
        for (name, _) in ALIGN {
            align.rect(name)?;
        }
        for name in ["tbTest", "tbCanvas", "tbReload", "branches", "viewScale"] {
            toolbar.rect(name)?;
        }
        let (parts, icons) = parts::load(&project, &mut renderer)?;
        let mut prop_height = 0;
        for name in [
            "name", "x", "y", "width", "height", "scaleX", "scaleY", "skewX", "skewY", "pivotX",
            "pivotY", "rotation", "alpha",
        ] {
            let [_, y, _, h] = props.rect(name)?;
            prop_height = prop_height.max(y + h);
        }
        Ok(Self {
            root: root.into(),
            labels: Default::default(),
            toolbar,
            profile: chrome::profile_icon(),
            objects,
            align,
            props,
            parts,
            icons,
            left,
            right,
            top,
            background,
            rail,
            prop_height: prop_height.max(255),
            object_y,
            align_y,
        })
    }
    fn images(&self) -> impl Iterator<Item = Arc<RenderImage>> + '_ {
        [
            self.toolbar.image.clone(),
            self.objects.image.clone(),
            self.align.image.clone(),
            self.props.image.clone(),
        ]
        .into_iter()
        .chain(self.labels.images())
        .chain(std::iter::once(self.profile.clone()))
        .chain(
            self.parts
                .values()
                .chain(self.icons.values())
                .map(|v| v.image.clone()),
        )
    }
}
/// An explicit empty value opts out, even in a checkout next to fgui-agent.
pub(super) fn discover() -> Option<PathBuf> {
    if let Some(s) = std::env::var_os("FGUI_UI") {
        return (!s.is_empty()).then(|| PathBuf::from(s));
    }
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.join("ui"));
        }
    }
    if let Ok(dir) = std::env::current_dir() {
        dirs.push(dir.join("FairyGUI-Editor/ui"));
        dirs.push(dir.join("../fgui-agent/FairyGUI-Editor/ui"));
    }
    dirs.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fgui-agent/FairyGUI-Editor/ui"));
    dirs.into_iter()
        .find(|root| root.join("assets/Builder/MainView.xml").is_file())
}

// Fit to a whole pixel box, but sample both axes using the same unrounded scale.
// GPUI rounds the destination quad, stretching the shorter axis of a fitted image.
fn fitted_preview(
    source: &gpui::RenderImage,
    w: usize,
    h: usize,
    width: usize,
    height: usize,
    scale: f32,
) -> Option<std::sync::Arc<gpui::RenderImage>> {
    if w == 0 || h == 0 || width == 0 || height == 0 || width.checked_mul(height)? > 1_048_576 {
        return None;
    }
    let data = source.as_bytes(0)?;
    if data.len() != w.checked_mul(h)?.checked_mul(4)? {
        return None;
    }
    let axis = |i: usize, n: usize| {
        let pos = ((i as f32 + 0.5) / scale - 0.5).clamp(0., (n - 1) as f32);
        let lo = pos.floor() as usize;
        (lo, (lo + 1).min(n - 1), pos - lo as f32)
    };
    let columns: Vec<_> = (0..width).map(|x| axis(x, w)).collect();
    let mut pixels = image::RgbaImage::new(width as u32, height as u32);
    for (x, y, pixel) in pixels.enumerate_pixels_mut() {
        let (x0, x1, u) = columns[x as usize];
        let (y0, y1, v) = axis(y as usize, h);
        // For a two-colour edge, accumulate coverage before fixed-point quantization.
        // Rounding four weights independently changes even solid fills.
        let texel = |x: usize, y: usize| {
            let off = 4 * (y * w + x);
            &data[off..off + 4]
        };
        let taps = [texel(x0, y0), texel(x1, y0), texel(x0, y1), texel(x1, y1)];
        if let Some(other) = taps.iter().copied().find(|v| *v != taps[0]) {
            if taps.iter().all(|v| *v == taps[0] || *v == other) {
                let weights = [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v];
                let coverage = (0..4)
                    .filter(|&i| taps[i] == other)
                    .map(|i| weights[i])
                    .sum::<f32>();
                let a = (coverage * 256.).round() as u32;
                for c in 0..4 {
                    pixel.0[c] =
                        ((u32::from(taps[0][c]) * (256 - a) + u32::from(other[c]) * a + 256 / 2)
                            / 256) as u8;
                }
                continue;
            }
        } else {
            pixel.0.copy_from_slice(taps[0]);
            continue;
        }
        for c in 0..4 {
            let at = |x: usize, y: usize| data[4 * (y * w + x) + c] as f32;
            let row = |y| at(x0, y) * (1. - u) + at(x1, y) * u;
            pixel.0[c] = (row(y0) * (1. - v) + row(y1) * v).round() as u8;
        }
    }
    Some(std::sync::Arc::new(gpui::RenderImage::new(vec![
        image::Frame::new(pixels),
    ])))
}
impl Editor {
    pub(super) fn reload_ui(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let source = self.skin.as_ref().map(|s| s.root.clone()).or_else(discover);
        let result = source
            .ok_or_else(|| "请设置 FGUI_UI 指向编辑器 UI 工程".to_string())
            .and_then(|path| Skin::load(&path));
        match result {
            Ok(next) => {
                if let Some(old) = self.skin.replace(next.attach(window, cx)) {
                    for img in old.images() {
                        cx.drop_image(img, Some(window));
                    }
                }
                self.status = "已重新加载 Builder 工作台".into();
            }
            Err(e) => self.status = format!("界面未更新：{e}"),
        }
        cx.notify();
    }
    pub(super) fn editor_header(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let mut names = vec!["tbReload", "branches", "viewScale", "tbLang", "tbBranch"];
        let view = &skin.toolbar;
        let mut line = view.layer().child(
            view.target("tbReload")
                .on_click(cx.listener(|this, _, w, cx| this.reload_ui(w, cx))),
        );
        for (id, action) in [("tbLang", "多语言"), ("tbBranch", "工程分支")] {
            if view.rects.contains_key(id) {
                line = line.child(view.target(id).on_click(
                    cx.listener(move |this, _, w, cx| this.project_action(action, w, cx)),
                ));
            }
        }
        if self.ws.doc().is_some() {
            names.push("tbTest");
            line = line.child(
                view.target("tbTest")
                    .on_click(cx.listener(|this, _, _, cx| this.open_runtime(cx))),
            );
        }
        let can_publish = !self.project_tools.publishing
            && !self.unsaved()
            && !self.changed_input(cx)
            && self.target_package().is_some();
        for (id, action, enabled) in [
            (
                "tbSaveAll",
                "全部保存",
                self.ws.writable() || self.unsaved() || self.changed_input(cx),
            ),
            ("tbCreatePkg", "新建包", self.ws.project.branch.is_none()),
            (
                "tbImport",
                "导入素材",
                self.ws.project.branch.is_none() && self.target_package().is_some(),
            ),
            (
                "tbCreateMc",
                "新建动画",
                self.ws.project.branch.is_none()
                    && self.target_package().is_some()
                    && !self.project_tools.publishing,
            ),
            (
                "tbCreateFont",
                "新建位图字体",
                self.ws.project.branch.is_none()
                    && self.target_package().is_some()
                    && !self.project_tools.publishing,
            ),
            ("tbPublish", "发布当前包", can_publish),
            ("tbPublishDesc", "当前包定义", can_publish),
            (
                "tbPublishSettings",
                "发布设置",
                !self.project_tools.publishing && self.ws.project.branch.is_none(),
            ),
            (
                "tbSave",
                "保存",
                self.ws.writable()
                    || self.ws.doc().is_some_and(|d| d.dirty)
                    || self.staged_count() > 0
                    || (self.editing.is_some()
                        && self.editing.as_ref().is_some_and(|(k, _)| k != "目标包")),
            ),
        ] {
            if enabled && view.rects.contains_key(id) {
                names.push(id);
                line = line.child(view.target(id).on_click(
                    cx.listener(move |this, _, w, cx| this.project_action(action, w, cx)),
                ));
            }
        }
        if self.ws.writable() || self.ws.project.branch.is_none() && self.target_package().is_some()
        {
            for &(id, label, _, _) in CREATE_COMPONENTS {
                if !view.rects.contains_key(id) {
                    continue;
                }
                names.push(id);
                line = line.child(view.target(id).on_click(cx.listener(
                    move |this, _, window, cx| {
                        if this.leave(cx) {
                            this.zen = false;
                            this.editing = Some((label.into(), String::new()));
                            this.value
                                .update(cx, |field, cx| field.set(String::new(), cx));
                            window.focus(&this.value.focus_handle(cx));
                        }
                    },
                )));
            }
        }
        if self.ws.writable() {
            names.push("tbCanvas");
            line = line.child(
                view.target("tbCanvas")
                    .on_click(cx.listener(|this, _, w, cx| {
                        if this.leave(cx) {
                            this.zen = false;
                            this.start_size(w, cx);
                        }
                    })),
            );
        }
        let branch = self
            .ws
            .project
            .branch
            .clone()
            .unwrap_or_else(|| "主干".into());
        line = line
            .child(
                view.target("branches")
                    .cursor_default()
                    .px_1()
                    .truncate()
                    .text_color(rgb(0xbdbdbd))
                    .flex()
                    .items_center()
                    .when(branch == "主干", |d| {
                        d.child(skin.caption("主干", 0xbdbdbd))
                    })
                    .when(branch != "主干", |d| d.child(branch)),
            )
            .child(
                view.target("viewScale")
                    .debug_selector(|| "zoom-picker".to_owned())
                    .flex()
                    .items_center()
                    .px_1()
                    .child(skin.latin_label(
                        &if self.ws.doc().is_some() {
                            self.preview.stage.percent()
                        } else {
                            "100%".into()
                        },
                        0xbdbdbd,
                        4.,
                    ))
                    .when_some(self.preview.stage.zoom_input.as_ref(), |d, input| {
                        d.child(super::stage::zoom::menu(input, cx))
                    })
                    .on_click(cx.listener(|this, _, w, cx| this.toggle_zoom(w, cx))),
            );
        if view.rects.contains_key("lang") {
            names.push("lang");
            line = line.child(
                view.target("lang")
                    .cursor_default()
                    .flex()
                    .items_center()
                    .px_1()
                    .text_color(rgb(0xbdbdbd))
                    .child(skin.optional_value("(无)")),
            );
        }
        let mut title = div()
            .relative()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-2.))
                    .right(px(-2.))
                    .child(skin.part("menu", false).fill()),
            )
            .flex()
            .items_center()
            .pl(px(2.));
        for (label, commands) in [
            (
                "文件",
                &[
                    "新建工程",
                    "打开工程",
                    "新建包",
                    "新建组件",
                    "保存",
                    "全部保存",
                    "发布当前包",
                    "发布设置",
                    "工程分支",
                    "多语言",
                    "发布全部包",
                    "仅发布定义",
                    "还原文件",
                    "关闭当前",
                ][..],
            ),
            ("编辑", &["撤销", "重做", "上移", "下移", "删除"][..]),
            (
                "资源",
                &[
                    "目标包",
                    "导入素材",
                    "搜索资源",
                    "导出标记",
                    "重命名资源",
                    "移动资源",
                    "跨包移动",
                    "复制资源",
                    "新建目录",
                    "移动所在目录",
                    "移入回收站",
                    "回收站",
                    "图片缩放",
                ][..],
            ),
            ("工具", &["运行预览", "重载界面"][..]),
            (
                "视图",
                &[
                    if self.zen {
                        "显示面板"
                    } else {
                        "专注画布"
                    },
                    "适合画布",
                    "实际尺寸",
                    "适合选区",
                    "导航缩略图",
                    "标尺与参考线  Ctrl+R",
                    "显示网格",
                    "网格吸附",
                    "网格设置",
                    "变换手柄",
                    "控制器",
                    "关联",
                    "属性控制",
                    "列表项",
                    "原始属性",
                ][..],
            ),
            ("帮助", &["关于工作台"][..]),
        ] {
            let opened = self.docks.menu == Some(label);
            let mut item = div()
                .id(label)
                .debug_selector(move || format!("menu-label-{label}"))
                .relative()
                .w(px(49.))
                .h(px(20.))
                .flex()
                .items_center()
                .pl(px(10.))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(0xaecbf0)))
                .child(skin.caption(label, 0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.docks.menu = (!opened).then_some(label);
                    cx.notify();
                }));
            if opened {
                let mut popup = div()
                    .id("workbench-menu")
                    .absolute()
                    .top(px(20.))
                    .left_0()
                    .w(px(145.))
                    .bg(rgb(0x383838))
                    .text_color(rgb(0xbdbdbd))
                    .border_1()
                    .border_color(rgb(0x292828))
                    .shadow_md()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.docks.menu = None;
                        cx.notify();
                    }));
                for &command in commands {
                    popup = popup.child(
                        div()
                            .id(command)
                            .debug_selector(move || format!("menu-command-{command}"))
                            .h(px(25.))
                            .flex()
                            .items_center()
                            .px_2()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0x3b4b67)))
                            .child(match command {
                                "显示网格" if self.ws.grid.visible => "显示网格    ✓",
                                "网格吸附" if self.ws.grid.snap => "网格吸附    ✓",
                                "导航缩略图" if self.preview.stage.minimap => "导航缩略图   ✓",
                                "导航缩略图" => "导航缩略图  Ctrl+M",
                                "网格设置" => "网格设置  Ctrl+Alt+G",
                                _ => command,
                            })
                            .on_click(cx.listener(move |this, _, w, cx| {
                                cx.stop_propagation();
                                this.docks.menu = None;
                                match command {
                                    "新建工程" | "打开工程" | "新建包" | "新建组件" | "保存"
                                    | "发布当前包" | "目标包" | "导入素材" | "重命名资源"
                                    | "导出标记" | "移动资源" | "图片缩放" | "跨包移动"
                                    | "复制资源" | "新建目录" | "移动所在目录" | "移入回收站"
                                    | "发布全部包" | "仅发布定义" => {
                                        this.project_action(command, w, cx)
                                    }
                                    "回收站" | "发布设置" | "工程分支" | "多语言" => {
                                        this.project_action(command, w, cx)
                                    }
                                    "全部保存" => this.save_all(cx),
                                    "还原文件" => this.revert_document(cx),
                                    "撤销" => this.history(false, cx),
                                    "重做" => this.history(true, cx),
                                    "上移" | "下移" | "删除" => {
                                        if this.ws.writable() && this.ws.doc().is_some() {
                                            let action = match command {
                                                "上移" => Tool::Layer(true),
                                                "下移" => Tool::Layer(false),
                                                _ => Tool::Delete,
                                            };
                                            this.structure(action, w, cx);
                                        }
                                    }
                                    "关闭当前" => {
                                        this.close_tab(cx);
                                    }
                                    "重载界面" => this.reload_ui(w, cx),
                                    "专注画布" | "显示面板" => this.toggle_panels(cx),
                                    "适合画布" => {
                                        this.apply_zoom(super::stage::zoom::Zoom::Canvas, w, cx)
                                    }
                                    "实际尺寸" => {
                                        this.apply_zoom(super::stage::zoom::Zoom::Scale(1.), w, cx)
                                    }
                                    "适合选区" => {
                                        this.apply_zoom(super::stage::zoom::Zoom::Selection, w, cx)
                                    }
                                    "导航缩略图" => this.toggle_minimap(w, cx),
                                    "显示网格" | "网格吸附" | "网格设置" => {
                                        this.grid_action(command, w, cx)
                                    }
                                    "标尺与参考线  Ctrl+R" => this.toggle_rulers(cx),
                                    "变换手柄" => this.toggle_transform(cx),
                                    "控制器" => {
                                        this.zen = false;
                                        this.switch_browser(docks::Browser::Controllers, cx);
                                    }
                                    "关联" | "属性控制" | "列表项" | "原始属性" => {
                                        let page = match command {
                                            "关联" => docks::Inspect::Relations,
                                            "属性控制" => docks::Inspect::Gear,
                                            "列表项" => docks::Inspect::Items,
                                            _ => docks::Inspect::Source,
                                        };
                                        if this.ws.doc().is_some_and(|doc| page.available(doc)) {
                                            this.zen = false;
                                            this.switch_inspector(page, cx);
                                        } else {
                                            this.status = "当前选择不支持此属性页".into();
                                        }
                                    }
                                    "运行预览" if this.ws.doc().is_some() => {
                                        this.open_runtime(cx)
                                    }
                                    "运行预览" => this.status = "请先打开组件".into(),
                                    "搜索资源" => this.open_resource_search(w, cx),
                                    "关于工作台" => {
                                        this.status = format!(
                                            "REA · 原生组件工作区 {}",
                                            env!("CARGO_PKG_VERSION")
                                        )
                                    }
                                    _ => unreachable!(),
                                }
                                cx.notify();
                            })),
                    );
                }
                popup = self.plugin_menu(popup, label, cx);
                item = item.child(gpui::deferred(popup).with_priority(2));
            }
            title = title.child(item);
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .bg(rgb(skin.background))
            .text_xs()
            .h(px(skin.top))
            .child(title.h(px(22.)).text_color(rgb(0)))
            .pt_0()
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .mt(px(1.))
                    .child(
                        div()
                            .id("builder-toolbar")
                            .min_w_0()
                            .flex_1()
                            .overflow_x_scroll()
                            .child({
                                let mut toolbar = view.dim(line, &names);
                                if let Some(&[x, y, w, h]) = view.rects.get("lang") {
                                    toolbar = toolbar.child(
                                        div()
                                            .id("toolbar-search")
                                            .flex_none()
                                            .size(px(24.))
                                            .flex()
                                            .justify_center()
                                            .items_center()
                                            .cursor_pointer()
                                            .hover(|d| d.bg(rgb(0x454545)))
                                            .child(
                                                skin.panel_icon("search").relative().top(px(-1.)),
                                            )
                                            .on_click(cx.listener(|this, _, w, cx| {
                                                this.open_resource_search(w, cx)
                                            }))
                                            .absolute()
                                            .left(px((x + w + 18) as f32))
                                            .top(px((y + (h - 24) / 2) as f32)),
                                    );
                                }
                                toolbar
                            }),
                    )
                    .child(
                        skin.local_profile()
                            .flex_none()
                            .mt(px(3.))
                            .mr(px(6.))
                            .id("local-profile")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.status = "本地工作台 · 未登录".into();
                                cx.notify();
                            })),
                    ),
            )
    }
    // Builder keeps the tool glyphs at full contrast. When selection is incomplete,
    // offer a non-mutating next step instead of triggering a document operation.
    fn selection_hint(
        &self,
        view: &View,
        key: &'static str,
        message: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = self.docks.menu == Some(key);
        let mut target = super::pointer::rail(view.target(key), key).on_click(cx.listener(
            move |this, _, w, cx| {
                if this.leave(cx) {
                    w.focus(&this.canvas_focus);
                    this.docks.menu = (!open).then_some(key);
                    cx.notify();
                }
            },
        ));
        if open {
            let popup = div()
                .id("selection-tip")
                .absolute()
                .left(px(32.))
                .bottom_0()
                .bg(rgb(0x383838))
                .text_color(rgb(0xeeeeee))
                .text_xs()
                .p_2()
                .whitespace_nowrap()
                .border_1()
                .border_color(rgb(0x292828))
                .shadow_md()
                .child(message)
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.docks.menu = None;
                    cx.notify();
                }));
            target = target.child(gpui::deferred(popup).with_priority(2));
        }
        target
    }
    pub(super) fn editor_rail(&self, skin: &Skin, cx: &mut Context<Self>) -> Stateful<Div> {
        let obj = &skin.objects;
        let mut objects = obj.layer();
        let mut names = Vec::new();
        let count = self.ws.doc().map_or(0, |d| d.selection().len());
        if self.ws.writable() {
            for (name, kind) in [
                ("text", Insert::Text),
                ("graph", Insert::Graph),
                ("richtext", Insert::RichText),
                ("inputtext", Insert::InputText),
                ("list", Insert::List),
                ("loader", Insert::Loader),
                ("loader3D", Insert::Loader3D),
            ] {
                names.push(name);
                objects = objects.child(super::pointer::rail(obj.target(name), name).on_click(
                    cx.listener(move |this, _, w, cx| this.structure(Tool::Insert(kind), w, cx)),
                ));
            }
            for (name, enabled) in [
                ("group", count > 1),
                ("ungroup", self.ws.doc().is_some_and(|d| d.group_selected())),
            ] {
                names.push(name);
                if enabled {
                    objects = objects.child(super::pointer::rail(obj.target(name), name).on_click(
                        cx.listener(move |this, _, w, cx| {
                            if this.leave(cx) {
                                this.status = if name == "group" {
                                    this.ws.group_selection()
                                } else {
                                    this.ws.ungroup()
                                }
                                .map(|_| "已更新组合".into())
                                .unwrap_or_else(|e| e);
                                w.focus(&this.canvas_focus);
                            }
                        }),
                    ));
                } else {
                    let hint = if name == "group" {
                        "成组需要至少两个对象，按 Ctrl+A 全选可见对象"
                    } else {
                        "请先选中一个组再解组"
                    };
                    objects = objects.child(self.selection_hint(obj, name, hint, cx));
                }
            }
        }
        let mut align = skin.align.layer();
        let mut enabled = Vec::new();
        if self.ws.writable() && count >= 1 {
            for (name, action) in ALIGN {
                enabled.push(name);
                if !self.ws.layout_available(&self.preview.stage.hits, action) {
                    let hint = match action.minimum() {
                        2 if count < 2 => "需要至少两个对象，按 Ctrl+A 全选可见对象",
                        _ => "请选择可移动且有明确尺寸的普通对象",
                    };
                    align = align.child(self.selection_hint(&skin.align, name, hint, cx));
                    continue;
                }
                align = align.child(
                    super::pointer::rail(skin.align.target(name), name).on_click(cx.listener(
                        move |this, _, w, cx| {
                            if matches!(action, Layout::Grid) {
                                this.start_table(w, cx);
                            } else if let Layout::Gap(axis, _) = action {
                                this.start_toolbar_gap(axis, w, cx);
                            } else if this.leave(cx) {
                                w.focus(&this.canvas_focus);
                                this.status = this
                                    .ws
                                    .arrange(&this.preview.stage.hits, action)
                                    .map(|_| "已应用排版".into())
                                    .unwrap_or_else(|e| e);
                            }
                        },
                    )),
                );
            }
        }
        let hand = self.preview.stage.hand_active();
        let pointer = skin.part("pointer_tools", hand);
        let mut buttons = div()
            .absolute()
            .top_0()
            .left_0()
            .w(px(skin.rail - 2.))
            .h(px(78.));
        for (key, drag) in [("arrow", false), ("hand", true)] {
            let [x, y, w, h] = pointer.rects[key];
            buttons = buttons.child(
                super::pointer::rail(
                    div()
                        .id(key)
                        .absolute()
                        .left(px((x - 1) as f32))
                        .top(px((y - 28) as f32))
                        .w(px(w as f32))
                        .h(px(h as f32))
                        .cursor_pointer()
                        .hover(|d| d.bg(rgb(0x454545)))
                        .child(pointer.region([x, y, w, h])),
                    key,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.cancel_drag(cx);
                    this.preview.stage.hand_tool = drag;
                    window.focus(&this.canvas_focus);
                    cx.notify();
                })),
            );
        }
        buttons = buttons.child(
            div()
                .absolute()
                .left(px(7.))
                .top(px(72.))
                .w(px(21.))
                .h(px(1.))
                .bg(rgb(0x292828)),
        );
        div()
            .id("builder-tools")
            .flex_none()
            .w(px(skin.rail))
            .border_l_1()
            .border_r_1()
            .border_b_1()
            .border_color(rgb(0x292828))
            .min_h_0()
            .overflow_y_scroll()
            .bg(rgb(skin.background))
            .child(
                div()
                    .relative()
                    .h(px((skin.align_y + skin.align.size[1])
                        .max(skin.object_y + skin.objects.size[1])
                        .saturating_add(33) as f32))
                    .child(buttons)
                    .child(
                        obj.dim(objects, &names)
                            .absolute()
                            .top(px((skin.object_y + 33) as f32))
                            .left(px(2.)),
                    )
                    .child(
                        skin.align
                            .dim(align, &enabled)
                            .absolute()
                            .top(px((skin.align_y + 33) as f32))
                            .left(px(2.)),
                    ),
            )
    }
    pub(super) fn thumbnail(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        use super::resource_preview::inspect;
        let selected = self
            .project_tools
            .selected
            .filter(|&i| self.ws.entries.get(i).is_some_and(|e| !e.component));
        let id = selected.or_else(|| self.ws.doc().map(|doc| doc.entry));
        let key = id
            .map(|i| {
                let e = &self.ws.entries[i];
                format!(
                    "dock-inspect:{}:{}:{}",
                    self.ws.project.packages[e.package].info.id, e.id, e.path
                )
            })
            .unwrap_or_else(|| "dock-empty".into());
        let inspection = window.use_keyed_state(gpui::SharedString::from(key), cx, |_, _| {
            inspect::Inspection::default()
        });
        let mut panel = docks::panel_frame(div(), 0.)
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .text_xs()
            .when_some(self.skin.as_ref(), |d, s| {
                d.child(
                    div()
                        .flex_none()
                        .flex()
                        .h(px(28.))
                        .child(docks::panel_tab(s, "预览", true, 59.).cursor_default())
                        .child(docks::tab_tail(0.))
                        .when(id.is_some(), |d| {
                            d.child(inspect::controls(&inspection, cx))
                        }),
                )
            });
        if let Some(i) = selected {
            return panel.child(self.resource_dock(i, inspection, window, cx));
        }
        if let (Some(doc), Some(frame)) = (self.ws.doc(), self.preview.frame.as_ref()) {
            let [w, h] = self.preview.stage.image;
            panel = panel
                .child(
                    div()
                        .flex_none()
                        .h(px(29.))
                        .px_1()
                        .flex()
                        .items_center()
                        .text_color(rgb(0xbdbdbd))
                        .pl(px(5.))
                        .when_some(self.skin.as_ref(), |d, skin| {
                            d.child(skin.latin_label(
                                &format!("{}    {w}x{h}", self.ws.entries[doc.entry].name),
                                0xbdbdbd,
                                5.,
                            ))
                        })
                        .child(div().flex_1())
                        .when_some(self.skin.as_ref(), |d, skin| {
                            let v = skin.part("preview_bar", false);
                            d.when_some(v.rects.get("option"), |d, &r| {
                                d.child(
                                    v.region(r)
                                        .relative()
                                        .left(px(-3.))
                                        .id("preview-settings")
                                        .cursor_pointer()
                                        .hover(|s| s.bg(rgb(0x454545)))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            if this.leave(cx) && this.ws.writable() {
                                                this.start_size(window, cx);
                                            }
                                        })),
                                )
                            })
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .px_2()
                        .pb(px(7.))
                        .child(inspect::pane(
                            &inspection,
                            {
                                let zoom = inspection.read(cx).zoom();
                                let frame = frame.clone();
                                let cache = self.thumbnail_cache.clone();
                                gpui::canvas(
                                    |_, _, _| (),
                                    move |b, _, window, cx| {
                                        let scale = (f32::from(b.size.width) / w)
                                            .min(f32::from(b.size.height) / h)
                                            .min(zoom);
                                        let width = px((w * scale).round());
                                        let height = px((h * scale).round());
                                        let pos = gpui::point(
                                            b.origin.x + ((b.size.width - width) * 0.5).floor(),
                                            b.origin.y + ((b.size.height - height) * 0.5).floor(),
                                        );
                                        let mut cache = cache.borrow_mut();
                                        let dims =
                                            (f32::from(width) as usize, f32::from(height) as usize);
                                        if cache.as_ref().is_some_and(|(key, old, _)| {
                                            *key != dims
                                                || !old.ptr_eq(&std::sync::Arc::downgrade(&frame))
                                        }) {
                                            if let Some((_, _, old)) = cache.take() {
                                                cx.drop_image(old, Some(window));
                                            }
                                        }
                                        if scale < 1. && cache.is_none() {
                                            if let Some(image) = fitted_preview(
                                                &frame, w as usize, h as usize, dims.0, dims.1,
                                                scale,
                                            ) {
                                                *cache = Some((
                                                    dims,
                                                    std::sync::Arc::downgrade(&frame),
                                                    image,
                                                ));
                                            }
                                        }
                                        let frame =
                                            cache.as_ref().map_or(&frame, |(_, _, img)| img);
                                        let _ = window.paint_image(
                                            Bounds::new(pos, size(width, height)),
                                            Default::default(),
                                            frame.clone(),
                                            0,
                                            false,
                                        );
                                    },
                                )
                                .size_full()
                            },
                            cx,
                        )),
                );
        }
        panel
    }
    fn package_selector(&self, skin: &Skin, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = self.docks.menu == Some("library-package");
        let combo = skin.part("package_combo", false);
        let mut selector = div()
            .id("library-package")
            .absolute()
            .left(px(5.))
            .top(px(3.))
            .w(px(200.))
            .max_w(gpui::relative(0.50))
            .h(px(20.))
            .border_1()
            .border_color(rgb(if open { 0x82bcff } else { 0x515151 }))
            .bg(rgb(0x454545))
            .px_1()
            .flex()
            .items_center()
            .text_color(rgb(0xbdbdbd))
            .text_xs()
            .cursor_pointer()
            .hover(|d| d.border_color(rgb(0x818181)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(match &self.ws.library_package {
                        Some(name) => div().child(name.clone()),
                        None => skin.caption("所有包", 0xbdbdbd).relative().left(px(-1.)),
                    }),
            )
            .child(
                combo
                    .region([combo.size[0] - 18, 1, 17, 18])
                    .absolute()
                    .right_0()
                    .top_0(),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.docks.menu = (!open).then_some("library-package");
                cx.notify();
            }));
        if open {
            let mut popup = div()
                .id("package-options")
                .absolute()
                .top(px(20.))
                .left_0()
                .w_full()
                .max_h(px(240.))
                .overflow_y_scroll()
                .bg(rgb(0x383838))
                .border_1()
                .border_color(rgb(0x292828))
                .shadow_md()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.docks.menu = None;
                    cx.notify();
                }));
            for (i, package) in std::iter::once(None)
                .chain(
                    self.ws
                        .project
                        .packages
                        .iter()
                        .map(|p| Some(p.info.dir.clone())),
                )
                .enumerate()
            {
                popup = popup.child(
                    div()
                        .id(("scope", i))
                        .h(px(23.))
                        .px_1()
                        .truncate()
                        .when(package == self.ws.library_package, |d| d.bg(rgb(0x3b4b67)))
                        .hover(|d| d.bg(rgb(0x454545)))
                        .child(package.clone().unwrap_or_else(|| "所有包".into()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.ws.scope_library(package.clone());
                            for scroll in
                                [&this.library_scroll, &this.folder_scroll, &this.file_scroll]
                            {
                                scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
                            }
                            this.docks.menu = None;
                            cx.notify();
                        })),
                );
            }
            selector = selector.child(gpui::deferred(popup).with_priority(2));
        }
        selector
    }
    pub(super) fn library_header(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let v = skin.part("library", false);
        let h = v.rects["treeView"][1];
        let mut line = v
            .layer()
            .child(v.target("group").bg(rgb(skin.background)).cursor_default());
        let mut enabled = vec!["group"];
        if v.rects.contains_key("btnTwoColumn") {
            enabled.push("btnTwoColumn");
            line = line.child(
                v.target("btnTwoColumn")
                    .when(self.ws.split_library.is_some(), |d| {
                        d.bg(gpui::rgba(0x4c9adb55))
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        let enabled = this.ws.split_library.is_none();
                        this.ws.set_split_library(enabled);
                        if let Some(row) = this.ws.doc().and_then(|doc| {
                            this.ws.rows.iter().position(|r| r.entry == Some(doc.entry))
                        }) {
                            this.scroll_resource(row);
                        }
                        cx.notify();
                    })),
            );
        }
        if v.rects.contains_key("btnSync") && self.ws.doc().is_some() {
            enabled.push("btnSync");
            line = line.child(
                v.target("btnSync")
                    .when(self.follow_document, |v| v.bg(gpui::rgba(0x4c9adb55)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.follow_document = !this.follow_document;
                        this.follow_active_resource(cx);
                        this.status = if this.follow_document {
                            "资源库跟随活动文档"
                        } else {
                            "已关闭文档跟随"
                        }
                        .into();
                        cx.notify();
                    })),
            );
        }
        if v.rects.contains_key("btnRefresh") && !self.project_tools.publishing {
            enabled.push("btnRefresh");
            line = line.child(
                v.target("btnRefresh")
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.leave(cx) {
                            this.status = this
                                .ws
                                .refresh_library()
                                .map(|_| "已刷新资源目录".to_owned())
                                .unwrap_or_else(|e| e);
                            cx.notify();
                        }
                    })),
            );
        }
        for (name, locate) in [("btnCollapseAll", false), ("btnLocate", true)] {
            if locate && self.ws.doc().is_none() {
                continue;
            }
            enabled.push(name);
            line = line.child(v.target(name).on_click(cx.listener(move |this, _, _, cx| {
                let target = if locate {
                    this.ws.doc().map(|d| d.entry)
                } else {
                    None
                };
                this.search
                    .update(cx, |input, cx| input.set(String::new(), cx));
                if let Some(i) = this.ws.fold_library(target) {
                    this.scroll_resource(i);
                }
                cx.notify();
            })));
        }
        for key in ["btnRefresh", "btnSync", "btnTwoColumn", "btnLocate"] {
            if !enabled.contains(&key) {
                if let Some(&[x, y, w, h]) = v.rects.get(key) {
                    line = line.child(
                        div()
                            .absolute()
                            .left(px(x as f32))
                            .top(px(y as f32))
                            .w(px(w as f32))
                            .h(px(h as f32))
                            .bg(gpui::rgba(0x383838bb)),
                    );
                }
            }
        }
        div()
            .flex_none()
            .h(px(h as f32))
            .mr(px(-12.))
            .overflow_hidden()
            .flex()
            .justify_end()
            .relative()
            .child(line)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .right_0()
                    .h(px(1.))
                    .bg(rgb(0x292828)),
            )
            .child(self.package_selector(skin, cx))
    }
}
impl Skin {
    pub(super) fn add_controller_label(&self) -> Div {
        let v = self.part("gear", false);
        let [x, y, _, height] = v.rects["add"];
        div()
            .flex()
            .items_center()
            .gap(px(1.))
            .child(v.region([x, y, 16, height]).relative().left(px(-1.)))
            .child(self.caption("增加控制器", 0xbdbdbd).relative().top(px(1.)))
    }
    fn object_slots(
        kind: &str,
    ) -> Option<(
        &'static str,
        &'static [(&'static str, &'static str, &'static str, &'static str)],
    )> {
        Some(match kind {
            "text" | "inputtext" | "richtext" => (
                "text",
                &[
                    ("n17", "font", "font", ""),
                    ("n33", "fontSize", "fontSize", "12"),
                    ("n35", "color", "color", "#000000"),
                    ("n42", "leading", "leading", "3"),
                    ("n44", "letterSpacing", "letterSpacing", "0"),
                ],
            ),
            "image" => (
                "image",
                &[
                    ("n71", "color", "color", "#ffffff"),
                    ("n98", "flipHZ", "flip", "none"),
                    ("n87", "fillMethod", "fillMethod", "none"),
                    ("n103", "fillOrigin", "fillOrigin", "0"),
                    ("fillClockwise", "fillClockwise", "fillClockwise", "true"),
                    ("n100", "fillAmount", "fillAmount", "1"),
                ],
            ),
            "component" => (
                "component",
                &[("n68", "pageController", "pageController", "无")],
            ),
            "list" | "tree" => (
                "list",
                &[
                    ("n17", "layout", "layout", "col"),
                    ("n103", "repeatX", "lineItemCount", "0"),
                    ("n33", "lineGap", "lineGap", "0"),
                    ("n61", "columnGap", "colGap", "0"),
                ],
            ),
            _ => return None,
        })
    }
    pub(super) fn has_object_fields(&self, kind: &str) -> bool {
        let Some((name, rows)) = Self::object_slots(kind) else {
            return false;
        };
        let view = self.part(name, false);
        rows.iter().all(|(label, slot, _, _)| {
            view.rects.contains_key(*label) && view.rects.contains_key(*slot)
        })
    }
    /// Place interactive fields at their Builder template coordinates. Only draw
    /// populated slots, so unrelated template controls never suggest fake actions.
    pub(super) fn object_fields(
        &self,
        editor: &Editor,
        kind: &str,
        attrs: &BTreeMap<String, String>,
        writable: bool,
        cx: &mut Context<Editor>,
    ) -> Option<Div> {
        let (panel, rows) = Self::object_slots(kind)?;
        let view = self.part(panel, false);
        let mut panel = div()
            .relative()
            .w(px(270.))
            .flex_none()
            .text_xs()
            .text_color(rgb(0xbdbdbd));
        let mut bottom = 0.;
        let mut top = None;
        for &(label, slot, key, default) in rows {
            let (label, slot) = if key == "lineItemCount" {
                match attrs.get("layout").map(String::as_str) {
                    Some("flow_hz" | "flow_horizontal") => (label, slot),
                    Some("flow_vt" | "flow_vertical") => ("n97", "repeatY"),
                    _ => continue,
                }
            } else {
                (label, slot)
            };
            if key == "fillClockwise"
                && !attrs
                    .get("fillMethod")
                    .is_some_and(|v| v.starts_with("radial"))
            {
                continue;
            }
            let rect = *view.rects.get(label)?;
            let [x, y, w, h] = *view.rects.get(slot)?;
            let w = if slot == "flipHZ" {
                view.rects.get("flipVT").map_or(w, |v| v[0] + v[2] - x)
            } else {
                w
            };
            let first = *top.get_or_insert(y.min(rect[1]));
            let value = attrs
                .get(key)
                .or_else(|| {
                    if key == "colGap" {
                        attrs.get("columnGap")
                    } else {
                        None
                    }
                })
                .map_or(default, String::as_str)
                .to_owned();
            let enabled = writable
                && match kind {
                    "list" | "tree" => true,
                    "component" => false,
                    "image" => {
                        let method = attrs.get("fillMethod").map_or("none", String::as_str);
                        match key {
                            "fillClockwise" => method.starts_with("radial"),
                            "fillOrigin" | "fillAmount" => {
                                method.starts_with("radial")
                                    || matches!(method, "horizontal" | "vertical")
                            }
                            _ => true,
                        }
                    }
                    _ => super::editable(key, &value),
                };
            if key == "fillClockwise" {
                panel = panel.child(
                    div()
                        .absolute()
                        .left(px(4.))
                        .top(px((y as f32 - first as f32).max(0.)))
                        .child("顺时针"),
                );
            } else {
                panel = panel.child(
                    div()
                        .absolute()
                        .left(px(rect[0] as f32))
                        .top(px((rect[1] as f32 - first as f32).max(0.)))
                        .child(view.region(rect)),
                );
            }
            let mut line = div()
                .id(gpui::SharedString::from(format!("type-field-{slot}")))
                .absolute()
                .left(px(x as f32))
                .top(px(y as f32 - first as f32))
                .w(px(w as f32))
                .h(px(h as f32))
                .overflow_hidden()
                .flex()
                .items_center()
                .px_1()
                .bg(rgb(0x414141));
            if enabled
                && matches!(
                    key,
                    "flip" | "fillMethod" | "fillOrigin" | "layout" | "fillClockwise"
                )
            {
                let raw = editor.staged_value(key).unwrap_or(&value);
                if key == "fillClockwise" {
                    let on = matches!(raw, "true" | "1");
                    line = line
                        .debug_selector(|| "prop-fillClockwise".into())
                        .cursor_pointer()
                        .child(if on { "✓" } else { "□" })
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.set_inline_choice(
                                key,
                                default,
                                if on { "false" } else { "true" },
                                w,
                                cx,
                            )
                        }));
                } else {
                    line = editor.image_select(line, key, raw, h, cx);
                }
                panel = panel.child(line);
                bottom = f32::max(bottom, y as f32 + h as f32 - first as f32);
                continue;
            }
            if enabled
                && matches!(
                    key,
                    "font"
                        | "fontSize"
                        | "leading"
                        | "letterSpacing"
                        | "fillAmount"
                        | "lineItemCount"
                        | "lineGap"
                        | "colGap"
                )
            {
                line = line.debug_selector(move || format!("prop-{key}"));
                if let Some(input) = editor.cell_view(key, cx) {
                    line = line.child(input);
                } else {
                    let raw = editor.staged_value(key).unwrap_or(&value).to_owned();
                    line = line.child(div().min_w_0().flex_1().truncate().child(raw));
                    if editor.can_inline(key) {
                        line = line.cursor_text().on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(move |s, _, w, cx| s.begin_cell(key, key, default, w, cx)),
                        );
                    }
                }
                if matches!(key, "font" | "fontSize") && editor.can_inline(key) {
                    line = editor.font_options(
                        line,
                        key,
                        editor.staged_value(key).unwrap_or(&value),
                        h,
                        cx,
                    );
                }
                panel = panel.child(line);
                bottom = f32::max(bottom, y as f32 + h as f32 - first as f32);
                continue;
            }
            if enabled {
                let current = value.clone();
                line = line
                    .cursor_pointer()
                    .hover(|v| v.bg(rgb(0x37556d)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !this.leave(cx) {
                            return;
                        }
                        if key == "color" {
                            this.inspector_color(key, &current, window, cx);
                        } else if key == "selectionMode" {
                            this.list_action("选择模式", window, cx);
                        } else {
                            this.edit_attribute(key, &current, window, cx);
                        }
                    }));
            } else {
                line = line.text_color(rgb(0x989898));
            }
            if key == "color" {
                if let Ok(color) = u32::from_str_radix(value.trim_start_matches('#'), 16) {
                    line = line.child(
                        div()
                            .flex_none()
                            .w(px(16.))
                            .h(px(12.))
                            .mr_1()
                            .bg(rgb(color & 0xffffff)),
                    );
                }
            }
            panel = panel.child(line.child(div().truncate().child(value)));
            bottom = f32::max(bottom, y as f32 + h as f32 - first as f32);
        }
        Some(panel.h(px(bottom + 4.)))
    }
    fn graph_selector(
        &self,
        field: Stateful<Div>,
        current: &'static str,
        open: bool,
        h: i32,
        cx: &mut Context<Editor>,
    ) -> Stateful<Div> {
        let mut selector = field
            .cursor_pointer()
            .hover(|d| d.bg(gpui::rgba(0x82bcff24)))
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.leave(cx) {
                    this.docks.menu = (!open).then_some("graph-type");
                }
            }));
        if open {
            let mut options = div()
                .id("shape-options")
                .absolute()
                .top(px(h as f32))
                .left_0()
                .w_full()
                .bg(rgb(0x383838))
                .border_1()
                .border_color(rgb(0x292828))
                .shadow_md()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.docks.menu = None;
                    cx.notify();
                }));
            for (kind, label) in [
                ("rect", "矩形"),
                ("eclipse", "椭圆"),
                ("polygon", "多边形"),
                ("regular", "正多边形"),
            ] {
                let selected = current == kind;
                options = options.child(
                    div()
                        .id(kind)
                        .h(px(24.))
                        .flex()
                        .items_center()
                        .px_1()
                        .when(selected, |d| d.bg(rgb(0x3b4b67)))
                        .hover(|d| d.bg(rgb(0x454545)))
                        .child(self.caption(label, 0xbdbdbd))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.docks.menu = None;
                            if !selected && this.leave(cx) {
                                this.status = this
                                    .ws
                                    .set_graph_shape(kind)
                                    .map(|_| format!("已切换为{label}"))
                                    .unwrap_or_else(|e| e);
                                window.focus(&this.canvas_focus);
                            }
                            cx.notify();
                        })),
                );
            }
            selector = selector.child(gpui::deferred(options).with_priority(2));
        }
        selector
    }
    pub(super) fn graph_values(
        &self,
        editor: &Editor,
        attrs: &BTreeMap<String, String>,
        vertex: usize,
        locked: bool,
        open: bool,
        writable: bool,
        cx: &mut Context<Editor>,
    ) -> Div {
        let (kind, caption) = match attrs.get("type").map(String::as_str) {
            Some("rect") => ("rect", "矩形"),
            Some("polygon") => ("polygon", "多边形"),
            Some("regular" | "regular_polygon") => ("regular", "正多边形"),
            _ => ("eclipse", "椭圆"),
        };
        let v = self.part("graph", kind == "rect");
        let mut panel = v.layer().text_xs().text_color(rgb(0xbdbdbd));
        if matches!(kind, "polygon" | "regular") && writable && !locked {
            panel = panel.child(
                div()
                    .id("polygon-edit")
                    .absolute()
                    .left(px(239.))
                    .top(px(6.))
                    .size(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x555555)))
                    .child(self.panel_icon("edit_polygon"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.leave(cx) {
                            this.preview.stage.hand_tool = false;
                            this.toggle_transform(cx);
                            window.focus(&this.canvas_focus);
                        }
                    })),
            );
        }
        for (control, field, default) in [
            ("type", "type", caption),
            ("lineSize", "lineSize", "1"),
            ("cornerRadius", "corner", ""),
        ] {
            if let Some(&[x, y, w, h]) = v.rects.get(control) {
                if field != "type" {
                    if let Some(input) = editor.cell_view(field, cx) {
                        panel = panel.child(v.target(control).flex().items_center().child(input));
                        continue;
                    }
                }
                let value = if field == "type" {
                    default
                } else {
                    editor
                        .staged_value(field)
                        .or_else(|| attrs.get(field).map(String::as_str))
                        .unwrap_or(default)
                };
                panel = panel.child(
                    div()
                        .absolute()
                        .left(px(x as f32))
                        .top(px(y as f32))
                        .w(px(w as f32))
                        .h(px(h as f32))
                        .flex()
                        .items_center()
                        .px_1()
                        .when(field != "type", |d| d.overflow_hidden())
                        .id(field)
                        .debug_selector(move || format!("prop-{field}"))
                        .when(
                            writable && field != "type" && editor.can_inline(field),
                            |d| {
                                d.cursor_text().on_mouse_down(
                                    gpui::MouseButton::Left,
                                    cx.listener(move |s, _, w, cx| {
                                        s.begin_cell(field, field, default, w, cx)
                                    }),
                                )
                            },
                        )
                        .when(field == "type", |d| {
                            d.child(self.caption(default, 0xbdbdbd))
                        })
                        .when(writable && field == "type", |d| {
                            self.graph_selector(d, kind, open, h, cx)
                        })
                        .when(field != "type", |d| {
                            d.child(
                                self.latin_label(value, 0xbdbdbd, 4.)
                                    .relative()
                                    .left(px(-1.)),
                            )
                        }),
                );
            }
        }
        for (field, default) in [("lineColor", "#000000"), ("fillColor", "#ffffff")] {
            let raw = editor
                .staged_value(field)
                .or_else(|| attrs.get(field).map(String::as_str))
                .unwrap_or(default);
            if let Some(&[x, y, w, h]) = v.rects.get(field) {
                let bytes = pickers::rgba_bytes(raw).unwrap_or([0; 4]);
                let swatch = div()
                    .relative()
                    .w(px(30.))
                    .h_full()
                    .border_1()
                    .border_color(rgb(0))
                    .when(bytes[3] < 255, |d| {
                        d.bg(rgb(0xeeeeee)).children(
                            (0..28).filter(|n| (n % 7 + n / 7) % 2 == 0).map(|n| {
                                div()
                                    .absolute()
                                    .left(px((n % 7 * 4) as f32))
                                    .top(px((n / 7 * 4) as f32))
                                    .w(px(4.))
                                    .h(px(if n >= 21 { 2. } else { 4. }))
                                    .bg(rgb(0x999999))
                            }),
                        )
                    })
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .bg(gpui::rgba(u32::from_be_bytes(bytes))),
                    );
                panel = panel.child(
                    div()
                        .absolute()
                        .left(px(x as f32))
                        .top(px(y as f32))
                        .w(px(w as f32))
                        .h(px(h as f32))
                        .child(swatch)
                        .id(field)
                        .debug_selector(move || format!("prop-{field}"))
                        .when(writable && editor.can_inline(field), |d| {
                            let raw = raw.to_owned();
                            d.cursor_pointer()
                                .on_click(cx.listener(move |this, _, w, cx| {
                                    this.inspector_color(field, &raw, w, cx)
                                }))
                        }),
                );
            }
        }
        // Bottom-extension relations can expand the template past the last visible row.
        let content_height = v
            .rects
            .get("cornerRadius")
            .map_or(if kind == "regular" { 109 } else { v.size[1] }, |r| {
                r[1] + r[3] + 7
            });
        div()
            .child(inspector_title(self, "图形", 31.).relative().top(px(1.)))
            .child(
                div()
                    .h(px(content_height as f32))
                    .overflow_hidden()
                    .child(panel),
            )
            .when(kind == "regular", |mut panel| {
                for (key, label, default) in [
                    ("sides", "边数", "3"),
                    ("startAngle", "旋转", "0"),
                    ("distances", "顶点半径", ""),
                ] {
                    let raw = attrs.get(key).cloned().unwrap_or_else(|| default.into());
                    let locked =
                        key == "sides" && attrs.get("distances").is_some_and(|s| !s.is_empty());
                    let row = div()
                        .id(key)
                        .flex()
                        .items_center()
                        .h(px(26.))
                        .text_xs()
                        .child(
                            div()
                                .w(px(87.))
                                .flex()
                                .justify_center()
                                .child(self.caption(label, 0xbdbdbd)),
                        )
                        .child(
                            div()
                                .w(px(if key == "distances" { 160. } else { 50. }))
                                .h(px(20.))
                                .truncate()
                                .bg(rgb(0x454545))
                                .px_1()
                                .child(if key == "distances" && raw.is_empty() {
                                    "默认 · 全部为 1".to_owned()
                                } else {
                                    raw.clone()
                                }),
                        )
                        .when(locked, |v| v.child("已设置顶点半径"))
                        .when(writable && !locked, |v| {
                            v.cursor_pointer()
                                .hover(|d| d.bg(rgb(0x454545)))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.edit_attribute(key, &raw, window, cx)
                                }))
                        });
                    panel = panel.child(row);
                }
                panel.when(
                    writable && attrs.get("distances").is_some_and(|s| !s.is_empty()),
                    |p| {
                        p.child(
                            div()
                                .pl(px(87.))
                                .child(button("全部重置").on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if this.leave(cx) {
                                            this.status = this
                                                .ws
                                                .save("distances", "")
                                                .map(|_| "已重置全部半径".to_owned())
                                                .unwrap_or_else(|e| e);
                                            cx.notify();
                                        }
                                    },
                                ))),
                        )
                    },
                )
            })
            .when(kind == "polygon", |panel| {
                let raw = attrs.get("points").cloned().unwrap_or_default();
                let fields = raw.split(',').collect::<Vec<_>>();
                let count = fields.len() / 2;
                let index = vertex.min(count.saturating_sub(1));
                let mut controls = div().flex().items_center().h(px(26.)).gap_1().pl(px(4.));
                for (label, next) in [
                    ("上一点", index.saturating_sub(1)),
                    ("下一点", (index + 1).min(count.saturating_sub(1))),
                ] {
                    controls = controls.child(button(label).on_click(cx.listener(
                        move |this, _, _, cx| {
                            if this.leave(cx) {
                                let doc = &mut this.ws.tabs[this.ws.active];
                                doc.vertex_focus = Some((doc.elements[doc.node].id.clone(), next));
                                cx.notify();
                            }
                        },
                    )));
                }
                controls =
                    controls.child(div().text_xs().child(format!("点 {} / {count}", index + 1)));
                let mut axes = div().flex().items_center().h(px(26.)).pl(px(87.)).gap_2();
                for (axis, label) in [(0, "X"), (1, "Y")] {
                    let value = fields
                        .get(index * 2 + axis)
                        .copied()
                        .unwrap_or("")
                        .to_owned();
                    axes = axes.child(
                        div()
                            .id(("vertex-axis", axis))
                            .flex()
                            .items_center()
                            .gap_1()
                            .w(px(69.))
                            .h(px(20.))
                            .px_1()
                            .bg(rgb(0x454545))
                            .text_xs()
                            .child(label)
                            .child(div().truncate().child(value.clone()))
                            .when(writable && !locked, |v| {
                                v.cursor_pointer().hover(|d| d.bg(rgb(0x555555))).on_click(
                                    cx.listener(move |this, _, window, cx| {
                                        this.edit_attribute(
                                            &format!("顶点轴:{index}:{axis}"),
                                            &value,
                                            window,
                                            cx,
                                        )
                                    }),
                                )
                            }),
                    );
                }
                panel.child(controls).child(axes).child(
                    div().flex().gap_1().pl(px(87.)).py_1().when(writable, |v| {
                        v.child(
                            button(if locked {
                                "解锁顶点"
                            } else {
                                "锁定顶点"
                            })
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    if this.leave(cx) {
                                        this.status = this
                                            .ws
                                            .toggle_vertex_lock()
                                            .map(|v| {
                                                if v {
                                                    "顶点已锁定".to_owned()
                                                } else {
                                                    "顶点已解锁".to_owned()
                                                }
                                            })
                                            .unwrap_or_else(|e| e);
                                        cx.notify();
                                    }
                                },
                            )),
                        )
                        .when(!locked, |v| {
                            v.child(button("顶点坐标").on_click(cx.listener(
                                move |this, _, w, cx| this.edit_attribute("points", &raw, w, cx),
                            )))
                        })
                    }),
                )
            })
    }
}
pub(super) fn inspector_title(skin: &Skin, title: &'static str, height: f32) -> Div {
    div()
        .h(px(height))
        .pl(px(6.))
        .pr(px(3.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_xs()
        .text_color(rgb(0xbdbdbd))
        .child(
            div()
                .flex_none()
                .w(px(12.))
                .h(px(6.))
                .relative()
                .when(matches!(title, "属性控制" | "关联"), |d| {
                    d.top(px(1.))
                })
                // Keep the disclosure triangle on the half-pixel edge of the title row.
                .child(
                    div()
                        .absolute()
                        .top(px(-1.))
                        .w_full()
                        .h(px(1.))
                        .bg(gpui::rgba(0xbdbdbd11)),
                )
                .children((0..6).map(|n| {
                    div()
                        .absolute()
                        .left(px(n as f32))
                        .top(px(n as f32))
                        .w(px((12 - 2 * n) as f32))
                        .h(px(1.))
                        .bg(rgb(0xbdbdbd))
                        .flex()
                        .justify_between()
                        .child(div().size(px(1.)).bg(rgb(0x7d7d7d)))
                        .child(div().size(px(1.)).bg(rgb(0x828282)))
                })),
        )
        .child(skin.caption(title, 0xbdbdbd).relative().top(px(
            if matches!(title, "基本" | "图形" | "效果" | "其它") {
                0.
            } else {
                1.
            },
        )))
        .child(div().flex_1().h(px(1.)).bg(rgb(0x515151)))
}
impl Editor {
    pub(super) fn inspector_links(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let doc = self.ws.doc().unwrap();
        let mut links = div().text_xs().text_color(rgb(0xbdbdbd));
        for (part, title, page) in [
            ("gear", "属性控制", docks::Inspect::Gear),
            ("relations", "关联", docks::Inspect::Relations),
        ] {
            let is_gear = page == docks::Inspect::Gear;
            let v = skin.part(part, false);
            let enabled = page.available(doc);
            let mut section = div().flex().flex_col().child(inspector_title(
                skin,
                title,
                if is_gear { 28. } else { 29. },
            ));
            if is_gear {
                let names = ["gearDisplay", "gearXY", "gearSize", "gearColor", "gearText"]
                    .iter()
                    .filter_map(|k| doc.gear_value(k).map(|(c, _)| c.to_string()))
                    .collect::<std::collections::BTreeSet<_>>();
                let value = if names.is_empty() {
                    "(无)".to_owned()
                } else {
                    names.into_iter().collect::<Vec<_>>().join("、")
                };
                let row = skin.part("gear_row", false);
                section = section.child(
                    row.layer().child(
                        row.target("controller")
                            .cursor_default()
                            .flex()
                            .items_center()
                            .pl(px(4.))
                            .pr(px(16.))
                            .truncate()
                            .child(skin.optional_value(&value)),
                    ),
                );
            } else {
                let container = doc.elements[doc.node + 1..]
                    .iter()
                    .take_while(|e| e.depth > 1)
                    .filter(|e| {
                        e.depth == 2
                            && e.kind == "relation"
                            && e.attrs.get("target").is_none_or(String::is_empty)
                    })
                    .filter_map(|e| e.attrs.get("sidePair").cloned())
                    .collect::<Vec<_>>()
                    .join(",");
                let v = skin.part("relation_row", false);
                let row = v.layer().id("parent-relations").top(px(1.)).child(
                    v.target("relations")
                        .flex()
                        .items_center()
                        .pl(px(4.))
                        .pr(px(16.))
                        .truncate()
                        .when(container.is_empty(), |d| {
                            d.child(skin.caption("未定义", 0xbdbdbd))
                        })
                        .when(!container.is_empty(), |d| d.child(container)),
                );
                section = section.child(row.when(enabled, |r| {
                    r.cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                        let Some(doc) = this.ws.doc() else { return };
                        let entry = doc.entry;
                        if this.leave(cx) {
                            this.relation_target = Some((entry, String::new()));
                            this.docks.inspect = docks::Inspect::Relations;
                        }
                    }))
                }));
            }
            let add = div()
                .id(part)
                .ml(px(10.))
                .flex()
                .items_center()
                .gap_2()
                .child({
                    let [x, y, _, h] = v.rects["add"];
                    div()
                        .flex()
                        .items_center()
                        .gap(px(2.))
                        .h(px(h as f32))
                        .child(v.region([x, y, 16, h]).relative().top(px(1.)))
                        .child(
                            skin.caption(
                                if is_gear {
                                    "更多控制"
                                } else {
                                    "对其他元件"
                                },
                                0xbdbdbd,
                            )
                            .relative()
                            .top(px(if is_gear { 1. } else { 2. })),
                        )
                });
            let add = if enabled {
                add.cursor_pointer()
                    .hover(|s| s.bg(rgb(0x454545)))
                    .on_click(cx.listener(move |this, _, _, cx| this.switch_inspector(page, cx)))
            } else if is_gear && doc.controllers.is_empty() {
                add.cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                    this.switch_browser(docks::Browser::Controllers, cx)
                }))
            } else {
                add.opacity(0.5)
            };
            let mut actions = div().flex().items_center().child(add.w(px(95.)));
            for (paste, icon, label) in [(false, "copy", "复制"), (true, "paste", "粘贴")] {
                let available = if paste {
                    enabled && self.ws.can_paste_properties(is_gear)
                } else {
                    doc.has_properties(is_gear)
                };
                let action = div()
                    .id((part, usize::from(paste)))
                    .flex()
                    .items_center()
                    .w(px(59.))
                    .h(px(22.))
                    .gap(px(2.))
                    .child(
                        skin.panel_icon(icon)
                            .relative()
                            .top(px(if is_gear { 1. } else { 2. })),
                    )
                    .child(
                        skin.caption(label, if available { 0xbdbdbd } else { 0x777777 })
                            .relative()
                            .top(px(if is_gear { 1. } else { 2. })),
                    );
                actions = actions.child(action.when(available, |d| {
                    d.cursor_pointer()
                        .hover(|s| s.bg(rgb(0x454545)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.leave(cx) {
                                let result = if paste {
                                    this.ws.paste_properties(is_gear)
                                } else {
                                    this.ws.copy_properties(is_gear)
                                };
                                this.status = result
                                    .map(|_| {
                                        if paste {
                                            "已粘贴".to_owned()
                                        } else {
                                            "已复制".to_owned()
                                        }
                                    })
                                    .unwrap_or_else(|e| e);
                                cx.notify();
                            }
                        }))
                }));
            }
            links = links.child(
                section
                    .h(px(if is_gear { 82. } else { 105. }))
                    .child(actions),
            );
        }
        let attrs = &doc.elements[doc.node].attrs;
        for (part, title, slots) in [
            (
                "effect",
                "效果",
                [
                    ("blendMode", "blend", "Normal"),
                    ("filter", "filter", "(无)"),
                ],
            ),
            (
                "other",
                "其它",
                [
                    ("tooltips", "tooltips", ""),
                    ("customData", "customData", ""),
                ],
            ),
        ] {
            let v = skin.part(part, false);
            let mut panel = v.layer();
            for (slot, key, default) in slots {
                let value = attrs.get(key).map_or(default, String::as_str);
                let [x, y, w, h] = v.rects[slot];
                panel = panel.child(
                    div()
                        .absolute()
                        .left(px(x as f32))
                        .top(px(y as f32))
                        .w(px(w as f32))
                        .h(px(h as f32))
                        .px_1()
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .when(part == "effect", |d| d.child(skin.optional_value(value)))
                        .when(part != "effect", |d| {
                            d.items_start().pt(px(2.)).child(value.to_owned())
                        }),
                );
            }
            links = links
                .child(
                    inspector_title(skin, title, if part == "effect" { 29. } else { 25. })
                        .when(part == "other", |d| d.relative().top(px(-2.))),
                )
                .child(panel);
        }
        links
    }
    pub(super) fn basic_values(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let doc = self.ws.doc().unwrap();
        let node = &doc.elements[doc.node];
        let v = &skin.props;
        let mut panel = v.layer();
        for &(name, key, index) in super::inline::BASIC {
            let raw = self
                .staged_value(key)
                .map(str::to_owned)
                .or_else(|| node.attrs.get(key).cloned())
                .unwrap_or_default();
            let value = if raw.is_empty() {
                match key {
                    "scale" | "alpha" => "1",
                    "skew" | "pivot" | "rotation" => "0",
                    _ => "—",
                }
                .into()
            } else if key == "name" {
                raw.clone()
            } else {
                raw.split(',').nth(index).unwrap_or("—").to_string()
            };
            // Builder paints the axis label into the left side of the control.
            // Keep its gutter intact for both the readout and the focused input.
            let inset = match key {
                "name" => 5.,
                "alpha" | "rotation" => 3.,
                _ => 20.,
            };
            let field = v
                .target(name)
                .debug_selector(move || format!("prop-{name}"))
                .flex()
                .items_center()
                .pl(px(inset));
            if let Some(input) = self.cell_view(name, cx) {
                panel = panel
                    .child(field.child(input.debug_selector(move || format!("prop-input-{name}"))));
                continue;
            }
            let mut field = field
                .text_color(rgb(0xbdbdbd))
                .text_xs()
                .overflow_hidden()
                .child(skin.latin_label(
                    &value,
                    0xbdbdbd,
                    match key {
                        "name" => 4.,
                        "alpha" | "rotation" => 4.,
                        _ => 5.,
                    },
                ));
            if self.can_inline(key) {
                field = field.cursor_text().on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |s, _, w, cx| s.begin_cell(name, key, "", w, cx)),
                );
            } else {
                field = field.cursor_default();
            }
            if inset == 20. && self.can_inline(key) {
                field = field.child(self.axis_tag(name, key, cx));
            }
            panel = panel.child(field);
        }
        if v.rects.contains_key("aspectLocked") && self.aspect_size().is_some() {
            let active = self.aspect_active();
            panel = panel.child(
                v.target("aspectLocked")
                    .debug_selector(|| "aspect-lock".into())
                    .flex()
                    .items_center()
                    .pl(px(3.))
                    .when(active, |d| d.child(div().size(px(8.)).bg(rgb(0xaecbf0))))
                    .on_click(cx.listener(|s, _, _, cx| s.toggle_aspect(cx))),
            );
        }
        if v.rects.contains_key("n55") && self.can_inline("pivot") {
            panel = panel.child(self.pivot_options(v.target("n55"), cx));
        }
        for key in ["visible", "grayed", "touchable"] {
            if !v.rects.contains_key(key) {
                continue;
            }
            let default = key != "grayed";
            let set = node
                .attrs
                .get(key)
                .map_or(default, |value| matches!(value.as_str(), "true" | "1"));
            let row = doc.node;
            if set != default {
                let [x, y, _, h] = v.rects[key];
                panel = panel.child(
                    div()
                        .absolute()
                        .left(px(x as f32 + 2.))
                        .top(px((y + h / 2 - 4) as f32))
                        .size(px(8.))
                        .bg(rgb(0xaecbf0)),
                );
            }
            if self.ws.writable() && !node.id.is_empty() && !crate::workspace::locked(node) {
                panel = panel
                    .child(v.target(key).on_click(
                        cx.listener(move |this, _, _, cx| this.layer_flag(row, key, cx)),
                    ));
            }
        }
        div()
            .h(px(skin.prop_height as f32))
            .bg(rgb(skin.background))
            .overflow_hidden()
            .child(panel)
    }
}

/// Paint the gutter after layout so the thumb follows wheel and keyboard scrolling.
// Store the grab point in the window's element state, not in the row that happens to be visible.
#[derive(Clone, Copy)]
struct Grab {
    y: f32,
    offset: f32,
}
fn rail_input(
    window: &mut Window,
    cx: &mut gpui::App,
    handle: &gpui::ScrollHandle,
    track: gpui::Bounds<gpui::Pixels>,
    thumb_top: f32,
    length: f32,
    travel: f32,
    extra: f32,
    id: &'static str,
) {
    use gpui::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    if travel <= 0. || extra <= 0. {
        return;
    }
    let grab = window.use_keyed_state(id, cx, |window, cx| {
        cx.observe_window_activation(window, |v: &mut Option<Grab>, window, _| {
            if !window.is_window_active() {
                *v = None;
            }
        })
        .detach();
        None::<Grab>
    });
    let down = grab.clone();
    let scroll = handle.clone();
    window.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
        if !phase.bubble() || e.button != MouseButton::Left || !track.contains(&e.position) {
            return;
        }
        let at = f32::from(e.position.y - track.origin.y);
        let offset = -f32::from(scroll.offset().y);
        if at >= thumb_top && at < thumb_top + length {
            down.update(cx, |v, _| {
                *v = Some(Grab {
                    y: f32::from(e.position.y),
                    offset,
                })
            });
        } else {
            let page = f32::from(scroll.bounds().size.height);
            let y = if at < thumb_top {
                offset - page
            } else {
                offset + page
            };
            scroll.set_offset(gpui::point(scroll.offset().x, px(-y.clamp(0., extra))));
        }
        cx.stop_propagation();
        w.refresh();
    });
    let scroll = handle.clone();
    let update = move |anchor: Grab, y: gpui::Pixels| {
        let value = (anchor.offset + (f32::from(y) - anchor.y) * extra / travel).clamp(0., extra);
        scroll.set_offset(gpui::point(scroll.offset().x, px(-value)));
    };
    let moving = grab.clone();
    let apply = update.clone();
    window.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
        if !phase.capture() {
            return;
        }
        let Some(anchor) = *moving.read(cx) else {
            return;
        };
        if e.pressed_button == Some(MouseButton::Left) {
            apply(anchor, e.position.y);
            cx.stop_propagation();
        } else {
            moving.update(cx, |v, _| *v = None);
        }
        w.refresh();
    });
    window.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
        if !phase.capture() || e.button != MouseButton::Left {
            return;
        }
        let Some(anchor) = *grab.read(cx) else {
            return;
        };
        grab.update(cx, |v, _| *v = None);
        update(anchor, e.position.y);
        cx.stop_propagation();
        w.refresh();
    });
}
pub(super) fn vertical_rail(
    id: &'static str,
    handle: gpui::ScrollHandle,
) -> impl gpui::IntoElement {
    paint_rail(id, handle, 0., false)
}
// The inspector has a content margin below the last row; its scrollbar
// spans the panel rather than stopping at the margin.
pub(super) fn rail_with_inset(handle: gpui::ScrollHandle, bottom: f32) -> impl gpui::IntoElement {
    paint_rail("inspector-rail", handle, bottom, true)
}
fn paint_rail(
    id: &'static str,
    handle: gpui::ScrollHandle,
    bottom: f32,
    inspector: bool,
) -> impl gpui::IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |_, _, window, cx| {
            let viewport = handle.bounds();
            let height = f32::from(viewport.size.height) + bottom;
            if height < 1. {
                return;
            }
            let border = if inspector { 1. } else { 0. };
            let height = height - border;
            if height <= 0. {
                return;
            }
            let origin = gpui::point(viewport.right(), viewport.origin.y + px(border));
            window.paint_quad(gpui::fill(
                gpui::Bounds::new(origin, gpui::size(px(12.), px(height))),
                rgb(0x3f3f3f),
            ));
            let extra = f32::from(handle.max_offset().height);
            if extra <= 0. {
                return;
            }
            // Basic's scroll track leaves space for the rounded end caps.
            let inset = (2_f32 - border).min(height / 2.);
            let track = height - 2. * inset;
            // InspectorView's viewport and content both exclude two 5px margins.
            // The scroll handle supplies the viewport without the 1px border.
            let fraction = if inspector {
                let inner = (height + border - 10.).max(1.);
                inner / (inner + (extra - 10.).max(0.))
            } else {
                height / (height + extra)
            };
            let length = (track * fraction).round().clamp(12_f32.min(track), track);
            let top = inset
                + ((track - length) * (-f32::from(handle.offset().y) / extra).clamp(0., 1.))
                    .round();
            rail_input(
                window,
                cx,
                &handle,
                gpui::Bounds::new(origin, gpui::size(px(12.), px(height))),
                top,
                length,
                track - length,
                extra,
                id,
            );
            // Basic's small handle has pixel-aligned, non-antialiased end caps.
            if inspector && length >= 12. {
                let stripe = |x: f32, y: f32, w: f32, h: f32| {
                    gpui::fill(
                        gpui::Bounds::new(
                            gpui::point(origin.x + px(x), origin.y + px(top + y)),
                            gpui::size(px(w), px(h)),
                        ),
                        rgb(0x505050),
                    )
                };
                window.paint_quad(stripe(1., 4., 10., length - 8.));
                for (row, (left, width)) in [(5., 3.), (3., 6.), (2., 8.), (1., 9.)]
                    .into_iter()
                    .enumerate()
                {
                    let y = row as f32;
                    window.paint_quad(stripe(left, y, width, 1.));
                    window.paint_quad(stripe(12. - left - width, length - 1. - y, width, 1.));
                }
                return;
            }
            window.paint_quad(
                gpui::fill(
                    gpui::Bounds::new(
                        gpui::point(origin.x + px(1.), origin.y + px(top)),
                        gpui::size(px(10.), px(length)),
                    ),
                    rgb(0x505050),
                )
                .corner_radii(px(5.)),
            );
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::GenericImageView;
    #[test]
    fn builder_reload_tracks_top_level_geometry() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("assets/Builder");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="com" name="Tools.xml" path="/"/></resources></packageDescription>"#).unwrap();
        let file = dir.join("Tools.xml");
        for x in [10, 55] {
            let xml = format!(
                r##"<component size="100,50"><displayList><graph id="first" name="first" xy="0,0" size="5,5" type="rect"><relation target="" sidePair="width-width"/></graph><graph id="second" name="graph" xy="{x},10" size="20,20" type="rect" lineSize="0" fillColor="#0088ff"/></displayList></component>"##
            );
            std::fs::write(&file, &xml).unwrap();
            let project = Project::open(tmp.path()).unwrap();
            let v =
                View::build(&project, &mut fgui_render::Renderer::default(), "Tools.xml").unwrap();
            assert_eq!(v.rect("graph").unwrap(), [x, 10, 20, 20]);
            let hit = |at: i32| {
                v.rects
                    .iter()
                    .find(|(_, r)| r[0] <= at && at < r[0] + r[2] && r[1] <= 15 && 15 < r[1] + r[3])
                    .map(|(k, _)| k.as_str())
            };
            assert_eq!(hit(x + 2), Some("graph"));
            assert_eq!(hit(if x == 10 { 57 } else { 12 }), None);
            assert_eq!(v.pixels.get_pixel((x + 2) as u32, 15).0, [0, 136, 255, 255]);
            assert_eq!(std::fs::read_to_string(&file).unwrap(), xml);
        }
    }
    #[test]
    #[ignore = "requires FGUI_UI with the official editor project"]
    fn official_builder_bindings() {
        let root = PathBuf::from(std::env::var_os("FGUI_UI").expect("FGUI_UI"));
        assert_eq!(discover().as_deref(), Some(root.as_path()));
        let skin = Skin::load(&root).unwrap();
        for name in [
            "file",
            "tab",
            "tree",
            "expander",
            "layer",
            "controller",
            "motion",
        ] {
            assert!(
                skin.part(name, false).pixels != skin.part(name, true).pixels,
                "unchanged selection: {name}"
            );
        }
        for (kind, key) in [
            ("graph", "type"),
            ("text", "fontSize"),
            ("image", "color"),
            ("movieclip", "frame"),
            ("loader", "url"),
            ("list", "layout"),
            ("component", "pageController"),
        ] {
            assert!(skin.property_label(kind, key).is_some(), "{kind}.{key}");
        }
        for name in [
            "component",
            "image",
            "text",
            "folder",
            "movieclip",
            "search",
            "export_mark",
        ] {
            assert!(
                skin.icons[name].pixels.pixels().any(|p| p[3] != 0),
                "empty icon {name}"
            );
        }
        for &(id, _, _, _) in CREATE_COMPONENTS {
            skin.toolbar.rect(id).unwrap();
        }
        assert!(skin.part("movie", false).pixels != skin.part("movie", true).pixels);
        for (view, names) in [
            (
                &skin.objects,
                &[
                    "text",
                    "richtext",
                    "inputtext",
                    "graph",
                    "list",
                    "loader",
                    "group",
                    "ungroup",
                ][..],
            ),
            (
                skin.part("graph", false),
                &["type", "lineSize", "lineColor", "fillColor"][..],
            ),
            (skin.part("graph", true), &["cornerRadius"][..]),
            (
                skin.part("library", false),
                &["btnTwoColumn", "treeView"][..],
            ),
            (&skin.toolbar, &["tbTest", "tbReload", "tbCanvas"][..]),
            (&skin.align, &["n33", "n37", "n96"][..]),
            (
                &skin.props,
                &["x", "height", "scaleX", "pivotY", "alpha", "rotation"][..],
            ),
        ] {
            for name in names {
                let [x, y, w, h] = view.rect(name).unwrap();
                assert!(w > 0 && h > 0);
                let area =
                    image::imageops::crop_imm(&view.pixels, x as u32, y as u32, w as u32, h as u32);
                let first = area.get_pixel(0, 0);
                assert!(area.pixels().any(|(_, _, p)| p != first), "empty {name}");
                println!("{name} {x},{y} {w}×{h}");
            }
        }
    }
}

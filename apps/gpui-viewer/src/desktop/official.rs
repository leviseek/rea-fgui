//! Runtime host for FairyGUI's editor project. Never modify the skin project on disk.
mod chrome;
mod parts;
use super::*;
pub(crate) use chrome::surface;
use std::path::{Path, PathBuf};

use super::stage::Tool;
use crate::workspace::{Insert, Layout};
use std::collections::BTreeMap;

const ALIGN: [(&str, Layout); 8] = [
    ("n33", Layout::Align(0, 0)),
    ("n34", Layout::Align(0, 1)),
    ("n35", Layout::Align(0, 2)),
    ("n36", Layout::Align(1, 0)),
    ("n37", Layout::Align(1, 1)),
    ("n38", Layout::Align(1, 2)),
    ("n41", Layout::Distribute(1)),
    ("n96", Layout::Distribute(0)),
];
pub(super) struct View {
    image: Arc<RenderImage>,
    pub size: [i32; 2],
    rects: BTreeMap<String, [i32; 4]>,
    #[cfg(test)]
    pixels: image::RgbaImage,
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
        let frame = renderer
            .render_component(project, pkg, &comp, &selected)
            .map_err(|e| format!("{name}: {e}"))?;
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
    root: PathBuf,
    toolbar: View,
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
        for name in ["text", "graph", "group", "ungroup"] {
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
            toolbar,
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
            prop_height,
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
        let mut names = vec!["tbReload", "branches", "viewScale"];
        let view = &skin.toolbar;
        let mut line = view.layer().child(
            view.target("tbReload")
                .on_click(cx.listener(|this, _, w, cx| this.reload_ui(w, cx))),
        );
        if self.ws.doc().is_some() {
            names.push("tbTest");
            line = line.child(
                view.target("tbTest")
                    .on_click(cx.listener(|this, _, _, cx| this.open_runtime(cx))),
            );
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
                    .bg(rgb(skin.background))
                    .px_1()
                    .truncate()
                    .child(branch),
            )
            .child(
                view.target("viewScale")
                    .bg(rgb(skin.background))
                    .px_1()
                    .child("适应画布")
                    .on_click(cx.listener(|this, _, _, cx| this.fit_stage(cx))),
            );
        let title = div()
            .relative()
            .child(skin.part("menu", false).fill())
            .flex()
            .items_center()
            .px_2()
            .gap_2()
            .text_xs()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(format!("REA    /    {}", self.ws.project.root.display())),
            );
        let mut title = title;
        for label in [
            "撤销",
            "重做",
            if self.zen {
                "显示面板"
            } else {
                "专注画布"
            },
            "关闭当前",
            "重载界面",
        ] {
            title = title.child(
                div()
                    .id(label)
                    .cursor_pointer()
                    .px_2()
                    .hover(|s| s.bg(rgb(0x565656)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, w, cx| match label {
                        "撤销" => this.history(false, cx),
                        "重做" => this.history(true, cx),
                        "关闭当前" => {
                            if this.leave(cx) {
                                this.ws.close();
                            }
                        }
                        "重载界面" => this.reload_ui(w, cx),
                        _ => this.toggle_panels(cx),
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .bg(rgb(skin.background))
            .text_xs()
            .child(title.h(px((skin.top - view.size[1] as f32).max(22.))))
            .child(
                div()
                    .id("builder-toolbar")
                    .overflow_x_scroll()
                    .child(view.dim(line, &names)),
            )
    }
    pub(super) fn editor_rail(&self, skin: &Skin, cx: &mut Context<Self>) -> Stateful<Div> {
        let obj = &skin.objects;
        let mut objects = obj.layer();
        let mut names = Vec::new();
        let count = self.ws.doc().map_or(0, |d| d.selection().len());
        if self.ws.writable() {
            for (name, kind) in [("text", Insert::Text), ("graph", Insert::Graph)] {
                names.push(name);
                objects = objects.child(obj.target(name).on_click(
                    cx.listener(move |this, _, w, cx| this.structure(Tool::Insert(kind), w, cx)),
                ));
            }
            for (name, enabled) in [
                ("group", count > 1),
                ("ungroup", self.ws.doc().is_some_and(|d| d.group_selected())),
            ] {
                if enabled {
                    names.push(name);
                    objects = objects.child(obj.target(name).on_click(cx.listener(
                        move |this, _, w, cx| {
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
                        },
                    )));
                }
            }
        }
        let mut align = skin.align.layer();
        let mut enabled = Vec::new();
        if self.ws.writable() && count >= 2 {
            for (i, (name, action)) in ALIGN.into_iter().enumerate() {
                if i >= 6 && count < 3 {
                    continue;
                }
                enabled.push(name);
                align = align.child(skin.align.target(name).on_click(cx.listener(
                    move |this, _, w, cx| {
                        if this.leave(cx) {
                            w.focus(&this.canvas_focus);
                            this.status = this
                                .ws
                                .arrange(&this.preview.stage.hits, action)
                                .map(|_| "已应用排版".into())
                                .unwrap_or_else(|e| e);
                        }
                    },
                )));
            }
        }
        div()
            .id("builder-tools")
            .flex_none()
            .w(px(skin.rail))
            .min_h_0()
            .overflow_y_scroll()
            .bg(rgb(skin.background))
            .child(
                div()
                    .relative()
                    .h(px((skin.align_y + skin.align.size[1])
                        .max(skin.object_y + skin.objects.size[1])
                        as f32))
                    .child(
                        obj.dim(objects, &names)
                            .absolute()
                            .top(px(skin.object_y as f32))
                            .left(px(3.)),
                    )
                    .child(
                        skin.align
                            .dim(align, &enabled)
                            .absolute()
                            .top(px(skin.align_y as f32))
                            .left(px(3.)),
                    ),
            )
    }
    pub(super) fn library_header(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let v = skin.part("library", false);
        let h = v.rects["treeView"][1];
        let mut line = v.layer().child(
            v.target("group")
                .bg(rgb(skin.background))
                .text_xs()
                .cursor_default()
                .child(format!("资源库    {}", self.ws.entries.len())),
        );
        let mut enabled = vec!["group"];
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
                    this.library_scroll
                        .scroll_to_item(i, gpui::ScrollStrategy::Center);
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
            .overflow_hidden()
            .child(line)
    }
    pub(super) fn basic_values(&self, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let doc = self.ws.doc().unwrap();
        let node = &doc.elements[doc.node];
        let v = &skin.props;
        let mut panel = v.layer();
        for (name, key, index) in [
            ("name", "name", 0),
            ("x", "xy", 0),
            ("y", "xy", 1),
            ("width", "size", 0),
            ("height", "size", 1),
            ("scaleX", "scale", 0),
            ("scaleY", "scale", 1),
            ("skewX", "skew", 0),
            ("skewY", "skew", 1),
            ("pivotX", "pivot", 0),
            ("pivotY", "pivot", 1),
            ("alpha", "alpha", 0),
            ("rotation", "rotation", 0),
        ] {
            let raw = node.attrs.get(key).cloned().unwrap_or_default();
            let value = if raw.is_empty() {
                "—".into()
            } else if key == "name" {
                raw.clone()
            } else {
                raw.split(',').nth(index).unwrap_or("—").to_string()
            };
            let mut field = v
                .target(name)
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .overflow_hidden()
                .child(value);
            if self.ws.writable()
                && !node.id.is_empty()
                && node.attrs.contains_key(key)
                && editable(key, &raw)
            {
                field = field.on_click(cx.listener(move |this, _, w, cx| {
                    if this.leave(cx) {
                        this.editing = Some((key.into(), raw.clone()));
                        this.value.update(cx, |f, cx| f.set(raw.clone(), cx));
                        w.focus(&this.value.focus_handle(cx));
                    }
                }));
            } else {
                field = field.cursor_default();
            }
            panel = panel.child(field);
        }
        div()
            .h(px(skin.prop_height as f32))
            .bg(rgb(skin.background))
            .overflow_hidden()
            .child(panel)
    }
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
        for name in ["file", "tab", "tree", "layer", "controller", "motion"] {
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
        for name in ["component", "image", "text", "folder", "movieclip"] {
            assert!(
                skin.icons[name].pixels.pixels().any(|p| p[3] != 0),
                "empty icon {name}"
            );
        }
        assert!(skin.part("movie", false).pixels != skin.part("movie", true).pixels);
        for (view, names) in [
            (&skin.objects, &["text", "graph", "group", "ungroup"][..]),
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

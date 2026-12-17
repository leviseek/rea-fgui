mod bitmap_font;
mod docks;
mod drafts;
mod extract;
mod inline;
mod movieclip;
pub(crate) mod official;
mod pickers;
mod plugins;
mod pointer;
mod project;
mod resource_info;
mod resource_preview;
mod runtime;
mod stage;
mod timeline;
mod workbench;
use crate::{
    input::{self, TextInput},
    workspace::{editable as xml_editable, Workspace},
};
use fgui_model::Project;
use gpui::{
    div, prelude::*, px, rgb, size, uniform_list, App, Application, Bounds, Context, Div, Entity,
    Focusable, Stateful, Window, WindowBounds, WindowOptions,
};
use workbench::{button, heading, primary};

use gpui::RenderImage;
use std::sync::Arc;
fn editable(key: &str, old: &str) -> bool {
    matches!(key, "batchWidth" | "batchHeight") || xml_editable(key, old)
}
#[derive(Default)]
struct Preview {
    renderer: fgui_render::Renderer,
    stage: stage::Stage,
    navigation: stage::Navigation,
    key: Option<(usize, u64)>,
    group_input: Option<(usize, String, String)>,
    frame: Option<Arc<RenderImage>>,
    live: Option<Live>,
    label: String,
}
#[derive(PartialEq, Eq)]
enum LiveKey {
    Drag([i32; 2]),
    Matrix(crate::workspace::Matrix),
    Array(crate::workspace::Matrix),
    Recolor(stage::colors::Theme),
}
struct Live {
    key: LiveKey,
    hits: fgui_render::HitMap,
    frame: Arc<RenderImage>,
}
fn render_image(mut pixels: image::RgbaImage) -> Arc<RenderImage> {
    // RenderImage 接收 BGRA 像素。
    for p in pixels.pixels_mut() {
        p.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([image::Frame::new(pixels)]))
}
impl Preview {
    fn pane(
        &mut self,
        ws: &Workspace,
        group_input: Option<(usize, String, String)>,
        focus: &gpui::FocusHandle,
        skin: Option<&official::Skin>,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Div {
        let official = skin.is_some();
        // Focus can move before the canvas receives the key-up (e.g. into a search field).
        if !focus.is_focused(window) {
            self.stage.end_measure();
        }
        self.renderer.list_selection = ws.doc().and_then(|d| d.item_preview.clone());
        let key = ws.doc().map(|d| (d.entry, d.revision));
        if key != self.key || group_input != self.group_input {
            self.group_input = group_input;
            if key.map(|k| k.0) != self.key.map(|k| k.0) {
                self.stage.open(official);
            }
            self.navigation.sync(ws, &mut self.stage);
            self.key = key;
            self.renderer.editor_isolation = ws.doc().and_then(|d| d.isolation.clone());
            self.stage.cancel();
            if let Some(old) = self.frame.take() {
                cx.drop_image(old, Some(window));
            }
            self.label = "画布".into();
            if let Some((entry, _)) = key {
                let e = &ws.entries[entry];
                let pkg = &ws.project.packages[e.package];
                let doc = ws.doc().unwrap();
                // Partial input (e.g. "12,") leaves the last committed document intact.
                let input_ops = self.group_input.as_ref().and_then(|(_, key, value)| {
                    let changes = ws.attribute_changes(key, value).ok()?;
                    ws.preview_changes(&changes).ok()
                });
                match self.renderer.render_pages(
                    &ws.project,
                    &pkg.info.dir,
                    &e.id,
                    input_ops.as_deref().unwrap_or(&doc.pending),
                    &doc.pages,
                ) {
                    Ok(frame) => {
                        let (w, h) = frame.pixels.dimensions();
                        self.stage.image = [w as f32, h as f32];
                        self.stage.hits = frame.hits;
                        self.label = format!("画布    {w} × {h}");
                        if !frame.warnings.is_empty() {
                            self.label
                                .push_str(&format!("   ·   部分预览 ({})", frame.warnings.len()));
                        }
                        self.frame = Some(render_image(frame.pixels));
                    }
                    Err(err) => self.label = err,
                }
            }
        }
        self.stage.sync_rename(ws);
        let preview_key = self
            .stage
            .scan_key(ws, cx)
            .or_else(|| self.stage.matrix_settings(ws, cx))
            .or_else(|| self.stage.offset().map(LiveKey::Drag));
        if self.live.as_ref().map(|l| &l.key) != preview_key.as_ref() {
            if let Some(old) = self.live.take() {
                cx.drop_image(old.frame, Some(window));
            }
            if let (Some(key), Some(doc)) = (preview_key, ws.doc()) {
                let e = &ws.entries[doc.entry];
                let pkg = &ws.project.packages[e.package];
                let result = match key {
                    LiveKey::Recolor(ref rules) => {
                        self.stage.scan_preview(ws, rules).and_then(|edits| {
                            self.renderer.render_pages(
                                &ws.project,
                                &pkg.info.dir,
                                &e.id,
                                &edits,
                                &doc.pages,
                            )
                        })
                    }
                    LiveKey::Array(spec) => {
                        self.stage.array_preview(ws, spec).and_then(|component| {
                            self.renderer
                                .render_component(&ws.project, pkg, component, &doc.pages)
                        })
                    }
                    LiveKey::Matrix(spec) => self.stage.matrix_preview(spec).and_then(|edits| {
                        self.renderer.render_pages(
                            &ws.project,
                            &pkg.info.dir,
                            &e.id,
                            &edits,
                            &doc.pages,
                        )
                    }),
                    LiveKey::Drag(_) => {
                        if let Some(preview) = self.stage.duplicate_preview() {
                            preview.and_then(|component| {
                                self.renderer.render_component(
                                    &ws.project,
                                    pkg,
                                    component,
                                    &doc.pages,
                                )
                            })
                        } else {
                            self.stage.changes().and_then(|edits| {
                                self.renderer.render_pages(
                                    &ws.project,
                                    &pkg.info.dir,
                                    &e.id,
                                    &edits,
                                    &doc.pages,
                                )
                            })
                        }
                    }
                };
                match result {
                    Ok(frame) => {
                        self.live = Some(Live {
                            key,
                            hits: frame.hits,
                            frame: render_image(frame.pixels),
                        })
                    }
                    Err(err) if matches!(key, LiveKey::Recolor(..)) => self.stage.scan_error(err),
                    Err(err) if matches!(key, LiveKey::Matrix(_) | LiveKey::Array(_)) => {
                        self.stage.matrix_error(err)
                    }
                    Err(err) => {
                        self.stage.cancel();
                        self.label = err;
                    }
                }
            }
        }
        self.surface(ws, focus, skin, cx)
    }
}
#[derive(Clone)]
struct ResourceDrag {
    entry: usize,
    label: String,
}
impl Render for ResourceDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .bg(rgb(0x234c70))
            .text_color(rgb(0xeff4ff))
            .px_3()
            .py_1()
            .child(self.label.clone())
    }
}
#[derive(Clone)]
struct LayerDrag {
    rows: Vec<usize>,
    label: String,
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct LayerDrop {
    row: usize,
    after: bool,
}
#[derive(Clone, Copy, PartialEq)]
struct LayerAutoScroll {
    pointer_y: f32,
    top: f32,
    bottom: f32,
}
impl Render for LayerDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .bg(rgb(0x234c70))
            .text_color(rgb(0xeff4ff))
            .px_3()
            .py_1()
            .child(self.label.clone())
    }
}
type LayoutFrame = (String, Result<Arc<RenderImage>, String>);
fn parse_size(raw: &str) -> Result<[i32; 2], String> {
    let error = "请输入正整数宽,高";
    let (w, h) = raw.split_once(',').ok_or(error)?;
    let parse = |v: &str| v.trim().parse::<i32>().ok().filter(|n| *n > 0).ok_or(error);
    Ok([parse(w)?, parse(h)?])
}
struct SkeletonCache {
    path: std::path::PathBuf,
    stamp: Option<(u64, Option<std::time::SystemTime>)>,
    kind: String,
    result: Result<fgui_import::skeleton::SkeletonInfo, String>,
}
struct Editor {
    skeleton_info: std::cell::RefCell<Option<SkeletonCache>>,
    external: Option<(usize, String)>,
    merge_choices: std::collections::BTreeMap<(String, String, String, String), bool>,
    merge_key: Option<(String, String, String, String)>,
    prompt: Option<drafts::Prompt>,
    pickers: pickers::Pickers,
    project_tools: project::ProjectTools,
    skin: Option<std::rc::Rc<official::Skin>>,
    library_scroll: gpui::UniformListScrollHandle,
    folder_scroll: gpui::UniformListScrollHandle,
    file_scroll: gpui::UniformListScrollHandle,
    thumbnail_size: Option<u16>,
    library_width: f32,
    follow_document: bool,
    zen: bool,
    runtime: Option<runtime::Runtime>,
    movie: Option<movieclip::Player>,
    font_panel: Option<bitmap_font::Panel>,
    font_info: Option<Vec<String>>,
    plugins: plugins::Plugins,
    movie_rail: movieclip::Rail,
    motion_form: Option<timeline::form::Form>,
    audition: timeline::audio::Audio,
    listening: Option<usize>,
    motion: Option<timeline::Player>,
    motion_image: Option<Arc<RenderImage>>,
    thumbnail_cache: std::rc::Rc<
        std::cell::RefCell<
            Option<(
                (usize, usize),
                std::sync::Weak<gpui::RenderImage>,
                std::sync::Arc<gpui::RenderImage>,
            )>,
        >,
    >,
    layout_frame: Option<LayoutFrame>,
    layer_drop: Option<LayerDrop>,
    layer_scroll: Option<LayerAutoScroll>,
    layer_scroll_tick: Option<std::time::Instant>,
    docks: docks::Docks,
    relation_target: Option<(usize, String)>,
    percent: bool,
    canvas_focus: gpui::FocusHandle,
    popup_focus: gpui::FocusHandle,
    popup: Option<pointer::Popup>,
    batch_grids: Option<pickers::batch::Batch>,
    grid_manager: Option<pickers::batch::Manager>,
    grid_recoveries: usize,
    batch_skin: Option<stage::colors::batch::Batch>,
    replacing: bool,
    extracting: Option<(String, String)>,
    extract_name: Entity<TextInput>,
    replace_query: Entity<TextInput>,
    preview: Preview,
    ws: Workspace,
    search: Entity<TextInput>,
    layer_search: Entity<TextInput>,
    value: Entity<TextInput>,
    editing: Option<(String, String)>,
    cell: Option<inline::Cell>,
    aspect: Option<inline::Aspect>,
    drafts: std::collections::BTreeMap<usize, drafts::Draft>,
    status: String,
}
impl Editor {
    fn new(mut ws: Workspace, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |this, window, cx| {
            if let Some(r) = &mut this.runtime {
                r.audio_focus(window.is_window_active());
            }
            if !window.is_window_active() {
                this.preview.stage.release_space();
                this.preview.stage.stop_color_drag();
                this.stop_scrub(window, cx);
                if this.preview.stage.end_measure() {
                    cx.notify();
                }
                this.preview.stage.zoom_input = None;
                this.stop_audition();
                if let Some(run) = &mut this.runtime {
                    run.pointer(None, "cancel");
                    cx.notify();
                }
                this.cancel_drag(cx);
                this.track_finish(false, cx);
                this.record_end(false, cx);
                if let Some(p) = &mut this.movie {
                    p.pause(std::time::Instant::now());
                    cx.notify();
                }
                if let Some(p) = &mut this.motion {
                    p.deactivate();
                    cx.notify();
                }
            }
        })
        .detach();
        let search = cx.new(|cx| TextInput::new("搜索路径、名称或 ID", cx));
        let replace_query = cx.new(|cx| TextInput::new("搜索组件路径、名称或 ID", cx));
        cx.observe(&replace_query, |_, _, cx| cx.notify()).detach();
        let layer_search = cx.new(|cx| TextInput::new("搜索...", cx));
        cx.observe(&layer_search, |_, _, cx| cx.notify()).detach();
        cx.on_focus(&layer_search.focus_handle(cx), window, |_, _, cx| {
            cx.notify()
        })
        .detach();
        cx.on_blur(&layer_search.focus_handle(cx), window, |_, _, cx| {
            cx.notify()
        })
        .detach();
        let value = cx.new(|cx| TextInput::new("输入属性值", cx));
        cx.observe(&value, |_, _, cx| cx.notify()).detach();
        cx.observe(&search, |this, field, cx| {
            if this.skin.is_none() || this.docks.library == docks::LibraryPage::Search {
                this.ws.filter(field.read(cx).content.as_ref());
            }
            cx.notify();
        })
        .detach();
        let mut status = String::new();
        if let Some(i) = ws.entries.iter().position(|e| e.component) {
            if let Err(e) = ws.open(i) {
                status = e;
            }
        }
        let skin = official::discover().and_then(|path| match official::Skin::load(&path) {
            Ok(s) => Some(s.attach(window, cx)),
            Err(e) => {
                status = format!("Builder UI 加载失败：{e}");
                None
            }
        });
        if status.is_empty() && skin.is_none() {
            status = "点击淡紫色属性编辑，保存会写入工程".into();
        }
        Self {
            skin,
            skeleton_info: Default::default(),
            project_tools: project::ProjectTools::load(&ws.project.root),
            library_scroll: Default::default(),
            folder_scroll: Default::default(),
            file_scroll: Default::default(),
            thumbnail_size: None,
            library_width: 0.,
            follow_document: false,
            zen: false,
            preview: Preview::default(),
            canvas_focus: {
                let focus = cx.focus_handle();
                cx.on_blur(&focus, window, |this, _, cx| {
                    let measured = this.preview.stage.end_measure();
                    if this.preview.stage.release_space() || measured {
                        cx.notify();
                    }
                })
                .detach();
                focus
            },
            popup_focus: cx.focus_handle(),
            popup: None,
            batch_grids: None,
            grid_manager: None,
            grid_recoveries: ws.grid_recovery_count(),
            batch_skin: None,
            replacing: false,
            extracting: None,
            extract_name: cx.new(|cx| TextInput::new("组件名称", cx)),
            replace_query,
            ws,
            search,
            layer_search,
            value,
            motion_form: None,
            audition: Default::default(),
            listening: None,
            runtime: None,
            movie: None,
            font_panel: None,
            font_info: None,
            plugins: Default::default(),
            movie_rail: Default::default(),
            motion: None,
            motion_image: None,
            thumbnail_cache: Default::default(),
            layout_frame: None,
            layer_drop: None,
            layer_scroll: None,
            layer_scroll_tick: None,
            docks: Default::default(),
            relation_target: None,
            percent: false,
            editing: None,
            cell: None,
            aspect: None,
            drafts: Default::default(),
            external: None,
            merge_choices: Default::default(),
            merge_key: None,
            prompt: None,
            pickers: Default::default(),
            status,
        }
    }
    fn toggle_panels(&mut self, cx: &mut Context<Self>) {
        if self.zen || self.leave(cx) {
            self.cancel_drag(cx);
            self.zen = !self.zen;
            cx.notify();
        }
    }

    fn edit_attribute(
        &mut self,
        key: &str,
        raw: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.leave(cx) {
            let staged = self
                .ws
                .doc()
                .filter(|doc| doc.selection().len() == 1)
                .and_then(|_| self.staged_value(key))
                .map(str::to_owned);
            let raw = staged.as_deref().unwrap_or(raw);
            self.editing = Some((key.to_owned(), raw.to_owned()));
            self.value
                .update(cx, |field, cx| field.set(raw.to_owned(), cx));
            window.focus(&self.value.focus_handle(cx));
        }
    }
    fn leave(&mut self, cx: &mut Context<Self>) -> bool {
        self.preview.stage.cancel();
        cx.notify();
        if self
            .editing
            .as_ref()
            .is_some_and(|(_, old)| old != self.value.read(cx).content.as_ref())
        {
            self.status = "有未保存的属性，请先保存或取消".into();
            return false;
        }
        self.editing = None;
        self.project_tools.create_at = None;
        self.status.clear();
        true
    }
    fn apply(&mut self, cx: &mut Context<Self>) {
        if self.adjusting_grid() {
            self.status = "请点击应用到本张，返回列表后统一保存".into();
            cx.notify();
            return;
        }
        if self
            .editing
            .as_ref()
            .is_some_and(|(key, old)| editable(key, old))
            && (self.ws.buffered
                || self.staged_count() > 0
                || self.ws.doc().is_some_and(|d| d.selection().len() > 1))
        {
            self.save_tabs(false, cx);
            return;
        }
        if let Some((key, _)) = &self.editing {
            let value = self.value.read(cx).content.as_ref();
            if matches!(key.as_str(), "新建动画" | "新建位图字体") {
                let input = value.trim().to_owned();
                let dir = self.target_package().unwrap_or_default().to_owned();
                if input.is_empty() {
                    self.status = "请输入资源名称".into();
                } else if key == "新建动画" {
                    self.pick_sequence(dir, input, cx);
                } else {
                    match self.ws.create_image_font(&dir, &input) {
                        Ok(idx) => {
                            self.editing = None;
                            self.project_tools.selected = Some(idx);
                            self.status = format!("已创建 {}", self.ws.entries[idx].name);
                        }
                        Err(e) => self.status = e,
                    }
                }
                cx.notify();
                return;
            }
            if key == "新建工程" {
                let name = value.trim().to_owned();
                if name.is_empty() {
                    self.status = "请输入工程名".into();
                } else {
                    self.pick_project_path("新建工程", Some(name), cx);
                }
                cx.notify();
                return;
            }
            if key == "保存译文" || key == "新建分支" {
                let v = value.to_owned();
                let result = if key == "保存译文" {
                    self.save_translation(&v).map(|_| "已保存本地译文")
                } else {
                    self.ws
                        .project
                        .edit_branch("create", v.trim(), None)
                        .map(|_| "已创建分支，可从工程分支打开")
                        .map_err(|e| e.to_string())
                };
                match result {
                    Ok(msg) => {
                        self.editing = None;
                        self.status = msg.into();
                    }
                    Err(e) => self.status = e,
                }
                cx.notify();
                return;
            }
            let result = if let Some(axis) = key.strip_prefix("顶点轴:") {
                axis.split_once(':')
                    .and_then(|(i, a)| Some((i.parse().ok()?, a.parse().ok()?)))
                    .ok_or_else(|| "无效顶点".to_owned())
                    .and_then(|(i, a)| self.ws.set_vertex_axis(i, a, value))
            } else if let Some(n) = key.strip_prefix("顶点坐标:") {
                self.ws.set_vertex_xy(n.parse().unwrap_or(0), value)
            } else if let Some(option) = key.strip_prefix("3D装载器:") {
                self.ws.loader_option(option, value)
            } else if key == "新建目录" {
                let target = self
                    .project_tools
                    .create_at
                    .as_ref()
                    .map(|(dir, _)| dir.as_str())
                    .or_else(|| self.target_package())
                    .unwrap_or_default()
                    .to_owned();
                self.ws.create_directory(&target, value)
            } else if matches!(
                key.as_str(),
                "重命名资源"
                    | "导出标记"
                    | "移动资源"
                    | "图片缩放"
                    | "复制资源"
                    | "跨包移动"
                    | "移动所在目录"
                    | "移入回收站"
            ) {
                let favorites = self
                    .docks
                    .favorites
                    .iter()
                    .filter_map(|&idx| self.ws.entries.get(idx))
                    .map(|e| {
                        (
                            self.ws.project.packages[e.package].info.id.clone(),
                            e.id.clone(),
                        )
                    })
                    .collect::<std::collections::BTreeSet<_>>();
                let result = self
                    .project_tools
                    .selected
                    .ok_or_else(|| String::from("请先选中资源"))
                    .and_then(|i| {
                        if key == "图片缩放" {
                            self.grid_target(i)?;
                        }
                        Ok(i)
                    })
                    .and_then(|i| self.ws.edit_resource(i, key, value));
                if result.is_ok() {
                    self.preview.key = None;
                    self.preview.renderer = Default::default();
                    if key == "移入回收站" {
                        self.project_tools.selected = None;
                        self.docks.favorites = self
                            .ws
                            .entries
                            .iter()
                            .enumerate()
                            .filter_map(|(idx, e)| {
                                favorites
                                    .contains(&(
                                        self.ws.project.packages[e.package].info.id.clone(),
                                        e.id.clone(),
                                    ))
                                    .then_some(idx)
                            })
                            .collect();
                    }
                    self.docks.library = docks::LibraryPage::Resources;
                    self.search.update(cx, |f, cx| f.set(String::new(), cx));
                }
                result
            } else if key == "新建包" {
                let name = value.trim().to_owned();
                let result = self.ws.add_package(&name);
                if result.is_ok() {
                    self.project_tools.package = Some(name);
                    self.docks.library = docks::LibraryPage::Resources;
                    self.search.update(cx, |f, cx| f.set(String::new(), cx));
                }
                result
            } else if let Some(&(_, _, extension, size)) = official::CREATE_COMPONENTS
                .iter()
                .find(|(_, label, _, _)| *label == key.as_str())
            {
                let result = if let Some((dir, folder)) = &self.project_tools.create_at {
                    self.ws.create_in(dir, folder, value, extension, size)
                } else if self.project_tools.package.is_some() || self.ws.doc().is_none() {
                    let dir = self.target_package().unwrap_or_default().to_owned();
                    self.ws.create_in(&dir, "/", value, extension, size)
                } else {
                    self.ws.create_sibling(value, extension, size)
                };
                if result.is_ok() {
                    self.docks.library = docks::LibraryPage::Resources;
                    self.search
                        .update(cx, |field, cx| field.set(String::new(), cx));
                    self.layer_search
                        .update(cx, |field, cx| field.set(String::new(), cx));
                }
                result
            } else if let Some(action) = key.strip_prefix("列表 · ") {
                match action {
                    "删除项" if value != "删除" => Err("请输入“删除”确认".into()),
                    "删除项" => self.ws.list_edit("remove", value),
                    "标题" => self.ws.list_edit("title", value),
                    "选中标题" => self.ws.list_edit("selectedTitle", value),
                    "选中图标" => self.ws.list_edit("selectedIcon", value),
                    "条目名称" => self.ws.list_edit("name", value),
                    "行列数量" => self.ws.list_edit("lineItemCount", value),
                    "自动尺寸" => self.ws.list_edit("autoItemSize", value),
                    "树缩进" => self.ws.list_edit("indent", value),
                    "选择模式" => self.ws.list_edit("selectionMode", value),
                    "图标" => self.ws.list_edit("icon", value),
                    "单项模板" => self.ws.list_edit("url", value),
                    "默认模板" => self.ws.list_edit("defaultItem", value),
                    "布局" => self.ws.list_edit("layout", value),
                    "列距,行距" => self.ws.list_edit("gaps", value),
                    _ => Err("无效的列表操作".into()),
                }
            } else if matches!(key.as_str(), "横排间距" | "竖排间距") {
                value
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| "请输入非负整数间距".to_owned())
                    .and_then(|gap| {
                        self.ws
                            .group_layout(if key == "横排间距" { "hz" } else { "vt" }, gap)
                    })
            } else if key == "组件尺寸" {
                parse_size(value).and_then(|size| self.ws.resize_root(size))
            } else if let Some((action, name)) = key.split_once(':') {
                use crate::workspace::ControlEdit::*;
                let op = match action {
                    "新建控制器" => Create(value.into()),
                    "改控制器名" => Rename(value.into()),
                    "新增页" => Add(value.into()),
                    "改页名" => PageName(value.into()),
                    "联动页面" => Link(value.into()),
                    "联动子组件" => ChildLink(value.into()),
                    "解除子联动" => UnlinkChild(value.into()),
                    "播放动效" => Play(value.into()),
                    "解除动效" if value == "解除" => Unplay,
                    "解除动效" | "解除联动" if value != "解除" => {
                        self.status = "请输入“解除”确认".into();
                        cx.notify();
                        return;
                    }
                    "解除联动" if value == "解除" => Unlink,
                    "删除页" if value == "删除" => RemovePage,
                    "删除控制器" if value == "删除" => Remove,
                    _ => {
                        self.status = "请输入“删除”确认操作".into();
                        cx.notify();
                        return;
                    }
                };
                self.ws.change_controller(name, op)
            } else if key.starts_with("gear") {
                self.ws.save_gear(key, value)
            } else {
                self.ws.save(key, value)
            };
            match result {
                Ok(()) => {
                    self.editing = None;
                    self.project_tools.create_at = None;
                    self.status = if self.ws.doc().is_some_and(|d| d.dirty) {
                        "已应用到文档，尚未保存"
                    } else {
                        "已保存到工程"
                    }
                    .into();
                }
                Err(e) => self.status = e,
            }
            cx.notify();
        }
    }
    fn history(&mut self, redo: bool, cx: &mut Context<Self>) {
        if self.leave(cx) {
            self.status = match self.ws.history(redo) {
                Ok(()) => if redo { "已重做" } else { "已撤销" }.into(),
                Err(e) => e,
            };
        }
    }
    fn resource_kind(&self, index: usize) -> &str {
        let e = &self.ws.entries[index];
        self.ws.project.packages[e.package].info.resources[e.resource]
            .kind
            .as_str()
    }
    fn stop_audition(&mut self) {
        self.audition.stop();
        self.listening = None;
    }
    fn audition_sound(&mut self, index: usize, cx: &mut Context<Self>) {
        let same = self.listening == Some(index);
        self.stop_audition();
        self.status.clear();
        if !same {
            let entry = &self.ws.entries[index];
            let url = self.ws.resource_url(entry);
            match self.ws.sound_path(&url) {
                Ok(path) => {
                    self.audition.begin(0.);
                    self.audition.play(&path, 50.);
                    if let Some(message) = &self.audition.error {
                        self.status = message.clone();
                    } else {
                        self.listening = Some(index);
                    }
                }
                Err(message) => self.status = message,
            }
        }
        cx.notify();
    }
    fn open_resource_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.zen = false;
        self.docks.library = docks::LibraryPage::Search;
        self.ws.library_package = None;
        self.ws.filter(self.search.read(cx).content.as_ref());
        window.focus(&self.search.focus_handle(cx));
        cx.notify();
    }
    fn library_tabs(&self, skin: &official::Skin, cx: &mut Context<Self>) -> Div {
        use docks::LibraryPage::*;
        let mut tabs = div().h(px(28.)).flex().items_center().text_xs();
        for (page, label, width) in [
            (Resources, "资源库", 71.),
            (Favorites, "收藏夹", 71.),
            (Search, "搜索", 59.),
        ] {
            let active = self.docks.library == page;
            tabs = tabs.child(
                docks::panel_tab(skin, label, active, width).on_click(cx.listener(
                    move |this, _, window, cx| {
                        if page == Search {
                            this.open_resource_search(window, cx);
                            return;
                        }
                        this.docks.library = page;
                        this.ws.filter("");
                        window.focus(&this.canvas_focus);
                        cx.notify();
                    },
                )),
            );
        }
        let mut header = div().flex_none().child(tabs.child(docks::tab_tail(12.)));
        match self.docks.library {
            Resources => header.child(self.library_header(skin, cx)),
            Search => header.child(
                div()
                    .h(px(27.))
                    .overflow_hidden()
                    .child(self.search.clone()),
            ),
            Favorites => {
                if let Some(entry) = self.ws.doc().map(|doc| doc.entry) {
                    let label = if self.docks.favorites.contains(&entry) {
                        "取消收藏当前文档"
                    } else {
                        "收藏当前文档"
                    };
                    header = header.child(div().flex().items_center().h(px(27.)).px_1().child(
                        button(label).on_click(cx.listener(move |this, _, _, cx| {
                            if !this.docks.favorites.remove(&entry) {
                                this.docks.favorites.insert(entry);
                            }
                            cx.notify();
                        })),
                    ));
                }
                header
            }
        }
    }
    fn library(&self, cx: &mut Context<Self>) -> Div {
        let pane = div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .bg(rgb(self
                .skin
                .as_ref()
                .map_or(workbench::PANEL, |s| s.background)))
            .child(match &self.skin {
                Some(s) => self.library_tabs(s, cx),
                None => heading(format!("资源库    {}", self.ws.entries.len())),
            })
            .child(
                div().flex().flex_none().px_1().child(
                    button(if self.grid_recoveries > 0 {
                        "九宫格草稿 · 有自动恢复点"
                    } else {
                        "九宫格草稿"
                    })
                    .debug_selector(|| "grid-drafts".into())
                    .on_click(cx.listener(|s, _, w, cx| s.open_grid_manager(w, cx))),
                ),
            )
            .when(self.skin.is_none(), |d| {
                d.child(div().p_2().child(self.search.clone()))
            })
            .when(self.skin.is_some(), |d| docks::panel_frame(d, 12.));
        let favorites = self.skin.is_some() && self.docks.library == docks::LibraryPage::Favorites;
        if self.skin.is_some() && self.docks.library == docks::LibraryPage::Resources {
            if let Some(split) = &self.ws.split_library {
                let folders = self.library_list(false, true, false, split.folders.len(), cx);
                let files = self.library_list(false, false, true, split.files.len(), cx);
                return pane.child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .child(folders.pr(px(12.)).border_r_1().border_color(rgb(0x292828)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(files)
                                .child(self.thumbnail_controls(cx)),
                        ),
                );
            }
        }
        let count = if favorites {
            self.docks.favorites.len()
        } else {
            self.ws.rows.len()
        };
        if count == 0 {
            return pane.child(div().p_3().child(if favorites {
                "本次会话尚未收藏文档"
            } else {
                "没有匹配资源"
            }));
        }
        pane.child(self.library_list(favorites, false, false, count, cx))
    }
    fn thumbnail_controls(&self, cx: &mut Context<Self>) -> Div {
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_end()
            .h(px(24.))
            .border_t_1()
            .border_color(rgb(0x292828));
        let split = self.ws.split_library.as_ref().expect("file pane");
        let count = split.marked.len();
        let all = count == split.files.len();
        let mut selection = div()
            .flex()
            .flex_none()
            .h(px(23.))
            .items_center()
            .justify_between()
            .px(px(4.))
            .text_xs();
        for (label, select) in [("全选", true), ("清空", false)] {
            if (select && all) || (!select && count == 0) {
                continue;
            }
            selection = selection.child(
                div()
                    .id(("library-mark", select as usize))
                    .debug_selector(|| label.into())
                    .cursor_pointer()
                    .text_color(rgb(0xbcdcff))
                    .hover(|v| v.bg(rgb(0x454545)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(split) = &mut this.ws.split_library {
                            split.select_all(select);
                            this.status =
                                format!("已选 {} / {} 项", split.marked.len(), split.files.len());
                            cx.notify();
                        }
                    })),
            );
        }
        selection = selection.child(format!("{count} / {}", split.files.len()));
        let stack = |bar: Div| {
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(selection)
                .child(bar)
        };
        if count > 0 {
            for (label, exported) in [("导出", true), ("取消导出", false)] {
                bar = bar.child(
                    div()
                        .id(label)
                        .debug_selector(|| label.into())
                        .text_xs()
                        .px(px(3.))
                        .cursor_pointer()
                        .hover(|d| d.bg(rgb(0x454545)))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.leave(cx) {
                                this.status = this
                                    .ws
                                    .export_selection(exported)
                                    .map(|n| format!("已写入包清单 · {label} {n} 项"))
                                    .unwrap_or_else(|e| e);
                                cx.notify();
                            }
                        })),
                );
            }
            return stack(bar);
        }
        for (label, mode) in [
            ("列表", None),
            ("小", Some(30)),
            ("中", Some(46)),
            ("大", Some(70)),
        ] {
            bar = bar.child(
                div()
                    .id(("library-size", mode.unwrap_or(0) as usize))
                    .debug_selector(|| label.into())
                    .text_xs()
                    .px(px(4.))
                    .h(px(21.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_color(rgb(0xeeeeee))
                    .when(mode == self.thumbnail_size, |d| d.bg(rgb(0x3b4b67)))
                    .hover(|d| d.bg(rgb(0x454545)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.thumbnail_size = mode;
                        let index = this
                            .project_tools
                            .selected
                            .or_else(|| this.ws.doc().map(|d| d.entry));
                        let row = this
                            .ws
                            .split_library
                            .as_ref()
                            .and_then(|s| s.files.iter().position(|&i| Some(i) == index))
                            .unwrap_or(0);
                        this.file_scroll.scroll_to_item(
                            row / this.file_columns(),
                            gpui::ScrollStrategy::Center,
                        );
                        cx.notify();
                    })),
            );
        }
        stack(bar)
    }
    fn file_columns(&self) -> usize {
        // Split panes share the dock; leave room for the separator and scroll rail.
        self.thumbnail_size.map_or(1, |side| {
            ((self.library_width * 0.5 - 20.) / (f32::from(side) + 16.).max(54.))
                .floor()
                .max(1.) as usize
        })
    }
    fn instance_source(&self) -> Option<usize> {
        let doc = self.ws.doc()?;
        let node = doc.elements.get(doc.node)?;
        let src = node.attrs.get("src")?;
        let owner = &self.ws.entries[doc.entry];
        let pkg = node
            .attrs
            .get("pkg")
            .filter(|v| !v.is_empty())
            .unwrap_or(&self.ws.project.packages[owner.package].info.id);
        self.ws
            .entries
            .iter()
            .position(|e| &e.id == src && &self.ws.project.packages[e.package].info.id == pkg)
    }
    fn reveal_resource(&mut self, idx: usize, cx: &mut Context<Self>) {
        self.zen = false;
        self.locate_resource(idx, cx);
        self.status = self.ws.entries[idx].path.clone();
    }
    // Navigation updates the library without leaving focus mode or replacing the editor status.
    fn locate_resource(&mut self, idx: usize, cx: &mut Context<Self>) {
        self.docks.library = docks::LibraryPage::Resources;
        self.search.update(cx, |f, cx| f.set(String::new(), cx));
        if let Some(row) = self.ws.fold_library(Some(idx)) {
            self.project_tools.selected = Some(idx);
            if let Some(split) = &mut self.ws.split_library {
                // A plain click opens a file; reveal must leave exactly one file marked.
                split.select_all(false);
                split.select_file(idx, true, false);
            }
            self.scroll_resource(row);
        }
        cx.notify();
    }
    fn scroll_resource(&self, row: usize) {
        if let Some(split) = &self.ws.split_library {
            if let Some(i) = split
                .folders
                .iter()
                .position(|&r| self.ws.rows[r].key == split.folder)
            {
                self.folder_scroll
                    .scroll_to_item(i, gpui::ScrollStrategy::Center);
            }
            if let Some(i) = split
                .files
                .iter()
                .position(|&e| self.ws.rows[row].entry == Some(e))
            {
                self.file_scroll
                    .scroll_to_item(i / self.file_columns(), gpui::ScrollStrategy::Center);
            }
        } else {
            self.library_scroll
                .scroll_to_item(row, gpui::ScrollStrategy::Center);
        }
    }
    fn library_list(
        &self,
        favorites: bool,
        folders: bool,
        files: bool,
        count: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let thumbnails = files && self.thumbnail_size.is_some();
        let columns = if thumbnails { self.file_columns() } else { 1 };
        let grid = columns > 1;
        let thumb = f32::from(self.thumbnail_size.unwrap_or(46));
        let (id, scroll) = if folders {
            ("resource-folders", &self.folder_scroll)
        } else if files {
            (
                if thumbnails {
                    "resource-thumbnails"
                } else {
                    "resource-files"
                },
                &self.file_scroll,
            )
        } else {
            ("resources", &self.library_scroll)
        };
        let list = div().flex_1().min_w_0().min_h_0().flex().flex_col();
        if count == 0 {
            return list.child(div().p_2().text_xs().child("暂无资源"));
        }
        list.when(self.skin.is_some(), |d| {
            d.child(official::vertical_rail(
                match id {
                    "resource-folders" => "folders-rail",
                    "resource-files" | "resource-thumbnails" => "files-rail",
                    _ => "tree-rail",
                },
                scroll.0.borrow().base_handle.clone(),
            ))
        })
        .child(
            uniform_list(
                id,
                count.div_ceil(columns),
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    let mut pinned = this.docks.favorites.iter().skip(range.start);
                    let mut cell = |i: usize| {
                        let favorite;
                        let row = if favorites {
                            let entry = *pinned.next().expect("visible favorite");
                            let e = &this.ws.entries[entry];
                            favorite = crate::workspace::Row {
                                label: e.path.clone(),
                                key: String::new(),
                                depth: 0,
                                entry: Some(entry),
                            };
                            &favorite
                        } else if folders || files {
                            let split = this.ws.split_library.as_ref().expect("split library");
                            if folders {
                                &this.ws.rows[split.folders[i]]
                            } else {
                                let index = split.files[i];
                                let e = &this.ws.entries[index];
                                favorite = crate::workspace::Row {
                                    label: e.name.clone(),
                                    key: e.path.clone(),
                                    depth: 0,
                                    entry: Some(index),
                                };
                                &favorite
                            }
                        } else {
                            &this.ws.rows[i]
                        };
                        let key = row.key.clone();
                        let entry = row.entry;
                        let selected = if folders {
                            this.ws
                                .split_library
                                .as_ref()
                                .is_some_and(|s| s.folder == key)
                        } else if files {
                            let split = this.ws.split_library.as_ref().expect("file pane");
                            if split.marked.is_empty() {
                                this.project_tools
                                    .selected
                                    .or_else(|| this.ws.doc().map(|d| d.entry))
                                    == entry
                            } else {
                                entry.is_some_and(|i| split.marked.contains(&i))
                            }
                        } else {
                            entry.is_some()
                                && this
                                    .project_tools
                                    .selected
                                    .or_else(|| this.ws.doc().map(|d| d.entry))
                                    == entry
                        };
                        let (prefix, color) = match entry {
                            None => (if this.ws.folded(&key) { "▸" } else { "▾" }, 0x93cfff),
                            Some(j) if this.listening == Some(j) => ("停止", 0xffbd82),
                            Some(j) if this.resource_kind(j) == "sound" => ("试听", 0x72dbc2),
                            Some(j) if this.resource_kind(j) == "movieclip" => ("动画", 0x72dbc2),
                            Some(j) if this.ws.entries[j].component => ("◇", 0xeff4ff),
                            _ => ("·", 0x96a7ba),
                        };
                        div()
                            .id((id, i))
                            .when(files, |v| v.debug_selector(|| format!("file-{i}")))
                            .when(!files, |v| v.debug_selector(|| format!("library-{key}")))
                            .when(entry.is_none(), |view| {
                                let folder = key.clone();
                                view.on_mouse_down(
                                    gpui::MouseButton::Right,
                                    cx.listener(move |this, e, w, cx| {
                                        this.show_context(
                                            pointer::Target::Folder(folder.clone()),
                                            e,
                                            w,
                                            cx,
                                        )
                                    }),
                                )
                            })
                            .when_some(entry, |view, j| {
                                let resource = &this.ws.entries[j];
                                #[cfg(test)]
                                let view = view.when(selected && !favorites, |view| {
                                    // Keep the row selector used for multi-select and drag tests.
                                    view.child(div().absolute().inset_0().debug_selector(|| {
                                        format!(
                                            "reveal-{}-{}{}",
                                            if files { "file" } else { "tree" },
                                            this.ws.project.packages[resource.package].info.id,
                                            resource.id
                                        )
                                    }))
                                });
                                view.when(this.popup.is_none(), |view| {
                                    pointer::resource_hint(view, j, cx)
                                })
                                .on_mouse_down(
                                    gpui::MouseButton::Right,
                                    cx.listener(move |this, e, w, cx| {
                                        this.show_context(pointer::Target::Resource(j), e, w, cx)
                                    }),
                                )
                            })
                            .w_full()
                            .relative()
                            .when_some(this.skin.as_ref(), |d, s| {
                                d.h(px(if thumbnails {
                                    if grid {
                                        thumb + 28.
                                    } else {
                                        thumb + 10.
                                    }
                                } else {
                                    s.part("tree", selected).size[1] as f32
                                }))
                                .when(selected, |d| {
                                    d.child(
                                        div().absolute().inset_0().right(px(1.)).bg(rgb(0x3b4b67)),
                                    )
                                })
                            })
                            .pl(px(12. + row.depth as f32 * 14.))
                            .py_1()
                            .truncate()
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(this.skin.is_none(), |d| d.h(px(28.)))
                            .when(this.skin.is_some(), |d| {
                                // The tree reserves space for the expander on leaves too.
                                let prefix_width = match entry {
                                    None => 12.,
                                    Some(i) if this.resource_kind(i) == "sound" => 2.,
                                    Some(_) if files => 0.,
                                    Some(_) => 13.,
                                };
                                d.py_0()
                                    .gap_1()
                                    .pl(px(prefix_width + row.depth as f32 * 14.))
                            })
                            .pr_2()
                            .when(grid, |d| {
                                d.flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(2.))
                                    .py(px(3.))
                                    .gap(px(2.))
                            })
                            .text_size(px(13.))
                            .when(selected && this.skin.is_none(), |s| {
                                s.bg(rgb(workbench::SELECTED))
                            })
                            .when(this.skin.is_some(), |d| {
                                d.text_xs().text_color(rgb(if selected {
                                    0xffffff
                                } else {
                                    0xbdbdbd
                                }))
                            })
                            .hover(|s| s.bg(rgb(workbench::LINE)))
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(12.))
                                    .text_color(rgb(color))
                                    .when(
                                        this.skin.is_none()
                                            || !grid
                                                && entry.is_some_and(|j| {
                                                    this.resource_kind(j) == "sound"
                                                }),
                                        |d| d.child(prefix),
                                    ),
                            )
                            .when_some(this.skin.as_ref(), |d, s| {
                                let kind =
                                    entry
                                        .map(|i| this.resource_kind(i))
                                        .unwrap_or_else(|| {
                                            match (row.depth == 0, this.ws.folded(&row.key)) {
                                                (true, true) => "package",
                                                (true, false) => "package_open",
                                                (false, true) => "folder",
                                                _ => "folder_open",
                                            }
                                        });
                                let exported = entry.is_some_and(|i| {
                                    let e = &this.ws.entries[i];
                                    this.ws.project.packages[e.package].info.resources[e.resource]
                                        .exported
                                });
                                let icon = if thumbnails && kind == "image" {
                                    use gpui::StyledImage as _;
                                    let e = &this.ws.entries[entry.expect("image entry")];
                                    let pkg = &this.ws.project.packages[e.package];
                                    let path = pkg.resource_file(&pkg.info.resources[e.resource]);
                                    div().size(px(thumb)).flex_none().bg(rgb(0x292929)).child(
                                        gpui::img(path)
                                            .size_full()
                                            .object_fit(gpui::ObjectFit::Contain)
                                            .with_fallback(|| {
                                                div().text_xs().child("无预览").into_any_element()
                                            }),
                                    )
                                } else if thumbnails {
                                    div()
                                        .size(px(thumb))
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(s.icon(kind))
                                } else {
                                    s.icon(kind).size(px(16.))
                                };
                                d.when(entry.is_none(), |d| {
                                    d.child(
                                        s.part("expander", !this.ws.folded(&row.key))
                                            .layer()
                                            .absolute()
                                            .left(px(row.depth as f32 * 14. - 1.))
                                            .top(px(3.)),
                                    )
                                })
                                .child(icon.relative().when(exported, |icon| {
                                    icon.child(
                                        s.panel_icon("export_mark")
                                            .size(px(6.))
                                            .absolute()
                                            .right(px(-2.))
                                            .bottom(px(-2.)),
                                    )
                                }))
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .flex()
                                    .items_center()
                                    .when(grid, |d| d.w_full().justify_center())
                                    .child(if grid {
                                        div().truncate().text_xs().child(
                                            if this.listening == entry {
                                                "停止试听".to_owned()
                                            } else {
                                                row.label.clone()
                                            },
                                        )
                                    } else if let Some(skin) = &this.skin {
                                        let text = if entry
                                            .is_some_and(|i| this.ws.entries[i].component)
                                        {
                                            row.label.trim_end_matches(".xml")
                                        } else {
                                            row.label.as_str()
                                        };
                                        skin.latin_label(
                                            text,
                                            if selected { 0xffffff } else { 0xbdbdbd },
                                            4.,
                                        )
                                    } else {
                                        div().truncate().child(row.label.clone())
                                    }),
                            )
                            .when_some(
                                entry.filter(|&j| {
                                    let e = &this.ws.entries[j];
                                    matches!(
                                        this.ws.project.packages[e.package].info.resources
                                            [e.resource]
                                            .kind
                                            .as_str(),
                                        "component" | "image"
                                    )
                                }),
                                |view, j| {
                                    view.on_drag(
                                        ResourceDrag {
                                            entry: j,
                                            label: row.label.clone(),
                                        },
                                        |drag, _, _, cx| cx.new(|_| drag.clone()),
                                    )
                                },
                            )
                            .on_click(cx.listener(
                                move |this, event: &gpui::ClickEvent, window, cx| {
                                    if files {
                                        if let Some(split) = &mut this.ws.split_library {
                                            let m = window.modifiers();
                                            if let Some(i) = entry {
                                                split.select_file(i, m.control, m.shift);
                                            }
                                            if m.control || m.shift {
                                                this.status = format!(
                                                    "已选 {} / {} 项 · 底栏可设置导出标记",
                                                    split.marked.len(),
                                                    split.files.len()
                                                );
                                                cx.notify();
                                                return;
                                            }
                                        }
                                    }
                                    if !this.editing.as_ref().is_some_and(|(key, _)| {
                                        matches!(
                                            key.as_str(),
                                            "重命名资源" | "移动资源" | "图片缩放" | "导出标记"
                                        )
                                    }) {
                                        this.project_tools.selected = entry;
                                    }
                                    match entry {
                                        None if folders => {
                                            this.ws.choose_folder(&key);
                                            this.file_scroll
                                                .scroll_to_item(0, gpui::ScrollStrategy::Top);
                                        }
                                        None => this.ws.toggle(&key),
                                        Some(j)
                                            if matches!(
                                                this.resource_kind(j),
                                                "font" | "movieclip"
                                            ) && event.click_count() < 2 =>
                                        {
                                            this.status =
                                                format!("{} · 双击打开", this.ws.entries[j].path);
                                        }
                                        Some(j)
                                            if this.resource_kind(j) == "font"
                                                && this.ws.entries[j]
                                                    .name
                                                    .to_ascii_lowercase()
                                                    .ends_with(".fnt") =>
                                        {
                                            this.open_font(j, cx)
                                        }
                                        Some(j)
                                            if this.resource_kind(j) == "font"
                                                && [".ttf", ".otf", ".ttc"].iter().any(
                                                    |suffix| {
                                                        this.ws.entries[j]
                                                            .name
                                                            .to_ascii_lowercase()
                                                            .ends_with(suffix)
                                                    },
                                                ) =>
                                        {
                                            this.open_font_info(j, cx);
                                        }
                                        Some(j) if this.resource_kind(j) == "movieclip" => {
                                            this.open_movie(j, cx)
                                        }
                                        Some(j) if this.resource_kind(j) == "sound" => {
                                            this.audition_sound(j, cx);
                                        }
                                        Some(j) if !this.ws.entries[j].component => {
                                            let e = &this.ws.entries[j];
                                            let res = &this.ws.project.packages[e.package]
                                                .info
                                                .resources[e.resource];
                                            this.status = format!(
                                                "{}   ·   {}   ·   {}",
                                                e.path, res.kind, res.id
                                            );
                                            if let (Some([x, y, w, h]), Some(iw), Some(ih)) =
                                                (res.scale9, res.width, res.height)
                                            {
                                                let size = [iw as f64, ih as f64];
                                                let parts = fgui_render::nine_slice(
                                                    size,
                                                    size,
                                                    [x, y, w, h].map(f64::from),
                                                );
                                                this.status.push_str(&format!(
                                                    "   ·   九宫格 {} 片",
                                                    parts.len()
                                                ));
                                            }
                                        }
                                        Some(j) => {
                                            this.open_tab(j, cx);
                                        }
                                    }
                                    cx.notify();
                                },
                            ))
                    };
                    range
                        .map(|row| {
                            if !grid {
                                return cell(row).into_any_element();
                            }
                            let start = row * columns;
                            let mut line = div().w_full().flex().pr(px(10.)).h(px(thumb + 28.));
                            for i in start..start + columns {
                                line = if i < count {
                                    line.child(cell(i))
                                } else {
                                    line.child(div().flex_1().min_w_0().px(px(2.)))
                                };
                            }
                            line.into_any_element()
                        })
                        .collect()
                }),
            )
            .track_scroll(scroll.clone())
            .flex_1()
            .when(self.skin.is_some(), |d| d.mt(px(1.)).ml(px(1.))),
        )
    }
    fn control_action(
        &mut self,
        name: &str,
        action: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::workspace::ControlEdit::*;
        if !self.leave(cx) {
            return;
        }
        let operation = match action {
            "前移" => Shift(-1),
            "后移" => Shift(1),
            "设为默认" => Default,
            _ => {
                let initial = match action {
                    "改控制器名" => name.to_owned(),
                    "改页名" => self
                        .ws
                        .doc()
                        .and_then(|doc| {
                            doc.controllers
                                .iter()
                                .find(|c| c.name == name)?
                                .choices
                                .iter()
                                .find(|(id, _)| Some(id) == doc.pages.get(name))
                        })
                        .map(|(_, label)| label.clone())
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                self.editing = Some((format!("{action}:{name}"), initial.clone()));
                self.value.update(cx, |field, cx| field.set(initial, cx));
                window.focus(&self.value.focus_handle(cx));
                return;
            }
        };
        self.status = self
            .ws
            .change_controller(name, operation)
            .map(|_| "已应用控制器修改".to_string())
            .unwrap_or_else(|e| e);
    }
    fn controller_panel(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut panel = div()
            .id("controller-panel")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_2()
            .bg(rgb(workbench::PANEL));
        let Some(doc) = self.ws.doc() else {
            return panel;
        };
        if self.ws.writable() {
            panel = panel.child(button("新建控制器").on_click(cx.listener(
                |this, _, window, cx| this.control_action("", "新建控制器", window, cx),
            )));
        }
        for (ci, c) in doc.controllers.iter().enumerate() {
            let mut row = div()
                .flex()
                .flex_wrap()
                .items_center()
                .p_1()
                .gap_1()
                .border_b_1()
                .border_color(rgb(workbench::LINE));
            let manage = self
                .docks
                .manage
                .as_ref()
                .is_some_and(|(i, n)| *i == doc.entry && n == &c.name);
            let entry = doc.entry;
            let name = c.name.clone();
            row =
                row.child(
                    div()
                        .id(("controller", ci))
                        .w_full()
                        .flex()
                        .items_center()
                        .py_1()
                        .child(div().flex_1().min_w_0().truncate().child(c.name.clone()))
                        .when(self.ws.writable(), |d| {
                            d.child(button(if manage { "收起" } else { "管理" }).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    if this.leave(cx) {
                                        this.docks.manage =
                                            (!manage).then(|| (entry, name.clone()));
                                    }
                                }),
                            ))
                        }),
                );
            for (pi, (id, label)) in c.choices.iter().enumerate() {
                let selected = doc.pages.get(&c.name) == Some(id);
                let name = c.name.clone();
                let page = id.clone();
                row = row.child(
                    div()
                        .id(gpui::SharedString::from(format!("page-{ci}-{pi}")))
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .bg(rgb(if selected { 0x226452 } else { 0x26384d }))
                        .hover(|s| s.bg(rgb(0x365573)))
                        .relative()
                        .when_some(self.skin.as_ref(), |d, s| {
                            d.child(s.part("controller", selected).fill())
                                .when(selected, |d| d.text_color(rgb(0xffc47e)))
                        })
                        .child(if id == &c.default {
                            format!("{label} · 默认")
                        } else {
                            label.clone()
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if this.leave(cx) {
                                this.status = this
                                    .ws
                                    .switch_page(&name, &page)
                                    .map(|_| "页面预览 · 未写入工程".to_string())
                                    .unwrap_or_else(|e| e);
                                window.focus(&this.canvas_focus);
                            }
                        })),
                );
            }
            if manage && self.ws.writable() {
                let mut actions = div()
                    .id(("manage", ci))
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .p_1()
                    .text_xs();
                for action in [
                    "新增页",
                    "改页名",
                    "联动页面",
                    "解除联动",
                    "联动子组件",
                    "解除子联动",
                    "播放动效",
                    "解除动效",
                    "前移",
                    "后移",
                    "设为默认",
                    "删除页",
                    "改控制器名",
                    "删除控制器",
                ] {
                    let name = c.name.clone();
                    actions = actions.child(button(action).px_1().on_click(cx.listener(
                        move |this, _, window, cx| this.control_action(&name, action, window, cx),
                    )));
                }
                for (_, to, ctl, id) in &c.links {
                    row = row.child(
                        div()
                            .px_2()
                            .text_xs()
                            .child(format!("页面 {to} → {ctl} / {id}")),
                    );
                }
                for label in &c.action_labels {
                    row = row.child(div().px_2().text_xs().child(label.clone()));
                }
                row = row.child(actions);
            }
            panel = panel.child(row);
        }
        panel
    }

    fn start_size(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        if let Some(doc) = self.ws.doc() {
            let size = doc.root_size.clone();
            self.editing = Some(("组件尺寸".into(), size.clone()));
            self.value.update(cx, |input, cx| input.set(size, cx));
            window.focus(&self.value.focus_handle(cx));
        }
    }
    fn canvas_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let value = self
            .editing
            .as_ref()
            .filter(|(k, _)| k == "组件尺寸")
            .map(|_| self.value.read(cx).content.to_string());
        if self.layout_frame.as_ref().map(|(key, _)| key) != value.as_ref() {
            if let Some((_, Ok(old))) = self.layout_frame.take() {
                cx.drop_image(old, Some(window));
            }
            if let Some(key) = value {
                let image = parse_size(&key)
                    .and_then(|size| self.ws.layout_preview(size))
                    .map(|f| render_image(f.pixels));
                self.layout_frame = Some((key, image));
            }
        }
        if let Some((key, result)) = &self.layout_frame {
            let pane = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .bg(rgb(0x10151d))
                .child(heading(format!("尺寸预览   {key} · 未保存")));
            return match result {
                Ok(frame) => pane.child(
                    div().flex_1().min_h_0().child(
                        gpui::img(frame.clone())
                            .size_full()
                            .object_fit(gpui::ObjectFit::Contain),
                    ),
                ),
                Err(message) => {
                    pane.child(div().p_3().text_color(rgb(0xffbb91)).child(message.clone()))
                }
            };
        }
        let group_input = self.cell_preview(cx).or_else(|| {
            self.editing.as_ref().and_then(|(key, old)| {
                let doc = self.ws.doc()?;
                let count = doc.selection().len();
                let single_group = count == 1
                    && doc.opened_group().is_some()
                    && matches!(key.as_str(), "xy" | "size");
                let color = matches!(key.as_str(), "color" | "fillColor" | "lineColor");
                if !doc.pending.is_empty()
                    || !(color || single_group || count > 1 && editable(key, old))
                {
                    return None;
                }
                let value = self
                    .preview
                    .stage
                    .picker_preview(&self.value, cx)
                    .unwrap_or_else(|| self.value.read(cx).content.to_string());
                (value != *old).then(|| (doc.node, key.clone(), value))
            })
        });
        let canvas = self.preview.pane(
            &self.ws,
            group_input,
            &self.canvas_focus,
            self.skin.as_deref(),
            window,
            cx,
        );
        if let Some(path) = self.component_path(cx) {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .child(path)
                .child(canvas)
        } else {
            canvas
        }
    }
    fn relation_panel(&self, cx: &mut Context<Self>) -> Div {
        let Some(doc) = self.ws.doc() else {
            return div();
        };
        let Some(el) = doc.elements.get(doc.node) else {
            return div();
        };
        let panel = div()
            .flex()
            .flex_col()
            .px_2()
            .text_size(px(13.))
            .child(workbench::section("关联目标"));
        let target = self
            .relation_target
            .as_ref()
            .filter(|(entry, id)| {
                *entry == doc.entry
                    && id != &el.id
                    && doc.elements.iter().any(|e| e.depth == 1 && e.id == *id)
            })
            .map(|(_, id)| id.clone())
            .unwrap_or_default();
        let mut picker = div()
            .id("relation-targets")
            .flex()
            .flex_none()
            .overflow_x_scroll()
            .items_center()
            .p_1()
            .gap_1()
            .child("目标");
        for (i, (id, name)) in std::iter::once((String::new(), "父组件".to_string()))
            .chain(
                doc.elements
                    .iter()
                    .filter(|e| e.depth == 1 && !e.id.is_empty() && e.id != el.id)
                    .map(|e| (e.id.clone(), format!("{} {}", e.name, e.id))),
            )
            .enumerate()
        {
            let entry = doc.entry;
            picker = picker.child(
                div()
                    .id(("target", i))
                    .relative()
                    .child(official::surface("controller", target == id))
                    .flex_none()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(rgb(if target == id { 0x226452 } else { 0x26384d }))
                    .child(name)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.relation_target = Some((entry, id.clone()));
                        cx.notify();
                    })),
            );
        }
        let mut actions = div().flex().flex_wrap().gap_1().p_1();
        let percent = self.percent;
        actions = actions.child(
            button(if percent { "百分比" } else { "固定间距" }).on_click(cx.listener(
                |this, _, _, cx| {
                    this.percent = !this.percent;
                    cx.notify();
                },
            )),
        );
        let pairs = doc.elements[doc.node + 1..]
            .iter()
            .take_while(|e| e.depth > 1)
            .filter(|e| {
                e.depth == 2
                    && e.kind == "relation"
                    && e.attrs.get("target").map_or("", String::as_str) == target
            })
            .filter_map(|e| e.attrs.get("sidePair"))
            .flat_map(|s| s.split(','))
            .collect::<Vec<_>>();
        for (label, side) in [
            ("左", "left-left"),
            ("水平居中", "center-center"),
            ("右", "right-right"),
            ("上", "top-top"),
            ("垂直居中", "middle-middle"),
            ("下", "bottom-bottom"),
            ("左跟右", "left-right"),
            ("上跟下", "top-bottom"),
            ("左跟中", "left-center"),
            ("右跟左", "right-left"),
            ("右跟中", "right-center"),
            ("上跟中", "top-middle"),
            ("下跟上", "bottom-top"),
            ("下跟中", "bottom-middle"),
            ("跟宽", "width-width"),
            ("跟高", "height-height"),
        ] {
            let selected = pairs.iter().any(|p| p.trim_end_matches('%') == side);
            let target = target.clone();
            actions = actions.child(
                button(label)
                    .px_2()
                    .when(selected, |b| b.bg(rgb(0x226452)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.leave(cx) {
                            this.status = this
                                .ws
                                .set_relation(&target, side, percent)
                                .map(|_| "已应用关系修改".to_owned())
                                .unwrap_or_else(|e| e);
                        }
                    })),
            );
        }
        for (i, side) in pairs.into_iter().enumerate() {
            let target = target.clone();
            let side = side.to_owned();
            actions = actions.child(
                div()
                    .id(("unlink", i))
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .text_color(rgb(0xffbb91))
                    .child(format!("移除 {side}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.leave(cx) {
                            this.status = this
                                .ws
                                .relation(&target, &side, true)
                                .map(|_| "关系已移除".to_owned())
                                .unwrap_or_else(|e| e);
                        }
                    })),
            );
        }
        panel
            .child(picker)
            .child(workbench::section("关联方式"))
            .child(actions)
    }
    fn group_panel(&self, cx: &mut Context<Self>) -> Div {
        let Some(doc) = self.ws.doc() else {
            return div();
        };
        let mut bar = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .items_center()
            .text_xs()
            .bg(rgb(0x182435));
        if !doc.group_selected() {
            if doc.selection().len() > 1 {
                bar = bar.p_1().child(button("成组  Ctrl+G").on_click(cx.listener(
                    |this, _, window, cx| {
                        if this.leave(cx) {
                            this.status = this
                                .ws
                                .group_selection()
                                .map(|_| "已成组".to_string())
                                .unwrap_or_else(|e| e);
                            window.focus(&this.canvas_focus);
                        }
                    },
                )));
            }
            return bar;
        }
        let attrs = &doc.elements[doc.node].attrs;
        let current = attrs.get("layout").map_or("none", String::as_str);
        bar = bar
            .p_1()
            .child(button("解组").on_click(cx.listener(|this, _, window, cx| {
                if this.leave(cx) {
                    this.status = this
                        .ws
                        .ungroup()
                        .map(|_| "已解组".to_string())
                        .unwrap_or_else(|e| e);
                    window.focus(&this.canvas_focus);
                }
            })));
        for (label, layout, attr) in [
            ("自由", "none", ""),
            ("横排", "hz", "colGap"),
            ("竖排", "vt", "lineGap"),
        ] {
            let gap = attrs.get(attr).cloned().unwrap_or_else(|| "0".into());
            bar = bar.child(
                button(label)
                    .px_2()
                    .when(layout == current, |b| b.bg(rgb(0x226452)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !this.leave(cx) {
                            return;
                        }
                        if layout == "none" {
                            this.status = this
                                .ws
                                .group_layout(layout, 0)
                                .map(|_| "已切换到自由布局".to_string())
                                .unwrap_or_else(|e| e);
                            return;
                        }
                        this.editing = Some((format!("{label}间距"), gap.clone()));
                        this.value
                            .update(cx, |input, cx| input.set(gap.clone(), cx));
                        window.focus(&this.value.focus_handle(cx));
                    })),
            );
        }
        if let Some(gap) = attrs.get(if current == "hz" { "colGap" } else { "lineGap" }) {
            bar = bar.child(format!("{gap} px"));
        }
        bar
    }
    fn list_action(&mut self, action: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        let Some(doc) = self.ws.doc() else {
            return;
        };
        let Some(node) = doc.list_node() else {
            return;
        };
        let items = doc.list_items();
        let current = items.get(doc.item_index());
        let initial = match action {
            "标题" | "图标" | "单项模板" => {
                let key = match action {
                    "标题" => "title",
                    "图标" => "icon",
                    _ => "url",
                };
                current
                    .and_then(|e| e.attrs.get(key))
                    .cloned()
                    .unwrap_or_default()
            }
            "默认模板" => node.attrs.get("defaultItem").cloned().unwrap_or_default(),
            "自动尺寸" | "行列数量" | "选择模式" | "树缩进" => {
                let (k, default) = match action {
                    "自动尺寸" => (
                        "autoItemSize",
                        if matches!(
                            node.attrs.get("layout").map(String::as_str),
                            Some("flow_hz" | "flow_vt")
                        ) {
                            "false"
                        } else {
                            "true"
                        },
                    ),
                    "行列数量" => ("lineItemCount", "0"),
                    "选择模式" => ("selectionMode", "single"),
                    _ => ("indent", "30"),
                };
                doc.list_node()
                    .and_then(|el| {
                        el.attrs.get(k).or_else(|| {
                            if k == "autoItemSize" {
                                el.attrs.get("autoResizeItem")
                            } else {
                                None
                            }
                        })
                    })
                    .cloned()
                    .unwrap_or_else(|| default.to_owned())
            }
            "选中标题" | "选中图标" | "条目名称" => {
                let k = match action {
                    "选中标题" => "selectedTitle",
                    "选中图标" => "selectedIcon",
                    _ => "name",
                };
                doc.list_items()
                    .get(doc.item_index())
                    .and_then(|el| el.attrs.get(k))
                    .cloned()
                    .unwrap_or_default()
            }
            "布局" => node
                .attrs
                .get("layout")
                .cloned()
                .unwrap_or_else(|| "col".into()),
            "列距,行距" => format!(
                "{},{}",
                node.attrs.get("colGap").map_or("0", String::as_str),
                node.attrs.get("lineGap").map_or("0", String::as_str)
            ),
            "删除项" => String::new(),
            _ => {
                let (op, value) = match action {
                    "新增" => ("add", ""),
                    "子项" => ("child", ""),
                    "上移项" => ("up", ""),
                    "下移项" => ("down", ""),
                    "降级" => ("nest", ""),
                    "提升" => ("lift", ""),
                    "单行" => ("layout", "row"),
                    "单列" => ("layout", "col"),
                    "横流" => ("layout", "flow_hz"),
                    "竖流" => ("layout", "flow_vt"),
                    _ => return,
                };
                self.status = self
                    .ws
                    .list_edit(op, value)
                    .map(|_| "已应用列表修改".to_owned())
                    .unwrap_or_else(|e| e);
                return;
            }
        };
        self.editing = Some((format!("列表 · {action}"), initial.clone()));
        self.value.update(cx, |field, cx| field.set(initial, cx));
        window.focus(&self.value.focus_handle(cx));
    }
    fn list_picker(&self, key: &str, cx: &mut Context<Self>) -> Div {
        let icon = matches!(key, "列表 · 图标" | "列表 · 选中图标" | "gearIcon");
        if !icon && !matches!(key, "列表 · 默认模板" | "列表 · 单项模板") {
            return div();
        }
        let raw = self.value.read(cx).content.to_string();
        let query = if raw.starts_with("ui://") {
            String::new()
        } else {
            raw.to_lowercase()
        };
        let mut choices = div()
            .id("list-resources")
            .h(px(128.))
            .overflow_y_scroll()
            .bg(rgb(0x101926));
        for (i, e) in self.ws.entries.iter().enumerate().filter(|(_, e)| {
            let ok = if icon {
                self.ws.project.packages[e.package].info.resources[e.resource].kind == "image"
            } else {
                e.component
            };
            ok && e.path.to_lowercase().contains(&query)
        }) {
            let url = self.ws.resource_url(e);
            choices = choices.child(
                div()
                    .id(("list-res", i))
                    .cursor_pointer()
                    .p_1()
                    .text_xs()
                    .truncate()
                    .when(url == raw, |b| b.bg(rgb(0x226452)))
                    .hover(|b| b.bg(rgb(0x264562)))
                    .child(e.path.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.value
                            .update(cx, |field, cx| field.set(url.clone(), cx));
                        cx.notify();
                    })),
            );
        }
        div()
            .text_xs()
            .child("输入名称筛选，点击资源后保存")
            .child(choices)
    }
    fn list_panel(&self, cx: &mut Context<Self>) -> Div {
        let Some(doc) = self.ws.doc() else {
            return div();
        };
        let Some(node) = doc.list_node() else {
            return div();
        };
        let tree = node.kind == "tree"
            || node
                .attrs
                .get("treeView")
                .is_some_and(|s| s == "true" || s == "1");
        let items = doc.list_items();
        let index = doc.item_index();
        let mut panel = div()
            .flex()
            .flex_col()
            .p_1()
            .gap_1()
            .text_xs()
            .bg(rgb(0x182435))
            .child(format!(
                "{} · {} 项",
                if tree { "树" } else { "列表" },
                items.len()
            ));
        if !items.is_empty() {
            let mut rows = div()
                .id("list-items")
                .h(px((items.len().min(4) * 24) as f32))
                .overflow_y_scroll();
            for (i, e) in items.iter().enumerate() {
                let depth = e
                    .attrs
                    .get("level")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0)
                    .min(8);
                let title = e
                    .attrs
                    .get("title")
                    .filter(|s| !s.is_empty())
                    .map_or("未命名", String::as_str);
                rows = rows.child(
                    div()
                        .id(("list-item", i))
                        .relative()
                        .child(official::surface("tree", i == index))
                        .h(px(24.))
                        .pl(px(5. + depth as f32 * 12.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .when(i == index, |b| b.bg(rgb(0x226452)))
                        .hover(|b| b.bg(rgb(0x264562)))
                        .child(div().truncate().child(format!("{}  {title}", i + 1)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.leave(cx) {
                                if let Err(e) = this.ws.pick_item(i) {
                                    this.status = e;
                                }
                            }
                        })),
                );
            }
            panel = panel.child(rows);
        }
        if !self.ws.writable() {
            return panel;
        }
        let mut bar = div().flex().flex_wrap().gap_1();
        let layout = node.attrs.get("layout").map_or("col", String::as_str);
        let selected = node
            .attrs
            .get("selectionMode")
            .map_or("single", String::as_str);
        let mut modes = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .items_center()
            .child("选择模式");
        for (label, mode) in [
            ("单选", "single"),
            ("多选", "multiple"),
            ("点击多选", "multipleSingleClick"),
            ("禁选", "none"),
        ] {
            modes = modes.child(
                button(label)
                    .when(mode == selected, |b| b.bg(rgb(0x226452)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.leave(cx) {
                            this.status = this
                                .ws
                                .list_edit("selectionMode", mode)
                                .err()
                                .unwrap_or_default();
                            cx.notify();
                        }
                    })),
            );
        }
        panel = panel.child(modes);
        let auto = node
            .attrs
            .get("autoItemSize")
            .or_else(|| node.attrs.get("autoResizeItem"))
            .is_none_or(|v| !matches!(v.as_str(), "false" | "0"));
        panel = panel.child(
            button(if auto {
                "自动尺寸：开"
            } else {
                "自动尺寸：关"
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.leave(cx) {
                    this.status = this
                        .ws
                        .list_edit("autoItemSize", if auto { "false" } else { "true" })
                        .err()
                        .unwrap_or_default();
                    cx.notify();
                }
            })),
        );
        for (action, mode) in [
            ("默认模板", ""),
            ("新增", ""),
            ("子项", ""),
            ("上移项", ""),
            ("下移项", ""),
            ("降级", ""),
            ("提升", ""),
            ("删除项", ""),
            ("标题", ""),
            ("图标", ""),
            ("单项模板", ""),
            ("单列", "col"),
            ("单行", "row"),
            ("横流", "flow_hz"),
            ("竖流", "flow_vt"),
            ("列距,行距", ""),
            ("行列数量", ""),
            ("树缩进", ""),
            ("选中标题", ""),
            ("选中图标", ""),
            ("条目名称", ""),
        ] {
            if matches!(action, "子项" | "树缩进" | "降级" | "提升") && !tree
                || items.is_empty()
                    && mode.is_empty()
                    && !matches!(
                        action,
                        "新增"
                            | "默认模板"
                            | "列距,行距"
                            | "自动尺寸"
                            | "行列数量"
                            | "选择模式"
                            | "树缩进"
                    )
            {
                continue;
            }
            if let Some(title) = match action {
                "默认模板" => Some("模板与结构"),
                "标题" => Some("当前项"),
                "单列" => Some("列表布局"),
                _ => None,
            } {
                bar = bar.child(workbench::section(title));
            }
            bar =
                bar.child(
                    button(action)
                        .px_2()
                        .when(!mode.is_empty() && mode == layout, |b| b.bg(rgb(0x226452)))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.list_action(action, window, cx)
                        })),
                );
        }
        panel.child(bar)
    }
    fn gear_choices(&self, key: &str, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().gap_1();
        let actions: &[(&'static str, usize, &'static str)] = match key {
            "gearLook" => &[
                ("不透明", 0, "1"),
                ("半透明", 0, "0.5"),
                ("变灰", 2, "1"),
                ("正常颜色", 2, "0"),
                ("可触摸", 3, "1"),
                ("禁用触摸", 3, "0"),
            ],
            "gearAnimation" => &[("播放", 1, "p"), ("暂停", 1, "s")],
            _ => return row,
        };
        let raw = self.value.read(cx).content.to_string();
        let expected = if key == "gearLook" { 4 } else { 2 };
        let values = raw.split(',').map(str::trim).collect::<Vec<_>>();
        if values.len() != expected {
            return row;
        }
        for &(label, i, v) in actions {
            let active = values[i] == v;
            row = row.child(
                button(label)
                    .when(active, |b| b.bg(rgb(0x226452)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let input = this.value.read(cx).content.to_string();
                        let mut parts = input.split(',').map(str::trim).collect::<Vec<_>>();
                        if parts.len() == expected {
                            parts[i] = v;
                            this.value
                                .update(cx, |field, cx| field.set(parts.join(","), cx));
                            cx.notify();
                        }
                    })),
            );
        }
        row
    }
    fn color_choices(&self, key: &str, cx: &mut Context<Self>) -> Div {
        let mut row = div();
        if !matches!(key, "color" | "fillColor" | "lineColor") {
            return row;
        }
        let raw = self.value.read(cx).content.as_ref();
        let alpha = raw
            .strip_prefix('#')
            .filter(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .map_or("", |s| &s[..2]);
        row = row.flex().flex_wrap().gap_1().mt_2();
        for color in [
            0xffffffu32,
            0x999999,
            0x383838,
            0x000000,
            0xf26459,
            0xffbe55,
            0xffee84,
            0x55c98c,
            0x38b7ce,
            0x4b91ff,
            0x8568dd,
            0xd87ab2,
        ] {
            let value = format!("#{alpha}{color:06X}");
            let selected = raw.eq_ignore_ascii_case(&value);
            row = row.child(
                div()
                    .id(("swatch", color as usize))
                    .size(px(24.))
                    .bg(rgb(color))
                    .border_2()
                    .border_color(rgb(if selected { 0xaecbf0 } else { 0x292828 }))
                    .cursor_pointer()
                    .hover(|s| s.border_color(rgb(0xffffff)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.value.update(cx, |f, cx| f.set(value.clone(), cx));
                        window.focus(&this.value.focus_handle(cx));
                    })),
            );
        }
        div().child(row).child(self.channels(cx)).child(
            div()
                .text_xs()
                .mt_1()
                .child("输入 #RRGGBB 或 #AARRGGBB，选色保留透明度"),
        )
    }
    fn edit_form(&self, cx: &mut Context<Self>) -> Div {
        if let Some((key, _)) = &self.editing {
            if matches!(
                key.as_str(),
                "回收站" | "发布设置" | "工程分支" | "多语言" | "新建动画" | "新建位图字体"
            ) {
                return self.project_options(key, cx);
            }
        }
        if self.editing.as_ref().is_some_and(|(k, _)| k == "目标包") {
            return self.choose_package(cx);
        }
        let mut pane = div();
        if self.ws.doc().is_some_and(|doc| doc.selection().len() > 1)
            && self
                .editing
                .as_ref()
                .is_some_and(|(key, _)| editable(key, ""))
        {
            pane = pane.child(div().px_3().child("所选对象将统一使用输入值"));
        }
        if let Some((key, _)) = &self.editing {
            pane = pane.child(
                div()
                    .p_3()
                    .child(
                        if let Some(&(_, _, _, [width, height])) = official::CREATE_COMPONENTS
                            .iter()
                            .find(|(_, label, _, _)| *label == key.as_str())
                        {
                            let folder = self
                                .project_tools
                                .package
                                .as_deref()
                                .or_else(|| {
                                    self.ws
                                        .doc()
                                        .and_then(|doc| {
                                            self.ws.entries[doc.entry].path.rsplit_once('/')
                                        })
                                        .map(|(dir, _)| dir)
                                })
                                .or_else(|| self.target_package())
                                .unwrap_or("");
                            format!("{key} · {folder}/ · {width}×{height}，请输入名称")
                        } else if matches!(
                            key.as_str(),
                            "重命名资源"
                                | "导出标记"
                                | "移动资源"
                                | "图片缩放"
                                | "复制资源"
                                | "跨包移动"
                                | "移动所在目录"
                                | "移入回收站"
                        ) {
                            let path = self
                                .project_tools
                                .selected
                                .and_then(|i| self.ws.entries.get(i))
                                .map_or("", |e| e.path.as_str());
                            let help = match key.as_str() {
                                "导出标记" => "输入“导出”或“取消”，保存时直接写入包清单",
                                "图片缩放" => "普通 / 平铺 / 九宫格中心区 x,y,宽,高",
                                "移动资源" => "输入包内目录，如 /images/",
                                "复制资源" => "输入副本文件名（保留扩展名）",
                                "跨包移动" => "输入目标包和目录，如 UI/images/",
                                "移动所在目录" => "当前资源所在目录的新路径，如 /icons/",
                                "移入回收站" => {
                                    "输入 删除 空格 文件名，原文件保留在 .rea-trash"
                                }
                                _ => "请输入含扩展名的文件名",
                            };
                            format!("{path} · {help}")
                        } else if matches!(key.as_str(), "batchWidth" | "batchHeight") {
                            format!(
                                "统一{}（px）· 保留各自的{}",
                                if key == "batchWidth" {
                                    "宽度"
                                } else {
                                    "高度"
                                },
                                if key == "batchWidth" {
                                    "高度"
                                } else {
                                    "宽度"
                                }
                            )
                        } else if key == "sides" {
                            "正多边形边数 · 3 到 1024".into()
                        } else if key.starts_with("顶点坐标:") {
                            "输入局部坐标 x,y · 支持小数".into()
                        } else if key == "distances" {
                            "每个顶点一个倍率（0–1），用英文逗号分隔 · 留空恢复默认".into()
                        } else if key == "startAngle" {
                            "起始角（度）· 从右侧沿顺时针旋转".into()
                        } else if key == "points" {
                            "局部坐标 x1,y1,x2,y2,… · 至少三个顶点，自动闭合".into()
                        } else if key.starts_with("播放动效:") {
                            "动效名,次数,延迟秒,退出停止 · 例 slide,1,0,true".into()
                        } else if key.starts_with("联动子组件:") {
                            "子组件对象 ID,控制器名,页面 ID".into()
                        } else if key.starts_with("解除子联动:") {
                            "输入要解除联动的子组件对象 ID".into()
                        } else if key.starts_with("解除动效:") {
                            "输入“解除”移除本页播放动作".into()
                        } else if key.starts_with("联动页面:") {
                            "目标控制器名,页面 ID（例如 mode,1）".into()
                        } else if key.starts_with("解除联动:") {
                            "输入“解除”移除本页联动".into()
                        } else if key == "列表 · 删除项" {
                            "删除当前项及全部子节点，输入“删除”确认".to_string()
                        } else if key.starts_with("删除") {
                            format!("{key} · 将清理关联 Gear，输入“删除”确认")
                        } else {
                            format!("编辑   {key}")
                        },
                    )
                    .child(self.value.clone())
                    .when(
                        matches!(key.as_str(), "color" | "fillColor" | "lineColor"),
                        |d| {
                            d.child(
                                button("调色板")
                                    .debug_selector(|| "palette-open".into())
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.open_palette(
                                            stage::palette::Target::Field(this.value.clone()),
                                            w,
                                            cx,
                                        )
                                    })),
                            )
                        },
                    )
                    .child(self.color_choices(key, cx))
                    .when(key == "图片缩放", |d| d.child(self.grid_view(cx)))
                    .child({
                        let choices: &[&'static str] = match key.as_str() {
                            "列表 · 自动尺寸" => &["true", "false"],
                            "列表 · 选择模式" => {
                                &["single", "multiple", "multipleSingleClick", "none"]
                            }
                            "gearFontSize" | "fontSize" => &["12", "14", "16", "18", "24", "32"],
                            "leading" | "letterSpacing" => &["0", "1", "2", "3", "4", "8"],
                            "flip" => &["none", "hz", "vt", "both"],
                            "fillMethod" => &[
                                "none",
                                "horizontal",
                                "vertical",
                                "radial90",
                                "radial180",
                                "radial360",
                            ],
                            "fillClockwise" => &["true", "false"],
                            "fillOrigin"
                                if self
                                    .ws
                                    .doc()
                                    .and_then(|doc| doc.elements.get(doc.node))
                                    .and_then(|el| el.attrs.get("fillMethod"))
                                    .is_some_and(|v| v.starts_with("radial")) =>
                            {
                                &["0", "1", "2", "3"]
                            }
                            "fillOrigin" => &["0", "1"],
                            "fillAmount" => &["0", "0.25", "0.5", "0.75", "1"],
                            "列表 · 布局" => &["col", "row", "flow_hz", "flow_vt"],
                            "align" => &["left", "center", "right"],
                            "vAlign" => &["top", "middle", "bottom"],
                            "bold" | "italic" | "underline" => &["true", "false"],
                            "图片缩放" => &["普通", "平铺"],
                            _ => &[],
                        };
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .children(choices.iter().copied().map(|v| {
                                button(v).on_click(cx.listener(move |this, _, _, cx| {
                                    this.value.update(cx, |f, cx| f.set(v.into(), cx))
                                }))
                            }))
                    })
                    .when(key == "gearLook" || key == "gearAnimation", |row| {
                        row.child(self.gear_choices(key, cx))
                    })
                    .child(self.list_picker(key, cx))
                    .child(
                        div()
                            .mt_2()
                            .flex()
                            .gap_2()
                            .flex_wrap()
                            .when(editable(key, ""), |d| {
                                d.child(
                                    button("暂存")
                                        .debug_selector(|| "stage-attribute".to_owned())
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.stage_attribute(cx)),
                                        ),
                                )
                            })
                            .child(
                                primary("保存")
                                    .debug_selector(|| "apply-library-input".to_string())
                                    .on_click(cx.listener(|this, _, _, cx| this.apply(cx))),
                            )
                            .child(
                                button("取消")
                                    .debug_selector(|| "cancel-library-input".to_string())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.editing = None;
                                        this.project_tools.create_at = None;
                                        this.status.clear();
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }
        pane
    }
    fn gear_panel(&self, cx: &mut Context<Self>) -> Div {
        let doc = self.ws.doc().unwrap();
        let mut pane = div();
        if doc.selection().len() == 1 && !doc.controllers.is_empty() {
            let mut gears = div().id("gears").p_2();
            for (idx, (kind, label)) in [
                ("gearDisplay", "可见性"),
                ("gearXY", "位置"),
                ("gearSize", "尺寸"),
                ("gearColor", "颜色"),
                ("gearText", "文本"),
                ("gearLook", "外观 · 透明度,角度,变灰,触摸"),
                ("gearAnimation", "动画 · 帧号,p 播放 / s 暂停"),
                ("gearIcon", "图标 · ui:// 资源地址"),
                ("gearDisplay2", "第二可见性"),
                ("gearFontSize", "字号"),
            ]
            .into_iter()
            .enumerate()
            {
                let mut row = div()
                    .id(("gear", idx))
                    .relative()
                    .child(official::surface("inspector", false))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .child(
                        div()
                            .w_full()
                            .text_color(rgb(workbench::MUTED))
                            .child(label),
                    );
                if let Some((controller, value)) = doc.gear_value(kind) {
                    let visible = value == "true";
                    let display = matches!(kind, "gearDisplay" | "gearDisplay2");
                    row = row.child(div().flex_1().truncate().child(format!(
                        "{controller} · {}",
                        if display {
                            if visible {
                                "可见"
                            } else {
                                "隐藏"
                            }
                        } else {
                            value.as_str()
                        }
                    )));
                    if self.ws.writable() {
                        row = row
                            .child(
                                button(if display {
                                    if visible {
                                        "隐藏"
                                    } else {
                                        "显示"
                                    }
                                } else {
                                    "编辑"
                                })
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        if !this.leave(cx) {
                                            return;
                                        }
                                        if display {
                                            this.status = this
                                                .ws
                                                .save_gear(
                                                    kind,
                                                    if visible { "false" } else { "true" },
                                                )
                                                .map(|_| "已应用本页可见性".to_string())
                                                .unwrap_or_else(|e| e);
                                        } else {
                                            this.editing = Some((kind.into(), value.clone()));
                                            this.value.update(cx, |field, cx| {
                                                field.set(value.clone(), cx)
                                            });
                                            window.focus(&this.value.focus_handle(cx));
                                        }
                                    },
                                )),
                            )
                            .child(button("解绑").on_click(cx.listener(move |this, _, _, cx| {
                                if this.leave(cx) {
                                    this.status = this
                                        .ws
                                        .bind_gear(kind, None)
                                        .map(|_| "已解除绑定，可撤销".to_string())
                                        .unwrap_or_else(|e| e);
                                }
                            })));
                    }
                } else if self.ws.writable() && doc.can_bind(kind) {
                    for (i, ctl) in doc.controllers.iter().enumerate() {
                        let name = ctl.name.clone();
                        row = row.child(
                            div()
                                .id(("bind", i))
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(rgb(0x26384d))
                                .cursor_pointer()
                                .hover(|s| s.bg(rgb(0x365573)))
                                .child(format!("绑定 {name}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if this.leave(cx) {
                                        this.status = this
                                            .ws
                                            .bind_gear(kind, Some(&name))
                                            .map(|_| "已绑定，可按页编辑".to_string())
                                            .unwrap_or_else(|e| e);
                                    }
                                })),
                        );
                    }
                } else {
                    continue;
                }
                gears = gears.child(row);
            }
            pane = pane.child(gears);
        }
        pane
    }
    fn attr_row(
        &self,
        key: &str,
        label: &str,
        value: &str,
        allowed: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let k = key.to_owned();
        let v = self.staged_value(key).unwrap_or(value).to_owned();
        let skin_label = self.skin.as_ref().and_then(|skin| {
            let doc = self.ws.doc()?;
            skin.property_label(&doc.elements.get(doc.node)?.kind, key)
        });
        let direct = allowed
            && self.can_inline(key)
            && matches!(
                key,
                "text"
                    | "title"
                    | "prompt"
                    | "tooltips"
                    | "font"
                    | "fontSize"
                    | "letterSpacing"
                    | "leading"
                    | "lineSize"
                    | "alpha"
                    | "rotation"
                    | "xy"
                    | "size"
                    | "scale"
                    | "pivot"
                    | "skew"
            );
        let input = self.cell_view(key, cx);
        let active = input.is_some();
        let debug = k.clone();
        div()
            .id(gpui::SharedString::from(format!("attr-{k}")))
            .debug_selector(move || format!("attr-{debug}"))
            .flex()
            .items_center()
            .gap_2()
            .px_1()
            .py_1()
            .border_b_1()
            .border_color(rgb(workbench::LINE))
            .child(
                div()
                    .w(px(104.))
                    .flex_none()
                    .text_size(px(12.))
                    .text_color(rgb(if allowed {
                        workbench::ACCENT
                    } else {
                        workbench::MUTED
                    }))
                    .child(skin_label.unwrap_or_else(|| div().child(label.to_string()))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .rounded_sm()
                    .px_2()
                    .py_1()
                    .when(allowed, |d| {
                        d.bg(rgb(workbench::BASE))
                            .relative()
                            .child(official::surface("input", false))
                    })
                    .child(input.unwrap_or_else(|| div().child(v.clone()))),
            )
            .when(allowed && !active, |s| {
                s.cursor_pointer()
                    .hover(|s| s.bg(rgb(workbench::LINE)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if direct {
                            this.begin_cell(&k, &k, &v, window, cx);
                        } else if this.leave(cx) {
                            this.editing = Some((k.clone(), v.clone()));
                            this.value.update(cx, |field, cx| field.set(v.clone(), cx));
                            window.focus(&this.value.focus_handle(cx));
                        }
                    }))
            })
    }
    fn type_controls(&self, cx: &mut Context<Self>) -> Option<Div> {
        let doc = self.ws.doc()?;
        let node = doc.elements.get(doc.node)?;
        let kind = node.kind.as_str();
        let title = match kind {
            "text" | "richtext" | "inputtext" => "文字样式",
            "image" => "图片资源",
            "component" => "组件实例",
            "loader" => "装载器",
            "loader3D" => "3D 内容装载器",
            "list" | "tree" => "列表与条目",
            _ => return None,
        };
        let mut pane = div()
            .flex()
            .flex_col()
            .gap_1()
            .px_2()
            .py_1()
            .text_xs()
            .child(workbench::section(title));
        let editable = self.ws.writable() && !node.id.is_empty() && !crate::workspace::locked(node);
        if let Some(fields) = self
            .skin
            .as_ref()
            .and_then(|s| s.object_fields(self, kind, &node.attrs, editable, cx))
        {
            pane = pane.child(fields);
        }
        if kind == "loader3D" {
            let raw = node
                .attrs
                .get("url")
                .or_else(|| node.attrs.get("icon"))
                .map_or("", String::as_str);
            let writable = editable && doc.selection().len() == 1;
            if raw.is_empty() {
                pane = pane.child("未绑定 Spine / DragonBones");
            } else {
                match self.ws.skeleton_source(raw) {
                    Err(err) => pane = pane.child(div().text_color(rgb(0xffbb75)).child(err)),
                    Ok((label, path, format)) => {
                        pane = pane.child(div().text_color(rgb(0xbcdcff)).child(label));
                        let stamp = path.metadata().ok().map(|m| (m.len(), m.modified().ok()));
                        let mut cache = self.skeleton_info.borrow_mut();
                        if cache
                            .as_ref()
                            .is_none_or(|c| c.path != path || c.stamp != stamp || c.kind != format)
                        {
                            let result = fgui_import::skeleton::inspect(&path, format)
                                .map_err(|e| e.to_string());
                            *cache = Some(SkeletonCache {
                                path,
                                stamp,
                                kind: format.to_owned(),
                                result,
                            });
                        }
                        match &cache.as_ref().unwrap().result {
                            Err(err) => {
                                pane =
                                    pane.child(div().text_color(rgb(0xffbb75)).child(err.clone()))
                            }
                            Ok(meta) => {
                                let name = if format == "spine" {
                                    "Spine"
                                } else {
                                    "DragonBones"
                                };
                                let [width, height] = meta.size;
                                pane = pane.child(format!(
                                    "{name} {} · {width:.0} × {height:.0}",
                                    meta.version
                                ));
                                if meta.binary {
                                    pane = pane.child("二进制骨架仅读取文件头，动画名可手动输入");
                                } else {
                                    pane = pane.child(format!(
                                        "{} 根骨骼 · {} 个动画",
                                        meta.bones,
                                        meta.animations.len()
                                    ));
                                    let mut list = div()
                                        .id("skeleton-animations")
                                        .max_h(px(108.))
                                        .overflow_y_scroll()
                                        .flex()
                                        .flex_col();
                                    for (i, name) in meta.animations.iter().enumerate() {
                                        let selected = node
                                            .attrs
                                            .get("animationName")
                                            .or_else(|| node.attrs.get("animation"))
                                            == Some(name);
                                        let value = name.clone();
                                        list=list.child(div().id(("animation-name",i)).flex_none().h(px(22.)).px_1().truncate().child(name.clone()).when(selected,|v|v.bg(rgb(0x37556d))).when(writable,|v|v.cursor_pointer().hover(|d|d.bg(rgb(0x454545))).on_click(cx.listener(move|this,_,_,cx|{
                                            if this.leave(cx){this.status=this.ws.loader_option("animationName",&value).map(|_|format!("已选择动画 {value}")).unwrap_or_else(|e|e);cx.notify();}
                                        }))));
                                    }
                                    pane = pane.child(list);
                                }
                            }
                        }
                    }
                }
            }
            for (key, label, default) in [
                ("animationName", "动画", ""),
                ("skinName", "皮肤", ""),
                ("frame", "帧", "0"),
                ("color", "颜色", "#FFFFFF"),
            ] {
                let value = node
                    .attrs
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| default.to_string());
                pane = pane.child(
                    div()
                        .id(gpui::SharedString::from(format!("loader3d-{key}")))
                        .flex()
                        .items_center()
                        .gap_1()
                        .h(px(24.))
                        .child(div().w(px(70.)).child(label))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .bg(rgb(0x454545))
                                .px_1()
                                .child(if value.is_empty() {
                                    "默认".to_owned()
                                } else {
                                    value.clone()
                                }),
                        )
                        .when(writable, |v| {
                            v.cursor_pointer()
                                .hover(|d| d.bg(rgb(0x454545)))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.edit_attribute(
                                        &format!("3D装载器:{key}"),
                                        &value,
                                        window,
                                        cx,
                                    )
                                }))
                        }),
                );
            }
            let mut toggles = div().flex().flex_wrap().gap_1();
            for (key, label, default) in [
                ("playing", "播放", true),
                ("loop", "循环", true),
                ("autoSize", "自动大小", false),
            ] {
                let on = node.attrs.get(key).map_or(default, |v| v == "true");
                toggles = toggles.child(button(label).when(on, |d| d.bg(rgb(0x37556d))).when(
                    writable,
                    |v| {
                        v.on_click(cx.listener(move |this, _, _, cx| {
                            if this.leave(cx) {
                                this.status = this
                                    .ws
                                    .loader_option(key, if on { "false" } else { "true" })
                                    .err()
                                    .unwrap_or_default();
                                cx.notify();
                            }
                        }))
                    },
                ));
            }
            pane = pane.child(toggles);
        }
        if matches!(kind, "loader" | "loader3D") && editable && doc.selection().len() == 1 {
            let mut row = div().flex().flex_wrap().gap_1();
            for (key, options) in [
                (
                    "fill",
                    &[
                        ("原尺寸", "none"),
                        ("等比适应", "scale"),
                        ("拉伸", "scaleFree"),
                        ("匹配宽", "scaleMatchWidth"),
                        ("匹配高", "scaleMatchHeight"),
                        ("铺满", "scaleNoBorder"),
                    ][..],
                ),
                (
                    "align",
                    &[("左", "left"), ("中", "center"), ("右", "right")][..],
                ),
                (
                    "vAlign",
                    &[("顶", "top"), ("居中", "middle"), ("底", "bottom")][..],
                ),
                (
                    "shrinkOnly",
                    &[("仅缩小", "true"), ("允许放大", "false")][..],
                ),
                ("url", &[("解除图片", " ")][..]),
            ] {
                for &(label, value) in options {
                    let label = if kind == "loader3D" && key == "url" {
                        "解除绑定"
                    } else {
                        label
                    };
                    let value = value.trim();
                    let selected = node.attrs.get(key).map_or(
                        matches!(
                            (key, value),
                            ("align", "left")
                                | ("vAlign", "top")
                                | ("fill", "none")
                                | ("shrinkOnly", "false")
                        ),
                        |v| v == value,
                    );
                    row = row.child(
                        button(label)
                            .when(selected, |d| d.bg(rgb(0x37556d)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.leave(cx) {
                                    this.status = this
                                        .ws
                                        .loader_option(key, value)
                                        .map(|_| "已更新装载器".to_owned())
                                        .unwrap_or_else(|e| e);
                                    cx.notify();
                                }
                            })),
                    );
                }
            }
            let is_3d = kind == "loader3D";
            let mut choices = div()
                .id("loader-pictures")
                .max_h(px(140.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_1();
            for (idx, e) in self.ws.entries.iter().enumerate().filter(|(_, entry)| {
                let r = &self.ws.project.packages[entry.package].info.resources[entry.resource];
                if is_3d {
                    matches!(r.kind.as_str(), "spine" | "dragonbones")
                } else {
                    r.kind == "image"
                }
            }) {
                let pkg = &self.ws.project.packages[e.package];
                let url = format!("ui://{}{}", pkg.info.id, e.id);
                let selected = node.attrs.get("url") == Some(&url);
                choices = choices.child(
                    div()
                        .id(("loader-source", idx))
                        .flex_none()
                        .p_1()
                        .cursor_pointer()
                        .bg(rgb(if selected { 0x37556d } else { 0x414141 }))
                        .hover(|s| s.bg(rgb(0x466a88)))
                        .child(e.path.clone())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.leave(cx) {
                                this.status = this
                                    .ws
                                    .loader_option("url", &url)
                                    .map(|_| {
                                        if is_3d {
                                            "已绑定骨骼资源".to_owned()
                                        } else {
                                            "已绑定图片".to_owned()
                                        }
                                    })
                                    .unwrap_or_else(|e| e);
                                cx.notify();
                            }
                        })),
                );
            }
            pane = pane
                .child(row)
                .child(if is_3d {
                    "骨骼资源"
                } else {
                    "图片资源"
                })
                .child(choices);
        }
        if matches!(kind, "list" | "tree" | "component") && editable {
            let current = node.attrs.get("pageController");
            let can_bind = self.ws.supports_paging(node);
            if current.is_some() || can_bind && !doc.controllers.is_empty() {
                let mut choices = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .child("分页控制");
                if can_bind {
                    for ctrl in &doc.controllers {
                        let name = ctrl.name.clone();
                        let selected = current == Some(&name);
                        let label = gpui::SharedString::from(name.clone());
                        choices = choices.child(
                            div()
                                .id(gpui::SharedString::from(format!("page-controller-{name}")))
                                .px_2()
                                .py_1()
                                .bg(rgb(if selected { 0x226452 } else { 0x414141 }))
                                .cursor_pointer()
                                .hover(|s| s.bg(rgb(0x37556d)))
                                .child(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if this.leave(cx) {
                                        this.status = this
                                            .ws
                                            .save("pageController", &name)
                                            .err()
                                            .unwrap_or_default();
                                        cx.notify();
                                    }
                                })),
                        );
                    }
                }
                if current.is_some() {
                    choices = choices.child(button("解除分页").on_click(cx.listener(
                        |this, _, _, cx| {
                            if this.leave(cx) {
                                this.status =
                                    this.ws.save("pageController", "").err().unwrap_or_default();
                                cx.notify();
                            }
                        },
                    )));
                }
                pane = pane.child(choices);
            }
        }
        if matches!(kind, "list" | "tree") {
            if editable {
                pane = pane.child(self.list_panel(cx));
            } else {
                pane = pane.child(format!("{} 项 · 只读", doc.list_items().len()));
            }
            return Some(pane);
        }
        if matches!(kind, "image" | "component") {
            if kind == "image"
                && editable
                && self
                    .skin
                    .as_ref()
                    .is_none_or(|skin| !skin.has_object_fields(kind))
            {
                let mut controls = div().flex().flex_wrap().gap_1();
                for (key, label, default) in [
                    ("flip", "翻转", "none"),
                    ("fillMethod", "填充", "none"),
                    ("fillOrigin", "原点", "0"),
                    ("fillClockwise", "顺时针", "true"),
                    ("fillAmount", "比例", "1"),
                ] {
                    let method = node.attrs.get("fillMethod").map_or("none", String::as_str);
                    if (key == "fillClockwise" && !method.starts_with("radial"))
                        || (matches!(key, "fillOrigin" | "fillAmount") && method == "none")
                    {
                        continue;
                    }
                    let raw = node
                        .attrs
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| default.into());
                    controls = controls.child(button(label).on_click(
                        cx.listener(move |this, _, w, cx| this.edit_attribute(key, &raw, w, cx)),
                    ));
                }
                pane = pane.child(controls);
            }
            let target = self
                .instance_source()
                .map(|idx| (idx, &self.ws.entries[idx]));
            if let Some((idx, entry)) = target {
                pane = pane.child(div().text_xs().child(entry.path.clone()));
                let url = self.ws.resource_url(entry);
                pane = pane.child(div().text_xs().child(url));
                if entry.component && idx != doc.entry {
                    if editable && doc.selection().len() == 1 {
                        match self.ws.instance_pages() {
                            Ok(controllers) => {
                                let raw = node.attrs.get("controller").map_or("", String::as_str);
                                let fields: Vec<_> = raw.split(',').collect();
                                for (ci, (name, pages)) in controllers.into_iter().enumerate() {
                                    let current =
                                        fields.chunks_exact(2).find(|p| p[0] == name).map(|p| p[1]);
                                    let mut row = div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_1()
                                        .child(format!("{name} · 初始页"));
                                    for (pi, (value, label)) in
                                        std::iter::once((None, "跟随源组件".to_string()))
                                            .chain(pages.into_iter().map(|(id, label)| {
                                                let label = if label.is_empty() {
                                                    id.clone()
                                                } else {
                                                    label
                                                };
                                                (Some(id), label)
                                            }))
                                            .enumerate()
                                    {
                                        let key = name.clone();
                                        let selected = current == value.as_deref();
                                        row = row.child(
                                            div()
                                                .id((
                                                    gpui::SharedString::from(format!(
                                                        "instance-page-{ci}"
                                                    )),
                                                    pi,
                                                ))
                                                .px_2()
                                                .py_1()
                                                .cursor_pointer()
                                                .bg(rgb(if selected { 0x226452 } else { 0x414141 }))
                                                .hover(|s| s.bg(rgb(0x37556d)))
                                                .child(label)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if this.leave(cx) {
                                                        this.status = this
                                                            .ws
                                                            .set_instance_page(
                                                                &key,
                                                                value.as_deref(),
                                                            )
                                                            .err()
                                                            .unwrap_or_default();
                                                        cx.notify();
                                                    }
                                                })),
                                        );
                                    }
                                    pane = pane.child(row);
                                }
                            }
                            Err(reason) => pane = pane.child(reason),
                        }
                    }
                    pane = pane.child(button("打开源组件").on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.open_tab(idx, cx);
                            cx.notify();
                        },
                    )));
                } else if kind == "image" {
                    pane = pane.child(button("在资源库中定位").on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.reveal_resource(idx, cx);
                        },
                    )));
                }
            } else {
                pane = pane.child("未找到源资源");
            }
            return Some(pane);
        }
        if editable {
            let mut row = div().flex().flex_wrap().gap_1();
            for (key, label, default) in [
                ("fontSize", "字号", "12"),
                ("color", "颜色", "#000000"),
                ("align", "对齐", "left"),
                ("vAlign", "垂直", "top"),
                ("bold", "粗体", "false"),
                ("italic", "斜体", "false"),
                ("underline", "下划线", "false"),
            ] {
                let value = node
                    .attrs
                    .get(key)
                    .map(String::as_str)
                    .unwrap_or(default)
                    .to_owned();
                if matches!(key, "fontSize" | "color")
                    && self
                        .skin
                        .as_ref()
                        .is_some_and(|skin| skin.has_object_fields(kind))
                {
                    continue;
                }
                let toggled = matches!(value.as_str(), "true" | "1");
                let caption = if matches!(key, "bold" | "italic" | "underline") {
                    label.to_owned()
                } else {
                    format!("{label} {value}")
                };
                let mut ctrl = div()
                    .id(gpui::SharedString::from(format!("style-{key}")))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .bg(rgb(if toggled { 0x226452 } else { 0x414141 }))
                    .hover(|d| d.bg(rgb(0x37556d)));
                if let Some(v) = self
                    .skin
                    .as_ref()
                    .and_then(|skin| skin.property_label(kind, key))
                {
                    ctrl = ctrl.child(v).child(value.clone());
                } else {
                    ctrl = ctrl.child(caption);
                }
                if matches!(key, "align" | "vAlign") {
                    let options = if key == "align" {
                        [("left", "左"), ("center", "中"), ("right", "右")]
                    } else {
                        [("top", "上"), ("middle", "中"), ("bottom", "下")]
                    };
                    let mut group = div().flex().gap_px();
                    for (next, title) in options {
                        group = group.child(
                            div()
                                .id(next)
                                .debug_selector(move || format!("style-{next}"))
                                .cursor_pointer()
                                .px_2()
                                .py_1()
                                .bg(rgb(if value == next { 0x37668c } else { 0x414141 }))
                                .hover(|s| s.bg(rgb(0x477496)))
                                .child(title)
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    s.set_inline_choice(key, default, next, w, cx)
                                })),
                        );
                    }
                    row = row.child(group);
                } else {
                    row = row.child(
                        ctrl.debug_selector(move || format!("style-{key}"))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                if matches!(key, "bold" | "italic" | "underline") {
                                    s.set_inline_choice(
                                        key,
                                        default,
                                        if toggled { "false" } else { "true" },
                                        w,
                                        cx,
                                    );
                                } else {
                                    s.edit_attribute(key, &value, w, cx);
                                }
                            })),
                    );
                }
            }
            pane = pane.child(row);
            if matches!(kind, "text" | "inputtext" | "richtext") {
                pane = pane.child(self.text_effects(cx));
            }
        } else {
            pane = pane.child("只读");
        }
        Some(pane)
    }
    fn property_groups(&self, cx: &mut Context<Self>) -> Div {
        let doc = self.ws.doc().unwrap();
        let mut pane = div().px_3().pb_3().when(self.staged_count() > 0, |d| {
            d.child(
                div()
                    .py_1()
                    .text_xs()
                    .text_color(rgb(workbench::ACCENT))
                    .child(self.staged_summary()),
            )
        });
        let Some(node) = doc.elements.get(doc.node) else {
            return docks::hint("从画布工具栏添加文本或矩形，或从资源库拖入对象");
        };
        if doc.group_selected() && self.ws.writable() {
            pane = pane
                .child(workbench::section("组布局"))
                .child(self.group_panel(cx));
        }
        let basic_shape = node.kind == "graph"
            && matches!(
                node.attrs.get("type").map(String::as_str),
                Some("rect" | "ellipse" | "eclipse" | "polygon" | "regular" | "regular_polygon")
            );
        if let Some(skin) = &self.skin {
            pane = pane.px(px(1.)).child(self.basic_values(skin, cx));
            if basic_shape {
                pane = pane.child(skin.graph_values(
                    self,
                    &node.attrs,
                    doc.vertex_index(),
                    doc.vertices_locked() && node.attrs.get("type").is_some_and(|t| t == "polygon"),
                    self.docks.menu == Some("graph-type"),
                    self.ws.writable()
                        && doc.selection().len() == 1
                        && !node.id.is_empty()
                        && !crate::workspace::locked(node),
                    cx,
                ));
            }
        }
        if let Some(panel) = self.type_controls(cx) {
            pane = pane.child(panel);
        }
        let mut any = self.skin.is_some()
            || matches!(
                node.kind.as_str(),
                "text" | "inputtext" | "richtext" | "component" | "image" | "list" | "tree"
            );
        for (title, fields) in [
            (
                "位置与尺寸",
                &[
                    ("xy", "位置 X / Y"),
                    ("size", "宽 / 高"),
                    ("pivot", "轴心"),
                    ("scale", "缩放"),
                    ("rotation", "旋转"),
                ][..],
            ),
            (
                "外观",
                &[
                    ("alpha", "不透明度"),
                    ("visible", "可见"),
                    ("color", "颜色"),
                    ("fillColor", "填充色"),
                    ("lineColor", "描边色"),
                ][..],
            ),
            (
                "内容",
                &[
                    ("text", "文本"),
                    ("title", "标题"),
                    ("prompt", "提示文本"),
                    ("tooltips", "悬停提示"),
                    ("icon", "图标"),
                    ("url", "资源地址"),
                    ("fontSize", "字号"),
                    ("align", "水平对齐"),
                    ("vAlign", "垂直对齐"),
                    ("leading", "行距"),
                    ("letterSpacing", "字距"),
                    ("bold", "粗体"),
                    ("italic", "斜体"),
                    ("underline", "下划线"),
                    ("frame", "帧序号"),
                    ("font", "字体"),
                    ("type", "类型"),
                    ("lineSize", "线条粗细"),
                    ("points", "顶点坐标"),
                    ("layout", "布局"),
                    ("lineGap", "行距"),
                    ("columnGap", "列距"),
                    ("pageController", "分页控制"),
                    ("fillMethod", "填充方法"),
                    ("playing", "自动播放"),
                ][..],
            ),
        ] {
            let mut first = true;
            for &(key, label) in fields {
                if self.skin.is_some()
                    && (matches!(
                        key,
                        "xy" | "size" | "scale" | "pivot" | "alpha" | "rotation"
                    ) || basic_shape
                        && matches!(
                            key,
                            "type" | "points" | "lineSize" | "fillColor" | "lineColor"
                        ))
                {
                    continue;
                }
                let text_kind = matches!(node.kind.as_str(), "text" | "richtext" | "inputtext");
                if self
                    .skin
                    .as_ref()
                    .is_some_and(|skin| skin.has_object_fields(&node.kind))
                    && match node.kind.as_str() {
                        "text" | "richtext" | "inputtext" => matches!(
                            key,
                            "font" | "leading" | "letterSpacing" | "fontSize" | "color"
                        ),
                        "list" | "tree" => matches!(key, "layout" | "columnGap" | "lineGap"),
                        "image" => matches!(
                            key,
                            "color" | "flip" | "fillMethod" | "fillAmount" | "fillOrigin"
                        ),
                        "component" => key == "pageController",
                        _ => false,
                    }
                {
                    continue;
                }
                if text_kind
                    && self.ws.writable()
                    && !node.id.is_empty()
                    && !crate::workspace::locked(node)
                    && matches!(
                        key,
                        "fontSize" | "color" | "align" | "vAlign" | "bold" | "italic" | "underline"
                    )
                {
                    continue;
                }
                let default = if text_kind {
                    match key {
                        "fontSize" => Some("12"),
                        "font" => Some(""),
                        "color" => Some("#000000"),
                        "align" => Some("left"),
                        "vAlign" => Some("top"),
                        "leading" => Some("3"),
                        "letterSpacing" => Some("0"),
                        "bold" | "italic" | "underline" => Some("false"),
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some(value) = node.attrs.get(key).map(String::as_str).or(default) {
                    if first {
                        pane = pane.child(workbench::section(title));
                        first = false;
                        any = true;
                    }
                    pane = pane.child(self.attr_row(
                        key,
                        label,
                        value,
                        self.ws.writable()
                            && !node.id.is_empty()
                            && !crate::workspace::locked(node)
                            && editable(key, value),
                        cx,
                    ));
                }
            }
        }
        if let Some(skin) = &self.skin {
            if doc.selection().len() == 1 && node.depth == 1 && !node.id.is_empty() {
                pane = pane.child(self.inspector_links(skin, cx));
            }
        }
        if !any {
            pane = pane.child(docks::hint("此对象没有常用属性，可在原始页查看完整字段"));
        }
        pane
    }
    fn raw_properties(&self, cx: &mut Context<Self>) -> Div {
        let doc = self.ws.doc().unwrap();
        let mut pane = div().px_3();
        for (offset, node) in doc
            .elements
            .iter()
            .skip(doc.node)
            .enumerate()
            .take_while(|(offset, e)| *offset == 0 || e.depth > 1)
        {
            let mut group = div().id(("xml-node", offset)).child(
                div()
                    .py_2()
                    .text_color(rgb(workbench::MUTED))
                    .child(node.kind.clone()),
            );
            for (key, value) in &node.attrs {
                group = group.child(self.attr_row(
                    key,
                    key,
                    value,
                    offset == 0
                        && self.ws.writable()
                        && !node.id.is_empty()
                        && editable(key, value),
                    cx,
                ));
            }
            pane = pane.child(group);
        }
        pane
    }
}
impl Editor {
    fn layer_drag_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !cx.has_active_drag() {
            self.layer_drop = None;
            self.layer_scroll = None;
            self.layer_scroll_tick = None;
            return;
        }
        let Some(scroll) = self.layer_scroll else {
            self.layer_scroll_tick = None;
            return;
        };
        const MARGIN: f32 = 28.;
        const SPEED: f32 = 640.;
        let speed = |distance: f32| {
            let ratio = (distance / MARGIN).clamp(0., 1.);
            ratio * ratio * SPEED
        };
        // ScrollHandle 的 y 偏移向下滚动时为负。
        let velocity = if scroll.pointer_y < scroll.top + MARGIN {
            speed(scroll.top + MARGIN - scroll.pointer_y)
        } else if scroll.pointer_y > scroll.bottom - MARGIN {
            -speed(scroll.pointer_y - (scroll.bottom - MARGIN))
        } else {
            0.
        };
        if velocity == 0. {
            self.layer_scroll_tick = None;
            return;
        }
        let now = std::time::Instant::now();
        let seconds = self.layer_scroll_tick.map_or(1. / 60., |last| {
            now.duration_since(last).as_secs_f32().clamp(0., 0.05)
        });
        self.layer_scroll_tick = Some(now);
        if seconds > 0. {
            let handle = self.preview.stage.scroll.0.borrow().base_handle.clone();
            let offset = handle.offset();
            let max = handle.max_offset();
            let next_y =
                (f32::from(offset.y) + velocity * seconds).clamp(-f32::from(max.height), 0.);
            if (next_y - f32::from(offset.y)).abs() > 0.01 {
                handle.set_offset(gpui::point(offset.x, px(next_y)));
            }
        }
        window.request_animation_frame();
    }
}
impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(prompt) = self.prompt {
            return self.confirm_view(prompt, cx);
        }
        if self.pickers.presets.is_some() {
            return self.nine_presets_view(cx);
        }
        if self.grid_manager.is_some() {
            return self.grid_manager_view(cx);
        }
        if self.batch_grids.is_some() {
            return self.batch_grids_view(cx);
        }
        if self.batch_skin.is_some() {
            return self.batch_skin_view(cx);
        }
        if self.grid_open() {
            return self.grid_editor(cx);
        }
        if self.listening.is_some() {
            if self.audition.playing() {
                window.request_animation_frame();
            } else {
                self.stop_audition();
            }
        }
        if self.font_info.is_some() {
            return self.font_info_view(cx);
        }
        if self.font_panel.is_some() {
            return self.font_view(cx);
        }
        if self.movie.is_some() {
            return self.movie_view(window, cx);
        }
        self.movie_rail.clear(window, cx);
        if self.runtime.is_some() {
            return self.runtime_view(window, cx);
        }
        if self.motion.is_some() {
            return self.motion_view(window, cx);
        }
        if self.motion_form.is_some() {
            return div()
                .size_full()
                .bg(rgb(0x141c27))
                .p_4()
                .child(self.motion_fields(cx));
        }
        if let Some(old) = self.motion_image.take() {
            cx.drop_image(old, Some(window));
        }
        self.preview.stage.auto_scroll_frame();
        if self.preview.stage.auto_scroll_active() {
            window.request_animation_frame();
        }
        self.layer_drag_tick(window, cx);
        let width = f32::from(window.viewport_size().width);
        self.library_width = self.skin.as_ref().map_or(248., |s| s.dock_widths(width).0);
        // Library absorbs vertical growth. Keep the two lower docks usable on small windows.
        let height = f32::from(window.viewport_size().height);
        let lower_dock = if height > 0. {
            ((height - 115.) / 3.).ceil().clamp(110., 229.)
        } else {
            229.
        };
        let compact = width > 0. && width < 1150.;
        let bar =
            if let Some(skin) = &self.skin {
                self.editor_header(skin, cx)
            } else {
                workbench::toolbar()
                    .child(workbench::brand("设计"))
                    .when(self.unsaved() || self.changed_input(cx), |d| {
                        d.child(
                            button("全部保存")
                                .on_click(cx.listener(|this, _, _, cx| this.save_all(cx))),
                        )
                    })
                    .child(button("打开工程").on_click(
                        cx.listener(|this, _, w, cx| this.project_action("打开工程", w, cx)),
                    ))
                    .child(button("新建包").on_click(
                        cx.listener(|this, _, w, cx| this.project_action("新建包", w, cx)),
                    ))
                    .child(button("新建组件").on_click(
                        cx.listener(|this, _, w, cx| this.project_action("新建组件", w, cx)),
                    ))
                    .child(workbench::rule())
                    .child(
                        div().min_w_0().flex_1().truncate().child(
                            self.ws
                                .project
                                .root
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned(),
                        ),
                    )
                    .child(
                        div()
                            .max_w(px(108.))
                            .truncate()
                            .text_color(rgb(workbench::MUTED))
                            .child(
                                self.ws
                                    .project
                                    .branch
                                    .clone()
                                    .unwrap_or_else(|| "主干".into()),
                            ),
                    )
                    .child(workbench::rule())
                    .child(
                        button(if self.zen {
                            "显示面板"
                        } else {
                            "专注画布"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_panels(cx);
                        })),
                    )
                    .when(self.ws.doc().is_some(), |bar| {
                        bar.child(
                            primary("运行预览")
                                .on_click(cx.listener(|this, _, _, cx| this.open_runtime(cx))),
                        )
                    })
                    .child(
                        button("撤销")
                            .on_click(cx.listener(|this, _, _, cx| this.history(false, cx))),
                    )
                    .child(
                        button("重做")
                            .on_click(cx.listener(|this, _, _, cx| this.history(true, cx))),
                    )
                    .child(button("关闭当前").on_click(cx.listener(|this, _, _, cx| {
                        this.close_tab(cx);
                    })))
            };
        let tabs = div()
            .id("tabs")
            .flex()
            .flex_none()
            .overflow_x_scroll()
            .when(self.skin.is_none(), |d| d.bg(rgb(workbench::PANEL)))
            .gap_px()
            .children(self.ws.tabs.iter().enumerate().map(|(i, doc)| {
                pointer::hint(
                    div().id(("tab", i)),
                    self.ws.entries[doc.entry].path.clone(),
                )
                .debug_selector(|| format!("pointer-tab-{}", self.ws.entries[doc.entry].id))
                .on_mouse_down(
                    gpui::MouseButton::Right,
                    cx.listener(move |this, e, w, cx| {
                        this.show_context(pointer::Target::Tab(i), e, w, cx)
                    }),
                )
                .when(self.dirty_tab(i, cx), |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(3.))
                            .left(px(3.))
                            .size(px(6.))
                            .rounded_full()
                            .bg(rgb(0xffb85c)),
                    )
                })
                .flex_none()
                .flex()
                .items_center()
                .h(px(36.))
                .max_w(px(220.))
                .truncate()
                .px_3()
                .cursor_pointer()
                .text_size(px(13.))
                .border_b_2()
                .border_color(rgb(workbench::PANEL))
                .text_color(rgb(workbench::MUTED))
                .when(i == self.ws.active, |s| {
                    s.bg(rgb(workbench::RAISED))
                        .text_color(rgb(workbench::INK))
                        .border_color(rgb(workbench::ACCENT))
                })
                .hover(|s| s.bg(rgb(workbench::LINE)))
                .relative()
                .when_some(self.skin.as_ref(), |d, skin| {
                    let active = i == self.ws.active;
                    let name = self.ws.entries[doc.entry].name.trim_end_matches(".xml");
                    let view = skin.part("file", active);
                    let right = if active { 21. } else { 6. };
                    let d = d
                        .px_0()
                        .border_b_0()
                        .text_xs()
                        .h(px(view.size[1] as f32))
                        .child(view.file_background())
                        .child(
                            div().flex_none().w(px(28.)).flex().items_center().child(
                                skin.icon("component")
                                    .size(px(16.))
                                    .relative()
                                    .left(px(7.))
                                    .top(px(1.)),
                            ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .max_w(px(220. - 28. - right))
                                .overflow_hidden()
                                .child(skin.latin_label(
                                    name,
                                    if active { 0xffffff } else { 0x959595 },
                                    6.,
                                )),
                        );
                    if active {
                        d.child(
                            div()
                                .id(("close-file", i))
                                .flex_none()
                                .w(px(right))
                                .h(px(20.))
                                .relative()
                                .top(px(1.))
                                .child(skin.part("close", false).region([0, 0, 20, 20]))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    if this.ws.active == i {
                                        this.close_tab(cx);
                                    }
                                })),
                        )
                    } else {
                        d.pr(px(right))
                    }
                })
                .when(self.skin.is_none(), |d| {
                    d.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(self.ws.entries[doc.entry].name.clone()),
                    )
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    let entry = this.ws.tabs[i].entry;
                    this.open_tab(entry, cx);
                }))
            }));
        let canvas = self.canvas_pane(window, cx);
        let mut nodes = div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .bg(rgb(self
                .skin
                .as_ref()
                .map_or(workbench::PANEL, |s| s.background)));
        if let Some(doc) = self.ws.doc() {
            if let Some(group) = doc.opened_group().map(str::to_owned) {
                let label = doc
                    .elements
                    .iter()
                    .find(|e| e.depth == 1 && e.kind == "group" && e.id == group)
                    .map(|e| {
                        if e.name.is_empty() {
                            e.id.clone()
                        } else {
                            e.name.clone()
                        }
                    })
                    .unwrap_or(group);
                nodes = nodes.child(
                    div()
                        .id("group-context")
                        .debug_selector(|| "group-context".to_string())
                        .flex_none()
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_xs()
                        .bg(rgb(0x2a3947))
                        .text_color(rgb(0xd8e6f5))
                        .child(format!("组内编辑：{label}"))
                        .child(
                            div()
                                .id("leave-group")
                                .debug_selector(|| "leave-group".to_string())
                                .cursor_pointer()
                                .hover(|d| d.text_color(rgb(0xffffff)))
                                .child("返回上级")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.close_group(cx);
                                    window.focus(&this.canvas_focus);
                                })),
                        ),
                );
            }
            let query = if self.skin.is_some() {
                self.layer_search.read(cx).content.trim()
            } else {
                ""
            };
            let layers = doc.layer_rows(query);
            if layers.is_empty() {
                nodes = nodes.child(div().p_3().child(if query.is_empty() {
                    "无显示元素"
                } else {
                    "没有匹配的图层"
                }));
            } else {
                let reorder_enabled = query.trim().is_empty();
                let selected_rows: Vec<usize> = doc
                    .selection()
                    .into_iter()
                    .filter_map(|index| doc.row(index))
                    .collect();
                let multi_drag = selected_rows.len() > 1
                    && reorder_enabled
                    && selected_rows.iter().all(|&row| self.ws.layer_movable(row));
                nodes = nodes
                    .when(self.skin.is_some(), |d| {
                        d.relative()
                            .pl(px(1.))
                            .pr(px(12.))
                            .child(official::vertical_rail("layers-rail",
                                self.preview.stage.scroll.0.borrow().base_handle.clone(),
                            ))
                    })
                    .child(
                        div()
                            .id("layer-list")
                            .debug_selector(|| "layer-list".to_string())
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .on_drag_move::<LayerDrag>(cx.listener(
                                |this,
                                 event: &gpui::DragMoveEvent<LayerDrag>,
                                 _,
                                 cx| {
                                    let p = event.event.position;
                                    let b = event.bounds;
                                    let inside = p.x >= b.origin.x
                                        && p.x <= b.right()
                                        && p.y >= b.origin.y
                                        && p.y <= b.bottom();
                                    let margin = px(28.);
                                    let scrolling = inside
                                        && (p.y < b.origin.y + margin
                                            || p.y > b.bottom() - margin);
                                    let next = scrolling.then_some(LayerAutoScroll {
                                        pointer_y: f32::from(p.y),
                                        top: f32::from(b.origin.y),
                                        bottom: f32::from(b.bottom()),
                                    });
                                    if this.layer_scroll != next {
                                        this.layer_scroll = next;
                                        if next.is_none() {
                                            this.layer_scroll_tick = None;
                                        }
                                        cx.notify();
                                    }
                                    if !inside && this.layer_drop.is_some() {
                                        this.layer_drop = None;
                                        cx.notify();
                                    }
                                },
                            ))
                            .child(
                        uniform_list(
                            ("nodes", doc.entry),
                            layers.len(),
                            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                                range
                                    .map(|index| {
                                        let (display, i) = layers[index];
                                        let doc = &this.ws.tabs[this.ws.active];
                                        let e = &doc.elements[i];
                                        let kind = e.kind.clone();
                                        let label = if e.name.is_empty() {
                                            e.id.clone()
                                        } else {
                                            e.name.clone()
                                        };
                                        let draggable =
                                            reorder_enabled && this.ws.layer_movable(i);
                                        let drag_rows = if multi_drag && selected_rows.contains(&i) {
                                            selected_rows.clone()
                                        } else {
                                            vec![i]
                                        };
                                        let drag_label = if drag_rows.len() > 1 {
                                            format!("移动 {} 个图层", drag_rows.len())
                                        } else {
                                            label.clone()
                                        };
                                        let mut row = div()
                                            .id(("node", i))
                                            .debug_selector(||format!("layer-{i}"))
                                            .when(cfg!(test),|view|view.child(div().absolute().inset_0().debug_selector(||format!("context-layer-{}",e.id))))
                                            .on_hover(cx.listener(move |this,over:&bool,_,cx|this.layer_hover(i,*over,cx)))
                                            .on_mouse_down(gpui::MouseButton::Right,cx.listener(move |this,e,w,cx| this.show_context(pointer::Target::Object(i),e,w,cx)))
                                            .w_full()
                                            .flex()
                                            .items_center()
                                            .h(px(28.))
                                            .gap_2()
                                            .pr_2()
                                            .pl(px(12. + e.depth.saturating_sub(1) as f32 * 12.))
                                            .cursor_pointer()
                                            .text_size(px(13.))
                                            .when(doc.selected(i), |d| {
                                                d.bg(rgb(workbench::SELECTED))
                                            })
                                            .relative()
                                            .when_some(this.skin.as_ref(), |d, s| {
                                                let v = s.part("layer", doc.selected(i));
                                                d.h(px(v.size[1] as f32))
                                                    .text_xs()
                                                    .pl(px(17.))
                                                    .gap_1()
                                                    .pr_0()
                                                    .text_color(rgb(if doc.selected(i) {
                                                        0xffffff
                                                    } else {
                                                        0xbdbdbd
                                                    }))
                                                    .child(v.fill())
                                                    .child(
                                                        s.icon(&e.kind)
                                                            .size(px(16.))
                                                            .relative()
                                                            .left(px(-1.))
                                                            .top(px(-1.)),
                                                    )
                                            })
                                            .hover(|s| s.bg(rgb(workbench::LINE)))
                                            .when(this.preview.stage.hover_row()==Some(i) && !doc.selected(i),|d|{
                                                d.child(div().absolute().inset_0().bg(gpui::rgba(0x76caff35)).debug_selector(||format!("hover-layer-{}",e.id)))
                                            })
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .truncate()
                                                    .flex()
                                                    .items_center()
                                                    .child({
                                                        let text = if e.name.is_empty() {
                                                            &e.id
                                                        } else {
                                                            &e.name
                                                        };
                                                        if let Some(skin) = &this.skin {
                                                            skin.latin_label(
                                                                text,
                                                                if doc.selected(i) {
                                                                    0xffffff
                                                                } else {
                                                                    0xbdbdbd
                                                                },
                                                                4.,
                                                            )
                                                        } else {
                                                            div().truncate().child(text.clone())
                                                        }
                                                    }),
                                            )
                                            .when(this.skin.is_none(), |d| {
                                                d.child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(workbench::MUTED))
                                                        .child(e.kind.clone()),
                                                )
                                            })
                                            .when_some(this.layer_drop.filter(|drop| drop.row == i), |d, drop| {
                                                d.child(
                                                    div()
                                                        .id(("layer-drop-line", i))
                                                        .debug_selector(|| format!("layer-drop-{i}"))
                                                        .absolute()
                                                        .left_0()
                                                        .right_0()
                                                        .h(px(2.))
                                                        .bg(rgb(0x7fe0ff))
                                                        .when(drop.after, |d| d.bottom_0())
                                                        .when(!drop.after, |d| d.top_0()),
                                                )
                                            })
                                            .when_some(this.skin.as_ref(), |mut d, skin| {
                                                for (key, value) in
                                                    [("visible", "false"), ("locked", "true")]
                                                {
                                                    let marked = e
                                                        .attrs
                                                        .get(key)
                                                        .is_some_and(|v| v == value);
                                                    d = d.child(
                                                        div()
                                                            .flex_none()
                                                            .w(px(if key == "visible" {
                                                                20.
                                                            } else {
                                                                24.
                                                            }))
                                                            .h_full()
                                                            .border_l_1()
                                                            .border_color(rgb(0x555555))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .text_color(rgb(0xbdbdbd))
                                                            .child(skin.layer_status(key, marked))
                                                            .id((key,i)).when(this.ws.writable()&&!e.id.is_empty()&&(key=="locked"||!crate::workspace::locked(e)),|d|d.cursor_pointer().on_click(cx.listener(move |this,_,_,cx|{cx.stop_propagation();this.layer_flag(i,key,cx);}))),
                                                    );
                                                }
                                                d
                                            })
                                            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                                                if this.leave(cx) {
                                                    if event.click_count() >= 2 {
                                                        if kind == "component" {
                                                            this.enter_component(i, window, cx);
                                                            return;
                                                        }
                                                        if kind == "group" {
                                                            this.enter_group(i, window, cx);
                                                            return;
                                                        }
                                                    }
                                                    if window.modifiers().shift {
                                                        this.ws.toggle_selection(display);
                                                    } else {
                                                        this.ws.select_only(i);
                                                    }
                                                    window.focus(&this.canvas_focus);
                                                }
                                            }));
                                        row = row
                                            .on_drag_move::<LayerDrag>(cx.listener(
                                                move |this,
                                                      event: &gpui::DragMoveEvent<LayerDrag>,
                                                      _,
                                                      cx| {
                                                    let p = event.event.position;
                                                    let b = event.bounds;
                                                    if p.x < b.origin.x
                                                        || p.x > b.right()
                                                        || p.y < b.origin.y
                                                        || p.y > b.bottom()
                                                    {
                                                        return;
                                                    }
                                                    let next = LayerDrop {
                                                        row: i,
                                                        after: p.y > b.center().y,
                                                    };
                                                    if this.layer_drop != Some(next) {
                                                        this.layer_drop = Some(next);
                                                        cx.notify();
                                                    }
                                                },
                                            ))
                                            .drag_over::<LayerDrag>(|style, _, _, _| {
                                                style.bg(rgb(0x2f5274))
                                            })
                                            .on_drop(cx.listener(move |this, drag: &LayerDrag, window, cx| {
                                                if drag.rows.contains(&i) {
                                                    this.layer_drop = None;
                                                    this.layer_scroll = None;
                                                    this.layer_scroll_tick = None;
                                                    cx.notify();
                                                    return;
                                                }
                                                let after = this
                                                    .layer_drop
                                                    .is_some_and(|drop| drop.row == i && drop.after);
                                                if this.leave(cx) {
                                                    let result = this.ws.reorder_layers(
                                                        &drag.rows, i, after,
                                                    );
                                                    this.status = result
                                                        .map(|_| {
                                                            if drag.rows.len() == 1 {
                                                                "已调整图层顺序".to_string()
                                                            } else {
                                                                format!(
                                                                    "已调整 {} 个图层",
                                                                    drag.rows.len()
                                                                )
                                                            }
                                                        })
                                                        .unwrap_or_else(|e| e);
                                                    window.focus(&this.canvas_focus);
                                                }
                                                this.layer_drop = None;
                                                this.layer_scroll = None;
                                                this.layer_scroll_tick = None;
                                                cx.notify();
                                            }));
                                        if draggable {
                                            row = row.on_drag(
                                                LayerDrag {
                                                    rows: drag_rows,
                                                    label: drag_label,
                                                },
                                                |drag, _, _, cx| cx.new(|_| drag.clone()),
                                            );
                                        }
                                        row
                                    })
                                    .collect()
                            }),
                        )
                        .track_scroll(self.preview.stage.scroll.clone())
                        .flex_1(),
                            ),
                    );
            }
        } else {
            nodes = nodes.child(heading("从资源库打开组件".into()));
        }
        let path = self
            .ws
            .doc()
            .map(|doc| self.ws.entries[doc.entry].path.clone())
            .unwrap_or_default();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(self
                .skin
                .as_ref()
                .map_or(workbench::BASE, |s| s.background)))
            .text_color(rgb(workbench::INK))
            .text_size(px(13.))
            .relative()
            .child(bar)
            .when_some(
                self.external
                    .as_ref()
                    .filter(|(e, _)| self.ws.doc().is_some_and(|d| d.entry == *e)),
                |d, (_, detail)| {
                    d.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_2()
                            .p_1()
                            .bg(rgb(0x463625))
                            .child("文件已在外部修改")
                            .child(button("查看差异").on_click(cx.listener(|this, _, _, cx| {
                                if let Some((_, info)) = this.ws.external_change() {
                                    this.merge_key = None;
                                    this.merge_choices.clear();
                                    this.status = info;
                                    this.prompt = Some(drafts::Prompt::Reload);
                                } else {
                                    this.external = None;
                                }
                                cx.notify();
                            })))
                            .child(
                                div()
                                    .text_xs()
                                    .truncate()
                                    .child(detail.lines().next().unwrap_or_default().to_owned()),
                            ),
                    )
                },
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_px()
                    .when(self.skin.is_some(), |d| d.px(px(4.)).gap(px(6.)))
                    .when(!self.zen, |d| {
                        d.child(
                            div()
                                .flex_none()
                                .w(px(if compact && self.skin.is_none() {
                                    202.
                                } else {
                                    self.library_width
                                }))
                                .flex()
                                .flex_col()
                                .gap_px()
                                .when(self.skin.is_some(), |d| d.gap(px(6.)))
                                .child(self.library(cx))
                                .child(
                                    self.component_browser(nodes, window, cx)
                                        .when(self.skin.is_some(), |d| {
                                            d.flex_none().flex_basis(px(lower_dock))
                                        }),
                                )
                                .when(self.skin.is_some(), |d| {
                                    d.child(
                                        self.thumbnail(window, cx)
                                            .flex_none()
                                            .flex_basis(px(lower_dock)),
                                    )
                                }),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .when(self.skin.is_some(), |d| {
                                d.border_r_1().border_color(rgb(0x292828))
                            })
                            .child(if self.skin.is_some() {
                                div()
                                    .relative()
                                    .flex_none()
                                    .child(
                                        div()
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .right_0()
                                            .h(px(1.))
                                            .bg(rgb(0x292828)),
                                    )
                                    .child(tabs)
                                    .child(
                                        div()
                                            .absolute()
                                            .bottom_0()
                                            .left_0()
                                            .right_0()
                                            .h(px(1.))
                                            .bg(rgb(0x292828)),
                                    )
                                    .into_any_element()
                            } else {
                                tabs.into_any_element()
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_1()
                                    .min_h_0()
                                    .when_some(self.skin.as_ref(), |d, s| {
                                        d.child(self.editor_rail(s, cx))
                                    })
                                    .child(canvas.min_w_0()),
                            ),
                    )
                    .when(!self.zen, |d| d.child(self.object_dock(width, compact, cx))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .h(px(28.))
                    .px_3()
                    .gap_3()
                    .bg(rgb(workbench::PANEL))
                    .text_xs()
                    .text_color(rgb(workbench::MUTED))
                    .relative()
                    .when_some(self.skin.as_ref(), |d, s| {
                        let bar = d
                            .h(px(s.part("status", false).size[1] as f32))
                            .bg(rgb(s.background));
                        if self.status.is_empty() {
                            bar
                        } else {
                            bar.child(s.part("status", false).fill())
                        }
                    })
                    .when(
                        self.ws.doc().is_some_and(|d| d.dirty) && self.editing.is_none(),
                        |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .gap_2()
                                    .items_center()
                                    .bg(rgb(workbench::PANEL))
                                    .child(primary("保存文档").on_click(
                                        cx.listener(|this, _, _, cx| this.save_tabs(false, cx)),
                                    ))
                                    .child(button("放弃并重载").on_click(cx.listener(
                                        |this, _, _, cx| {
                                            this.prompt = Some(drafts::Prompt::Reload);
                                            cx.notify();
                                        },
                                    ))),
                            )
                        },
                    )
                    .when(self.skin.is_none(), |d| {
                        d.child(div().min_w_0().flex_1().truncate().child(path))
                    })
                    .child(
                        div()
                            .max_w(gpui::relative(0.72))
                            .truncate()
                            .text_color(rgb(workbench::INK))
                            .child(self.status.clone()),
                    ),
            )
            .when(self.extracting.is_some(), |d| {
                d.child(gpui::deferred(self.extract_dialog(cx)).with_priority(6))
            })
            .when_some(self.popup.clone(), |d, p| {
                d.child(self.context_popup(p, window, cx))
            })
            .when(self.replacing, |d| {
                d.child(gpui::deferred(self.replace_picker(cx)).with_priority(6))
            })
    }
}
fn open_project_window(project: Project, cx: &mut App) -> Result<(), String> {
    let workspace = Workspace::editor(project);
    let bounds = Bounds::centered(None, size(px(1320.), px(800.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(920.), px(560.))),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("REA · 组件工作区");
            let editor = cx.new(|cx| Editor::new(workspace, window, cx));
            editor.update(cx, |_, cx| {
                cx.spawn(async move |weak, cx| loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_secs(2))
                        .await;
                    if weak
                        .update(cx, |this, cx| {
                            let event = this.ws.external_change();
                            if this.external != event {
                                this.external = event;
                                cx.notify();
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                })
                .detach();
            });
            let weak = editor.downgrade();
            window.on_window_should_close(cx, move |_, cx| {
                weak.update(cx, |editor, cx| editor.can_close_editor(cx))
                    .unwrap_or(true)
            });
            editor
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
pub fn show(project: Option<Project>) -> Result<(), String> {
    Application::new().run(move |cx: &mut App| {
        input::bind(cx);
        match project {
            Some(project) => open_project_window(project, cx),
            None => project::open_launcher(cx),
        }
        .expect("无法打开 GPUI 窗口");
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
    Ok(())
}

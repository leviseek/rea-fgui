use super::*;
use std::path::PathBuf;

/// The launcher owns no project or scratch files. The existing editor window
/// stays open when opening another project from its File menu.
struct Launcher {
    name: Entity<TextInput>,
    status: String,
    busy: bool,
}
impl Launcher {
    fn pick(&mut self, create: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let name = self.name.read(cx).content.trim().to_string();
        if create && name.is_empty() {
            self.status = "请输入工程名称".into();
            window.focus(&self.name.focus_handle(cx));
            cx.notify();
            return;
        }
        self.busy = true;
        self.status.clear();
        cx.notify();
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(
                if create {
                    "选择工程父目录"
                } else {
                    "打开工程目录"
                }
                .into(),
            ),
        });
        cx.spawn_in(window, async move |launcher, window| {
            let result = match paths.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => {
                    let folder = paths[0].clone();
                    let result = window
                        .background_executor()
                        .spawn(async move { project_at(folder, create.then_some(name.as_str())) })
                        .await;
                    match result {
                        Ok(project) => window
                            .update(|_, cx| open_project_window(project, cx))
                            .map_err(|e| e.to_string())
                            .and_then(|r| r)
                            .map(|_| true),
                        Err(e) => Err(e),
                    }
                }
                Ok(Ok(_)) => Ok(false),
                Ok(Err(e)) => Err(e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let _ = window.update(|window, cx| {
                if matches!(&result, Ok(true)) {
                    window.remove_window();
                    return;
                }
                let _ = launcher.update(cx, |this, cx| {
                    this.busy = false;
                    this.status = result.err().unwrap_or_default();
                    cx.notify();
                });
            });
        })
        .detach();
    }
}
impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .bg(rgb(workbench::BASE))
            .text_color(rgb(workbench::INK))
            .child(
                div()
                    .w(px(440.))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .bg(rgb(workbench::PANEL))
                    .rounded_md()
                    .child(heading("REA · FairyGUI 工作台".into()))
                    .child(
                        button("打开已有工程目录")
                            .on_click(cx.listener(|this, _, w, cx| this.pick(false, w, cx))),
                    )
                    .child(workbench::rule())
                    .child(div().text_sm().child("新建 Unity 工程"))
                    .child(self.name.clone())
                    .child(
                        primary("选择父目录并创建")
                            .on_click(cx.listener(|this, _, w, cx| this.pick(true, w, cx))),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if self.busy {
                                workbench::MUTED
                            } else {
                                0xf29d83
                            }))
                            .child(if self.busy {
                                "正在打开工程…".into()
                            } else {
                                self.status.clone()
                            }),
                    ),
            )
    }
}
pub(super) fn open_launcher(cx: &mut App) -> Result<(), String> {
    let bounds = Bounds::centered(None, size(px(620.), px(430.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(480.), px(360.))),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("REA · 打开工程");
            let name = cx.new(|cx| TextInput::new("工程名称", cx));
            cx.new(|_| Launcher {
                name,
                status: String::new(),
                busy: false,
            })
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
fn project_at(path: PathBuf, name: Option<&str>) -> Result<Project, String> {
    let root = if let Some(name) = name {
        let report = fgui_model::createproject::create_project(&path, name, "Unity")
            .map_err(|e| e.to_string())?;
        PathBuf::from(report.root)
    } else {
        path
    };
    Project::open(&root).map_err(|e| e.to_string())
}

#[derive(Default)]
pub(super) struct ProjectTools {
    pub(super) selected: Option<usize>,
    pub(super) package: Option<String>,
    pub(super) publishing: bool,
    pub(super) definitions_only: bool,
    pub(super) all_packages: bool,
}
impl Editor {
    pub(super) fn target_package(&self) -> Option<&str> {
        self.project_tools
            .package
            .as_deref()
            .or_else(|| self.ws.current_package())
            .or_else(|| {
                self.ws
                    .project
                    .packages
                    .first()
                    .map(|p| p.info.dir.as_str())
            })
    }
    pub(super) fn project_action(
        &mut self,
        action: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if action == "全部保存" {
            self.save_all(cx);
            return;
        }
        if matches!(
            action,
            "发布当前包" | "发布全部包" | "仅发布定义" | "当前包定义"
        ) && (self.unsaved() || self.changed_input(cx))
        {
            self.status = "请先全部保存或取消其他文档的草稿".into();
            cx.notify();
            return;
        }
        if action == "保存"
            && self.editing.is_none()
            && (self.staged_count() > 0 || self.ws.doc().is_some_and(|d| d.dirty))
        {
            self.save_tabs(false, cx);
            return;
        }
        if action == "保存" {
            if self
                .editing
                .as_ref()
                .is_some_and(|(key, _)| key != "目标包")
            {
                self.apply(cx)
            } else {
                self.status = self
                    .ws
                    .saved_status()
                    .map(|_| "文档已保存".to_string())
                    .unwrap_or_else(|e| e);
                cx.notify();
            }
            return;
        }
        if !self.leave(cx) {
            return;
        }
        match action {
            "重命名资源" | "移动资源" | "图片缩放" | "复制资源" | "跨包移动" | "移动所在目录"
            | "移入回收站" => {
                let Some(index) = self.project_tools.selected else {
                    self.status = "请先点击资源库中的资源".into();
                    return;
                };
                let entry = &self.ws.entries[index];
                let res = &self.ws.project.packages[entry.package].info.resources[entry.resource];
                if self.ws.project.branch.is_some() {
                    self.status = "该操作仅支持主干".into();
                    return;
                }
                if action == "图片缩放" && res.kind != "image" {
                    self.status = "请选择图片资源".into();
                    return;
                }
                let old = match action {
                    "移动资源" | "移动所在目录" => res.path.clone(),
                    "复制资源" => format!("副本_{}", res.name),
                    "跨包移动" | "移入回收站" => String::new(),
                    "重命名资源" => res.name.clone(),
                    _ => res
                        .scale9
                        .map(|[x, y, w, h]| format!("{x},{y},{w},{h}"))
                        .unwrap_or_else(|| res.scale.clone().unwrap_or_else(|| "normal".into())),
                };
                self.zen = false;
                if action == "图片缩放" {
                    self.load_grid(index, w, cx);
                }
                self.edit_attribute(action, &old, w, cx);
            }
            "新建目录" | "新建包" | "新建工程" | "新建组件" => {
                self.zen = false;
                self.editing = Some((action.into(), String::new()));
                self.value.update(cx, |f, cx| f.set(String::new(), cx));
                w.focus(&self.value.focus_handle(cx));
            }
            "目标包" | "回收站" | "发布设置" => {
                self.zen = false;
                self.editing = Some((action.into(), String::new()));
                self.value.update(cx, |f, cx| f.set(String::new(), cx));
            }
            "打开工程" | "导入素材" | "发布当前包" | "发布全部包" | "仅发布定义" | "当前包定义" => {
                self.pick_project_path(action, None, cx)
            }
            _ => return,
        }
        cx.notify();
    }
    pub(super) fn project_options(&self, key: &str, cx: &mut Context<Self>) -> Div {
        let mut pane = div().p_3().flex().flex_col().gap_2().child(key.to_owned());
        if key == "回收站" {
            let rows = self.ws.trash_entries();
            if rows.is_empty() {
                pane = pane.child("没有可恢复的记录");
            }
            for (token, name) in rows {
                pane = pane.child(
                    div()
                        .id(gpui::SharedString::from(token.clone()))
                        .p_2()
                        .bg(rgb(0x414141))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(0x3b4b67)))
                        .child(format!("恢复 {name} · {token}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            match this.ws.recover_resource(&token) {
                                Ok(i) => {
                                    this.editing = None;
                                    this.project_tools.selected = Some(i);
                                    this.docks.library = docks::LibraryPage::Resources;
                                    this.search.update(cx, |f, cx| f.set(String::new(), cx));
                                    this.preview.key = None;
                                    this.preview.renderer = Default::default();
                                    this.status = format!("已恢复 {}", this.ws.entries[i].path);
                                }
                                Err(e) => this.status = e,
                            }
                            cx.notify();
                        })),
                );
            }
        } else {
            pane = pane
                .child(format!(
                    "目标包：{}",
                    self.target_package().unwrap_or("未选择")
                ))
                .child(
                    button(if self.project_tools.all_packages {
                        "范围：全部包"
                    } else {
                        "范围：当前包"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.project_tools.all_packages = !this.project_tools.all_packages;
                        cx.notify();
                    })),
                )
                .child(
                    button(if self.project_tools.definitions_only {
                        "内容：仅定义"
                    } else {
                        "内容：定义、图集及附属文件"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.project_tools.definitions_only = !this.project_tools.definitions_only;
                        cx.notify();
                    })),
                )
                .child(
                    primary("选择目录并发布").on_click(cx.listener(|this, _, w, cx| {
                        let action = match (
                            this.project_tools.all_packages,
                            this.project_tools.definitions_only,
                        ) {
                            (true, true) => "仅发布定义",
                            (true, false) => "发布全部包",
                            (false, true) => "当前包定义",
                            _ => "发布当前包",
                        };
                        this.editing = None;
                        this.project_action(action, w, cx);
                    })),
                )
        }
        pane.child(button("返回").on_click(cx.listener(|this, _, _, cx| {
            this.editing = None;
            cx.notify();
        })))
    }
    pub(super) fn choose_package(&self, cx: &mut Context<Self>) -> Div {
        let mut pane = div()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child("选择创建、导入和发布的目标包");
        for pkg in &self.ws.project.packages {
            let name = pkg.info.dir.clone();
            let label = if self.target_package() == Some(name.as_str()) {
                format!("{name}  ·  当前")
            } else {
                name.clone()
            };
            pane = pane.child(
                div()
                    .id(gpui::SharedString::from(name.clone()))
                    .px_2()
                    .py_1()
                    .cursor_pointer()
                    .bg(rgb(0x414141))
                    .hover(|d| d.bg(rgb(0x3b4b67)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.project_tools.package = Some(name.clone());
                        this.editing = None;
                        this.status = format!("目标包：{name}");
                        cx.notify();
                    })),
            );
        }
        pane.child(button("跟随文档").on_click(cx.listener(|this, _, _, cx| {
            this.project_tools.package = None;
            this.editing = None;
            cx.notify();
        })))
    }
    pub(super) fn pick_project_path(
        &mut self,
        action: &'static str,
        new_name: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let import = action == "导入素材";
        let publish = matches!(
            action,
            "发布当前包" | "发布全部包" | "仅发布定义" | "当前包定义"
        );
        if publish && self.project_tools.publishing {
            self.status = "正在发布，请稍候".into();
            return;
        }
        let dir = self.target_package().unwrap_or_default().to_owned();
        if import || publish {
            if let Err(e) = self.ws.require_main() {
                self.status = e;
                return;
            }
            if dir.is_empty() {
                self.status = "请先新建包".into();
                return;
            }
        }
        let prompt = match action {
            "导入素材" => format!("导入到 {dir}/"),
            "发布当前包" | "当前包定义" => format!("{action} · 选择 {dir} 发布目录"),
            "发布全部包" | "仅发布定义" => {
                format!("{action} · 选择输出目录")
            }
            "新建工程" => "选择工程父目录".into(),
            _ => "打开工程目录".into(),
        };
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: import,
            directories: !import,
            multiple: import,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |editor, cx| {
            let mut paths = match paths.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => paths,
                Ok(Ok(_)) => return,
                error => {
                    let _ = editor.update(cx, |this, cx| {
                        this.status = format!("选择路径失败：{error:?}");
                        cx.notify();
                    });
                    return;
                }
            };
            if import {
                let _ = editor.update(cx, |this, cx| {
                    let total = paths.len();
                    let mut count = 0;
                    let mut errors = Vec::new();
                    for path in paths {
                        match this.ws.import_asset(&dir, path.clone()) {
                            Ok(()) => count += 1,
                            Err(e) => errors.push(format!("{}：{e}", path.display())),
                        }
                    }
                    if count > 0 {
                        this.docks.library = docks::LibraryPage::Resources;
                        this.search.update(cx, |f, cx| f.set(String::new(), cx));
                    }
                    this.status =
                        format!("已导入 {count}/{total} 到 {dir}/  {}", errors.join("；"));
                    cx.notify();
                });
                return;
            }
            let path = paths.remove(0);
            if publish {
                let Ok(Some((root, name))) = editor.update(cx, |this, cx| {
                    if this.project_tools.publishing || this.unsaved() || this.changed_input(cx) {
                        this.status = "发布中或存在未保存输入".into();
                        cx.notify();
                        return None;
                    }
                    let plan = this.ws.publish_plan(&dir);
                    cx.notify();
                    match plan {
                        Ok(p) => {
                            this.project_tools.publishing = true;
                            this.status = format!("正在发布 {dir}…");
                            Some(p)
                        }
                        Err(e) => {
                            this.status = e;
                            None
                        }
                    }
                }) else {
                    return;
                };
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        if action == "当前包定义" {
                            crate::workspace::publish_definition(&root, &name, &path)
                        } else if action == "发布当前包" {
                            crate::workspace::publish_package(&root, &name, &path)
                        } else {
                            crate::workspace::publish_all(&root, &path, action != "仅发布定义")
                        }
                    })
                    .await;
                let _ = editor.update(cx, |this, cx| {
                    this.project_tools.publishing = false;
                    this.status = match result {
                        Ok(path) => format!("{action}完成：{}", path.display()),
                        Err(e) => format!("发布失败：{e}"),
                    };
                    cx.notify();
                });
                return;
            }
            let result = cx
                .background_executor()
                .spawn(async move { project_at(path, new_name.as_deref()) })
                .await;
            let opened = match result {
                Ok(project) => cx
                    .update(|cx| open_project_window(project, cx))
                    .map_err(|e| e.to_string())
                    .and_then(|r| r),
                Err(e) => Err(e),
            };
            let _ = editor.update(cx, |this, cx| {
                match opened {
                    Ok(()) => {
                        if this
                            .editing
                            .as_ref()
                            .is_some_and(|(key, _)| key == "新建工程")
                        {
                            this.editing = None;
                        }
                        this.status = "工程已在新窗口打开".into()
                    }
                    Err(e) => this.status = e,
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn layer_flag(&mut self, row: usize, key: &str, cx: &mut Context<Self>) {
        if self.leave(cx) {
            self.status = self.ws.toggle_layer(row, key).err().unwrap_or_default();
            cx.notify();
        }
    }
}

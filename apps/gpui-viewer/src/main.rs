use std::path::PathBuf;

use fgui_model::{ElementInfo, Project};
#[cfg(feature = "desktop")]
use gpui::{
    div, prelude::*, px, rgb, size, uniform_list, App, Application, Bounds, Context, Window,
    WindowBounds, WindowOptions,
};

struct Entry {
    package: usize,
    id: String,
    label: String,
}

struct Browser {
    project: Project,
    entries: Vec<Entry>,
    selected: Option<usize>,
    elements: Vec<ElementInfo>,
    element: Option<usize>,
    error: Option<String>,
}

impl Browser {
    fn new(project: Project) -> Self {
        let mut entries = Vec::new();
        for (package, pkg) in project.packages.iter().enumerate() {
            for res in pkg.info.resources.iter().filter(|r| r.kind == "component") {
                entries.push(Entry {
                    package,
                    id: res.id.clone(),
                    label: format!(
                        "{}{}{}",
                        pkg.info.dir,
                        res.path,
                        res.name.trim_end_matches(".xml")
                    ),
                });
            }
        }
        entries.sort_by(|a, b| a.label.cmp(&b.label));
        Self {
            project,
            entries,
            selected: None,
            elements: vec![],
            element: None,
            error: None,
        }
    }

    fn select(&mut self, index: usize) {
        let entry = &self.entries[index];
        self.selected = Some(index);
        self.element = None;
        self.elements.clear();
        self.error = None;
        match self
            .project
            .load_component(&self.project.packages[entry.package], &entry.id)
        {
            Ok(comp) => {
                self.elements = comp.display_elements();
                if !self.elements.is_empty() {
                    self.element = Some(0);
                }
            }
            Err(err) => self.error = Some(err.to_string()),
        }
    }

    fn check(mut self) -> Result<(), String> {
        if self.entries.is_empty() {
            return Err("工程中没有组件".into());
        }
        let mut failed = 0;
        let mut count = 0;
        for i in 0..self.entries.len() {
            self.select(i);
            if let Some(err) = &self.error {
                eprintln!("{} ({}): {err}", self.entries[i].label, self.entries[i].id);
                failed += 1;
            }
            count += self.elements.len();
        }
        println!(
            "{} packages, {} components, {count} display elements, {failed} errors",
            self.project.packages.len(),
            self.entries.len()
        );
        if failed > 0 {
            return Err(format!("{failed} 个组件读取失败"));
        }
        Ok(())
    }
}

#[cfg(feature = "desktop")]
fn heading(label: String) -> impl IntoElement {
    div()
        .flex_none()
        .px_4()
        .py_3()
        .bg(rgb(0x212b3a))
        .text_color(rgb(0xbac9db))
        .child(label)
}

#[cfg(feature = "desktop")]
impl Render for Browser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let branch = self.project.branch.as_deref().unwrap_or("主干");
        let mut library = div()
            .flex()
            .flex_col()
            .w_1_3()
            .h_full()
            .bg(rgb(0x141c27))
            .child(heading(format!("组件   {}", self.entries.len())));
        if self.entries.is_empty() {
            library = library.child(div().p_4().child("工程中没有组件"));
        } else {
            library = library.child(
                uniform_list(
                    "components",
                    self.entries.len(),
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .map(|i| {
                                div()
                                    .id(("component", i))
                                    .px_4()
                                    .py_2()
                                    .truncate()
                                    .cursor_pointer()
                                    .when(this.selected == Some(i), |d| {
                                        d.bg(rgb(0x224766)).text_color(rgb(0xffffff))
                                    })
                                    .hover(|d| d.bg(rgb(0x304660)))
                                    .child(this.entries[i].label.clone())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.select(i);
                                        cx.notify();
                                    }))
                            })
                            .collect()
                    }),
                )
                .flex_1(),
            );
        }
        let mut nodes = div()
            .flex()
            .flex_col()
            .w_1_3()
            .h_full()
            .bg(rgb(0x17202d))
            .child(heading(format!("显示列表   {}", self.elements.len())));
        if let Some(error) = &self.error {
            nodes = nodes.child(div().p_4().text_color(rgb(0xffab9d)).child(error.clone()));
        } else if self.elements.is_empty() {
            nodes = nodes.child(div().p_4().child("无显示元素"));
        } else {
            nodes = nodes.child(
                uniform_list(
                    ("nodes", self.selected.unwrap_or_default()),
                    self.elements.len(),
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .map(|i| {
                                let e = &this.elements[i];
                                div()
                                    .id(("element", i))
                                    .px_4()
                                    .py_2()
                                    .truncate()
                                    .cursor_pointer()
                                    .when(this.element == Some(i), |d| {
                                        d.bg(rgb(0x224766)).text_color(rgb(0xffffff))
                                    })
                                    .hover(|d| d.bg(rgb(0x304660)))
                                    .child(format!("{}    {}    {}", e.kind, e.name, e.id))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.element = Some(i);
                                        cx.notify();
                                    }))
                            })
                            .collect()
                    }),
                )
                .flex_1(),
            );
        }
        let mut inspector = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(rgb(0x141c27))
            .child(heading("元素属性".into()));
        if let Some(i) = self.element {
            let attrs = &self.elements[i].attrs;
            inspector = inspector.child(
                div()
                    .id(("props", self.selected.unwrap_or_default()))
                    .flex_1()
                    .overflow_y_scroll()
                    .children(attrs.iter().map(|(key, value)| {
                        div()
                            .px_4()
                            .py_2()
                            .border_b_1()
                            .border_color(rgb(0x2b3747))
                            .child(div().text_color(rgb(0x8fc9fa)).child(key.clone()))
                            .child(div().child(value.clone()))
                    })),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0d141f))
            .text_color(rgb(0xd7e1ed))
            .text_sm()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .px_4()
                    .py_3()
                    .flex_none()
                    .child(div().text_color(rgb(0x65e3bc)).child("REA   /   只读"))
                    .child(branch.to_owned())
                    .child(
                        div()
                            .truncate()
                            .child(self.project.root.display().to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_px()
                    .child(library)
                    .child(nodes)
                    .child(inspector),
            )
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    let check = args.next_if(|arg| arg == "--check").is_some();
    let usage = "用法: rea-gpui-viewer [--check] <工程目录> [分支名]";
    let root = PathBuf::from(args.next().ok_or(usage)?);
    if !root.is_dir() {
        return Err(format!("工程目录不存在: {}", root.display()));
    }
    let branch = args
        .next()
        .map(|s| s.into_string().map_err(|_| usage))
        .transpose()?;
    if args.next().is_some() {
        return Err(usage.to_owned());
    }
    let project = Project::open_branch(&root, branch.as_deref()).map_err(|e| e.to_string())?;
    if branch.is_some() && project.branch.is_none() {
        return Err("指定的分支不存在".into());
    }
    let browser = Browser::new(project);
    if check {
        return browser.check();
    }
    #[cfg(feature = "desktop")]
    return show(browser);
    #[cfg(not(feature = "desktop"))]
    Err("无窗口构建仅支持 --check".into())
}

#[cfg(feature = "desktop")]
fn show(mut browser: Browser) -> Result<(), String> {
    if !browser.entries.is_empty() {
        browser.select(0);
    }
    Application::new().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1120.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("REA · 组件浏览器");
                cx.new(|_| browser)
            },
        )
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

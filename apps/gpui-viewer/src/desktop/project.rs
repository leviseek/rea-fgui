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

fn checked_branch(project: &Project, branch: Option<&str>) -> Result<Project, String> {
    if let Some(name) = branch {
        if !fgui_model::branchedit::list_branches(&project.root)
            .map_err(|e| e.to_string())?
            .iter()
            .any(|v| v == name)
        {
            return Err("该分支已不存在".into());
        }
        let dir = project.root.join(format!("assets_{name}"));
        if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err("分支目录异常".into());
        }
    }
    let mut next = Project::open_branch(&project.root, branch).map_err(|e| e.to_string())?;
    if next.branch.as_deref() != branch {
        return Err("分支读取失败".into());
    }
    next.journal_dir = project.journal_dir.clone();
    Ok(next)
}

// TranslationHelper.loadFromXML indexes direct <string> children by package+item-object.
#[derive(Clone, Default)]
pub(super) struct LocalePreview {
    pub(super) name: String,
    values: std::collections::BTreeMap<String, String>,
}
impl LocalePreview {
    fn from_xml(src: &str, name: String) -> Result<Self, String> {
        let xml = fgui_xml::parse(src.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        let mut out = Self {
            name,
            ..Default::default()
        };
        for node in xml.root.elems().filter(|n| n.name == "string") {
            let key = node
                .attr("name")
                .filter(|k| k.contains('-'))
                .ok_or("缺少有效的译文名称")?;
            let mut value = String::new();
            for child in &node.children {
                match child {
                    fgui_xml::Node::Text(raw) => {
                        value.push_str(&fgui_xml::unescape(raw).map_err(|e| e.to_string())?)
                    }
                    fgui_xml::Node::Comment(_) => {}
                    _ => return Err(format!("不支持内嵌节点：{key}")),
                }
            }
            if out.values.insert(key.to_owned(), value).is_some() {
                return Err(format!("译文键重复：{key}"));
            }
        }
        if out.values.is_empty() {
            return Err("未找到 FairyGUI 译文".into());
        }
        Ok(out)
    }
    fn local(ws: &Workspace, lang: &str) -> Result<Self, String> {
        let mut out = Self {
            name: lang.to_owned(),
            ..Default::default()
        };
        visit_text(ws, |key, local| {
            if let Some(value) = Translation::open(&ws.project.root, lang, local)?.original {
                out.values.insert(key.to_owned(), value);
            }
            Ok(())
        })?;
        if out.values.is_empty() {
            return Err("当前组件及子组件没有该语言的已保存译文".into());
        }
        Ok(out)
    }
    fn xml(&self) -> Result<String, String> {
        let mut xml = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n");
        for (key, value) in &self.values {
            if value.chars().any(|c| {
                (c < ' ' && !matches!(c, '\t' | '\r' | '\n'))
                    || matches!(c, '\u{fffe}' | '\u{ffff}')
            }) {
                return Err(format!("{key} 含 XML 不支持的字符"));
            }
            xml.push_str(&format!(
                "  <string name=\"{}\">{}</string>\n",
                fgui_xml::escape(key),
                fgui_xml::escape(value).replace('\r', "&#13;")
            ));
        }
        xml.push_str("</resources>\n");
        if xml.len() > 8 * 1024 * 1024 {
            return Err("语言文件超过 8 MiB".into());
        }
        if Self::from_xml(&xml, self.name.clone())?.values != self.values {
            return Err("译文回读不一致".into());
        }
        Ok(xml)
    }
    fn export(&self, folder: &std::path::Path) -> Result<PathBuf, String> {
        use std::io::Write;
        let xml = self.xml()?;
        let out = folder.join(format!("strings-{}.xml", self.name));
        let mut tmp = tempfile::NamedTempFile::new_in(folder).map_err(|e| e.to_string())?;
        tmp.write_all(xml.as_bytes())
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        tmp.persist_noclobber(&out)
            .map_err(|e| format!("无法创建语言文件（不覆盖同名文件）：{e}"))?;
        Ok(out)
    }
    fn translate(
        &self,
        root: &mut fgui_xml::Element,
        package: &str,
        resource: &str,
    ) -> Result<usize, String> {
        let mut count = 0;
        if let Some(list) = root.children_mut().find(|el| el.name == "displayList") {
            for el in list.children_mut() {
                let Some(id) = el.attr("id") else { continue };
                let key = format!("{package}{resource}-{id}");
                if matches!(el.name.as_str(), "text" | "richtext" | "inputtext") {
                    if let Some(value) = self.values.get(&key) {
                        el.set_attr("text", value);
                        count += 1;
                    }
                }
                let parent = el.name.clone();
                for (index, item) in el
                    .children_mut()
                    .filter(|e| caption_target(&parent, &e.name))
                    .enumerate()
                {
                    for (field, tail) in [("title", ""), ("selectedTitle", "-0")] {
                        if item.attr(field).is_some() {
                            let suffix = caption_suffix(&parent, index, tail);
                            if let Some(value) = self.values.get(&format!("{key}{suffix}")) {
                                item.set_attr(field, value);
                                count += 1;
                            }
                        }
                    }
                }
                for gear in el.children_mut().filter(|g| g.name == "gearText") {
                    let mut values = gear
                        .attr("values")
                        .unwrap_or("")
                        .split('|')
                        .map(str::to_owned)
                        .collect::<Vec<_>>();
                    let mut changed = false;
                    for (i, page) in gear.attr("pages").unwrap_or("").split(',').enumerate() {
                        if page.is_empty() {
                            continue;
                        }
                        if let Some(value) = self.values.get(&format!("{key}-texts_{i}")) {
                            if value.contains('|') {
                                return Err(format!("{key} 的 Gear 译文包含分隔符 |"));
                            }
                            if i >= values.len() {
                                values.resize(i + 1, String::new());
                            }
                            values[i] = value.clone();
                            changed = true;
                            count += 1;
                        }
                    }
                    if changed {
                        gear.set_attr("values", &values.join("|"));
                    }
                    if gear.attr("default").is_some() {
                        if let Some(value) = self.values.get(&format!("{key}-texts_def")) {
                            gear.set_attr("default", value);
                            count += 1;
                        }
                    }
                }
            }
        }
        Ok(count)
    }
    #[cfg(test)]
    fn apply(
        &self,
        root: &mut fgui_xml::Element,
        package: &str,
        resource: &str,
    ) -> Result<(), String> {
        if self.translate(root, package, resource)? == 0 {
            return Err("语言包没有匹配当前组件的文本".into());
        }
        Ok(())
    }
    pub(super) fn install(
        &self,
        ws: &Workspace,
        base: &mut fgui_model::Component,
        renderer: &mut fgui_render::Renderer,
    ) -> Result<(), String> {
        let doc = ws.doc().ok_or("请先打开组件")?;
        let entry = &ws.entries[doc.entry];
        let pkg = &ws.project.packages[entry.package];
        let mut count = self.translate(&mut base.doc.root, &pkg.info.id, &entry.id)?;
        visit_children(ws, base, entry.package, |mut child, pkg, id| {
            let n = self.translate(&mut child.doc.root, pkg, id)?;
            count += n;
            if n > 0 {
                renderer
                    .preview_components
                    .insert(child.path, child.doc.root);
            }
            Ok(())
        })?;
        if count == 0 {
            return Err("语言包没有匹配当前组件及子组件的文本".into());
        }
        Ok(())
    }
}
fn visit_children(
    ws: &Workspace,
    base: &fgui_model::Component,
    package: usize,
    mut visit: impl FnMut(fgui_model::Component, &str, &str) -> Result<(), String>,
) -> Result<(), String> {
    let mut seen = std::collections::HashSet::from([base.path.clone()]);
    let mut queue = Vec::new();
    let enqueue = |base: &fgui_model::Component, p: usize, q: &mut Vec<(usize, String)>| {
        if let Some(list) = base.doc.root.elems().find(|e| e.name == "displayList") {
            for el in list.elems().filter(|e| e.name == "component") {
                let Some(id) = el.attr("src") else { continue };
                let target = if let Some(pkg) = el.attr("pkg").filter(|s| !s.is_empty()) {
                    let Some(i) = ws.project.packages.iter().position(|v| v.info.id == pkg) else {
                        continue;
                    };
                    i
                } else {
                    p
                };
                q.push((target, id.to_owned()));
            }
        }
    };
    enqueue(base, package, &mut queue);
    while let Some((p, id)) = queue.pop() {
        let pkg = &ws.project.packages[p];
        let Some(res) = pkg.resource_by_id(&id) else {
            continue;
        };
        if !seen.insert(pkg.resource_file(res)) {
            continue;
        }
        if seen.len() > 4096 {
            return Err("引用组件超过 4096 个".into());
        }
        let child = ws
            .project
            .load_component(pkg, &res.id)
            .map_err(|e| e.to_string())?;
        enqueue(&child, p, &mut queue);
        visit(child, &pkg.info.id, &res.id)?;
    }
    Ok(())
}
fn visit_sources(
    ws: &Workspace,
    mut visit: impl FnMut(&str, &str, &str) -> Result<(), String>,
) -> Result<(), String> {
    let doc = ws.doc().ok_or("请先打开组件")?;
    let entry = &ws.entries[doc.entry];
    let base = doc.motion_snapshot(ws)?;
    let mut collect = |comp: &fgui_model::Component, pkg: &str, res: &str| -> Result<(), String> {
        if let Some(list) = comp.doc.root.elems().find(|e| e.name == "displayList") {
            for el in list.elems() {
                let Some(id) = el.attr("id").filter(|s| !s.is_empty()) else {
                    continue;
                };
                let key = format!("{pkg}{res}-{id}");
                let local = format!("{pkg}-{res}-{id}");
                if matches!(el.name.as_str(), "text" | "richtext" | "inputtext") {
                    visit(&key, &local, el.attr("text").unwrap_or_default())?;
                }
                for (index, child) in el
                    .elems()
                    .filter(|c| caption_target(&el.name, &c.name))
                    .enumerate()
                {
                    for (field, tail) in [("title", ""), ("selectedTitle", "-0")] {
                        if let Some(value) = child.attr(field) {
                            let suffix = caption_suffix(&el.name, index, tail);
                            visit(
                                &format!("{key}{suffix}"),
                                &format!("{local}{suffix}"),
                                value,
                            )?;
                        }
                    }
                }
                for gear in el.elems().filter(|g| g.name == "gearText") {
                    for (i, page) in gear.attr("pages").unwrap_or("").split(',').enumerate() {
                        if !page.is_empty() {
                            visit(
                                &format!("{key}-texts_{i}"),
                                &format!("{local}-texts_{i}"),
                                gear.attr("values")
                                    .unwrap_or_default()
                                    .split('|')
                                    .nth(i)
                                    .unwrap_or_default(),
                            )?;
                        }
                    }
                    if gear.attr("default").is_some() {
                        visit(
                            &format!("{key}-texts_def"),
                            &format!("{local}-texts_def"),
                            gear.attr("default").unwrap_or_default(),
                        )?;
                    }
                }
            }
        }
        Ok(())
    };
    collect(
        &base,
        &ws.project.packages[entry.package].info.id,
        &entry.id,
    )?;
    visit_children(ws, &base, entry.package, |child, pkg, id| {
        collect(&child, pkg, id)
    })
}
fn caption_target(parent: &str, child: &str) -> bool {
    match parent {
        "list" | "tree" => child == "item",
        "component" => matches!(child, "Button" | "Label" | "ComboBox"),
        _ => false,
    }
}
fn caption_suffix(parent: &str, index: usize, tail: &str) -> String {
    if parent == "component" {
        tail.into()
    } else {
        format!("-{index}{tail}")
    }
}
fn visit_text(
    ws: &Workspace,
    mut visit: impl FnMut(&str, &str) -> Result<(), String>,
) -> Result<(), String> {
    visit_sources(ws, |k, id, _| visit(k, id))
}
#[derive(Clone)]
struct TextRow {
    key: String,
    local: String,
    source: String,
    translated: Option<String>,
}
struct IncomingLocale {
    table: TranslationTable,
    rows: Vec<(TextRow, String)>,
    picked: std::collections::BTreeSet<usize>,
    ignored: usize,
}
impl IncomingLocale {
    fn prepare(ws: &Workspace, language: &str, locale: LocalePreview) -> Result<Self, String> {
        if ws.project.branch.is_some() {
            return Err("译文导入仅支持主干".into());
        }
        let table = TranslationTable::read(ws, language)?;
        let mut rows = Vec::new();
        let mut picked = std::collections::BTreeSet::new();
        let mut ignored = locale.values.len();
        for row in &table.rows {
            if let Some(value) = locale.values.get(&row.key) {
                if row.translated.as_ref() == Some(value) {
                    continue;
                }
                ignored -= 1;
                if row.translated.is_none() {
                    picked.insert(rows.len());
                }
                rows.push((row.clone(), value.clone()));
            }
        }
        if rows.is_empty() {
            return Err("没有需要导入的匹配译文".into());
        }
        Ok(Self {
            table,
            rows,
            picked,
            ignored,
        })
    }
}
struct TranslationTable {
    entry: usize,
    language: String,
    rows: Vec<TextRow>,
    missing: bool,
    page: usize,
}
impl TranslationTable {
    fn read(ws: &Workspace, lang: &str) -> Result<Self, String> {
        let doc = ws.doc().ok_or("请先打开组件")?;
        let mut rows = Vec::new();
        let mut ids = std::collections::HashSet::new();
        visit_sources(ws, |key, local, source| {
            if !ids.insert(local.to_owned()) {
                return Err(format!("译文标识冲突：{key}"));
            }
            let translated = Translation::open(&ws.project.root, lang, local)?.original;
            rows.push(TextRow {
                key: key.into(),
                local: local.into(),
                source: source.into(),
                translated,
            });
            Ok(())
        })?;
        if rows.is_empty() {
            return Err("当前组件没有可翻译字段".into());
        }
        Ok(Self {
            entry: doc.entry,
            language: lang.to_owned(),
            rows,
            missing: false,
            page: 0,
        })
    }
    fn checked(&self, ws: &Workspace, original: &TextRow) -> Result<Translation, String> {
        if ws.project.branch.is_some() || ws.doc().map(|doc| doc.entry) != Some(self.entry) {
            return Err("译文目标已变化".into());
        }
        let mut found = 0;
        visit_sources(ws, |key, id, src| {
            if key == original.key && id == original.local && src == original.source {
                found += 1;
            }
            Ok(())
        })?;
        if found != 1 {
            return Err("原文已变化，请刷新翻译表".into());
        }
        let data = Translation::open(&ws.project.root, &self.language, &original.local)?;
        if data.original != original.translated {
            return Err("译文已变化，请刷新翻译表".into());
        }
        Ok(data)
    }
}
#[test]
fn repeated_child_locale_is_scoped_to_runtime_and_roundtrips() {
    let tmp = tempfile::tempdir().unwrap();
    fgui_model::createproject::create_project(tmp.path(), "Studio", "Unity").unwrap();
    let root = tmp.path().join("Studio");
    let dir = root.join("assets/Texts");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("package.xml"),r#"<packageDescription id="textp001"><resources><component id="parent" name="Parent.xml" path="/"/><component id="child" name="Child.xml" path="/"/></resources></packageDescription>"#).unwrap();
    let child = r#"<component size="100,30"><displayList><text id="title" xy="0,0" size="95,25" text="Original"/></displayList></component>"#;
    std::fs::write(dir.join("Child.xml"), child).unwrap();
    std::fs::write(dir.join("Parent.xml"),r#"<component size="200,30"><displayList><component id="a" xy="0,0" src="child"/><component id="b" xy="100,0" src="child"/></displayList></component>"#).unwrap();
    let mut ws = Workspace::editor(Project::open(&root).unwrap());
    let i = ws.entries.iter().position(|e| e.id == "parent").unwrap();
    ws.open(i).unwrap();
    let doc = ws.doc().unwrap();
    let revision = doc.edit_revision;
    let pkg = &ws.project.packages[ws.entries[i].package];
    let mut base = doc.motion_snapshot(&ws).unwrap();
    let mut renderer = fgui_render::Renderer::default();
    let mut keys = vec![];
    visit_text(&ws, |key, _| {
        keys.push(key.to_owned());
        Ok(())
    })
    .unwrap();
    assert_eq!(keys, ["textp001child-title"]);
    Translation::open(&root, "en", "textp001-child-title")
        .unwrap()
        .save("Translated")
        .unwrap();
    let incoming = || {
        LocalePreview::from_xml(r#"<resources><string name="textp001child-title">Replacement</string><string name="unused-x">other</string></resources>"#,"input".into()).unwrap()
    };
    let conflicts = IncomingLocale::prepare(&ws, "en", incoming()).unwrap();
    assert!(conflicts.picked.is_empty());
    assert_eq!(conflicts.ignored, 1);
    let missing = IncomingLocale::prepare(&ws, "ja", incoming()).unwrap();
    assert_eq!(missing.picked.len(), 1);
    let (row, data) = &missing.rows[0];
    let target = missing.table.checked(&ws, row).unwrap();
    target.save(data).unwrap();
    assert!(missing.table.checked(&ws, row).is_err());
    let table = TranslationTable::read(&ws, "en").unwrap();
    assert_eq!(table.rows.len(), 1);
    let row = &table.rows[0];
    assert_eq!(row.source, "Original");
    assert_eq!(
        table.checked(&ws, row).unwrap().original.as_deref(),
        Some("Translated")
    );
    let locale = LocalePreview::local(&ws, "en").unwrap();
    let xml = locale.xml().unwrap();
    let loaded = LocalePreview::from_xml(&xml, "en".into()).unwrap();
    loaded.install(&ws, &mut base, &mut renderer).unwrap();
    assert_eq!(renderer.preview_components.len(), 1);
    let snapshot = renderer
        .preview_components
        .get(&dir.join("Child.xml"))
        .unwrap();
    assert_eq!(
        snapshot
            .elems()
            .next()
            .unwrap()
            .elems()
            .next()
            .unwrap()
            .attr("text"),
        Some("Translated")
    );
    let pristine = ws.project.load_component(pkg, "child").unwrap();
    assert_eq!(
        pristine
            .doc
            .root
            .elems()
            .next()
            .unwrap()
            .elems()
            .next()
            .unwrap()
            .attr("text"),
        Some("Original")
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("Child.xml")).unwrap(),
        child
    );
    assert_eq!(ws.doc().unwrap().edit_revision, revision);
    assert!(!ws.any_dirty());
}
#[test]
fn list_and_instance_translation_preserves_unmatched_items() {
    let locale=LocalePreview::from_xml(r#"<resources><string name="pkgcard-l-0">First</string><string name="pkgcard-l-0-0">Selected</string><string name="pkgcard-i">OK</string><string name="pkgcard-i-0">Done</string></resources>"#,"en".into()).unwrap();
    let mut doc=fgui_xml::parse(r#"<component><displayList><list id="l"><item title="一" selectedTitle="选中"/><item title="二"/></list><component id="i"><Button title="确定" selectedTitle="完成"/></component></displayList></component>"#).unwrap();
    assert_eq!(locale.translate(&mut doc.root, "pkg", "card").unwrap(), 4);
    let mut children = doc.root.elems().next().unwrap().elems();
    let mut items = children.next().unwrap().elems();
    let first = items.next().unwrap();
    assert_eq!(first.attr("title"), Some("First"));
    assert_eq!(first.attr("selectedTitle"), Some("Selected"));
    assert_eq!(items.next().unwrap().attr("title"), Some("二"));
    let button = children.next().unwrap().elems().next().unwrap();
    assert_eq!(button.attr("title"), Some("OK"));
    assert_eq!(button.attr("selectedTitle"), Some("Done"));
}
#[test]
fn roundtrip_gear_translations_and_refuse_overwrite() {
    let mut locale = LocalePreview {
        name: "en".into(),
        ..Default::default()
    };
    for (suffix, v) in [("1", "Open & <close>"), ("def", "")] {
        locale
            .values
            .insert(format!("abcdefghcard-t-texts_{suffix}"), v.into());
    }
    let dir = tempfile::tempdir().unwrap();
    let file = locale.export(dir.path()).unwrap();
    assert!(locale.export(dir.path()).is_err());
    let read =
        LocalePreview::from_xml(&std::fs::read_to_string(file).unwrap(), "en".into()).unwrap();
    let mut sample=fgui_xml::parse(r#"<component><displayList><text id="t"><gearText pages="a,b" values="one|two" default="fallback"/></text></displayList></component>"#).unwrap();
    read.apply(&mut sample.root, "abcdefgh", "card").unwrap();
    let gear = sample
        .root
        .elems()
        .next()
        .unwrap()
        .elems()
        .next()
        .unwrap()
        .elems()
        .next()
        .unwrap();
    assert_eq!(gear.attr("values"), Some("one|Open & <close>"));
    assert_eq!(gear.attr("default"), Some(""));
}
#[test]
fn locale_xml_keys_entities_and_missing_fallback() {
    let src = r#"<resources><string name="abcdefghcard-title">A &amp; B &lt;b&gt;</string><string name="abcdefghcard-empty"/><string name="abcdefghother-title">wrong</string></resources>"#;
    let locale = LocalePreview::from_xml(src, "en".into()).unwrap();
    let original=fgui_xml::parse(r#"<component><displayList><text id="title" text="标题"/><richtext id="empty" text="副标题"/><text id="other" text="保留"/></displayList></component>"#).unwrap();
    let mut sample = original.clone();
    locale.apply(&mut sample.root, "abcdefgh", "card").unwrap();
    let texts = |root: &fgui_xml::Element| {
        root.elems()
            .next()
            .unwrap()
            .elems()
            .map(|v| v.attr("text").unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(&sample.root), ["A & B <b>", "", "保留"]);
    assert_eq!(texts(&original.root), ["标题", "副标题", "保留"]);
    assert!(locale
        .apply(&mut sample.root, "abcdefgh", "absent")
        .is_err());
    assert!(
        LocalePreview::from_xml(&src.replace("card-empty", "card-title"), "en".into()).is_err()
    );
}
impl Editor {
    fn import_selected(&mut self, cx: &mut Context<Self>) {
        let result = (|| -> Result<String, String> {
            let state = self
                .project_tools
                .incoming
                .as_ref()
                .ok_or("请重新打开语言文件")?;
            let mut pending = Vec::new();
            for i in &state.picked {
                let (row, value) = state.rows.get(*i).ok_or("译文行已变化")?;
                if row.key.contains("-texts_") && value.contains('|') {
                    return Err(format!("{} 含 Gear 分隔符", row.key));
                }
                if value.len() > 65536 || value.contains('\0') {
                    return Err(format!("{} 译文无效或过长", row.key));
                }
                let entry = state.table.checked(&self.ws, row)?;
                pending.push((entry, value));
            }
            for (i, (entry, value)) in pending.iter().enumerate() {
                entry
                    .save(value)
                    .map_err(|e| format!("已写入 {i} 项，后续停止：{e}"))?;
            }
            Ok(format!("已导入 {} 条本地译文", pending.len()))
        })();
        self.project_tools.incoming = None;
        self.project_tools.table = None;
        self.status = result.unwrap_or_else(|e| e);
        cx.notify();
    }
    fn locale_report(&mut self, export: bool, cx: &mut Context<Self>) {
        let lang = self.value.read(cx).content.to_string();
        let lang = lang.trim();
        let mut missing = Vec::new();
        let mut locale = LocalePreview {
            name: lang.to_ascii_lowercase(),
            ..Default::default()
        };
        if let Err(e) = visit_text(&self.ws, |key, local| {
            if let Some(value) = Translation::open(&self.ws.project.root, lang, local)?.original {
                locale.values.insert(key.to_owned(), value);
            } else {
                missing.push(key.to_owned());
            }
            Ok(())
        }) {
            self.status = e;
            cx.notify();
            return;
        }
        let report = format!(
            "已译 {}，缺失 {} · {}",
            locale.values.len(),
            missing.len(),
            missing
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("、")
        );
        self.status = report.clone();
        cx.notify();
        if !export || locale.values.is_empty() {
            return;
        }
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("选择语言 XML 导出目录".into()),
        });
        cx.spawn(async move |editor, cx| {
            let folder = match paths.await {
                Ok(Ok(Some(paths))) if paths.len() == 1 => paths[0].clone(),
                _ => return,
            };
            let result = cx
                .background_executor()
                .spawn(async move { locale.export(&folder) })
                .await;
            let _ = editor.update(cx, |this, cx| {
                this.status = result
                    .map(|file| format!("已导出 {} · {report}", file.display()))
                    .unwrap_or_else(|e| e);
                cx.notify();
            });
        })
        .detach();
    }
    fn preview_language_file(&mut self, import: bool, cx: &mut Context<Self>) {
        let language = self.value.read(cx).content.trim().to_owned();
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择 FairyGUI 语言 XML".into()),
        });
        let target = self.ws.doc().map(|d| (d.entry, d.revision));
        cx.spawn(async move |editor, cx| {
            let path = match paths.await {
                Ok(Ok(Some(paths))) if paths.len() == 1 => paths.into_iter().next().unwrap(),
                Ok(Ok(_)) => return,
                _ => {
                    let _ = editor.update(cx, |this, cx| {
                        this.status = "选择语言文件失败".into();
                        cx.notify();
                    });
                    return;
                }
            };
            let locale = cx
                .background_executor()
                .spawn(async move {
                    if !path
                        .symlink_metadata()
                        .is_ok_and(|m| m.is_file() && m.len() <= 8 * 1024 * 1024)
                    {
                        return Err("请选择不超过 8 MiB 的语言文件".into());
                    }
                    let src = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                    LocalePreview::from_xml(
                        &src,
                        path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    )
                })
                .await;
            let _ = editor.update(cx, |this, cx| {
                if this.ws.doc().map(|d| (d.entry, d.revision)) != target
                    || !this.editing.as_ref().is_some_and(|(k, _)| k == "多语言")
                {
                    return;
                }
                if import {
                    if this.value.read(cx).content.trim() != language {
                        return;
                    }
                    match locale
                        .and_then(|locale| IncomingLocale::prepare(&this.ws, &language, locale))
                    {
                        Ok(state) => this.project_tools.incoming = Some(state),
                        Err(e) => this.status = e,
                    }
                } else {
                    match locale {
                        Ok(locale) => this.run_language(locale, cx),
                        Err(e) => this.status = e,
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
// Editor-local translations. Never rewrite the official settings/i18n.json file.
struct Translation {
    root: PathBuf,
    language: String,
    id: String,
    original: Option<String>,
}
impl Translation {
    fn open(root: &std::path::Path, language: &str, id: &str) -> Result<Self, String> {
        if !(2..=32).contains(&language.len())
            || !language.as_bytes()[0].is_ascii_alphabetic()
            || !language
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            || id.is_empty()
            || id.len() > 150
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err("语言代码或对象标识无效".into());
        }
        let mut item = Self {
            root: root.to_owned(),
            language: language.to_ascii_lowercase(),
            id: id.into(),
            original: None,
        };
        let file = item.file(false)?;
        match file.symlink_metadata() {
            Ok(m) if m.is_file() && m.len() <= 65536 => {
                item.original = Some(std::fs::read_to_string(file).map_err(|e| e.to_string())?)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Err("译文文件无法安全读取".into()),
        }
        Ok(item)
    }
    fn file(&self, create: bool) -> Result<PathBuf, String> {
        let mut dir = self.root.clone();
        for name in [".rea-locales".to_owned(), format!("lang-{}", self.language)] {
            dir.push(name);
            if create && !dir.exists() {
                std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
            }
            match dir.symlink_metadata() {
                Ok(m) if m.is_dir() => {}
                Err(e) if !create && e.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err("译文目录异常".into()),
            }
        }
        Ok(dir.join(format!("{}.txt", self.id)))
    }
    fn save(&self, value: &str) -> Result<(), String> {
        if value.len() > 65536 || value.contains('\0') {
            return Err("译文内容无效或超过 64 KiB".into());
        }
        let file = self.file(true)?;
        let mut tmp =
            tempfile::NamedTempFile::new_in(file.parent().unwrap()).map_err(|e| e.to_string())?;
        use std::io::Write;
        tmp.write_all(value.as_bytes())
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        if Self::open(&self.root, &self.language, &self.id)?.original != self.original {
            return Err("译文已在外部修改，请重新打开".into());
        }
        if self.original.is_some() {
            tmp.persist(&file).map_err(|e| e.to_string())?;
        } else {
            tmp.persist_noclobber(&file).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
impl Editor {
    fn translation_target(&self) -> Option<(String, String)> {
        let doc = self.ws.doc()?;
        if doc.selection().len() != 1 || self.ws.project.branch.is_some() {
            return None;
        }
        let node = doc.elements.get(doc.node)?;
        if !matches!(node.kind.as_str(), "text" | "richtext" | "inputtext")
            || node.id.is_empty()
            || node.depth != 1
        {
            return None;
        }
        let entry = &self.ws.entries[doc.entry];
        let pkg = &self.ws.project.packages[entry.package].info;
        Some((
            format!("{}-{}-{}", pkg.id, entry.id, node.id),
            node.attrs.get("text").cloned().unwrap_or_default(),
        ))
    }
    pub(super) fn save_translation(&mut self, value: &str) -> Result<(), String> {
        let entry = self
            .project_tools
            .translation
            .as_ref()
            .ok_or("请重新选择译文")?;
        if let Some(row) = self.project_tools.table_target.as_ref() {
            let table = self
                .project_tools
                .table
                .as_ref()
                .ok_or("请重新打开翻译表")?;
            let checked = table.checked(&self.ws, row)?;
            if checked.id != entry.id || checked.language != entry.language {
                return Err("译文目标已变化".into());
            }
            if row.key.contains("-texts_") && value.contains('|') {
                return Err("Gear 译文不能包含分隔符 |".into());
            }
            entry.save(value)?;
            self.project_tools.table_target = None;
            self.project_tools.table = None;
            self.project_tools.translation = None;
            return Ok(());
        }
        if !self
            .translation_target()
            .is_some_and(|(id, _)| entry.id == id)
        {
            return Err("译文目标已变化".into());
        }
        entry.save(value)?;
        self.project_tools.translation = None;
        Ok(())
    }
}
#[test]
fn toolbar_assets_validate_order_roundtrip_and_no_overwrite() {
    let tmp = tempfile::tempdir().unwrap();
    fgui_model::createproject::create_project(tmp.path(), "Studio", "Unity").unwrap();
    let root = tmp.path().join("Studio");
    let mut ws = Workspace::editor(
        Project::open(&root)
            .unwrap()
            .with_journal_dir(tmp.path().join("logs")),
    );
    ws.add_package("UI").unwrap();
    let a = tmp.path().join("run2.png");
    let b = tmp.path().join("run10.png");
    for (file, width) in [(&a, 4), (&b, 7)] {
        image::RgbaImage::from_pixel(width, 6, image::Rgba([10, 20, 30, 255]))
            .save(file)
            .unwrap();
        ws.import_asset("UI", file.clone()).unwrap();
    }
    let bytes = super::movieclip::new_sequence(vec![b, a]).unwrap();
    let idx = ws.register_created("UI", "walk", "jta", &bytes).unwrap();
    let clip = ws
        .project
        .read_movieclip("UI", &ws.entries[idx].id)
        .unwrap();
    assert_eq!(
        (clip.state.width, clip.state.height, clip.state.fps),
        (7, 6, 24)
    );
    assert_eq!(
        clip.state
            .frames
            .iter()
            .map(|f| f.width)
            .collect::<Vec<_>>(),
        [4, 7]
    );
    assert!(ws.register_created("UI", "walk", "jta", &bytes).is_err());
    assert!(ws
        .create_image_font("UI", "digits;0=run2.png;0=run10.png")
        .is_err());
    assert!(ws.create_image_font("UI", "digits;1=unknown.png").is_err());
    let idx = ws
        .create_image_font("UI", "digits;0=run2.png;1=run10.png")
        .unwrap();
    let font = ws.project.read_font("UI", &ws.entries[idx].id).unwrap();
    assert_eq!(font.state.glyphs.len(), 2);
    assert_eq!(font.state.glyphs[1].xadvance, 7);
    let s = &font.state;
    let mut glyphs = s.glyphs.clone();
    glyphs[0].xoffset = -1;
    ws.project
        .save_font(
            "UI",
            &font.id,
            &fgui_model::FontEdit {
                size: s.size,
                line_height: s.line_height,
                default_advance: s.default_advance,
                resizable: s.resizable,
                colored: s.colored,
                glyphs,
            },
            Some(&font.hash),
            false,
        )
        .unwrap();
    let registry = root.join("assets/UI/package.xml");
    let source = std::fs::read_to_string(&registry).unwrap();
    let mut doc = fgui_xml::parse(&source).unwrap();
    for item in doc
        .root
        .children_mut()
        .flat_map(|v| v.children_mut())
        .filter(|v| v.name == "image")
    {
        item.remove_attr("exported");
    }
    std::fs::write(&registry, fgui_xml::write_raw_element(&doc.root)).unwrap();
    let out = crate::workspace::publish_package(&root, "UI", tmp.path()).unwrap();
    let pkg =
        fgui_publish::decode::decode(&std::fs::read(out.join("UI_fui.bytes")).unwrap()).unwrap();
    let font_item = pkg.items.iter().find(|item| item.type_id == 5).unwrap();
    assert_eq!(font_item.raw_data[10], 0);
    assert_eq!(font_item.raw_data.len(), 100);
    for (index, glyph) in font.state.glyphs.iter().enumerate() {
        let pos = 34 + 35 * index;
        let id = u16::from_be_bytes(font_item.raw_data[pos..pos + 2].try_into().unwrap()) as usize;
        let source = glyph.img.as_deref().unwrap();
        assert_eq!(pkg.strings[id], source);
        assert!(pkg
            .items
            .iter()
            .any(|item| item.type_id == 0 && item.id.as_deref() == Some(source)));
    }
    for kind in [1, 5] {
        assert!(
            pkg.items
                .iter()
                .any(|item| item.type_id == kind && !item.raw_data.is_empty()),
            "asset type {kind}"
        );
    }
}
#[test]
fn local_translations_protect_external_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let open = |lang| Translation::open(root, lang, "abcdefghcard-n1");
    assert!(open("../bad").is_err());
    let a = open("en").unwrap();
    a.save("Title & text").unwrap();
    let b = open("en").unwrap();
    assert_eq!(b.original.as_deref(), Some("Title & text"));
    assert!(open("ja").unwrap().original.is_none());
    b.save("Another").unwrap();
    assert!(b.save("Conflict").is_err());
    assert_eq!(open("en").unwrap().original.as_deref(), Some("Another"));
}
#[test]
fn branch_windows_keep_main_view() {
    let tmp = tempfile::tempdir().unwrap();
    fgui_model::createproject::create_project(tmp.path(), "Studio", "Unity").unwrap();
    let main = Project::open(&tmp.path().join("Studio")).unwrap();
    main.edit_branch("create", "test", None).unwrap();
    let next = checked_branch(&main, Some("test")).unwrap();
    assert_eq!(next.branch.as_deref(), Some("test"));
    assert!(main.branch.is_none());
    assert!(checked_branch(&main, Some("absent")).is_err());
    assert!(checked_branch(&next, None).unwrap().branch.is_none());
}
#[derive(Default)]
pub(super) struct ProjectTools {
    pub(super) selected: Option<usize>,
    // Only for the current creation prompt. Never retarget publishing or imports.
    pub(super) create_at: Option<(String, String)>,
    pub(super) package: Option<String>,
    pub(super) publishing: bool,
    pub(super) definitions_only: bool,
    pub(super) all_packages: bool,
    separate_branches: bool,
    incremental: bool,
    saved: Option<String>,
    translation: Option<Translation>,
    table: Option<TranslationTable>,
    table_target: Option<TextRow>,
    incoming: Option<IncomingLocale>,
    comparison: Option<(String, Vec<(usize, String, String)>)>,
    review: Option<crate::workspace::BranchReview>,
    picked: std::collections::BTreeSet<usize>,
}
impl ProjectTools {
    fn path(root: &std::path::Path) -> PathBuf {
        root.join(".rea-publish-options")
    }
    fn bytes(&self) -> String {
        let mut bytes = format!(
            "rea-publish-v1\nall={}\ndefinitions={}\n",
            self.all_packages, self.definitions_only
        );
        if self.separate_branches {
            bytes.push_str("branches=separate\n");
        } else if self.incremental {
            bytes.push_str("output=incremental\n");
        }
        bytes
    }
    pub(super) fn load(root: &std::path::Path) -> Self {
        let mut result = Self::default();
        let file = Self::path(root);
        if !file
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() < 128)
        {
            return result;
        }
        let Ok(data) = std::fs::read_to_string(file) else {
            return result;
        };
        for all_packages in [false, true] {
            for definitions_only in [false, true] {
                let candidate = Self {
                    all_packages,
                    definitions_only,
                    separate_branches: data.ends_with("branches=separate\n"),
                    incremental: data.ends_with("output=incremental\n"),
                    ..Default::default()
                };
                if candidate.bytes() == data {
                    result = candidate;
                    result.saved = Some(data);
                    return result;
                }
            }
        }
        result
    }
    fn persist(&mut self, root: &std::path::Path) -> Result<(), String> {
        let file = Self::path(root);
        let data = self.bytes();
        let mut tmp = tempfile::NamedTempFile::new_in(root).map_err(|e| e.to_string())?;
        use std::io::Write;
        tmp.write_all(data.as_bytes())
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        if let Some(old) = &self.saved {
            if !file
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() < 128)
                || std::fs::read_to_string(&file).ok().as_ref() != Some(old)
            {
                return Err("发布设置已在外部修改，请重新打开工程".into());
            }
            tmp.persist(&file).map_err(|e| e.to_string())?;
        } else {
            tmp.persist_noclobber(&file)
                .map_err(|e| format!("未覆盖已有发布设置：{e}"))?;
        }
        self.saved = Some(data);
        Ok(())
    }
}
#[test]
fn publish_options_reload_and_protect_changes() {
    let folder = tempfile::tempdir().unwrap();
    let mut options = ProjectTools::load(folder.path());
    assert!(!options.incremental);
    options.incremental = true;
    options.persist(folder.path()).unwrap();
    assert!(ProjectTools::load(folder.path()).incremental);
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let mut a = ProjectTools::load(root);
    a.all_packages = true;
    a.persist(root).unwrap();
    let mut b = ProjectTools::load(root);
    assert!(b.all_packages && !b.definitions_only);
    assert!(!b.separate_branches);
    b.separate_branches = true;
    b.definitions_only = true;
    b.persist(root).unwrap();
    assert!(a.persist(root).is_err());
    let options = ProjectTools::load(root);
    assert!(options.definitions_only && options.separate_branches);
    let file = ProjectTools::path(root);
    std::fs::write(&file, "external").unwrap();
    assert!(ProjectTools::load(root).persist(root).is_err());
    assert_eq!(std::fs::read_to_string(file).unwrap(), "external");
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
        if action == "工程分支" {
            self.project_tools.review = None;
            self.project_tools.picked.clear();
            self.project_tools.comparison = None;
        }
        if action == "多语言" {
            self.project_tools.incoming = None;
            self.project_tools.table = None;
            self.project_tools.table_target = None;
        }
        match action {
            "重命名资源" | "移动资源" | "图片缩放" | "复制资源" | "跨包移动" | "移动所在目录"
            | "移入回收站" | "导出标记" => {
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
                    "导出标记" => if res.exported { "导出" } else { "取消" }.into(),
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
            "新建动画" | "新建位图字体" => {
                if self.ws.require_main().is_err() || self.target_package().is_none() {
                    self.status = "请先选择主干目标包".into();
                    return;
                }
                self.zen = false;
                self.editing = Some((action.into(), String::new()));
                self.value.update(cx, |f, cx| f.set(String::new(), cx));
                w.focus(&self.value.focus_handle(cx));
                self.status = if action == "新建动画" {
                    "输入动画名称后确认，选择 PNG/JPEG 帧，按文件名自然排序"
                } else {
                    "格式：字体名;0=zero.png;1=one.png（引用当前包图片）"
                }
                .into();
            }
            "目标包" | "回收站" | "发布设置" | "工程分支" | "多语言" => {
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
        if matches!(key, "新建动画" | "新建位图字体") {
            let movie = key == "新建动画";
            return pane
                .child(format!(
                    "目标包：{}",
                    self.target_package().unwrap_or_default()
                ))
                .child(if movie {
                    "输入动画名称，选择 PNG/JPEG 序列，按文件名自然排序，初始 24 帧/秒"
                } else {
                    "使用当前包的图片作字形，例：Digits;0=zero.png;1=one.png"
                })
                .child(self.value.clone())
                .child(
                    button(if movie {
                        "选择帧图片"
                    } else {
                        "创建位图字体"
                    })
                    .on_click(cx.listener(|this, _, _, cx| this.apply(cx))),
                )
                .child(button("取消").on_click(cx.listener(|this, _, _, cx| {
                    this.editing = None;
                    cx.notify();
                })));
        }
        if key == "工程分支" {
            if let Some(review) = &self.project_tools.review {
                let mut list = div()
                    .id("branch-object-review")
                    .max_h(px(385.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1();
                for (i, row) in review.rows.iter().enumerate() {
                    let checked = self.project_tools.picked.contains(&i);
                    let show = |s: &Option<String>| {
                        s.as_deref()
                            .map(|v| v.chars().take(120).collect::<String>())
                            .unwrap_or_else(|| "（无）".into())
                    };
                    let mut line = div()
                        .id(("branch-field", i))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .p_1()
                        .bg(rgb(if checked { 0x345c78 } else { 0x404040 }))
                        .child(format!(
                            "{} · {} · {}",
                            row.object,
                            row.field,
                            if !row.eligible {
                                "仅对照"
                            } else if checked {
                                "已选"
                            } else if row.field == "仅主干" {
                                "可追加至末尾"
                            } else {
                                "可选"
                            }
                        ))
                        .child(format!("主干：{}", show(&row.main)))
                        .child(format!("分支：{}", show(&row.branch)));
                    if row.eligible {
                        line = line
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x37556d)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let picked = &mut this.project_tools.picked;
                                if !picked.remove(&i) {
                                    picked.insert(i);
                                }
                                cx.notify();
                            }));
                    }
                    list = list.child(line);
                }
                pane = pane
                    .child(format!(
                        "顶层有 ID 对象 · {} 项差异，已选 {}",
                        review.rows.len(),
                        self.project_tools.picked.len()
                    ))
                    .child(list);
                if !self.project_tools.picked.is_empty() {
                    pane = pane.child(button("同步所选属性并追加新对象至分支草稿").on_click(
                        cx.listener(|this, _, _, cx| {
                            if let Some(compare) = &this.project_tools.review {
                                match this
                                    .ws
                                    .sync_branch_fields(compare, &this.project_tools.picked)
                                {
                                    Ok(()) => {
                                        this.project_tools.review = None;
                                        this.project_tools.picked.clear();
                                        this.editing = None;
                                        this.status =
                                            "已同步至分支草稿，可撤销，请检查后保存".into();
                                    }
                                    Err(e) => this.status = e,
                                }
                            }
                            cx.notify();
                        }),
                    ));
                }
                return pane.child(button("返回分支列表").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.project_tools.review = None;
                        this.project_tools.picked.clear();
                        cx.notify();
                    },
                )));
            }
            if self.ws.project.branch.is_some() && self.ws.writable() && !self.unsaved() {
                pane = pane.child(button("对照当前组件并选择主干属性").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.project_tools.picked.clear();
                        match this.ws.branch_review() {
                            Ok(review) => this.project_tools.review = Some(review),
                            Err(e) => this.status = e,
                        }
                        cx.notify();
                    },
                )));
            }
            if let Some((title, rows)) = &self.project_tools.comparison {
                let mut panel = div()
                    .id("branch-compare")
                    .flex()
                    .flex_col()
                    .max_h(px(410.))
                    .overflow_y_scroll()
                    .gap_2();
                for (n, left, right) in rows {
                    panel = panel.child(
                        div()
                            .flex_none()
                            .flex()
                            .flex_col()
                            .p_1()
                            .bg(rgb(0x353535))
                            .child(format!("第 {n} 行"))
                            .child(
                                div()
                                    .text_color(rgb(0xf6ca99))
                                    .child(format!("主干：{left}")),
                            )
                            .child(
                                div()
                                    .text_color(rgb(0x9ce7c7))
                                    .child(format!("分支：{right}")),
                            ),
                    );
                }
                if rows.is_empty() {
                    panel = panel.child("两个文件内容相同");
                }
                return pane
                    .child(title.clone())
                    .child("磁盘内容 · 按行号对照，最多显示 100 处摘要")
                    .child(
                        button("返回资源列表").on_click(cx.listener(|this, _, _, cx| {
                            this.project_tools.comparison = None;
                            cx.notify();
                        })),
                    )
                    .child(panel);
            }
            pane = pane.child(format!(
                "当前：{} · 在新窗口打开",
                self.ws.project.branch.as_deref().unwrap_or("主干")
            ));
            if self.ws.project.branch.is_some() {
                pane = pane
                    .child("资源覆盖 · 按包名或文件名筛选")
                    .child(self.value.clone());
                let query = self.value.read(cx).content.to_lowercase();
                let mut rows = div()
                    .id("branch-resources")
                    .max_h(px(260.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1();
                let mut found = 0;
                for entry in &self.ws.entries {
                    let pkg = &self.ws.project.packages[entry.package];
                    let Some(res) = pkg.resource_by_id(&entry.id) else {
                        continue;
                    };
                    if res.file.is_none() {
                        continue;
                    }
                    let path = format!("{}{}{}", pkg.info.dir, res.path, res.name);
                    if !path.to_lowercase().contains(&query) {
                        continue;
                    }
                    found += 1;
                    if found > 60 {
                        break;
                    }
                    let label = format!(
                        "{} · {path}",
                        if res.branch_owned {
                            "已覆盖"
                        } else {
                            "继承主干"
                        }
                    );
                    let name = pkg.info.dir.clone();
                    let id = entry.id.clone();
                    let main_name = name.clone();
                    let main_id = id.clone();
                    let mut row = div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_1()
                        .bg(rgb(0x414141))
                        .child(label);
                    if res.branch_owned {
                        if entry.component {
                            let idx = self
                                .ws
                                .entries
                                .iter()
                                .position(|e| e.package == entry.package && e.id == entry.id)
                                .unwrap();
                            let compare_name = name.clone();
                            let compare_id = id.clone();
                            let title = entry.name.clone();
                            row = row
                                .child(button("编辑分支副本").on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.editing = None;
                                        this.value.update(cx, |f, cx| f.set(String::new(), cx));
                                        this.open_tab(idx, cx);
                                        cx.notify();
                                    },
                                )))
                                .child(button("逐行对照 XML").on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        match this.ws.branch_lines(&compare_name, &compare_id) {
                                            Ok(rows) => {
                                                this.project_tools.comparison =
                                                    Some((title.clone(), rows))
                                            }
                                            Err(e) => this.status = e,
                                        }
                                        cx.notify();
                                    },
                                )));
                        }

                        row = row.child(button("对照主干文件").on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.status =
                                    this.ws.branch_comparison(&name, &id).unwrap_or_else(|e| e);
                                cx.notify();
                            },
                        )));
                    } else if self.ws.tabs.is_empty() {
                        row = row.child(button("从主干创建副本").on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.status = this
                                    .ws
                                    .copy_to_branch(&name, &id)
                                    .map(|_| "已创建分支副本".to_owned())
                                    .unwrap_or_else(|e| e);
                                cx.notify();
                            },
                        )));
                    }
                    row = row.child(button("定位主干文件").on_click(cx.listener(
                        move |this, _, _, cx| {
                            let main = Project::open(&this.ws.project.root)
                                .and_then(|p| p.package(&main_name)?.resource_path(&main_id));
                            match main {
                                Ok(path) => cx.reveal_path(&path),
                                Err(e) => this.status = e.to_string(),
                            }
                            cx.notify();
                        },
                    )));
                    rows = rows.child(row);
                }
                if found > 60 {
                    rows = rows.child("仅列出前 60 项，请缩小筛选范围");
                } else if found == 0 {
                    rows = rows.child("没有符合条件的资源");
                }
                if !self.ws.tabs.is_empty() {
                    pane = pane.child("关闭所有文档后可创建副本");
                }
                pane = pane.child(rows);
            }
            match fgui_model::branchedit::list_branches(&self.ws.project.root) {
                Ok(branches) => {
                    for branch in std::iter::once(None).chain(branches.into_iter().map(Some)) {
                        if branch == self.ws.project.branch {
                            continue;
                        }
                        let label = branch.clone().unwrap_or_else(|| "主干".into());
                        let id = gpui::SharedString::from(format!("open-branch-{label}"));
                        pane = pane.child(
                            div()
                                .id(id)
                                .px_2()
                                .py_1()
                                .cursor_pointer()
                                .bg(rgb(0x414141))
                                .hover(|v| v.bg(rgb(0x37556d)))
                                .child(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let result =
                                        checked_branch(&this.ws.project, branch.as_deref())
                                            .and_then(|p| super::open_project_window(p, cx));
                                    if let Err(e) = result {
                                        this.status = e;
                                    }
                                    cx.notify();
                                })),
                        );
                    }
                }
                Err(e) => pane = pane.child(e.to_string()),
            }
            if self.ws.project.branch.is_none() {
                pane = pane.child(button("新建分支").on_click(cx.listener(|this, _, w, cx| {
                    this.editing = Some(("新建分支".into(), String::new()));
                    this.value.update(cx, |f, cx| f.set(String::new(), cx));
                    w.focus(&this.value.focus_handle(cx));
                    cx.notify();
                })));
            }
        } else if key == "多语言" {
            if let Some(state) = &self.project_tools.incoming {
                let mut list = div()
                    .id("import-locale-review")
                    .flex()
                    .flex_col()
                    .gap_1()
                    .max_h(px(350.))
                    .overflow_y_scroll();
                for (i, (row, incoming)) in state.rows.iter().enumerate() {
                    let selected = state.picked.contains(&i);
                    let show = |v: &str| v.chars().take(90).collect::<String>();
                    list = list.child(
                        div()
                            .id(("locale-conflict", i))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .p_1()
                            .bg(rgb(if selected { 0x345c78 } else { 0x404040 }))
                            .cursor_pointer()
                            .child(format!(
                                "{} · {}",
                                if selected { "导入" } else { "保留" },
                                row.key
                            ))
                            .child(format!(
                                "本地：{}",
                                row.translated
                                    .as_deref()
                                    .map(show)
                                    .unwrap_or_else(|| "未翻译".into())
                            ))
                            .child(format!("文件：{}", show(incoming)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(t) = &mut this.project_tools.incoming {
                                    if !t.picked.remove(&i) {
                                        t.picked.insert(i);
                                    }
                                }
                                cx.notify();
                            })),
                    );
                }
                pane = pane
                    .child(format!(
                        "{} · 已选 {}，跳过未匹配或相同项 {}",
                        state.table.language,
                        state.picked.len(),
                        state.ignored
                    ))
                    .child("已有译文默认保留，点击行可切换。按项写入，遇错停止。")
                    .child(list);
                if !state.picked.is_empty() {
                    pane = pane.child(
                        button("确认导入所选译文")
                            .on_click(cx.listener(|this, _, _, cx| this.import_selected(cx))),
                    );
                }
                return pane.child(button("取消导入").on_click(cx.listener(|this, _, _, cx| {
                    this.project_tools.incoming = None;
                    cx.notify();
                })));
            }
            if self.ws.doc().is_some() && self.ws.project.branch.is_none() {
                pane =
                    pane.child(button("导入语言 XML 并核对").on_click(
                        cx.listener(|this, _, _, cx| this.preview_language_file(true, cx)),
                    ));
            }

            if self.ws.project.branch.is_none() && self.ws.doc().is_some() {
                pane = pane.child(button("打开或刷新翻译表").on_click(cx.listener(
                    |this, _, _, cx| {
                        let lang = this.value.read(cx).content.to_string();
                        match TranslationTable::read(&this.ws, lang.trim()) {
                            Ok(t) => {
                                this.project_tools.table = Some(t);
                                this.project_tools.table_target = None;
                            }
                            Err(e) => {
                                this.status = e;
                                this.project_tools.table = None;
                            }
                        }
                        cx.notify();
                    },
                )));
                if let Some(table) = self.project_tools.table.as_ref().filter(|t| {
                    self.ws.doc().map(|doc| doc.entry) == Some(t.entry)
                        && self.value.read(cx).content.trim() == t.language
                }) {
                    let rows = table
                        .rows
                        .iter()
                        .filter(|row| !table.missing || row.translated.is_none())
                        .collect::<Vec<_>>();
                    let count = rows.len();
                    let page = table.page.min(count.saturating_sub(1) / 25);
                    let mut bar = div()
                        .flex()
                        .gap_1()
                        .items_center()
                        .child(
                            button(if table.missing {
                                "全部译文"
                            } else {
                                "仅缺失"
                            })
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    if let Some(t) = &mut this.project_tools.table {
                                        t.missing = !t.missing;
                                        t.page = 0;
                                    }
                                    cx.notify();
                                },
                            )),
                        )
                        .child(format!("{} · {} 项", table.language, count));
                    for (label, next) in [("上一页", page.saturating_sub(1)), ("下一页", page + 1)]
                    {
                        if next != page && next * 25 < count {
                            bar = bar.child(button(label).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Some(t) = &mut this.project_tools.table {
                                        t.page = next;
                                    }
                                    cx.notify();
                                },
                            )));
                        }
                    }
                    let mut list = div()
                        .id(("translation-grid", page))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .max_h(px(265.))
                        .overflow_y_scroll();
                    for (i, row) in rows.into_iter().skip(page * 25).take(25).enumerate() {
                        let row = row.clone();
                        let display = |s: &str| s.chars().take(100).collect::<String>();
                        let mut line = div()
                            .id(("translation-row", i))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .p_1()
                            .bg(rgb(0x404040))
                            .hover(|s| s.bg(rgb(0x37556d)))
                            .cursor_pointer()
                            .child(row.key.clone())
                            .child(format!("原文：{}", display(&row.source)));
                        line = line.child(
                            div()
                                .text_color(rgb(if row.translated.is_some() {
                                    0x9ce7c7
                                } else {
                                    0xf6ca99
                                }))
                                .child(
                                    row.translated
                                        .as_deref()
                                        .map(|s| format!("译文：{}", display(s)))
                                        .unwrap_or_else(|| "未翻译 · 点击编辑".into()),
                                ),
                        );
                        list = list.child(line.on_click(cx.listener(move |this, _, w, cx| {
                            let Some(t) = this.project_tools.table.as_ref() else {
                                return;
                            };
                            match t.checked(&this.ws, &row) {
                                Ok(data) => {
                                    let text = data.original.clone().unwrap_or_default();
                                    this.project_tools.table_target = Some(row.clone());
                                    this.project_tools.translation = Some(data);
                                    this.editing = Some(("保存译文".into(), text.clone()));
                                    this.value.update(cx, |v, cx| v.set(text, cx));
                                    w.focus(&this.value.focus_handle(cx));
                                }
                                Err(e) => this.status = e,
                            }
                            cx.notify();
                        })));
                    }
                    pane = pane.child(bar).child(list);
                }
            }

            if self.ws.doc().is_some() {
                pane = pane
                    .child(
                        button("检查缺失译文")
                            .on_click(cx.listener(|this, _, _, cx| this.locale_report(false, cx))),
                    )
                    .child(
                        button("导出已译 XML")
                            .on_click(cx.listener(|this, _, _, cx| this.locale_report(true, cx))),
                    );
            }
            pane=pane.child("选择单个文本对象，输入语言代码（如 en 或 ja），再编辑该语言的译文。译文单独保存在工程内。")
                .child(self.value.clone());
            if self.ws.doc().is_some() {
                pane = pane
                    .child(
                        button("预览本地译文").on_click(cx.listener(|this, _, _, cx| {
                            let lang = this.value.read(cx).content.to_string();
                            match LocalePreview::local(&this.ws, lang.trim()) {
                                Ok(locale) => this.run_language(locale, cx),
                                Err(e) => this.status = e,
                            }
                            cx.notify();
                        })),
                    )
                    .child(button("预览语言 XML").on_click(
                        cx.listener(|this, _, _, cx| this.preview_language_file(false, cx)),
                    ))
                    .child("预览当前组件及嵌套组件的文本和 Gear，退出后恢复原文");
            }
            if let Some((id, source)) = self.translation_target() {
                pane = pane.child(format!("原文：{source}"));
                pane = pane.child(button("编辑译文").on_click(cx.listener(
                    move |this, _, w, cx| {
                        let lang = this.value.read(cx).content.to_string();
                        match Translation::open(&this.ws.project.root, lang.trim(), &id) {
                            Err(e) => this.status = e,
                            Ok(entry) => {
                                let text = entry.original.clone().unwrap_or_default();
                                this.editing = Some(("保存译文".into(), text.clone()));
                                this.project_tools.translation = Some(entry);
                                this.value.update(cx, |v, cx| v.set(text, cx));
                                w.focus(&this.value.focus_handle(cx));
                            }
                        }
                        cx.notify();
                    },
                )));
            } else {
                pane = pane.child("当前未选中可翻译的文本对象");
            }
        } else if key == "回收站" {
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
                    button(if self.project_tools.separate_branches {
                        "分支：独立发布主干和全部分支"
                    } else if self.ws.project.branch.is_some() {
                        "分支：合并当前分支"
                    } else {
                        "分支：仅主干"
                    })
                    .debug_selector(|| "publish-branches".to_string())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.project_tools.separate_branches =
                            !this.project_tools.separate_branches;
                        this.project_tools.incremental = false;
                        cx.notify();
                    })),
                )
                .when(
                    self.ws.project.branch.is_none() && !self.project_tools.separate_branches,
                    |d| {
                        d.child(
                            button(if self.project_tools.incremental {
                                "目录：固定更新（仅主干）"
                            } else {
                                "目录：每次新建"
                            })
                            .debug_selector(|| "publish-incremental".to_string())
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.project_tools.incremental =
                                        !this.project_tools.incremental;
                                    cx.notify();
                                },
                            )),
                        )
                    },
                )
                .child(
                    button("记住发布设置")
                        .debug_selector(|| "publish-remember".to_string())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.status = this
                                .project_tools
                                .persist(&this.ws.project.root)
                                .map(|_| "已保存发布范围、内容和分支模式".to_owned())
                                .unwrap_or_else(|e| e);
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
    pub(super) fn pick_sequence(&mut self, dir: String, name: String, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(format!("选择 {name} 的帧图片").into()),
        });
        cx.spawn(async move |editor, cx| {
            let paths = match paths.await {
                Ok(Ok(Some(v))) if !v.is_empty() => v,
                _ => return,
            };
            let result = cx
                .background_executor()
                .spawn(async move { super::movieclip::new_sequence(paths) })
                .await;
            let _ = editor.update(cx, |this, cx| {
                if !this.editing.as_ref().is_some_and(|(k, _)| k == "新建动画")
                    || this.value.read(cx).content.trim() != name
                    || this.target_package() != Some(dir.as_str())
                    || this.project_tools.publishing
                {
                    this.status = "目标已变化，未创建动画".into();
                    cx.notify();
                    return;
                }
                match result.and_then(|bytes| this.ws.register_created(&dir, &name, "jta", &bytes))
                {
                    Ok(idx) => {
                        this.editing = None;
                        this.project_tools.selected = Some(idx);
                        this.open_movie(idx, cx);
                    }
                    Err(e) => this.status = e,
                }
                cx.notify();
            });
        })
        .detach();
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
        if import {
            if let Err(e) = self.ws.require_main() {
                self.status = e;
                return;
            }
        }
        if import || publish {
            if dir.is_empty() {
                self.status = "请先新建包".into();
                return;
            }
        }
        let separate = publish && self.project_tools.separate_branches;
        let incremental = publish
            && !separate
            && self.ws.project.branch.is_none()
            && self.project_tools.incremental;
        let prompt = match action {
            "导入素材" => format!("导入到 {dir}/"),
            "发布当前包" | "当前包定义" => format!("{action} · 选择 {dir} 发布目录"),
            "发布全部包" | "仅发布定义" => {
                format!("{action} · 选择输出目录")
            }
            "新建工程" => "选择工程父目录".into(),
            _ => "打开工程目录".into(),
        };
        let prompt = if separate {
            format!("独立发布主干和全部分支 · {prompt}")
        } else if incremental {
            format!("固定更新 · 选择发布父目录 · {action}")
        } else {
            prompt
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
                let Ok(Some(((root, name), branch))) = editor.update(cx, |this, cx| {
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
                            Some((p, this.ws.project.branch.clone()))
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
                        let only =
                            matches!(action, "当前包定义" | "发布当前包").then_some(name.as_str());
                        let atlas = matches!(action, "发布当前包" | "发布全部包");
                        if separate {
                            crate::workspace::publish_separate(&root, only, &path, atlas)
                        } else if let Some(branch) = branch {
                            crate::workspace::publish_branch(&root, &branch, only, &path, atlas)
                        } else if incremental {
                            crate::workspace::publish_incremental(&root, only, &path, atlas)
                        } else if action == "当前包定义" {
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

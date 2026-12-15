//! Cache reusable chrome, never document contents. Text and input remain native.
use super::*;

type Parts = BTreeMap<(&'static str, bool), View>;
type Icons = BTreeMap<String, View>;

pub(super) fn prepare(
    comp: &mut fgui_model::Component,
    name: &str,
    active: bool,
) -> Result<BTreeMap<String, String>, String> {
    let mut pages = BTreeMap::new();
    if active {
        pages.insert("button".into(), "1".into());
    }
    if matches!(name, "EditableTreeItem.xml" | "HierarchyView_item.xml") {
        pages.insert("leaf".into(), "1".into());
    }
    let list = comp
        .doc
        .root
        .children_mut()
        .find(|e| e.name == "displayList")
        .ok_or_else(|| format!("{name}: 缺少显示列表"))?;
    for el in list.children_mut() {
        let key = el.attr("name").unwrap_or_default().to_owned();
        if key == "title" && matches!(el.name.as_str(), "text" | "richtext") {
            el.set_attr("text", "");
        }
        // Remove preview data before painting dynamic slots, including disabled controls.
        if name.ends_with("PropsPanel.xml") || name == "MovieClipEditDialog.xml" {
            for label in el
                .children_mut()
                .filter(|c| c.name == "Label" || c.name == "ComboBox")
            {
                label.set_attr("title", "");
            }
        }
        if name == "MovieClipEditDialog.xml" && key == "play" && active {
            let button = el
                .children_mut()
                .find(|c| c.name == "Button")
                .ok_or("缺少播放按钮")?;
            let icon = button
                .attr("selectedIcon")
                .ok_or("缺少暂停图标")?
                .to_owned();
            button.set_attr("icon", &icon);
        }
        let hide = match name {
            "FileTabButton.xml" => key == "closeButton",
            "ConsoleView_item.xml" => key == "icon",
            "HierarchyView_item.xml" => {
                matches!(key.as_str(), "n16" | "n12" | "n10" | "status" | "lock")
            }
            "Timeline.xml" => key == "range",
            "TimelineView.xml" => {
                matches!(
                    key.as_str(),
                    "prompt" | "inner" | "selContainer" | "maxFrame" | "fps" | "time" | "frame"
                ) || el.name == "list"
            }
            "TestView.xml" => el.name != "graph",
            "BasicPropsPanel.xml" => matches!(
                key.as_str(),
                "n53" | "showRestrictSize" | "aspectLocked" | "useSourceSize" | "anchor" | "n55"
            ),
            _ => false,
        };
        if hide {
            el.set_attr("visible", "false");
        }
    }
    Ok(pages)
}

pub(super) fn load(
    project: &Project,
    renderer: &mut fgui_render::Renderer,
) -> Result<(Parts, Icons), String> {
    let mut parts = Parts::new();
    for (package, entries) in [
        (
            "Basic",
            &[
                ("file", "FileTabButton.xml", true),
                ("tab", "TabButton.xml", true),
                ("tree", "EditableTreeItem.xml", true),
                ("button", "Button.xml", true),
                ("input", "TextInput.xml", false),
                ("close", "TabCloseButton.xml", false),
            ][..],
        ),
        (
            "Builder",
            &[
                ("menu", "MenuBar.xml", false),
                ("status", "ConsoleView_item.xml", false),
                ("library", "LibraryView.xml", false),
                ("layer", "HierarchyView_item.xml", true),
                ("controller", "ControllerItem.xml", true),
                ("motion", "TransitionListView_item.xml", true),
                ("inspector", "InspectorView.xml", false),
                ("track", "Timeline.xml", false),
                ("head", "TimelineHead.xml", false),
                ("timeline", "TimelineView.xml", false),
                ("movie", "MovieClipEditDialog.xml", true),
                ("runtime", "TestView.xml", false),
                ("text", "TextPropsPanel.xml", false),
                ("graph", "GraphPropsPanel.xml", false),
                ("image", "ImagePropsPanel.xml", false),
                ("loader", "LoaderPropsPanel.xml", false),
                ("list", "ListPropsPanel.xml", false),
                ("movieclip", "MovieClipPropsPanel.xml", false),
                ("component", "ComPropsPanel2.xml", false),
                ("item", "ListItemPropsPanel.xml", false),
                ("group", "GroupPropsPanel.xml", false),
            ][..],
        ),
    ] {
        for &(key, name, states) in entries {
            for active in [false, true].into_iter().take(if states { 2 } else { 1 }) {
                let v = View::render(project, renderer, package, name, active)?;
                let required: &[&str] = match key {
                    "movie" => &[
                        "play",
                        "prevFrame",
                        "nextFrame",
                        "currentFrame",
                        "fps",
                        "repeatDelay",
                        "frameDelay",
                        "n81",
                        "n62",
                        "n64",
                    ],
                    "library" => &["group", "btnCollapseAll", "btnLocate", "treeView"],
                    "inspector" => &["list"],
                    _ => &[],
                };
                for slot in required {
                    v.rect(slot).map_err(|e| format!("{name}: {e}"))?;
                }
                parts.insert((key, active), v);
            }
        }
    }
    let pkg = project.package("Builder").map_err(|e| e.to_string())?;
    let mut icons = Icons::new();
    for res in &pkg.info.resources {
        if res.kind != "image" || res.name.contains('@') || res.path != "/icons_obj/" {
            continue;
        }
        let Some(kind) = res
            .name
            .strip_prefix("icon_")
            .and_then(|n| n.split_once('.'))
            .map(|p| p.0)
        else {
            continue;
        };
        let Some(pixels) =
            fgui_render::decode_image(&pkg.resource_file(res), [res.width, res.height])
        else {
            continue;
        };
        icons.insert(
            kind.to_lowercase(),
            View {
                rects: Default::default(),
                size: [pixels.width() as i32, pixels.height() as i32],
                #[cfg(test)]
                pixels: pixels.clone(),
                image: render_image(pixels),
            },
        );
    }
    Ok((parts, icons))
}
impl Skin {
    pub(in crate::desktop) fn property_label(&self, kind: &str, key: &str) -> Option<Div> {
        let (panel, label) = match (kind, key) {
            ("text" | "richtext" | "inputtext", "fontSize") => ("text", "n33"),
            ("text" | "richtext" | "inputtext", "color") => ("text", "n35"),
            ("text" | "richtext" | "inputtext", "font") => ("text", "n17"),
            ("graph", "type") => ("graph", "n17"),
            ("graph", "lineSize") => ("graph", "n33"),
            ("graph", "lineColor") => ("graph", "n35"),
            ("graph", "fillColor") => ("graph", "n55"),
            ("loader", "url") => ("loader", "n17"),
            ("loader", "color") => ("loader", "n71"),
            ("loader", "frame") => ("loader", "n69"),
            ("image", "color") => ("image", "n71"),
            ("image", "fillMethod") => ("image", "n87"),
            ("movieclip", "frame") => ("movieclip", "n69"),
            ("movieclip", "color") => ("movieclip", "n71"),
            ("tree" | "list", "layout") => ("list", "n17"),
            ("tree" | "list", "lineGap") => ("list", "n33"),
            ("tree" | "list", "columnGap") => ("list", "n61"),
            ("component", "pageController") => ("component", "n68"),
            ("group", "layout") => ("group", "n80"),
            ("item", "title") => ("item", "n58"),
            ("item", "icon") => ("item", "n60"),
            _ => return None,
        };
        let v = self.part(panel, false);
        Some(v.region(*v.rects.get(label)?))
    }
    pub(in crate::desktop) fn part(&self, name: &'static str, active: bool) -> &View {
        &self.parts[&(name, active)]
    }
}

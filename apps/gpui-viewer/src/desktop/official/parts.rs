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
    if name == "TreeExpandButton.xml" {
        pages.insert("button".into(), if active { "1" } else { "0" }.into());
    } else if active {
        pages.insert("button".into(), "1".into());
    }
    if matches!(name, "EditableTreeItem.xml" | "HierarchyView_item.xml") {
        pages.insert("leaf".into(), "1".into());
    }
    if name == "DocumentView.xml" {
        pages.insert("editType".into(), if active { "1" } else { "0" }.into());
        // Only the two pointer tools are needed; omit the document placeholders.
        comp.doc.root.set_attr("size", "37,105");
    }
    if name == "UserInfo.xml" {
        pages.insert("c1".into(), "0".into());
    }
    if name == "RelationPropsItem.xml" {
        pages.insert("c1".into(), "1".into());
    }
    if name == "GraphPropsPanel.xml" {
        pages.insert("shape".into(), if active { "1" } else { "2" }.into());
        if active {
            comp.doc.root.set_attr("size", "270,140");
        }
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
        if name == "DocumentView.xml" && matches!(key.as_str(), "hand" | "arrow") {
            for button in el.children_mut().filter(|b| b.name == "Button") {
                button.set_attr(
                    "checked",
                    if (key == "hand") == active {
                        "true"
                    } else {
                        "false"
                    },
                );
            }
        }
        let hide = match name {
            "UserInfo.xml" => el.name == "graph",
            "DocumentView.xml" => !matches!(key.as_str(), "hand" | "arrow"),
            "MenuBar.xml" | "GearPropsPanel.xml" | "RelationPropsPanel.xml" => key == "list",
            "EditableTreeItem.xml" => matches!(
                key.as_str(),
                "expandButton" | "icon" | "sign" | "input" | "n8"
            ),
            "FileTabButton.xml" => key == "closeButton",
            "ConsoleView_item.xml" => key == "icon",
            "HierarchyView.xml" => matches!(key.as_str(), "list" | "warnings" | "searchBar"),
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
            "PreviewView.xml" => key != "option",
            "TestView.xml" => el.name != "graph",
            "GearPropsItem2.xml" => matches!(key.as_str(), "pages" | "cond" | "delete"),
            "RelationPropsItem.xml" => key == "target",
            "EffectPropsPanel.xml" => key == "filterEdit",
            "GraphPropsPanel.xml" => key == "polygonEdit",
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
                ("expander", "TreeExpandButton.xml", true),
                ("package_combo", "ComboBox.xml", false),
                ("button", "Button.xml", true),
                ("input", "TextInput.xml", false),
                ("close", "TabCloseButton.xml", false),
            ][..],
        ),
        (
            "Builder",
            &[
                ("menu", "MenuBar.xml", false),
                ("preview_bar", "PreviewView.xml", false),
                ("user_info", "UserInfo.xml", false),
                ("pointer_tools", "DocumentView.xml", true),
                ("status", "ConsoleView_item.xml", false),
                ("library", "LibraryView.xml", false),
                ("hierarchy", "HierarchyView.xml", false),
                ("layer", "HierarchyView_item.xml", true),
                ("controller", "ControllerItem.xml", true),
                ("motion", "TransitionListView_item.xml", true),
                ("inspector", "InspectorView.xml", false),
                ("gear", "GearPropsPanel.xml", false),
                ("gear_row", "GearPropsItem2.xml", false),
                ("relation_row", "RelationPropsItem.xml", false),
                ("relations", "RelationPropsPanel.xml", false),
                ("effect", "EffectPropsPanel.xml", false),
                ("other", "EtcPropsPanel.xml", false),
                ("track", "Timeline.xml", false),
                ("head", "TimelineHead.xml", false),
                ("timeline", "TimelineView.xml", false),
                ("movie", "MovieClipEditDialog.xml", true),
                ("runtime", "TestView.xml", false),
                ("text", "TextPropsPanel.xml", false),
                ("graph", "GraphPropsPanel.xml", true),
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
                    "user_info" => &["n138"],
                    "library" => &["group", "btnCollapseAll", "btnLocate", "treeView"],
                    "inspector" => &["list"],
                    "pointer_tools" => &["arrow", "hand"],
                    "gear" | "relations" => &["add"],
                    "gear_row" => &["controller"],
                    "relation_row" => &["relations"],
                    "effect" => &["blendMode", "filter"],
                    "other" => &["tooltips", "customData"],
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
        if res.kind != "image" || res.name.contains('@') {
            continue;
        }
        let Some(stem) = res.name.split_once('.').map(|(s, _)| s) else {
            continue;
        };
        let kind = match res.path.as_str() {
            "/icons_obj/" if stem == "bullet_red" => "export_mark",
            "/icons_obj/" => {
                let Some(k) = stem.strip_prefix("icon_") else {
                    continue;
                };
                k
            }
            "/icons_panel/" if stem.starts_with("panel_") => stem,
            "/icons/" if matches!(stem, "copy" | "paste" | "search" | "edit_polygon") => stem,
            "/icons/" if stem == "lock" => "layer_locked",
            "/icons/" if stem == "hide_in_editor" => "layer_hidden",
            "/icons/" if stem == "dot2" => "layer_dot",
            _ => continue,
        };
        let Some(pixels) = fgui_render::decode_image(
            &pkg.resource_file(res),
            if kind == "panel_lib" {
                [Some(18), Some(16)]
            } else {
                [res.width, res.height]
            },
        ) else {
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

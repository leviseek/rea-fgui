//! Workspace scope is explicit: component navigation is independent from the selected object.
use super::*;
use crate::workspace::Document;
use workbench::{ACCENT, BASE, INK, LINE, MUTED, PANEL, RAISED};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Browser {
    #[default]
    Layers,
    Controllers,
    Motions,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Inspect {
    #[default]
    Design,
    Relations,
    Gear,
    Items,
    Source,
    Console,
    References,
    Plugins,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum LibraryPage {
    #[default]
    Resources,
    Favorites,
    Search,
}
#[derive(Default)]
pub(super) struct Docks {
    pub library: LibraryPage,
    pub favorites: std::collections::BTreeSet<usize>,
    pub browser: Browser,
    pub menu: Option<&'static str>,
    pub inspect: Inspect,
    pub manage: Option<(usize, String)>,
    inspector_scroll: Option<((usize, usize, Inspect, bool), gpui::ScrollHandle)>,
}

pub(super) fn tab(label: &'static str, active: bool) -> Stateful<Div> {
    div()
        .id(label)
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .justify_center()
        .h(px(36.))
        .text_size(px(13.))
        .cursor_pointer()
        .border_b_2()
        .border_color(rgb(if active { ACCENT } else { PANEL }))
        .text_color(rgb(if active { INK } else { MUTED }))
        .when(active, |s| {
            s.bg(rgb(RAISED)).font_weight(gpui::FontWeight::SEMIBOLD)
        })
        .hover(|s| s.bg(rgb(LINE)))
        .relative()
        .child(official::surface("tab", active))
        .child(label)
}
pub(super) fn panel_tab(
    skin: &official::Skin,
    label: &'static str,
    active: bool,
    width: f32,
) -> Stateful<Div> {
    let icon = match label {
        "资源库" => Some("panel_lib"),
        "收藏夹" => Some("panel_favorite"),
        "搜索" => Some("panel_search"),
        "预览" => Some("panel_preview"),
        "显示列表" => Some("panel_hierarchy"),
        "动效" => Some("panel_transitions"),
        "检查器" => Some("panel_inspector"),
        "控制台" => Some("panel_console"),
        "引用" => Some("panel_reference"),
        "插件" => Some("panel_plugin"),
        _ => None,
    };
    div()
        .id(label)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(width))
        .h(px(28.))
        .border_t_1()
        .pt(px(1.))
        .pr(px(1.))
        .cursor_pointer()
        .text_xs()
        .bg(rgb(if active { 0x383838 } else { 0x323232 }))
        .text_color(rgb(if active { 0xffffff } else { 0xbdbdbd }))
        .border_r_1()
        .border_color(rgb(0x292828))
        .hover(|s| s.bg(rgb(0x454545)))
        .gap_1()
        .when_some(icon, |d, k| {
            d.child(
                skin.panel_icon(k)
                    .relative()
                    .left(px(if k == "panel_lib" { 0. } else { -1. })),
            )
        })
        .child(
            skin.caption(label, if active { 0xffffff } else { 0xbdbdbd })
                .relative()
                .left(px(1.)),
        )
        .when(!active, |d| {
            d.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(1.))
                    .bg(rgb(0x292828)),
            )
        })
}
// Only the occupied tabs share the panel's top edge. The unused area
// above the content is part of the workspace, including the outer corner.
pub(super) fn tab_tail(inset: f32) -> Div {
    div().flex_1().h(px(28.)).relative().child(
        div()
            .absolute()
            .left_0()
            .right(px(-inset))
            .bottom_0()
            .h(px(1.))
            .bg(rgb(0x292828)),
    )
}
// Tabs own their top edge. Start the right edge at the content area,
// leaving the unused portion of the tab strip open to the workspace.
pub(super) fn panel_frame(d: Div, inset: f32) -> Div {
    d.relative()
        .border_l_1()
        .border_b_1()
        .border_color(rgb(0x292828))
        .pr(px(inset + 1.))
        .child(
            div()
                .absolute()
                .right_0()
                .top(px(27.))
                .bottom_0()
                .w(px(1.))
                .bg(rgb(0x292828)),
        )
}
pub(super) fn strip() -> Div {
    div()
        .flex()
        .flex_none()
        .bg(rgb(PANEL))
        .border_b_1()
        .border_color(rgb(BASE))
}
pub(super) fn hint(msg: &'static str) -> Div {
    div()
        .p_3()
        .text_size(px(12.))
        .text_color(rgb(MUTED))
        .child(msg)
}
impl Inspect {
    fn label(self) -> &'static str {
        match self {
            Self::Design => "属性",
            Self::Relations => "关联",
            Self::Gear => "Gear",
            Self::Items => "列表项",
            Self::Source => "原始",
            Self::Console => "控制台",
            Self::References => "引用",
            Self::Plugins => "插件",
        }
    }
    pub(super) fn available(self, doc: &Document) -> bool {
        let single = doc.selection().len() == 1;
        let object = doc
            .elements
            .get(doc.node)
            .is_some_and(|e| e.depth == 1 && !e.id.is_empty());
        match self {
            Self::Design | Self::Console | Self::References | Self::Plugins => true,
            Self::Relations => single && object,
            Self::Gear => single && object && !doc.controllers.is_empty(),
            Self::Items => single && doc.list_node().is_some(),
            Self::Source => !doc.elements.is_empty() && doc.selection().len() <= 1,
        }
    }
}
impl Editor {
    pub(super) fn switch_browser(&mut self, page: Browser, cx: &mut Context<Self>) {
        if self.leave(cx) {
            self.docks.browser = page;
        }
    }
    pub(super) fn switch_inspector(&mut self, page: Inspect, cx: &mut Context<Self>) {
        let message = if page == Inspect::Console {
            Some(self.status.clone())
        } else {
            None
        };
        if self.leave(cx) {
            if let Some(message) = message {
                self.status = message;
            }
            if page == Inspect::Plugins {
                self.refresh_plugins();
            }
            self.docks.inspect = page;
        }
    }
    pub(super) fn inspect_page(&self) -> Inspect {
        self.ws
            .doc()
            .filter(|doc| self.docks.inspect.available(doc))
            .map_or(Inspect::Design, |_| self.docks.inspect)
    }
    pub(super) fn component_browser(
        &self,
        layers: Div,
        window: &gpui::Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let active = self.docks.browser;
        let mut tabs = strip().when(self.skin.is_some(), |d| d.border_b_0().bg(rgb(0x383838)));
        for (page, label) in [
            (Browser::Layers, "图层"),
            (Browser::Controllers, "控制器"),
            (Browser::Motions, "动效"),
        ] {
            // The controller panel is opened from View or the inspector in Builder mode.
            if self.skin.is_some() && page == Browser::Controllers && active != page {
                continue;
            }
            let item = if let Some(skin) = &self.skin {
                if page == Browser::Layers {
                    panel_tab(skin, "显示列表", active == page, 83.)
                } else {
                    panel_tab(
                        skin,
                        label,
                        active == page,
                        if page == Browser::Motions { 59. } else { 71. },
                    )
                }
            } else {
                tab(label, page == active)
            };
            tabs = tabs.child(
                item.on_click(cx.listener(move |this, _, _, cx| this.switch_browser(page, cx))),
            );
        }
        if self.skin.is_some() {
            tabs = tabs.child(tab_tail(0.));
        }
        let dock =
            div()
                .when(self.skin.is_some(), |d| panel_frame(d, 0.))
                .when(self.skin.is_none(), |d| {
                    d.border_t_1().border_color(rgb(BASE))
                })
                .flex()
                .flex_col()
                .bg(rgb(self.skin.as_ref().map_or(PANEL, |s| s.background)))
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(tabs.when(self.skin.is_some(), |d| d.bg(rgb(0x383838))))
                .when_some(
                    self.skin.as_ref().filter(|_| active == Browser::Layers),
                    |d, s| {
                        let v = s.part("hierarchy", false);
                        d.child(
                            div()
                                .flex_none()
                                .h(px(25.))
                                .mb(px(1.))
                                .flex()
                                .items_center()
                                .bg(rgb(0x383838))
                                .border_b_1()
                                .border_color(rgb(0x292828))
                                .overflow_hidden()
                                .child(v.region([0, 0, 22, 24]))
                                .child(div().flex_1().min_w_0().h(px(24.)).overflow_hidden().child(
                                    {
                                        if self.layer_search.focus_handle(cx).is_focused(window)
                                            || !self.layer_search.read(cx).content.is_empty()
                                        {
                                            div()
                                                .w_full()
                                                .h_full()
                                                .flex()
                                                .items_center()
                                                .child(self.layer_search.clone())
                                                .into_any_element()
                                        } else {
                                            div()
                                                .id("find-layer")
                                                .cursor(gpui::CursorStyle::IBeam)
                                                .size_full()
                                                .pl(px(6.))
                                                .pt(px(7.))
                                                .flex()
                                                .child(s.caption("搜索", 0xbdbdbd))
                                                .child(s.latin_label("...", 0xbdbdbd, 2.))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    window
                                                        .focus(&this.layer_search.focus_handle(cx));
                                                    cx.notify();
                                                }))
                                                .into_any_element()
                                        }
                                    },
                                ))
                                .child({
                                    let button = v.region([144, 0, 20, 24]);
                                    let rename = div().id("rename-layer").flex_none();
                                    if self.ws.renameable_layer().is_some() {
                                        rename.cursor_pointer().child(button).on_click(cx.listener(
                                            |this, _, window, cx| {
                                                if let Some(name) =
                                                    this.ws.renameable_layer().map(str::to_owned)
                                                {
                                                    this.edit_attribute("name", &name, window, cx);
                                                }
                                            },
                                        ))
                                    } else {
                                        rename.child(button.opacity(0.65))
                                    }
                                })
                                .child(v.region([164, 0, 56, 24]))
                                .child(v.region([220, 0, 1, 24]))
                                .child({
                                    let ctrl = v.region([221, 0, 23, 24]);
                                    let selected =
                                        self.ws.doc().filter(|_| self.ws.writable()).and_then(
                                            |doc| {
                                                let node = doc.elements.get(doc.node)?;
                                                (doc.selection().len() == 1
                                                    && node.depth == 1
                                                    && !node.id.is_empty()
                                                    && ("visible" == "locked"
                                                        || !crate::workspace::locked(node)))
                                                .then_some(doc.node)
                                            },
                                        );
                                    if let Some(row) = selected {
                                        ctrl.id("layer-header-visible")
                                            .cursor_pointer()
                                            .hover(|v| v.bg(rgb(0x454545)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.layer_flag(row, "visible", cx)
                                            }))
                                            .into_any_element()
                                    } else {
                                        ctrl.opacity(0.65).into_any_element()
                                    }
                                })
                                .child(v.region([244, 0, 1, 24]))
                                .child({
                                    let ctrl = v.region([245, 0, 35, 24]);
                                    let selected =
                                        self.ws.doc().filter(|_| self.ws.writable()).and_then(
                                            |doc| {
                                                let node = doc.elements.get(doc.node)?;
                                                (doc.selection().len() == 1
                                                    && node.depth == 1
                                                    && !node.id.is_empty()
                                                    && ("locked" == "locked"
                                                        || !crate::workspace::locked(node)))
                                                .then_some(doc.node)
                                            },
                                        );
                                    if let Some(row) = selected {
                                        ctrl.id("layer-header-locked")
                                            .cursor_pointer()
                                            .hover(|v| v.bg(rgb(0x454545)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.layer_flag(row, "locked", cx)
                                            }))
                                            .into_any_element()
                                    } else {
                                        ctrl.opacity(0.65).into_any_element()
                                    }
                                }),
                        )
                    },
                );
        let Some(doc) = self.ws.doc() else {
            return dock.child(hint("从资源库打开组件"));
        };
        match active {
            Browser::Layers => dock.child(layers),
            Browser::Controllers => dock.child(self.controller_panel(cx)),
            Browser::Motions => {
                let mut list = div()
                    .id(("component-motions", doc.entry))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_2();
                if self.ws.writable() {
                    list = list.child(button("新建动效").on_click(cx.listener(
                        |this, _, window, cx| {
                            if this.leave(cx) {
                                this.motion_form("create", 0, "", window, cx);
                            }
                        },
                    )));
                }
                if doc.motion_names.is_empty() {
                    list = list.child(hint("当前组件没有动效"));
                }
                for (index, name) in doc.motion_names.iter().enumerate() {
                    list = list.child(
                        div()
                            .id(("motion-entry", index))
                            .relative()
                            .when_some(self.skin.as_ref(), |d, s| {
                                d.child(s.part("motion", false).fill())
                                    .child(s.icon("movieclip"))
                            })
                            .mt_1()
                            .flex()
                            .items_center()
                            .px_2()
                            .h(px(32.))
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(LINE)))
                            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                            .child(div().text_xs().text_color(rgb(ACCENT)).child("时间轴"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.leave(cx) {
                                    this.open_motion(index, cx);
                                }
                            })),
                    );
                }
                dock.child(list)
            }
        }
    }
    pub(super) fn object_dock(&mut self, width: f32, compact: bool, cx: &mut Context<Self>) -> Div {
        let mut dock = div()
            .flex_none()
            .w(px(if compact && self.skin.is_none() {
                284.
            } else {
                self.skin.as_ref().map_or(320., |s| s.dock_widths(width).1)
            }))
            .bg(rgb(PANEL))
            .relative()
            .when_some(self.skin.as_ref(), |d, s| {
                let d = d.bg(rgb(s.background));
                if self.ws.doc().is_some() && self.editing.is_none() {
                    panel_frame(d, 13.)
                } else {
                    d.border_1().border_color(rgb(0x292828)).pr(px(13.))
                }
            })
            .flex()
            .flex_col();
        let Some(doc) = self.ws.doc() else {
            if self.editing.is_some() {
                return dock.child(self.edit_form(cx));
            }
            return dock
                .child(heading("属性".into()))
                .child(hint("打开组件后在画布或图层选择对象"));
        };
        let page = self.inspect_page();
        if self.editing.is_some() {
            dock = dock.child(heading("编辑属性".into()));
        } else {
            let mut tabs = strip();
            let pages = if self.skin.is_some() {
                [
                    Inspect::Design,
                    Inspect::Console,
                    Inspect::References,
                    Inspect::Plugins,
                ]
            } else {
                [
                    Inspect::Design,
                    Inspect::Items,
                    Inspect::Relations,
                    Inspect::Gear,
                ]
            };
            let extra = if self.skin.is_none() {
                Some(Inspect::Source)
            } else if !pages.contains(&page) {
                Some(page)
            } else {
                None
            };
            for p in pages.into_iter().chain(extra) {
                if !p.available(doc) {
                    continue;
                }
                let item = if let Some(skin) = &self.skin {
                    let label = if p == Inspect::Design {
                        "检查器"
                    } else {
                        p.label()
                    };
                    panel_tab(
                        skin,
                        label,
                        p == page,
                        35. + label.chars().count() as f32 * 12.,
                    )
                } else {
                    tab(p.label(), p == page)
                };
                tabs = tabs.child(
                    item.on_click(cx.listener(move |this, _, _, cx| this.switch_inspector(p, cx))),
                );
            }
            if self.skin.is_some() {
                tabs = tabs.child(tab_tail(13.));
            }
            dock = dock.child(tabs.when(self.skin.is_some(), |d| d.bg(rgb(0x383838)).border_b_0()));
        }
        if self.editing.is_none()
            && matches!(
                page,
                Inspect::Console | Inspect::References | Inspect::Plugins
            )
        {
            let mut rows = div()
                .id("workbench-info")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p_2()
                .text_xs()
                .text_color(rgb(0xbdbdbd));
            match page {
                Inspect::Console => {
                    let msg = if self.status.is_empty() {
                        "暂无消息".to_owned()
                    } else {
                        self.status.clone()
                    };
                    rows = rows.child(msg).children(
                        self.plugins
                            .log
                            .iter()
                            .rev()
                            .map(|line| div().py_1().child(line.clone())),
                    );
                }
                Inspect::References => {
                    let refs = doc
                        .elements
                        .iter()
                        .filter_map(|el| {
                            let src = el.attrs.get("src").or_else(|| el.attrs.get("url"))?;
                            Some(format!(
                                "{}  ·  {}",
                                el.name,
                                el.attrs.get("fileName").unwrap_or(src)
                            ))
                        })
                        .collect::<std::collections::BTreeSet<_>>();
                    rows = rows
                        .child("当前文档的资源引用")
                        .when(refs.is_empty(), |d| d.child(hint("无资源引用")))
                        .children(refs.into_iter().map(|v| div().py_1().child(v)));
                }
                Inspect::Plugins => {
                    rows = rows.child(self.plugin_panel(cx));
                }
                _ => unreachable!(),
            }
            return dock.child(rows);
        }
        let count = doc.selection().len();
        if self.editing.is_none() && self.staged_count() > 0 {
            dock = dock.child(
                div()
                    .flex()
                    .flex_none()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .p_1()
                    .child(format!("暂存 {} 项", self.staged_count()))
                    .child(
                        primary("保存")
                            .on_click(cx.listener(|this, _, _, cx| this.save_tabs(false, cx))),
                    )
                    .child(
                        button("放弃草稿")
                            .on_click(cx.listener(|this, _, _, cx| this.discard_pending(cx))),
                    ),
            );
        }
        if self.editing.is_none() && count > 1 && self.ws.writable() {
            let mut batch = div().flex().flex_none().flex_wrap().gap_1().p_1();
            let selected = doc
                .elements
                .iter()
                .enumerate()
                .filter_map(|(row, el)| (el.depth == 1 && doc.selected(row)).then_some(row))
                .collect::<Vec<_>>();
            let mut any = false;
            if self.can_inline("name") {
                any = true;
                let field = div()
                    .flex()
                    .items_center()
                    .w_full()
                    .min_w_0()
                    .gap_1()
                    .text_xs()
                    .h(px(24.))
                    .child("名称");
                let field = if let Some(input) = self.cell_view("name", cx) {
                    field.child(div().flex_1().min_w_0().child(input))
                } else {
                    field.child(
                        div()
                            .id("batch-name")
                            .debug_selector(|| "batch-name".into())
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .px_1()
                            .py(px(2.))
                            .bg(rgb(0x414141))
                            .cursor_text()
                            .hover(|d| d.bg(rgb(0x37556d)))
                            .child("a# → a0、a1、a2")
                            .on_click(
                                cx.listener(|s, _, w, cx| s.begin_cell("name", "name", "", w, cx)),
                            ),
                    )
                };
                batch = batch.child(field);
            }
            for (key, label) in [
                ("batchWidth", "宽度"),
                ("batchHeight", "高度"),
                ("alpha", "不透明度"),
                ("rotation", "旋转"),
                ("color", "颜色"),
                ("fontSize", "字号"),
                ("scale", "缩放"),
                ("skew", "倾斜"),
                ("pivot", "轴心"),
                ("lineSize", "线宽"),
                ("lineColor", "描边色"),
                ("fillColor", "填充色"),
            ] {
                let attr = if matches!(key, "batchWidth" | "batchHeight") {
                    "size"
                } else {
                    key
                };
                let values = selected
                    .iter()
                    .map(|&row| doc.batch_value(row, key, self.staged_row_value(row, attr)))
                    .collect::<Option<Vec<_>>>();
                let Some(values) = values else {
                    continue;
                };
                let first = values[0];
                let mixed = values.iter().any(|v| {
                    !v.eq_ignore_ascii_case(first)
                        && !(first.parse::<f64>().is_ok()
                            && first.parse::<f64>() == v.parse::<f64>())
                });
                any = true;
                let raw = if mixed {
                    String::new()
                } else {
                    first.to_owned()
                };
                let mut field = div()
                    .flex()
                    .items_center()
                    .w(px(125.))
                    .min_w_0()
                    .gap_1()
                    .text_xs()
                    .h(px(24.))
                    .child(label);
                if let Some(input) = self.cell_view(key, cx) {
                    field = field.child(div().flex_1().min_w_0().child(input));
                } else {
                    let color = matches!(key, "color" | "fillColor" | "lineColor");
                    field = field.child(
                        div()
                            .id(key)
                            .debug_selector(move || format!("batch-{key}"))
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .px_1()
                            .py(px(2.))
                            .bg(rgb(0x414141))
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x37556d)))
                            .child(if mixed {
                                "混合".to_owned()
                            } else {
                                raw.clone()
                            })
                            .on_click(cx.listener(move |s, _, w, cx| {
                                if color {
                                    s.inspector_color(key, &raw, w, cx);
                                } else {
                                    s.begin_cell(key, key, &raw, w, cx);
                                }
                            })),
                    );
                }
                batch = batch.child(field);
            }
            dock = dock.child(batch.when(!any, |d| d.child(hint("选区没有共同可编辑的属性"))));
        }
        let basic = self.skin.is_some() && page == Inspect::Design && count == 1;
        let mut scroll_heading = None;
        if self.editing.is_none() {
            let (kind, name) = if count > 1 {
                ("多选".into(), format!("{count} 个对象"))
            } else if let Some(e) = doc.elements.get(doc.node) {
                (
                    e.kind.clone(),
                    if e.name.is_empty() {
                        e.id.clone()
                    } else {
                        e.name.clone()
                    },
                )
            } else {
                ("组件".into(), self.ws.entries[doc.entry].name.clone())
            };
            let heading = div().flex_none().flex().items_center().gap_2().px_3();
            if basic {
                scroll_heading = Some(
                    official::inspector_title(self.skin.as_ref().unwrap(), "基本", 31.)
                        .ml(px(1.))
                        .mr(px(1.))
                        .relative()
                        .top(px(1.)),
                );
            } else {
                dock = dock.child(
                    heading
                        .h(px(40.))
                        .when(self.skin.is_some(), |d| d.h(px(30.)).text_xs())
                        .child(div().text_color(rgb(ACCENT)).child(kind))
                        .child(div().flex_1().min_w_0().truncate().child(name)),
                );
            }
        }
        if !self.ws.writable() {
            dock = dock.child(hint("主干只读 · 当前分支没有副本"));
        }
        let key = (doc.entry, doc.node, page, self.editing.is_some());
        let rail = match &self.docks.inspector_scroll {
            Some((current, handle)) if *current == key => handle.clone(),
            _ => {
                let handle = gpui::ScrollHandle::default();
                self.docks.inspector_scroll = Some((key, handle.clone()));
                handle
            }
        };
        let mut scroll = div()
            .id(gpui::SharedString::from(format!("inspect-{key:?}")))
            .children(scroll_heading)
            .when(basic, |d| d.mb(px(6.)))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if self.editing.is_some() {
            scroll = scroll.child(self.edit_form(cx));
        } else if count > 1 {
            scroll = scroll
                .child(self.group_panel(cx))
                .child(self.arrangement(cx));
        } else {
            scroll = scroll.child(match page {
                Inspect::Design => self.property_groups(cx),
                Inspect::Relations => self.relation_panel(cx),
                Inspect::Gear => self.gear_panel(cx),
                Inspect::Items => self.list_panel(cx),
                Inspect::Source => self.raw_properties(cx),
                Inspect::Console | Inspect::References | Inspect::Plugins => unreachable!(),
            });
        }
        if self.skin.is_some() {
            dock.child(scroll.track_scroll(&rail))
                .child(super::official::rail_with_inset(
                    rail,
                    if basic { 5. } else { 0. },
                ))
        } else {
            dock.child(scroll)
        }
    }
}

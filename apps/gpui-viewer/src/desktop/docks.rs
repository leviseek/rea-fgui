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
}
#[derive(Default)]
pub(super) struct Docks {
    pub browser: Browser,
    pub inspect: Inspect,
    pub manage: Option<(usize, String)>,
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
        }
    }
    fn available(self, doc: &Document) -> bool {
        let single = doc.selection().len() == 1;
        let object = doc
            .elements
            .get(doc.node)
            .is_some_and(|e| e.depth == 1 && !e.id.is_empty());
        match self {
            Self::Design => true,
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
        if self.leave(cx) {
            self.docks.inspect = page;
        }
    }
    pub(super) fn inspect_page(&self) -> Inspect {
        self.ws
            .doc()
            .filter(|doc| self.docks.inspect.available(doc))
            .map_or(Inspect::Design, |_| self.docks.inspect)
    }
    pub(super) fn component_browser(&self, layers: Div, cx: &mut Context<Self>) -> Div {
        let active = self.docks.browser;
        let mut tabs = strip();
        for (page, label) in [
            (Browser::Layers, "图层"),
            (Browser::Controllers, "控制器"),
            (Browser::Motions, "动效"),
        ] {
            tabs = tabs.child(
                tab(label, page == active)
                    .on_click(cx.listener(move |this, _, _, cx| this.switch_browser(page, cx))),
            );
        }
        let dock = div()
            .flex()
            .flex_col()
            .bg(rgb(PANEL))
            .border_t_1()
            .border_color(rgb(BASE))
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(tabs);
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
    pub(super) fn object_dock(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let mut dock = div()
            .flex_none()
            .w(px(if compact {
                284.
            } else {
                self.skin.as_ref().map_or(320., |s| s.right)
            }))
            .bg(rgb(PANEL))
            .relative()
            .when_some(self.skin.as_ref(), |d, s| {
                d.child(s.part("inspector", false).fill())
            })
            .flex()
            .flex_col();
        let Some(doc) = self.ws.doc() else {
            return dock
                .child(heading("属性".into()))
                .child(hint("打开组件后在画布或图层选择对象"));
        };
        let page = self.inspect_page();
        if self.editing.is_some() {
            dock = dock.child(heading("编辑属性".into()));
        } else {
            let mut tabs = strip();
            for p in [
                Inspect::Design,
                Inspect::Items,
                Inspect::Relations,
                Inspect::Gear,
                Inspect::Source,
            ] {
                if p.available(doc) {
                    tabs =
                        tabs.child(tab(p.label(), p == page).on_click(
                            cx.listener(move |this, _, _, cx| this.switch_inspector(p, cx)),
                        ));
                }
            }
            dock = dock.child(tabs);
        }
        let count = doc.selection().len();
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
            dock = dock.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .px_3()
                    .gap_2()
                    .h(px(40.))
                    .child(div().text_color(rgb(ACCENT)).child(kind))
                    .child(div().flex_1().min_w_0().truncate().child(name)),
            );
        }
        if !self.ws.writable() {
            dock = dock.child(hint("主干只读 · 当前分支没有副本"));
        }
        let mut scroll = div()
            .id(gpui::SharedString::from(format!(
                "inspect-{}-{}-{:?}-{}",
                doc.entry,
                doc.node,
                page,
                self.editing.is_some()
            )))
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
            });
        }
        dock.child(scroll)
    }
}

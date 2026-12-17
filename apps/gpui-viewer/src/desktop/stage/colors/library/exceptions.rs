//! Manage saved exceptions by resource identity, independently of the current canvas selection.
use super::{div, px, rgb, Context, Div, Editor, Entity, Focusable, TextInput, Window, KEYS};
use crate::desktop::stage::button;
use crate::workspace::{ThemeException, ThemeExceptions, Workspace};
use gpui::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Present,
    Missing(&'static str),
    Unknown(&'static str),
}
impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Present => "属性存在",
            Self::Missing(s) | Self::Unknown(s) => s,
        }
    }
}
struct Row {
    theme: String,
    key: ThemeException,
    path: String,
    object: String,
    search: String,
    status: Status,
}
struct Object {
    name: String,
    colors: [bool; 3],
}
struct Component {
    path: String,
    objects: Result<BTreeMap<String, Option<Object>>, Status>,
}
fn resolve(ws: &Workspace, pkg: &str, id: &str) -> Component {
    let mut found = ws
        .entries
        .iter()
        .filter(|e| e.component && e.id == id && ws.project.packages[e.package].info.id == pkg);
    let Some(entry) = found.next() else {
        return Component {
            path: format!("{pkg}/{id}"),
            objects: Err(Status::Missing("组件不存在")),
        };
    };
    let path = entry.path.clone();
    if found.next().is_some() {
        return Component {
            path,
            objects: Err(Status::Unknown("组件 ID 重复")),
        };
    }
    let Ok(doc) = ws
        .project
        .load_component(&ws.project.packages[entry.package], id)
    else {
        return Component {
            path,
            objects: Err(Status::Unknown("组件读取失败")),
        };
    };
    let mut objects = BTreeMap::new();
    for el in doc
        .display_elements()
        .into_iter()
        .filter(|e| e.depth == 1 && !e.id.is_empty())
    {
        let colors = KEYS.map(|(k, _)| el.attrs.contains_key(k));
        let name = if el.name.is_empty() { el.kind } else { el.name };
        objects
            .entry(el.id)
            .and_modify(|record| *record = None)
            .or_insert(Some(Object { name, colors }));
    }
    Component {
        path,
        objects: Ok(objects),
    }
}
fn inventory(ws: &Workspace, saved: &ThemeExceptions) -> Vec<Row> {
    let mut cache = BTreeMap::new();
    saved
        .entries()
        .map(|(theme, key)| {
            let (pkg, id, target, field) = key;
            let comp = cache
                .entry((pkg, id))
                .or_insert_with(|| resolve(ws, pkg, id));
            let (i, (_, label)) = KEYS
                .iter()
                .enumerate()
                .find(|(_, (k, _))| *k == field)
                .expect("validated exception key");
            let (name, status) = match &comp.objects {
                Err(status) => ("", *status),
                Ok(objects) => match objects.get(target) {
                    None => ("", Status::Missing("对象不存在")),
                    Some(None) => ("", Status::Unknown("对象 ID 重复")),
                    Some(Some(obj)) => (
                        obj.name.as_str(),
                        if obj.colors[i] {
                            Status::Present
                        } else {
                            Status::Missing("属性已移除")
                        },
                    ),
                },
            };
            let object = format!("{name} [{target}] · {label} ({field})");
            let search = format!(
                "{theme} {} {pkg} {id} {object} {}",
                comp.path,
                status.label()
            )
            .to_lowercase();
            Row {
                theme: theme.into(),
                key: key.clone(),
                path: comp.path.clone(),
                object,
                search,
                status,
            }
        })
        .collect()
}
pub(super) fn inspect_import(
    ws: &Workspace,
    name: &str,
    keys: &[ThemeException],
) -> (Vec<ThemeException>, Vec<String>) {
    let preview = ThemeExceptions::for_preview(name, keys.iter().cloned());
    let mut valid = Vec::new();
    let mut warnings = Vec::new();
    for row in inventory(ws, &preview) {
        if row.status == Status::Present {
            valid.push(row.key);
        } else {
            warnings.push(format!(
                "{} · {} · {}",
                row.path,
                row.object,
                row.status.label()
            ));
        }
    }
    (valid, warnings)
}
const LIMIT: usize = 6;
pub(super) struct Manager {
    pub(super) query: Entity<TextInput>,
    rows: Vec<Row>,
    checked: BTreeSet<usize>,
    invalid: bool,
    page: usize,
    notice: String,
    confirm: bool,
}
impl Manager {
    fn reset(&mut self) {
        self.page = 0;
        self.checked.clear();
        self.confirm = false;
        self.notice.clear();
    }
    fn matches(&self, cx: &gpui::App) -> Vec<usize> {
        let q = self.query.read(cx).content.trim().to_lowercase();
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| {
                ((!self.invalid || matches!(row.status, Status::Missing(_)))
                    && q.split_whitespace().all(|word| row.search.contains(word)))
                .then_some(i)
            })
            .collect()
    }
}
impl Editor {
    fn manager_mut(&mut self) -> Option<&mut Manager> {
        self.preview
            .stage
            .scan
            .as_mut()?
            .library
            .as_mut()?
            .manager
            .as_mut()
    }
    pub(super) fn open_exceptions(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(lib) = self
            .preview
            .stage
            .scan
            .as_mut()
            .and_then(|s| s.library.as_mut())
        else {
            return;
        };
        let rows = inventory(&self.ws, &lib.exceptions);
        let query = cx.new(|cx| TextInput::new("方案、组件、对象、属性或 ID", cx));
        cx.observe(&query, |v, field, cx| {
            if let Some(m) = v.manager_mut().filter(|m| m.query == field) {
                m.reset();
                cx.notify();
            }
        })
        .detach();
        w.focus(&query.focus_handle(cx));
        lib.manager = Some(Manager {
            query,
            rows,
            checked: Default::default(),
            invalid: false,
            page: 0,
            notice: String::new(),
            confirm: false,
        });
        cx.notify();
    }
    fn restore_exceptions(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &mut self.preview.stage.scan else {
            return;
        };
        let Some(lib) = &mut scan.library else {
            return;
        };
        let Some(m) = &mut lib.manager else {
            return;
        };
        let count = m.checked.len();
        if count == 0 {
            return;
        }
        cx.notify();
        if !m.confirm {
            m.confirm = true;
            m.notice.clear();
            return;
        }
        let selected = m.checked.iter().map(|&i| {
            let row = &m.rows[i];
            (row.theme.clone(), row.key.clone())
        });
        match lib.exceptions.restore(&self.ws, selected) {
            Err(e) => {
                m.confirm = false;
                m.notice = e;
            }
            Ok(()) => {
                if let Some(name) = &scan.loaded_theme {
                    scan.exceptions.retain(|&(row, kind)| {
                        let Some(el) = self.ws.doc().and_then(|doc| doc.elements.get(row)) else {
                            return true;
                        };
                        lib.exceptions.contains(
                            name,
                            &ThemeExceptions::key(&self.ws, scan.entry, &el.id, KEYS[kind].0),
                        )
                    });
                }
                m.rows = inventory(&self.ws, &lib.exceptions);
                m.reset();
                m.notice = format!("已恢复 {count} 项，载入主题时将参与换色");
            }
        }
    }
}
pub(super) fn panel(m: &Manager, cx: &mut Context<Editor>) -> Div {
    let visible = m.matches(cx);
    let pages = visible.len().div_ceil(LIMIT).max(1);
    let page = m.page.min(pages - 1);
    let stale = m
        .rows
        .iter()
        .filter(|r| matches!(r.status, Status::Missing(_)))
        .count();
    let unknown = m
        .rows
        .iter()
        .filter(|r| matches!(r.status, Status::Unknown(_)))
        .count();
    let mut header = div()
        .flex()
        .flex_wrap()
        .gap_2()
        .items_center()
        .child("主题例外")
        .child(format!(
            "匹配 {}/{} · 失效 {stale} · 待核对 {unknown}",
            visible.len(),
            m.rows.len()
        ))
        .child(
            button("返回方案库")
                .debug_selector(|| "except-back".into())
                .on_click(cx.listener(|v, _, w, cx| v.toggle_theme_library(w, cx))),
        );
    let mut tools = div()
        .flex()
        .flex_wrap()
        .gap_1()
        .items_center()
        .child(div().w(px(224.)).child(m.query.clone()))
        .child(
            button(if m.invalid {
                "显示全部"
            } else {
                "仅失效"
            })
            .debug_selector(|| "except-invalid".into())
            .on_click(cx.listener(|v, _, _, cx| {
                if let Some(m) = v.manager_mut() {
                    m.invalid = !m.invalid;
                    m.reset();
                    cx.notify();
                }
            })),
        );
    if !visible.is_empty() {
        let all = visible.len() == m.checked.len();
        tools = tools.child(
            button(if all {
                "取消全选"
            } else {
                "全选匹配项"
            })
            .debug_selector(|| "except-all".into())
            .on_click(cx.listener(move |v, _, _, cx| {
                if let Some(m) = v.manager_mut() {
                    m.checked.clear();
                    if !all {
                        m.checked.extend(m.matches(cx));
                    }
                    m.confirm = false;
                    m.notice.clear();
                    cx.notify();
                }
            })),
        );
    }
    if pages > 1 {
        header = header.child(format!("{}/{pages}", page + 1));
        for (label, n) in [
            ("上页", (page + pages - 1) % pages),
            ("下页", (page + 1) % pages),
        ] {
            header = header.child(button(label).on_click(cx.listener(move |v, _, _, cx| {
                if let Some(m) = v.manager_mut() {
                    m.page = n;
                    m.confirm = false;
                    cx.notify();
                }
            })));
        }
    }
    let mut list = div()
        .id(("except-list", page))
        .max_h(px(202.))
        .overflow_y_scroll();
    if visible.is_empty() {
        list = list.child(if m.rows.is_empty() {
            "当前工程分支没有已保存的例外"
        } else {
            "没有匹配的例外"
        });
    }
    for (slot, &i) in visible.iter().skip(page * LIMIT).take(LIMIT).enumerate() {
        let r = &m.rows[i];
        let checked = m.checked.contains(&i);
        let color = match r.status {
            Status::Missing(_) => 0xffac88,
            Status::Unknown(_) => 0xffd17a,
            Status::Present => 0x99d4b2,
        };
        list = list.child(
            div()
                .id(("except-item", i))
                .debug_selector(move || format!("except-item-{slot}"))
                .cursor_pointer()
                .flex()
                .gap_2()
                .items_center()
                .p_1()
                .bg(rgb(if checked { 0x305578 } else { 0x202932 }))
                .hover(|d| d.bg(rgb(0x395a75)))
                .child(if checked { "☑" } else { "☐" })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(format!("{} · {}", r.theme, r.path))
                        .child(r.object.clone()),
                )
                .child(div().text_color(rgb(color)).child(r.status.label()))
                .on_click(cx.listener(move |v, _, _, cx| {
                    if let Some(m) = v.manager_mut() {
                        if !m.checked.insert(i) {
                            m.checked.remove(&i);
                        }
                        m.confirm = false;
                        m.notice.clear();
                        cx.notify();
                    }
                })),
        );
    }
    let mut footer = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(format!("已选 {} 项", m.checked.len()));
    if !m.checked.is_empty() {
        footer = footer.child(
            button(if m.confirm {
                "确认恢复"
            } else {
                "恢复选中"
            })
            .debug_selector(|| "except-restore".into())
            .on_click(cx.listener(|v, _, _, cx| v.restore_exceptions(cx))),
        );
    }
    if m.confirm {
        footer = footer
            .child("将移除选中例外，保留组件原文")
            .child(button("取消").on_click(cx.listener(|v, _, _, cx| {
                if let Some(m) = v.manager_mut() {
                    m.confirm = false;
                    cx.notify();
                }
            })));
    } else {
        footer = footer.child(m.notice.clone());
    }
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .p_2()
        .bg(rgb(0x2d333a))
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .child(header)
        .child(tools)
        .child(list)
        .child(footer)
        .on_key_down(cx.listener(|v, e: &gpui::KeyDownEvent, w, cx| {
            if e.keystroke.key == "escape" {
                v.toggle_theme_library(w, cx);
                cx.stop_propagation();
            }
        }))
}
#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn exception_search(&self) -> Entity<TextInput> {
        self.preview
            .stage
            .scan
            .as_ref()
            .unwrap()
            .library
            .as_ref()
            .unwrap()
            .manager
            .as_ref()
            .unwrap()
            .query
            .clone()
    }
}

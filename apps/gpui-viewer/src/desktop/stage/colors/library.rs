mod exceptions;
mod transfer;
use super::{
    div, palette, px, rgb, Context, Div, Editor, Entity, Focusable, Scan, TextInput, Theme, Window,
    KEYS,
};
use crate::workspace::{ThemeLibrary, ThemeRules};
use gpui::prelude::*;

pub(in crate::desktop::stage) struct Library {
    pub name: Entity<TextInput>,
    exceptions: crate::workspace::ThemeExceptions,
    package: String,
    component: String,
    incoming: Option<transfer::Incoming>,
    manager: Option<exceptions::Manager>,
    saved: ThemeLibrary,
}
fn encode(theme: &Theme) -> ThemeRules {
    theme
        .iter()
        .map(|(&(from, scope), &to)| (from, scope.map(|k| KEYS[k].0.to_owned()), to))
        .collect()
}
pub(super) fn decode(rules: &ThemeRules) -> Theme {
    rules
        .iter()
        .map(|(from, scope, to)| {
            let index = scope.as_ref().map(|key| {
                KEYS.iter()
                    .position(|(k, _)| k == key)
                    .expect("validated theme attribute")
            });
            ((*from, index), *to)
        })
        .collect()
}
impl Editor {
    pub(in crate::desktop) fn toggle_theme_library(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(scan) = &mut self.preview.stage.scan else {
            return;
        };
        scan.error.clear();
        cx.notify();
        if let Some(lib) = &mut scan.library {
            if lib.incoming.take().is_some() {
                w.focus(&self.canvas_focus);
                return;
            }
            if lib.manager.take().is_some() {
                w.focus(&self.canvas_focus);
                return;
            }
        }
        if scan.library.take().is_some() {
            w.focus(&self.canvas_focus);
            return;
        }
        match ThemeLibrary::load(&self.ws) {
            Err(err) => scan.error = err,
            Ok(saved) => {
                let name = cx.new(|cx| TextInput::new("输入方案名称", cx));
                w.focus(&name.focus_handle(cx));
                let exceptions = match crate::workspace::ThemeExceptions::load(&self.ws) {
                    Ok(data) => data,
                    Err(err) => {
                        scan.error = err;
                        w.focus(&self.canvas_focus);
                        return;
                    }
                };
                let entry = &self.ws.entries[scan.entry];
                scan.library = Some(Library {
                    name,
                    incoming: None,
                    manager: None,
                    saved,
                    exceptions,
                    package: self.ws.project.packages[entry.package].info.id.clone(),
                    component: entry.id.clone(),
                });
            }
        }
    }
    fn save_theme(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(scan) = &mut self.preview.stage.scan else {
            return;
        };
        let Some(theme) = scan.active_theme(cx, None).filter(|r| !r.is_empty()) else {
            return;
        };
        let Some(lib) = &mut scan.library else {
            return;
        };
        let name = lib.name.read(cx).content.trim().to_owned();
        match lib.saved.save(&self.ws, &name, encode(&theme)) {
            Ok(()) => {
                scan.error.clear();
                self.status = format!("已保存主题方案「{name}」");
                lib.name.update(cx, |f, cx| f.set(String::new(), cx));
            }
            Err(err) => {
                scan.error = err;
                w.focus(&lib.name.focus_handle(cx));
            }
        }
        cx.notify();
    }
}
pub(super) fn panel(scan: &Scan, lib: &Library, cx: &mut Context<Editor>) -> Div {
    if let Some(p) = &lib.incoming {
        return transfer::panel(scan, lib, p, cx);
    }
    if let Some(m) = &lib.manager {
        return exceptions::panel(m, cx);
    }
    let mut head = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child("主题方案 · 当前工程分支");
    head = head.child(
        super::super::button("例外管理")
            .debug_selector(|| "theme-exceptions".into())
            .on_click(cx.listener(|v, _, w, cx| v.open_exceptions(w, cx))),
    );
    head = head.child(
        super::super::button("导入 JSON")
            .debug_selector(|| "theme-import".into())
            .on_click(cx.listener(|v, _, _, cx| v.theme_file(None, cx))),
    );
    let can_save = scan.active_theme(cx, None).is_some_and(|r| !r.is_empty());
    if can_save {
        head = head.child(div().w(px(156.)).child(lib.name.clone())).child(
            super::super::button("保存当前方案")
                .debug_selector(|| "theme-save".into())
                .on_click(cx.listener(|this, _, w, cx| this.save_theme(w, cx))),
        );
    }
    head = head.child(
        super::super::button("返回配色")
            .debug_selector(|| "theme-back".into())
            .on_click(cx.listener(|this, _, w, cx| this.toggle_theme_library(w, cx))),
    );
    let mut list = div()
        .id("theme-library-list")
        .max_h(px(150.))
        .overflow_y_scroll();
    if lib.saved.entries().next().is_none() {
        list = list.child("暂无方案。在组件配色中设置替换规则，再打开方案库保存。");
    }
    for (i, (name, rules)) in lib.saved.entries().enumerate() {
        let theme = decode(rules);
        let excluded: std::collections::BTreeSet<_> = scan
            .uses
            .values()
            .flatten()
            .filter_map(|u| {
                let key = (
                    lib.package.clone(),
                    lib.component.clone(),
                    u.id.clone(),
                    KEYS[u.kind].0.to_string(),
                );
                lib.exceptions
                    .contains(name, &key)
                    .then_some((u.row, u.kind))
            })
            .collect();
        let hits = scan.replacements_except(&theme, &excluded).count();
        let title = name.clone();
        let mut row = div()
            .id(("saved-theme", i))
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .child(div().flex_1().min_w_0().truncate().child(name.clone()));
        for (_, _, to) in rules.iter().take(3) {
            row = row.child(palette::chip(*to));
        }
        row = row.child(format!("{} 条 · 匹配 {hits} 处", theme.len()));
        let export_name = name.clone();
        row = row.child(
            super::super::button("导出 JSON")
                .debug_selector(move || format!("theme-export-{i}"))
                .on_click(cx.listener(move |v, _, _, cx| v.theme_file(Some(&export_name), cx))),
        );
        if hits > 0 {
            row = row.child(
                super::super::button("载入预览")
                    .debug_selector(move || format!("theme-load-{i}"))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        let Some(scan) = &mut this.preview.stage.scan else {
                            return;
                        };
                        if !scan.current(&this.ws) {
                            return;
                        }
                        scan.source = None;
                        scan.filter = None;
                        scan.loaded_theme = Some(title.clone());
                        scan.exceptions = excluded.clone();
                        scan.rules = theme.clone();
                        scan.error.clear();
                        scan.library = None;
                        this.status = format!("预览「{title}」· 匹配 {hits} 处");
                        w.focus(&this.canvas_focus);
                        cx.notify();
                    })),
            );
        } else {
            row = row.child(div().text_color(rgb(0xb9b9b9)).child("无可替换项"));
        }
        list = list.child(row);
    }
    div()
        .flex()
        .flex_none()
        .flex_col()
        .gap_1()
        .py_1()
        .px_2()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a))
        .child(head)
        .child(list)
        .child(
            div()
                .text_color(rgb(0xbacbdc))
                .child("载入将替换面板中的规则，确认应用后才修改组件。"),
        )
        .when(!scan.error.is_empty(), |d| {
            d.child(div().text_color(rgb(0xffae8c)).child(scan.error.clone()))
        })
        .on_key_down(cx.listener(move |this, e: &gpui::KeyDownEvent, w, cx| {
            if !e.is_held && e.keystroke.key == "escape" {
                this.toggle_theme_library(w, cx);
                cx.stop_propagation();
            } else if can_save && !e.is_held && e.keystroke.key == "enter" {
                this.save_theme(w, cx);
                cx.stop_propagation();
            }
        }))
}

//! Organize local grid checkpoints. Names are metadata, never filenames or resource IDs.
use super::*;
use std::time::UNIX_EPOCH;

#[derive(Clone, Copy, Default, PartialEq)]
enum Filter {
    #[default]
    All,
    Manual,
    Auto,
    Conflict,
}
pub(super) struct Tools {
    query: Entity<TextInput>,
    filter: Filter,
    action: Option<Action>,
}
struct Action {
    index: usize,
    name: Option<Entity<TextInput>>,
    error: String,
}
fn field(hint: &'static str, cx: &mut Context<Editor>) -> Entity<TextInput> {
    let field = cx.new(|cx| TextInput::new(hint, cx));
    cx.observe(&field, |_, _, cx| cx.notify()).detach();
    field
}
impl Tools {
    pub(super) fn new(cx: &mut Context<Editor>) -> Self {
        Self {
            query: field("搜索任务名、图片路径或包 ID", cx),
            filter: Filter::All,
            action: None,
        }
    }
    pub(super) fn visible(&self, r: &TaskRow, cx: &App) -> bool {
        let kind = match self.filter {
            Filter::All => true,
            Filter::Auto => r.automatic(),
            Filter::Manual => !r.automatic(),
            Filter::Conflict => r.conflict.is_some(),
        };
        kind && self
            .query
            .read(cx)
            .content
            .split_whitespace()
            .all(|term| r.search.contains(&term.to_lowercase()))
    }
    pub(super) fn bar(&self, cx: &mut Context<Editor>) -> Div {
        let mut bar = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_wrap()
            .child(div().w(px(260.)).child(self.query.clone()));
        for (id, title, filter) in [
            ("all", "全部", Filter::All),
            ("manual", "手动草稿", Filter::Manual),
            ("auto", "自动恢复", Filter::Auto),
            ("conflict", "有冲突", Filter::Conflict),
        ] {
            bar = bar.child(
                button(title)
                    .debug_selector(move || format!("draft-filter-{id}"))
                    .when(self.filter == filter, |b| b.bg(rgb(0x37668c)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Some(m) = &mut s.grid_manager {
                            m.tools.filter = filter;
                            cx.notify();
                        }
                    })),
            );
        }
        bar
    }
}
impl TaskRow {
    fn automatic(&self) -> bool {
        self.scope.starts_with("auto-")
    }
    pub(super) fn index_task(&mut self) {
        let mut terms = format!(
            "{} {} {} {}",
            self.value["title"].as_str().unwrap_or_default(),
            self.package,
            self.label,
            self.summary
        );
        if let Some(items) = self.value["rows"].as_array() {
            for item in items {
                if let Some(path) = item[0][1].as_str() {
                    terms.push(' ');
                    terms.push_str(path);
                }
            }
        }
        self.search = terms.to_lowercase();
    }
    pub(super) fn title(&self) -> String {
        match self.value["title"].as_str() {
            Some(t) => format!("{t}  ·  {}", self.label),
            None => self.label.clone(),
        }
    }
    pub(super) fn modified_label(&self) -> String {
        let Some(t) = self
            .modified
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        else {
            return "修改时间未知".into();
        };
        let secs = t.as_secs();
        let days = secs / 86400;
        // Gregorian 400-year eras, counting from March; show UTC independently of machine locale.
        let z = days + 719468;
        let era = z / 146097;
        let day = z % 146097;
        let y = (day - day / 1460 + day / 36524 - day / 146096) / 365;
        let doy = day - (365 * y + y / 4 - y / 100);
        let mp = (5 * doy + 2) / 153;
        let date = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = era * 400 + y + u64::from(month <= 2);
        format!(
            "修改于 {year:04}-{month:02}-{date:02} {:02}:{:02} UTC",
            secs / 3600 % 24,
            secs / 60 % 60
        )
    }
    pub(super) fn actions(&self, i: usize, cx: &mut Context<Editor>) -> Div {
        let mut actions = div().flex().gap_2();
        for (delete, label) in [(false, "命名"), (true, "清理")] {
            if delete && !self.automatic() {
                continue;
            }
            actions = actions.child(
                button(label)
                    .id((
                        if delete {
                            "draft-remove"
                        } else {
                            "draft-title"
                        },
                        i,
                    ))
                    .debug_selector(move || {
                        format!("draft-{}-{i}", if delete { "remove" } else { "title" })
                    })
                    .on_click(cx.listener(move |s, _, w, cx| {
                        let Some(m) = s.grid_manager.as_mut().filter(|m| m.worker.is_none()) else {
                            return;
                        };
                        let name = if delete {
                            w.focus(&s.canvas_focus);
                            None
                        } else {
                            let input = field("任务名（1–48 个字符）", cx);
                            let title = m.rows[i].value["title"]
                                .as_str()
                                .unwrap_or_default()
                                .to_string();
                            input.update(cx, |v, cx| v.set(title, cx));
                            w.focus(&input.focus_handle(cx));
                            Some(input)
                        };
                        m.tools.action = Some(Action {
                            index: i,
                            name,
                            error: String::new(),
                        });
                        cx.notify();
                    })),
            );
        }
        actions
    }
}
impl Editor {
    fn finish_task_action(&mut self, accept: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.grid_manager.as_mut() else {
            return;
        };
        let Some(mut a) = m.tools.action.take() else {
            return;
        };
        if accept {
            let r = &m.rows[a.index];
            let outcome = (|| -> Result<(), String> {
                if let Some(input) = &a.name {
                    let name = input.read(cx).content.to_string();
                    if NineLibrary::check_name(&name).is_err() {
                        return Err("任务名须为 1–48 个字符，首尾不能有空白".into());
                    }
                    if m.rows
                        .iter()
                        .enumerate()
                        .any(|(i, row)| i != a.index && row.value["title"].as_str() == Some(&name))
                    {
                        return Err("已有同名任务，请更换名称".into());
                    }
                    let mut updated = r.value.clone();
                    let obj = updated.as_object_mut().ok_or("草稿格式异常，无法命名")?;
                    obj.insert("title".into(), Value::String(name));
                    self.ws.store_grid_draft(
                        &r.package,
                        &r.scope,
                        &Some(r.value.clone()),
                        &updated,
                    )?;
                } else {
                    if !r.automatic() {
                        return Err("只能清理自动恢复点".into());
                    }
                    self.ws
                        .finish_grid_recovery(&r.package, &r.scope, &Some(r.value.clone()))?;
                }
                Ok(())
            })();
            if let Err(e) = outcome {
                a.error = e;
                m.tools.action = Some(a);
                cx.notify();
                return;
            }
            self.open_grid_manager(w, cx);
        } else {
            w.focus(&self.canvas_focus);
            cx.notify();
        }
    }
    pub(super) fn task_action_view(&self, m: &Manager, cx: &mut Context<Self>) -> Option<Div> {
        let a = m.tools.action.as_ref()?;
        let r = &m.rows[a.index];
        let deleting = a.name.is_none();
        let mut panel = div()
            .size_full()
            .track_focus(&self.canvas_focus)
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .bg(rgb(0x292c32))
            .text_color(rgb(0xe2e6eb))
            .text_sm()
            .capture_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    s.finish_task_action(false, w, cx);
                    cx.stop_propagation();
                }
            }))
            .child(if deleting {
                "清理自动恢复点"
            } else {
                "命名九宫格任务"
            })
            .child(r.title())
            .child(r.summary.clone())
            .child(r.modified_label());
        if let Some(name) = &a.name {
            panel = panel.child(div().w(px(320.)).child(name.clone()));
        } else {
            panel = panel.child(
                div()
                    .text_color(rgb(0xffbe82))
                    .child("删除此自动恢复点后无法撤销。手动草稿与工程图片将保留。"),
            );
        }
        Some(
            panel
                .child(div().text_color(rgb(0xffbe82)).child(a.error.clone()))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            button("取消")
                                .debug_selector(|| "draft-action-cancel".into())
                                .on_click(
                                    cx.listener(|s, _, w, cx| s.finish_task_action(false, w, cx)),
                                ),
                        )
                        .child(
                            primary(if deleting {
                                "确认删除"
                            } else {
                                "保存名称"
                            })
                            .debug_selector(|| "draft-action-accept".into())
                            .on_click(cx.listener(|s, _, w, cx| s.finish_task_action(true, w, cx))),
                        ),
                ),
        )
    }
    #[cfg(test)]
    pub(in crate::desktop) fn task_field(&self) -> Entity<TextInput> {
        let t = &self.grid_manager.as_ref().unwrap().tools;
        t.action
            .as_ref()
            .and_then(|a| a.name.clone())
            .unwrap_or_else(|| t.query.clone())
    }
    #[cfg(test)]
    pub(in crate::desktop) fn visible_tasks(&self, cx: &App) -> Vec<usize> {
        let m = self.grid_manager.as_ref().unwrap();
        m.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| m.tools.visible(r, cx))
            .map(|(i, _)| i)
            .collect()
    }
}

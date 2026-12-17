use super::{div, px, rgb, Context, Div, Editor};
use crate::{
    input::TextInput,
    workspace::{StyleBrush, StyleLibrary},
};
use gpui::{prelude::*, Entity, Focusable, Window};

pub(super) struct Presets {
    pub library: StyleLibrary,
    pub edit: Option<Form>,
    message: String,
}
pub(super) struct Form {
    original: Option<String>,
    pub name: Entity<TextInput>,
    pub fields: Vec<(&'static str, &'static str, Entity<TextInput>)>,
}
impl Form {
    fn new(brush: &StyleBrush, original: Option<String>, cx: &mut Context<Editor>) -> Self {
        let mut input = |value: &str| {
            let f = cx.new(|cx| TextInput::new("", cx));
            f.update(cx, |f, cx| f.set(value.to_owned(), cx));
            f
        };
        let name = input(original.as_deref().unwrap_or(&brush.source));
        let fields = brush
            .fields
            .iter()
            .filter(|f| f.enabled)
            .map(|f| (f.key, f.label, input(&f.value)))
            .collect();
        Self {
            original,
            name,
            fields,
        }
    }
}
impl Editor {
    pub(in crate::desktop) fn toggle_presets(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        if stage.presets.take().is_none() {
            match StyleLibrary::load(&self.ws) {
                Ok(library) => {
                    stage.presets = Some(Presets {
                        library,
                        edit: None,
                        message: String::new(),
                    })
                }
                Err(err) => self.status = err,
            }
        }
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn edit_preset(&mut self, name: Option<String>, w: &mut Window, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        let Some(panel) = &mut stage.presets else {
            return;
        };
        let picked = if let Some(name) = &name {
            panel.library.get(name).ok()
        } else {
            None
        };
        let Some(brush) = picked.as_ref().or(stage.brush.as_ref()) else {
            return;
        };
        let form = Form::new(brush, name, cx);
        if form.fields.is_empty() {
            panel.message = "请至少勾选一项格式刷属性".into();
            cx.notify();
            return;
        }
        w.focus(&form.name.focus_handle(cx));
        panel.message.clear();
        panel.edit = Some(form);
        cx.notify();
    }
    fn finish_preset(&mut self, save: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(panel) = &mut self.preview.stage.presets else {
            return;
        };
        let Some(form) = &panel.edit else {
            return;
        };
        if save {
            let name = form.name.read(cx).content.trim().to_owned();
            let values = form
                .fields
                .iter()
                .map(|(key, _, input)| (key.to_string(), input.read(cx).content.trim().to_owned()))
                .collect();
            if let Err(err) = panel
                .library
                .save(&self.ws, form.original.as_deref(), &name, values)
            {
                panel.message = err;
                cx.notify();
                return;
            }
            self.status = format!("已保存预设「{name}」");
        }
        panel.message.clear();
        panel.edit = None;
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn use_preset(&mut self, name: &str, as_brush: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        let Some(panel) = &mut stage.presets else {
            return;
        };
        let Ok(brush) = panel.library.get(name) else {
            return;
        };
        if as_brush {
            stage.brush = Some(brush);
            stage.hand_tool = false;
            stage.end_measure();
        } else {
            match self.ws.paint_style(&brush, None) {
                Ok(n) => self.status = format!("已应用「{name}」到 {n} 个对象"),
                Err(err) => {
                    panel.message = err;
                    cx.notify();
                    return;
                }
            }
        }
        stage.presets = None;
        w.focus(&self.canvas_focus);
        cx.notify();
    }
}
pub(super) fn panel(state: &Presets, has_brush: bool, cx: &mut Context<Editor>) -> Div {
    let mut root = div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .px_2()
        .py_1()
        .text_xs()
        .bg(rgb(0x252d35))
        .text_color(rgb(0xe4ecf4));
    if let Some(form) = &state.edit {
        let mut fields = div().flex().flex_wrap().gap_2().items_center();
        for (key, label, field) in &form.fields {
            fields = fields.child(
                div()
                    .flex()
                    .gap_1()
                    .items_center()
                    .child(*label)
                    .child(div().w(px(96.)).child(field.clone()))
                    .when(matches!(*key, "color" | "lineColor" | "fillColor"), |d| {
                        let field = field.clone();
                        let key = *key;
                        d.child(
                            div()
                                .id(key)
                                .px_1()
                                .py_1()
                                .bg(rgb(0x34566b))
                                .cursor_pointer()
                                .child("调色")
                                .debug_selector(move || format!("preset-palette-{key}"))
                                .on_click(cx.listener(move |this, _, w, cx| {
                                    this.open_palette(
                                        super::palette::Target::Field(field.clone()),
                                        w,
                                        cx,
                                    )
                                })),
                        )
                    }),
            );
        }
        root = root
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .items_center()
                    .child("预设名")
                    .child(div().w(px(150.)).child(form.name.clone()))
                    .child(
                        super::button("保存预设")
                            .debug_selector(|| "preset-save".to_string())
                            .on_click(
                                cx.listener(|this, _, w, cx| this.finish_preset(true, w, cx)),
                            ),
                    )
                    .child(
                        super::button("取消编辑").on_click(
                            cx.listener(|this, _, w, cx| this.finish_preset(false, w, cx)),
                        ),
                    ),
            )
            .child(fields)
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
                if matches!(e.keystroke.key.as_str(), "escape" | "enter") {
                    if !e.is_held {
                        this.finish_preset(e.keystroke.key == "enter", w, cx);
                    }
                    cx.stop_propagation();
                }
            }));
    } else {
        root = root.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .items_center()
                .child("样式预设 · 当前工程分支")
                .when(has_brush, |d| {
                    d.child(
                        super::button("保存勾选样式")
                            .debug_selector(|| "preset-new".into())
                            .on_click(cx.listener(|this, _, w, cx| this.edit_preset(None, w, cx))),
                    )
                })
                .child(
                    super::button("关闭 Esc")
                        .on_click(cx.listener(|this, _, w, cx| this.toggle_presets(w, cx))),
                ),
        );
        let mut list = div()
            .id("style-presets")
            .max_h(px(140.))
            .overflow_y_scroll();
        if state.library.names().next().is_none() {
            list = list.child("暂无预设。单选对象按 Shift+B 拾取样式，再保存勾选项。");
        }
        for (i, name) in state.library.names().enumerate() {
            let Ok(brush) = state.library.get(name) else {
                continue;
            };
            let details = brush
                .fields
                .iter()
                .map(|f| format!("{} {}", f.label, f.value))
                .collect::<Vec<_>>()
                .join(" · ");
            let (apply, pick, edit) = (name.clone(), name.clone(), name.clone());
            list = list.child(
                div()
                    .id(("preset", i))
                    .flex()
                    .items_center()
                    .gap_1()
                    .py_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(name.clone())
                            .child(div().text_color(rgb(0xbacbdc)).child(details)),
                    )
                    .child(
                        super::button("应用")
                            .debug_selector(move || format!("preset-apply-{i}"))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.use_preset(&apply, false, w, cx)
                            })),
                    )
                    .child(
                        super::button("载入格式刷")
                            .debug_selector(move || format!("preset-brush-{i}"))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.use_preset(&pick, true, w, cx)
                            })),
                    )
                    .child(
                        super::button("编辑")
                            .debug_selector(move || format!("preset-edit-{i}"))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.edit_preset(Some(edit.clone()), w, cx)
                            })),
                    ),
            );
        }
        root = root.child(list);
    }
    root.when(!state.message.is_empty(), |d| {
        d.child(div().text_color(rgb(0xffb394)).child(state.message.clone()))
    })
}

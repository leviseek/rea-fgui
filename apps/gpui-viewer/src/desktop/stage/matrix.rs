use super::{div, px, rgb, Context, Div, Editor, Stage};
use crate::{
    input::TextInput,
    workspace::{ArrayStart, Matrix, MoveStart, Workspace},
};
use gpui::{prelude::*, Entity, Focusable, Window};

enum Source {
    Arrange(MoveStart),
    Array(Box<ArrayStart>),
}
impl Source {
    fn current(&self, ws: &Workspace) -> bool {
        match self {
            Self::Arrange(start) => start.matrix_current(ws),
            Self::Array(start) => start.current(ws),
        }
    }
    fn copying(&self) -> bool {
        matches!(self, Self::Array(_))
    }
}
pub(super) struct MatrixInput {
    pub fields: [Entity<TextInput>; 4],
    spec: Matrix,
    start: Source,
    error: Option<String>,
}
impl MatrixInput {
    fn settings(&self, cx: &Context<Editor>) -> Result<Matrix, String> {
        let value = |index: usize| self.fields[index].read(cx).content.trim();
        let count = |i| value(i).parse::<usize>().map_err(|_| "请输入正整数行列数");
        let gap = |i| value(i).parse::<i32>().map_err(|_| "请输入整数间距");
        let cols = count(0)?;
        let rows = match &self.start {
            Source::Arrange(start) if self.spec.table => {
                if cols == 0 {
                    return Err("列数须为正整数".into());
                }
                start.selection_count().div_ceil(cols)
            }
            _ => count(1)?,
        };
        Ok(Matrix {
            counts: [cols, rows],
            gaps: [gap(2)?, gap(3)?],
            ..self.spec
        })
    }
}
impl Stage {
    pub(in crate::desktop) fn matrix_settings(
        &mut self,
        ws: &Workspace,
        cx: &Context<Editor>,
    ) -> Option<super::super::LiveKey> {
        let input = self.matrix_input.as_mut()?;
        if !input.start.current(ws) {
            self.matrix_input = None;
            return None;
        }
        match input.settings(cx) {
            Ok(spec) => Some(if input.start.copying() {
                super::super::LiveKey::Array(spec)
            } else {
                super::super::LiveKey::Matrix(spec)
            }),
            Err(e) => {
                input.error = Some(e);
                None
            }
        }
    }
    pub(in crate::desktop) fn matrix_preview(
        &mut self,
        spec: Matrix,
    ) -> Result<Vec<fgui_model::SetOp>, String> {
        let input = self.matrix_input.as_mut().ok_or("矩阵排列已关闭")?;
        input.error = None;
        let Source::Arrange(start) = &input.start else {
            return Err("请选择矩阵排列".into());
        };
        start.matrix_changes(&self.hits, spec)
    }
    pub(in crate::desktop) fn array_preview(
        &mut self,
        ws: &Workspace,
        spec: Matrix,
    ) -> Result<&fgui_model::Component, String> {
        let input = self.matrix_input.as_mut().ok_or("阵列复制已关闭")?;
        input.error = None;
        let Source::Array(start) = &mut input.start else {
            return Err("请选择阵列复制".into());
        };
        start.prepare(ws, spec)
    }
    pub(in crate::desktop) fn matrix_error(&mut self, error: String) {
        if let Some(input) = &mut self.matrix_input {
            input.error = Some(error);
        }
    }
}
impl Editor {
    pub(in crate::desktop) fn start_matrix(
        &mut self,
        copying: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_matrix(copying, false, w, cx);
    }
    pub(in crate::desktop) fn start_table(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.open_matrix(false, true, w, cx);
    }
    fn open_matrix(&mut self, copying: bool, table: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        let source = if copying {
            self.ws
                .begin_array(&stage.hits)
                .map(|a| Source::Array(Box::new(a)))
        } else {
            self.ws.begin_matrix(&stage.hits).map(Source::Arrange)
        };
        let start = match source {
            Ok(v) => v,
            Err(err) => {
                self.status = err;
                cx.notify();
                return;
            }
        };
        let spec = match &start {
            Source::Arrange(m) if table => match m.table_defaults(&stage.hits) {
                Ok(spec) => spec,
                Err(err) => {
                    self.status = err;
                    cx.notify();
                    return;
                }
            },
            Source::Arrange(m) => Matrix::square(m.selection_count()),
            Source::Array(_) => Matrix::square(2),
        };
        let fields = [
            spec.counts[0] as i32,
            spec.counts[1] as i32,
            spec.gaps[0],
            spec.gaps[1],
        ]
        .map(|n| {
            let field = cx.new(|cx| TextInput::new("整数", cx));
            field.update(cx, |f, cx| f.set(n.to_string(), cx));
            cx.observe(&field, |_, _, cx| cx.notify()).detach();
            field
        });
        stage.gap_input = None;
        stage.grid_input = None;
        stage.zoom_input = None;
        stage.hover = None;
        w.focus(&fields[0].focus_handle(cx));
        stage.matrix_input = Some(MatrixInput {
            fields,
            spec,
            start,
            error: None,
        });
        self.status.clear();
        cx.notify();
    }
    pub(super) fn finish_matrix(&mut self, apply: bool, w: &mut Window, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        let Some(input) = &mut stage.matrix_input else {
            return;
        };
        if apply {
            let result = input.settings(cx).and_then(|spec| {
                let key = if input.start.copying() {
                    super::super::LiveKey::Array(spec)
                } else {
                    super::super::LiveKey::Matrix(spec)
                };
                if self.preview.live.as_ref().map(|l| &l.key) != Some(&key) {
                    return Err(input
                        .error
                        .clone()
                        .unwrap_or_else(|| "请等待画布预览更新".into()));
                }
                match &input.start {
                    Source::Arrange(start) => self.ws.finish_matrix(start, &stage.hits, spec),
                    Source::Array(start) => self.ws.finish_array(start, spec),
                }
            });
            if let Err(err) = result {
                input.error = Some(err);
                cx.notify();
                return;
            }
            self.status = if input.spec.table {
                "已应用表格排列"
            } else if input.start.copying() {
                "已完成阵列复制"
            } else {
                "已应用矩阵排列"
            }
            .into();
        }
        stage.matrix_input = None;
        w.focus(&self.canvas_focus);
        cx.notify();
    }
}
#[derive(Clone, Copy)]
enum Choice {
    Flow(bool),
    Align(usize, u8),
}
pub(super) fn panel(input: &MatrixInput, cx: &mut Context<Editor>) -> Div {
    let copying = input.start.copying();
    let mut bar = div().flex().flex_wrap().items_center().gap_1();
    for (label, field) in ["列", "行", "列距", "行距"].into_iter().zip(&input.fields) {
        if input.spec.table && label == "行" {
            continue;
        }
        bar = bar.child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(label)
                .child(div().w(px(58.)).child(field.clone())),
        );
    }
    let mut options = div().flex().flex_wrap().gap_1().items_center();
    for (id, label, choice) in [
        ("matrix-row", "逐行", Choice::Flow(false)),
        ("matrix-column", "逐列", Choice::Flow(true)),
        ("matrix-left", "左", Choice::Align(0, 0)),
        ("matrix-center", "居中", Choice::Align(0, 1)),
        ("matrix-right", "右", Choice::Align(0, 2)),
        ("matrix-top", "顶", Choice::Align(1, 0)),
        ("matrix-middle", "居中", Choice::Align(1, 1)),
        ("matrix-bottom", "底", Choice::Align(1, 2)),
    ] {
        if input.spec.table || copying && matches!(choice, Choice::Align(..)) {
            continue;
        }
        let active = match choice {
            Choice::Flow(col) => input.spec.column_first == col,
            Choice::Align(i, n) => input.spec.align[i] == n,
        };
        if matches!(choice, Choice::Align(_, 0)) {
            options = options.child(div().ml_1().child(if id == "matrix-left" {
                "水平"
            } else {
                "垂直"
            }));
        }
        options = options.child(
            div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .cursor_pointer()
                .rounded_sm()
                .px_2()
                .py_1()
                .bg(rgb(if active { 0x335e84 } else { 0x454545 }))
                .hover(|d| d.bg(rgb(0x456780)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    if let Some(input) = &mut this.preview.stage.matrix_input {
                        match choice {
                            Choice::Flow(col) => input.spec.column_first = col,
                            Choice::Align(i, n) => input.spec.align[i] = n,
                        }
                        w.focus(&input.fields[0].focus_handle(cx));
                        cx.notify();
                    }
                })),
        );
    }
    div()
        .flex()
        .flex_none()
        .flex_col()
        .gap_1()
        .px_2()
        .py_1()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a))
        .child(bar.child("px"))
        .child(options.when(copying, |d| {
            d.child("复制顺序 · 行列数含原件，按选区整体外框计算间距")
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    super::button(if copying {
                        "应用复制"
                    } else if input.spec.table {
                        "排列表格"
                    } else {
                        "应用矩阵"
                    })
                    .on_click(cx.listener(|this, _, w, cx| this.finish_matrix(true, w, cx))),
                )
                .child(
                    super::button("取消")
                        .on_click(cx.listener(|this, _, w, cx| this.finish_matrix(false, w, cx))),
                )
                .child(
                    div()
                        .text_color(rgb(if input.error.is_some() {
                            0xffad89
                        } else {
                            0xbacbdc
                        }))
                        .child(input.error.clone().unwrap_or_else(|| {
                            if copying {
                                let count = input
                                    .settings(cx)
                                    .map(|s| {
                                        s.counts[0].saturating_mul(s.counts[1]).saturating_sub(1)
                                    })
                                    .unwrap_or(0);
                                format!("新增 {count} 份 · Enter 应用 / Esc 取消")
                            } else {
                                if input.spec.table {
                                    "预览 · 按实际尺寸逐行排列 · Enter 应用 / Esc 取消".into()
                                } else {
                                    "预览 · 间距按最大单元格计算 · Enter 应用 / Esc 取消".into()
                                }
                            }
                        })),
                ),
        )
        .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
            if matches!(e.keystroke.key.as_str(), "enter" | "escape") {
                if !e.is_held {
                    this.finish_matrix(e.keystroke.key == "enter", w, cx);
                }
                cx.stop_propagation();
            }
        }))
}

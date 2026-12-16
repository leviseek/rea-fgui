use super::*;

impl Editor {
    pub(super) fn start_extract(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.ws.extraction_preview() {
            Ok((name, folder, [width, height])) => {
                self.extract_name
                    .update(cx, |field, cx| field.set(name, cx));
                self.extracting =
                    Some((format!("{width} × {height}   ·   {folder}"), String::new()));
                window.focus(&self.extract_name.focus_handle(cx));
            }
            Err(err) => self.status = err,
        }
        cx.notify();
    }
    fn finish_extract(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.extracting.is_none() {
            return;
        }
        if confirm {
            let name = self.extract_name.read(cx).content.to_string();
            match self.ws.extract_component(&name) {
                Ok(path) => self.status = format!("已创建 {path}，请保存父组件"),
                Err(err) => {
                    if let Some((_, msg)) = &mut self.extracting {
                        *msg = err;
                    }
                    window.focus(&self.extract_name.focus_handle(cx));
                    cx.notify();
                    return;
                }
            }
        }
        self.extracting = None;
        window.focus(&self.canvas_focus);
        cx.notify();
    }
    pub(super) fn extract_dialog(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (info, error) = self.extracting.as_ref().unwrap();
        let action =
            |id: &'static str, label: &'static str, confirm: bool, cx: &mut Context<Self>| {
                div()
                    .id(id)
                    .debug_selector(|| id.to_owned())
                    .cursor_pointer()
                    .px_3()
                    .py_1()
                    .rounded_sm()
                    .bg(rgb(if confirm { 0x356791 } else { 0x484848 }))
                    .hover(|s| s.bg(rgb(0x457ba5)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.finish_extract(confirm, window, cx)
                    }))
            };
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::rgba(0x00000070))
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, window, cx| {
                if matches!(e.keystroke.key.as_str(), "escape" | "enter") {
                    this.finish_extract(e.keystroke.key == "enter", window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .w(px(404.))
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .bg(rgb(workbench::PANEL))
                    .text_color(rgb(workbench::INK))
                    .text_sm()
                    .rounded_md()
                    .shadow_lg()
                    .child("创建组件")
                    .child(div().text_xs().child("组件名称"))
                    .child(self.extract_name.clone())
                    .child(div().text_xs().child(info.clone()))
                    .child(
                        div()
                            .text_xs()
                            .child("子组件立即保存。撤销只恢复父组件中的原对象。"),
                    )
                    .when(!error.is_empty(), |d| {
                        d.child(div().text_color(rgb(0xffb89a)).child(error.clone()))
                    })
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .justify_end()
                            .child(action("extract-cancel", "取消", false, cx))
                            .child(action("extract-confirm", "创建", true, cx)),
                    ),
            )
    }
}

//! GPUI input overlays follow the same clipped canvas rectangles as runtime controls.
use super::*;
impl Runtime {
    pub(super) fn init_fields(&mut self, cx: &mut Context<Editor>) {
        let Some(list) = self
            .base
            .doc
            .root
            .children_mut()
            .find(|e| e.name == "displayList")
        else {
            return;
        };
        for (i, el) in list.children_mut().enumerate() {
            let yes = |key: &str| matches!(el.attr(key), Some("1" | "true"));
            if !(el.name == "inputtext" || el.name == "text" && yes("input")) {
                continue;
            }
            let password = yes("password");
            let prompt = el.attr("prompt").unwrap_or_default().to_owned();
            let text = el.attr("text").unwrap_or_default().to_owned();
            let limit = el
                .attr("maxLength")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let readonly = ["editable", "touchable"]
                .iter()
                .any(|key| matches!(el.attr(key), Some("false" | "0")))
                || yes("grayed");
            el.name = "text".into();
            if readonly {
                if password {
                    el.set_attr("text", &"•".repeat(text.chars().count()));
                }
                continue;
            }
            el.set_attr("text", "");
            el.set_attr("autoSize", "none");
            self.field_indices.push(i);
            self.fields
                .push(cx.new(|cx| TextInput::preview_field(prompt, text, password, limit, cx)));
        }
    }
    pub(super) fn field_layer(
        &self,
        mut pane: Stateful<Div>,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Stateful<Div> {
        if self.fields.is_empty() {
            return pane;
        }
        let bounds = self.bounds.get();
        let (vw, vh) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let [w, h] = self.size;
        let scale = (vw / w).min(vh / h);
        if !scale.is_finite() || scale <= 0. {
            return pane;
        }
        let mut visible = Vec::new();
        for (index, field) in self.field_indices.iter().zip(&self.fields) {
            let Some([x, y, width, height]) = self.hits.rect(*index) else {
                continue;
            };
            let focus = field.focus_handle(cx);
            let active = focus.is_focused(window);
            visible.push(focus);
            pane = pane.child(
                div()
                    .absolute()
                    .left(px((vw - w * scale) * 0.5 + x as f32 * scale))
                    .top(px((vh - h * scale) * 0.5 + y as f32 * scale))
                    .w(px(width as f32 * scale))
                    .h(px(height as f32 * scale))
                    .bg(rgb(0x0d141f))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(if active { 0x65e3bc } else { 0x41536b }))
                    .child(field.clone()),
            );
        }
        pane.on_key_down(cx.listener(move |_, e: &gpui::KeyDownEvent, window, cx| {
            if e.keystroke.key != "tab" || visible.is_empty() {
                return;
            }
            let reverse = e.keystroke.modifiers.shift;
            let count = visible.len();
            let next = match visible.iter().position(|h| h.is_focused(window)) {
                Some(i) if reverse => (i + count - 1) % count,
                Some(i) => (i + 1) % count,
                None if reverse => count - 1,
                None => 0,
            };
            window.focus(&visible[next]);
            cx.stop_propagation();
            cx.notify();
        }))
    }
}

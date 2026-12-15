//! GPUI input overlays follow the same clipped canvas rectangles as runtime controls.
use super::*;
impl Runtime {
    pub(super) fn sync_fields(&mut self, cx: &mut Context<Editor>) {
        self.fields.clear();
        self.field_rects.clear();
        for spec in self.renderer.preview_fields.drain(..) {
            let field = self.field_cache.entry(spec.path).or_insert_with(|| {
                cx.new(|cx| {
                    TextInput::preview_field(
                        spec.prompt,
                        spec.text,
                        spec.password,
                        spec.limit,
                        &spec.restrict,
                        spec.multiline,
                        cx,
                    )
                })
            });
            self.fields.push(field.clone());
            self.field_rects.push(spec.rect);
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
        for (&[x, y, width, height], field) in self.field_rects.iter().zip(&self.fields) {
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

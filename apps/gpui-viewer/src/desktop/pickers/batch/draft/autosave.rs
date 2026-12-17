//! Session-specific recovery slots share the manual checkpoint validation path.
use super::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
static NEXT: AtomicU64 = AtomicU64::new(0);
#[derive(Default)]
pub(super) struct Auto {
    pub(super) key: String,
    pub(super) last: Option<Value>,
    timer: Option<gpui::Task<()>>,
    message: String,
}
pub(super) fn selection(scope: &str) -> &str {
    if scope.starts_with("auto-") {
        if let Some((_, ids)) = scope.split_once(':') {
            return ids;
        }
    }
    scope
}
impl Batch {
    pub(in crate::desktop::pickers::batch) fn queue_auto(&mut self, cx: &mut Context<Editor>) {
        if self.loading || self.slot.error.is_some() {
            return;
        }
        let token = self.input.clone();
        let auto = &mut self.slot.automatic;
        auto.message = "等待自动暂存…".into();
        auto.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            let _ = this.update(cx, |s, cx| {
                let Some(b) = s.batch_grids.as_mut().filter(|b| b.input == token) else {
                    return;
                };
                let result = b.draft_data(&s.ws, cx).and_then(|mut value| {
                    let slot = &mut b.slot;
                    let auto = &mut slot.automatic;
                    if let Some(obj) = value.as_object_mut() {
                        obj.remove("title");
                    }
                    if let Some(title) = auto.last.as_ref().and_then(|v| v.get("title")) {
                        value["title"] = title.clone();
                    }
                    if auto.last.as_ref() != Some(&value) {
                        if auto.key.is_empty() {
                            let time = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_nanos();
                            auto.key = format!(
                                "auto-{time}-{}-{}:{}",
                                std::process::id(),
                                NEXT.fetch_add(1, Ordering::Relaxed),
                                slot.scope
                            );
                        }
                        s.ws.store_grid_draft(&slot.package, &auto.key, &auto.last, &value)?;
                        auto.last = Some(value);
                    }
                    Ok(())
                });
                b.slot.automatic.message = match result {
                    Ok(()) => "已自动暂存".into(),
                    Err(e) => format!("自动暂存失败：{e}"),
                };
                cx.notify();
            });
        }));
    }
    pub(in crate::desktop::pickers::batch) fn end_autosave(
        &mut self,
        ws: &Workspace,
    ) -> Result<(), String> {
        let auto = &mut self.slot.automatic;
        auto.timer = None;
        if auto.last.is_some() {
            ws.finish_grid_recovery(&self.slot.package, &auto.key, &auto.last)?;
        }
        Ok(())
    }
    pub(in crate::desktop::pickers::batch) fn auto_message(&self) -> String {
        self.slot.automatic.message.clone()
    }
}

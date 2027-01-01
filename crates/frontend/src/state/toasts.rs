use super::{AppState, ToastItem};
use gpui::Context;
use std::time::Duration;
use yc_bridge::ToastKind;

impl AppState {
    pub fn push_toast(&mut self, kind: ToastKind, message: String, cx: &mut Context<Self>) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem { id, kind, message });
        if self.toasts.len() > 4 {
            let excess = self.toasts.len() - 4;
            self.toasts.drain(0..excess);
        }
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(4))
                .await;
            let mut deferred_by_drag = false;
            loop {
                let is_dragging = this
                    .read_with(cx, |state, _| {
                        state.dragging_toast_id == Some(id)
                            && state.toasts.iter().any(|t| t.id == id)
                    })
                    .unwrap_or(false);
                if !is_dragging {
                    break;
                }
                deferred_by_drag = true;
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
            }
            if deferred_by_drag {
                cx.background_executor()
                    .timer(Duration::from_millis(1500))
                    .await;
            }
            let _ = this.update(cx, |state, cx| {
                if state.dragging_toast_id == Some(id) {
                    return;
                }
                let before = state.toasts.len();
                state.toasts.retain(|t| t.id != id);
                if state.toasts.len() != before {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn set_toast_dragging(&mut self, id: u64, dragging: bool) {
        if dragging {
            self.dragging_toast_id = Some(id);
        } else if self.dragging_toast_id == Some(id) {
            self.dragging_toast_id = None;
        }
    }

    pub fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.dragging_toast_id == Some(id) {
            self.dragging_toast_id = None;
        }
        let before = self.toasts.len();
        self.toasts.retain(|t| t.id != id);
        if self.toasts.len() != before {
            cx.notify();
        }
    }
}

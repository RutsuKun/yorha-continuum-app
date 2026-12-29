use gpui::{
    div, point, prelude::*, px, AnyElement, App, Bounds, CursorStyle, DispatchPhase, Element,
    ElementId, GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, SharedString, Window,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const DRAG_THRESHOLD_PX: f32 = 4.0;
const DISMISS_DISTANCE_PX: f32 = 100.0;
const DISMISS_TARGET_OFFSET_PX: f32 = 220.0;
const SNAP_BACK_DURATION: Duration = Duration::from_millis(180);
const DISMISS_ANIM_DURATION: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, Debug)]
enum SwipeAnimKind {
    SnapBack,
    DismissOut,
}

#[derive(Clone, Copy, Debug)]
struct SwipeAnim {
    kind: SwipeAnimKind,
    from_x: f32,
    to_x: f32,
    started_at: Instant,
    duration: Duration,
}

struct SwipeToastState {
    pointer_down: bool,
    dragging: bool,
    start_mouse_x: f32,
    start_offset_x: f32,
    offset_x: f32,
    anim: Option<SwipeAnim>,
    dismissed: bool,
    dismiss_emitted: bool,
}

impl Default for SwipeToastState {
    fn default() -> Self {
        Self {
            pointer_down: false,
            dragging: false,
            start_mouse_x: 0.0,
            start_offset_x: 0.0,
            offset_x: 0.0,
            anim: None,
            dismissed: false,
            dismiss_emitted: false,
        }
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

fn should_dismiss(offset_x: f32) -> bool {
    offset_x.abs() >= DISMISS_DISTANCE_PX
}

fn compute_toast_opacity(offset_x: f32, is_dismissing: bool) -> f32 {
    if is_dismissing {
        let progress = (offset_x.abs() / DISMISS_TARGET_OFFSET_PX).clamp(0.0, 1.0);
        (1.0 - progress).clamp(0.0, 1.0)
    } else {
        let progress = (offset_x.abs() / DISMISS_DISTANCE_PX).clamp(0.0, 1.0);
        (1.0 - progress * 0.75).clamp(0.25, 1.0)
    }
}

fn trigger_dismiss(
    s: &mut SwipeToastState,
    on_drag_change: &Rc<dyn Fn(bool, &mut Window, &mut App)>,
    window: &mut Window,
    cx: &mut App,
) {
    let was_dragging = s.dragging;
    s.pointer_down = false;
    s.dragging = false;

    if was_dragging {
        (on_drag_change)(false, window, cx);
    }

    let dir = if s.offset_x >= 0.0 { 1.0 } else { -1.0 };
    if !crate::animations::is_enabled() {
        s.offset_x = dir * DISMISS_TARGET_OFFSET_PX;
        s.anim = None;
        s.dismissed = true;
        window.refresh();
        return;
    }

    s.offset_x = dir * s.offset_x.abs().min(DISMISS_DISTANCE_PX);
    s.anim = Some(SwipeAnim {
        kind: SwipeAnimKind::DismissOut,
        from_x: s.offset_x,
        to_x: dir * DISMISS_TARGET_OFFSET_PX,
        started_at: Instant::now(),
        duration: DISMISS_ANIM_DURATION,
    });
    window.refresh();
}

fn finish_drag(
    s: &mut SwipeToastState,
    on_drag_change: &Rc<dyn Fn(bool, &mut Window, &mut App)>,
    window: &mut Window,
    cx: &mut App,
) {
    if should_dismiss(s.offset_x) {
        trigger_dismiss(s, on_drag_change, window, cx);
        return;
    }

    let was_dragging = s.dragging;
    s.pointer_down = false;
    s.dragging = false;

    if !was_dragging {
        return;
    }

    (on_drag_change)(false, window, cx);

    if crate::animations::is_enabled() && s.offset_x.abs() > 0.5 {
        s.anim = Some(SwipeAnim {
            kind: SwipeAnimKind::SnapBack,
            from_x: s.offset_x,
            to_x: 0.0,
            started_at: Instant::now(),
            duration: SNAP_BACK_DURATION,
        });
    } else {
        s.offset_x = 0.0;
        s.anim = None;
    }

    window.refresh();
}

/// Interactive horizontal swipe-to-dismiss wrapper for toast notifications.
///
/// Tracks horizontal pointer drag gestures with a small click deadzone, fades opacity
/// toward a fixed dismissal distance (`DISMISS_DISTANCE_PX`), and animates slide-out
/// or snap-back smoothly on release.
pub struct SwipeableToast {
    id: SharedString,
    child: Option<AnyElement>,
    on_dismiss: Rc<dyn Fn(&mut Window, &mut App)>,
    on_drag_change: Rc<dyn Fn(bool, &mut Window, &mut App)>,
}

impl SwipeableToast {
    pub fn new(
        id: impl Into<SharedString>,
        child: AnyElement,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
        on_drag_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            child: Some(child),
            on_dismiss: Rc::new(on_dismiss),
            on_drag_change: Rc::new(on_drag_change),
        }
    }
}

pub struct SwipeToastLayoutState {
    wrapped: AnyElement,
    state: Rc<RefCell<SwipeToastState>>,
    offset_x: f32,
}

pub struct SwipeToastPrepaint {
    hitbox: Hitbox,
}

impl IntoElement for SwipeableToast {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for SwipeableToast {
    type RequestLayoutState = SwipeToastLayoutState;
    type PrepaintState = SwipeToastPrepaint;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(SharedString::from(format!(
            "swipeable-toast-{}",
            self.id
        ))))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let state: Rc<RefCell<SwipeToastState>> = if let Some(global_id) = id {
            window.with_element_state(global_id, |prev, _window| {
                let s = prev.unwrap_or_else(|| Rc::new(RefCell::new(SwipeToastState::default())));
                (s.clone(), s)
            })
        } else {
            Rc::new(RefCell::new(SwipeToastState::default()))
        };

        let (offset_x, opacity, is_dragging, emit_dismiss) = {
            let mut s = state.borrow_mut();
            let mut emit_dismiss = false;

            if let Some(anim) = s.anim {
                let elapsed = Instant::now().duration_since(anim.started_at);
                let dur_secs = anim.duration.as_secs_f32().max(0.001);
                let t = (elapsed.as_secs_f32() / dur_secs).clamp(0.0, 1.0);
                let eased = ease_out_cubic(t);
                s.offset_x = anim.from_x + (anim.to_x - anim.from_x) * eased;

                if t >= 1.0 {
                    s.offset_x = anim.to_x;
                    s.anim = None;
                    if matches!(anim.kind, SwipeAnimKind::DismissOut) {
                        s.dismissed = true;
                        if !s.dismiss_emitted {
                            s.dismiss_emitted = true;
                            emit_dismiss = true;
                        }
                    }
                } else {
                    window.request_animation_frame();
                }
            }

            if s.dismissed && !s.dismiss_emitted {
                s.dismiss_emitted = true;
                emit_dismiss = true;
            }

            let is_dismissing = s.dismissed
                || matches!(
                    s.anim,
                    Some(SwipeAnim {
                        kind: SwipeAnimKind::DismissOut,
                        ..
                    })
                );
            let opacity = if s.dismissed {
                0.0
            } else {
                compute_toast_opacity(s.offset_x, is_dismissing)
            };

            (s.offset_x, opacity, s.dragging, emit_dismiss)
        };

        if emit_dismiss {
            let on_dismiss = self.on_dismiss.clone();
            window.defer(cx, move |window, cx| {
                (on_dismiss)(window, cx);
            });
        }

        let cursor = if is_dragging {
            CursorStyle::ClosedHand
        } else {
            CursorStyle::OpenHand
        };

        let inner = self.child.take().unwrap_or_else(|| div().into_any_element());
        let mut wrapped = div()
            .relative()
            .left(px(offset_x))
            .opacity(opacity)
            .cursor(cursor)
            .child(inner)
            .into_any_element();

        let layout_id = wrapped.request_layout(window, cx);
        (
            layout_id,
            SwipeToastLayoutState {
                wrapped,
                state,
                offset_x,
            },
        )
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        request_layout.wrapped.prepaint(window, cx);
        let shifted_bounds = Bounds::new(
            point(bounds.origin.x + px(request_layout.offset_x), bounds.origin.y),
            bounds.size,
        );
        // Insert after prepainting children so an `.occlude()` child does not block this hitbox.
        let hitbox = window.insert_hitbox(shifted_bounds, HitboxBehavior::Normal);
        SwipeToastPrepaint { hitbox }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Register swipe listeners before painting children so that in DispatchPhase::Bubble
        // (reverse registration order), child interactive controls (such as the close button)
        // receive MouseDownEvent / MouseUpEvent before SwipeableToast handles or stops them.

        // Mouse down on toast body begins tracking a potential horizontal swipe
        {
            let hitbox = prepaint.hitbox.clone();
            let state = request_layout.state.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                let mut s = state.borrow_mut();
                if s.dismissed
                    || matches!(
                        s.anim,
                        Some(SwipeAnim {
                            kind: SwipeAnimKind::DismissOut,
                            ..
                        })
                    )
                {
                    return;
                }
                let mouse_x = f32::from(event.position.x);
                s.pointer_down = true;
                s.dragging = false;
                s.anim = None;
                s.start_mouse_x = mouse_x;
                s.start_offset_x = s.offset_x;
                cx.stop_propagation();
            });
        }

        // Mouse move updates horizontal drag offset
        {
            let state = request_layout.state.clone();
            let on_drag_change = self.on_drag_change.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let mut s = state.borrow_mut();
                if !s.pointer_down {
                    return;
                }
                // Guard against button release outside the window
                if event.pressed_button != Some(MouseButton::Left) {
                    finish_drag(&mut s, &on_drag_change, window, cx);
                    return;
                }

                let mouse_x = f32::from(event.position.x);
                let delta_x = mouse_x - s.start_mouse_x;

                if !s.dragging {
                    if delta_x.abs() < DRAG_THRESHOLD_PX {
                        return;
                    }
                    s.dragging = true;
                    (on_drag_change)(true, window, cx);
                }

                s.offset_x = s.start_offset_x + delta_x;
                if should_dismiss(s.offset_x) {
                    trigger_dismiss(&mut s, &on_drag_change, window, cx);
                    return;
                }
                window.refresh();
            });
        }

        // Mouse up commits either slide-out dismissal or smooth snap-back
        {
            let state = request_layout.state.clone();
            let on_drag_change = self.on_drag_change.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                let mut s = state.borrow_mut();
                if !s.pointer_down {
                    return;
                }
                finish_drag(&mut s, &on_drag_change, window, cx);
            });
        }

        request_layout.wrapped.paint(window, cx);
    }
}

/// Wraps a toast element with horizontal swipe-to-dismiss behavior.
pub fn swipeable_toast(
    id: impl Into<SharedString>,
    content: AnyElement,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    on_drag_change: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    SwipeableToast::new(id, content, on_dismiss, on_drag_change).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dismisses_only_past_fixed_distance_threshold() {
        assert!(should_dismiss(DISMISS_DISTANCE_PX));
        assert!(should_dismiss(-DISMISS_DISTANCE_PX));
        assert!(should_dismiss(DISMISS_DISTANCE_PX + 20.0));
        assert!(!should_dismiss(DISMISS_DISTANCE_PX - 1.0));
        assert!(!should_dismiss(-(DISMISS_DISTANCE_PX - 1.0)));
        assert!(!should_dismiss(0.0));
    }

    #[test]
    fn opacity_fades_with_offset() {
        assert!((compute_toast_opacity(0.0, false) - 1.0).abs() < 1e-4);
        assert!(compute_toast_opacity(50.0, false) < 0.7);
        assert!((compute_toast_opacity(DISMISS_DISTANCE_PX, false) - 0.25).abs() < 1e-4);
        assert!((compute_toast_opacity(DISMISS_TARGET_OFFSET_PX, true) - 0.0).abs() < 1e-4);
    }

    #[test]
    fn ease_out_cubic_endpoints() {
        assert!((ease_out_cubic(0.0) - 0.0).abs() < 1e-6);
        assert!((ease_out_cubic(1.0) - 1.0).abs() < 1e-6);
        assert!(ease_out_cubic(0.5) > 0.5);
    }
}

use crate::theme;
use gpui::{
    div, fill, point, prelude::*, px, rgba, size, AnyElement, App, Bounds, Corners, DispatchPhase,
    Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, IntoElement,
    LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Position,
    ScrollHandle, ScrollWheelEvent, SharedString, Style, Window,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static SCROLL_HANDLES: RefCell<HashMap<SharedString, ScrollHandle>> =
        RefCell::new(HashMap::new());
}

/// Returns a persistent main-thread `ScrollHandle` associated with `id`.
pub fn scroll_handle_for(id: impl Into<SharedString>) -> ScrollHandle {
    let id: SharedString = id.into();
    SCROLL_HANDLES.with(|map| {
        map.borrow_mut()
            .entry(id)
            .or_insert_with(ScrollHandle::new)
            .clone()
    })
}

/// Extension trait so any `Stateful<Div>` can attach to a persistent `ScrollHandle` by ID.
pub trait ScrollTrackExt {
    fn track_scroll_id(self, id: impl Into<SharedString>) -> Self;
}

impl ScrollTrackExt for gpui::Stateful<gpui::Div> {
    fn track_scroll_id(self, id: impl Into<SharedString>) -> Self {
        let handle = scroll_handle_for(id);
        self.track_scroll(&handle)
    }
}

#[derive(Default)]
struct ScrollbarInteractState {
    dragging: bool,
    drag_start_mouse_y: f32,
    drag_start_scroll_y: f32,
    hovered: bool,
}

/// Custom YoRHa-themed vertical scrollbar overlay for a `ScrollHandle`.
///
/// Renders only when the tracked container actually overflows vertically, supports
/// hover widening, track click-to-jump, and thumb dragging. When `nested_capture` is
/// enabled, also captures wheel events over the tracked viewport in the `Capture` phase
/// so nested scrollable boxes scroll independently of outer scroll containers.
pub struct VerticalScrollbar {
    id: SharedString,
    scroll_handle: ScrollHandle,
    light_surface: bool,
    nested_capture: bool,
}

impl VerticalScrollbar {
    pub fn new(id: impl Into<SharedString>, scroll_handle: ScrollHandle) -> Self {
        Self {
            id: id.into(),
            scroll_handle,
            light_surface: false,
            nested_capture: false,
        }
    }

    pub fn light_surface(mut self, light: bool) -> Self {
        self.light_surface = light;
        self
    }

    pub fn nested_capture(mut self, capture: bool) -> Self {
        self.nested_capture = capture;
        self
    }
}

pub struct ScrollbarPrepaint {
    track_hitbox: Hitbox,
    viewport_hitbox: Option<Hitbox>,
}

impl IntoElement for VerticalScrollbar {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for VerticalScrollbar {
    type RequestLayoutState = ();
    type PrepaintState = ScrollbarPrepaint;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(SharedString::from(format!(
            "v-scrollbar-{}",
            self.id
        ))))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.position = Position::Absolute;
        style.inset.top = px(4.0).into();
        style.inset.bottom = px(4.0).into();
        style.inset.right = px(2.0).into();
        style.size.width = px(12.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        let track_hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let viewport_hitbox = if self.nested_capture {
            let vp = self.scroll_handle.bounds();
            if f32::from(vp.size.width) > 0.0 && f32::from(vp.size.height) > 0.0 {
                Some(window.insert_hitbox(vp, HitboxBehavior::Normal))
            } else {
                None
            }
        } else {
            None
        };
        ScrollbarPrepaint {
            track_hitbox,
            viewport_hitbox,
        }
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Intercept wheel scrolling in Capture phase for nested scroll containers so they
        // scroll independently before an outer `overflow_y_scroll` consumes the event.
        if let Some(vp_hitbox) = prepaint.viewport_hitbox.clone() {
            let handle = self.scroll_handle.clone();
            window.on_mouse_event(move |event: &ScrollWheelEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || !vp_hitbox.is_hovered(window) {
                    return;
                }
                let max_y = f32::from(handle.max_offset().height);
                if max_y <= 0.5 {
                    return;
                }
                let delta = event.delta.pixel_delta(px(20.0));
                let dy = f32::from(delta.y);
                if dy.abs() < 0.01 {
                    return;
                }
                let cur = handle.offset();
                let cur_y = f32::from(cur.y);
                let next_y = (cur_y + dy).clamp(-max_y, 0.0);
                if (next_y - cur_y).abs() > 0.01 {
                    handle.set_offset(point(cur.x, px(next_y)));
                    window.refresh();
                    cx.stop_propagation();
                }
            });
        }

        let max_y = f32::from(self.scroll_handle.max_offset().height);
        let viewport_h = f32::from(self.scroll_handle.bounds().size.height);
        let track_h = f32::from(bounds.size.height);
        if max_y <= 1.0 || viewport_h <= 1.0 || track_h <= 8.0 {
            return;
        }

        let state: Rc<RefCell<ScrollbarInteractState>> = if let Some(global_id) = id {
            window.with_element_state(global_id, |prev, _window| {
                let s = prev.unwrap_or_else(|| Rc::new(RefCell::new(ScrollbarInteractState::default())));
                (s.clone(), s)
            })
        } else {
            Rc::new(RefCell::new(ScrollbarInteractState::default()))
        };

        let content_h = viewport_h + max_y;
        let thumb_h = ((viewport_h / content_h) * track_h).clamp(28.0, track_h);
        let scrollable_track = (track_h - thumb_h).max(1.0);
        let scroll_y = (-f32::from(self.scroll_handle.offset().y)).clamp(0.0, max_y);
        let thumb_offset_y = (scroll_y / max_y) * scrollable_track;

        let track_top = f32::from(bounds.origin.y);
        let thumb_y = track_top + thumb_offset_y;

        let (is_hovered, is_dragging) = {
            let st = state.borrow();
            (st.hovered, st.dragging)
        };

        let bar_w: f32 = if is_hovered || is_dragging { 8.0 } else { 6.0 };
        let bar_x = f32::from(bounds.origin.x) + f32::from(bounds.size.width) - bar_w - 1.0;

        let (track_color, thumb_color) = if self.light_surface {
            let track = if is_hovered || is_dragging {
                rgba(0x4e4b4228)
            } else {
                rgba(0x4e4b4214)
            };
            let thumb = if is_dragging {
                rgba(0x4e4b42ff)
            } else if is_hovered {
                rgba(0x4e4b42cc)
            } else {
                rgba(0x4e4b4280)
            };
            (track, thumb)
        } else {
            let track = if is_hovered || is_dragging {
                rgba(0x1f1e1a66)
            } else {
                rgba(0x1f1e1a33)
            };
            let thumb = if is_dragging {
                rgba(0xcdc8b0ff)
            } else if is_hovered {
                rgba(0xcdc8b0cc)
            } else {
                rgba(0xcdc8b080)
            };
            (track, thumb)
        };

        let radius = px(bar_w * 0.5);
        let track_rect = Bounds::new(
            point(px(bar_x), bounds.origin.y),
            size(px(bar_w), bounds.size.height),
        );
        let thumb_rect = Bounds::new(
            point(px(bar_x), px(thumb_y)),
            size(px(bar_w), px(thumb_h)),
        );

        window.paint_quad(fill(track_rect, track_color).corner_radii(Corners::all(radius)));
        window.paint_quad(fill(thumb_rect, thumb_color).corner_radii(Corners::all(radius)));

        // Mouse down on scrollbar track or thumb
        {
            let hitbox = prepaint.track_hitbox.clone();
            let handle = self.scroll_handle.clone();
            let st = state.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                let mouse_y = f32::from(event.position.y);
                let mut s = st.borrow_mut();
                s.dragging = true;
                if mouse_y >= thumb_y && mouse_y <= thumb_y + thumb_h {
                    s.drag_start_mouse_y = mouse_y;
                    s.drag_start_scroll_y = scroll_y;
                } else {
                    let target_offset =
                        (mouse_y - track_top - thumb_h * 0.5).clamp(0.0, scrollable_track);
                    let new_scroll_y = (target_offset / scrollable_track) * max_y;
                    let cur = handle.offset();
                    handle.set_offset(point(cur.x, px(-new_scroll_y)));
                    s.drag_start_mouse_y = mouse_y;
                    s.drag_start_scroll_y = new_scroll_y;
                }
                cx.stop_propagation();
                window.refresh();
            });
        }

        // Mouse move for drag scrolling & hover feedback
        {
            let hitbox = prepaint.track_hitbox.clone();
            let handle = self.scroll_handle.clone();
            let st = state.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let mut s = st.borrow_mut();
                if s.dragging {
                    let delta_y = f32::from(event.position.y) - s.drag_start_mouse_y;
                    let new_scroll_y = (s.drag_start_scroll_y
                        + (delta_y / scrollable_track) * max_y)
                        .clamp(0.0, max_y);
                    let cur = handle.offset();
                    handle.set_offset(point(cur.x, px(-new_scroll_y)));
                    window.refresh();
                } else {
                    let now_hovered = hitbox.is_hovered(window);
                    if now_hovered != s.hovered {
                        s.hovered = now_hovered;
                        window.refresh();
                    }
                }
            });
        }

        // Mouse up to end drag
        {
            let st = state.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, _cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                let mut s = st.borrow_mut();
                if s.dragging {
                    s.dragging = false;
                    window.refresh();
                }
            });
        }

        let _ = cx;
    }
}

/// Visual vertical scrollbar overlay for a dark surface (uses YoRHa beige thumb).
pub fn vertical_scrollbar(id: impl Into<SharedString>) -> AnyElement {
    let id: SharedString = id.into();
    let handle = scroll_handle_for(id.clone());
    VerticalScrollbar::new(id, handle).into_any_element()
}

/// Visual vertical scrollbar overlay for a light surface (uses YoRHa dark thumb).
pub fn vertical_scrollbar_light(id: impl Into<SharedString>) -> AnyElement {
    let id: SharedString = id.into();
    let handle = scroll_handle_for(id.clone());
    VerticalScrollbar::new(id, handle)
        .light_surface(true)
        .into_any_element()
}

/// Nested dark code/summary box with its own independent scroll (captured before outer scroll
/// containers) and a built-in visual vertical scrollbar.
pub fn nested_scroll_box(
    id: impl Into<SharedString>,
    max_height_px: f32,
    content: AnyElement,
) -> AnyElement {
    let id: SharedString = id.into();
    let handle = scroll_handle_for(id.clone());
    div()
        .relative()
        .w_full()
        .rounded(px(8.0))
        .bg(theme::pvp_header_bg())
        .border_1()
        .border_color(rgba(0x4e4b4266))
        .overflow_hidden()
        .child(
            div()
                .id(id.clone())
                .w_full()
                .max_h(px(max_height_px))
                .overflow_y_scroll()
                .track_scroll(&handle)
                .child(content),
        )
        .child(VerticalScrollbar::new(id, handle).nested_capture(true))
        .into_any_element()
}

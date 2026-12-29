use gpui::{
    div, prelude::*, px, Animation, AnimationExt, AnyElement, App, Bounds, DispatchPhase, Element,
    ElementId, GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement,
    LayoutId, MouseMoveEvent, Pixels, Rgba, SharedString, Window,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const HOVER_TRANSITION_DURATION: Duration = Duration::from_millis(140);

static SYSTEM_ANIMATIONS_ENABLED: AtomicBool = AtomicBool::new(true);
static EFFECTIVE_ANIMATIONS_ENABLED: AtomicBool = AtomicBool::new(true);

/// Initializes the global animation state from the OS-level preference at startup.
pub fn init_from_system(system_enabled: bool) {
    SYSTEM_ANIMATIONS_ENABLED.store(system_enabled, Ordering::Relaxed);
    EFFECTIVE_ANIMATIONS_ENABLED.store(system_enabled, Ordering::Relaxed);
}

/// Applies the user's saved preference (`None` = follow OS setting).
pub fn set_preference(pref: Option<bool>) {
    let effective = pref.unwrap_or_else(system_enabled);
    EFFECTIVE_ANIMATIONS_ENABLED.store(effective, Ordering::Relaxed);
}

/// Returns whether the operating system currently has UI animations enabled.
pub fn system_enabled() -> bool {
    SYSTEM_ANIMATIONS_ENABLED.load(Ordering::Relaxed)
}

/// Returns whether animations are currently enabled in the app.
pub fn is_enabled() -> bool {
    EFFECTIVE_ANIMATIONS_ENABLED.load(Ordering::Relaxed)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// Smoothly interpolates between two `Hsla` colors in RGBA space.
/// When one endpoint is fully transparent, adopts the opaque endpoint's RGB so
/// fading in/out from transparent never passes through dark/gray mud.
pub fn lerp_color(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    let a: Rgba = from.into();
    let b: Rgba = to.into();
    let (ar, ag, ab) = if a.a <= 0.001 {
        (b.r, b.g, b.b)
    } else {
        (a.r, a.g, a.b)
    };
    let (br, bg, bb) = if b.a <= 0.001 {
        (a.r, a.g, a.b)
    } else {
        (b.r, b.g, b.b)
    };
    Rgba {
        r: ar + (br - ar) * t,
        g: ag + (bg - ag) * t,
        b: ab + (bb - ab) * t,
        a: a.a + (b.a - a.a) * t,
    }
    .into()
}

/// Maps normalized animation time `t` in `[0, 1]` through an initial delay fraction
/// and applies cubic ease-out to the active portion.
fn staggered_progress(t: f32, delay_fraction: f32) -> f32 {
    if delay_fraction <= 0.0 {
        return ease_out_cubic(t);
    }
    if t <= delay_fraction {
        return 0.0;
    }
    let active_span = (1.0 - delay_fraction).max(0.001);
    let local_t = ((t - delay_fraction) / active_span).clamp(0.0, 1.0);
    ease_out_cubic(local_t)
}

/// Smooth fade + subtle upward slide for page / tab / sub-tab content transitions.
pub fn animated_page(
    id: impl Into<SharedString>,
    fill_height: bool,
    content: AnyElement,
) -> AnyElement {
    if !is_enabled() {
        return content;
    }
    let anim_id: SharedString = id.into();
    div()
        .w_full()
        .relative()
        .when(fill_height, |el| {
            el.flex_1().h_full().min_h_0().flex().flex_col()
        })
        .child(content)
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(180)).with_easing(ease_out_cubic),
            |el, delta| el.opacity(delta).top(px((1.0 - delta) * 10.0)),
        )
        .into_any_element()
}

/// Smooth opacity fade-in for images, backgrounds, and subtle content reveals.
pub fn animated_fade_in(
    id: impl Into<SharedString>,
    duration_ms: u64,
    content: AnyElement,
) -> AnyElement {
    if !is_enabled() {
        return content;
    }
    let anim_id: SharedString = id.into();
    div()
        .size_full()
        .child(content)
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(duration_ms.max(1))).with_easing(ease_out_cubic),
            |el, delta| el.opacity(delta),
        )
        .into_any_element()
}

/// Smooth fade-in for a full-window modal overlay / backdrop.
pub fn animated_modal_backdrop(id: impl Into<SharedString>, content: AnyElement) -> AnyElement {
    if !is_enabled() {
        return content;
    }
    let anim_id: SharedString = id.into();
    div()
        .absolute()
        .inset_0()
        .size_full()
        .child(content)
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(160)).with_easing(ease_out_cubic),
            |el, delta| el.opacity(delta),
        )
        .into_any_element()
}

/// Smooth fade + gentle upward rise for modal dialog cards.
pub fn animated_modal_card(
    id: impl Into<SharedString>,
    fill_size: bool,
    content: AnyElement,
) -> AnyElement {
    if !is_enabled() {
        return content;
    }
    let anim_id: SharedString = id.into();
    div()
        .relative()
        .when(fill_size, |el| {
            el.w_full()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
        })
        .child(content)
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(200)).with_easing(ease_out_cubic),
            |el, delta| el.opacity(delta).top(px((1.0 - delta) * 14.0)),
        )
        .into_any_element()
}

/// Crisp fade + slight drop-down entrance for dropdown menus and popovers.
pub fn animated_dropdown(id: impl Into<SharedString>, content: AnyElement) -> AnyElement {
    if !is_enabled() {
        return content;
    }
    let anim_id: SharedString = id.into();
    div()
        .w_full()
        .relative()
        .child(content)
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(140)).with_easing(ease_out_cubic),
            |el, delta| el.opacity(delta).top(px((1.0 - delta) * -6.0)),
        )
        .into_any_element()
}

/// Slide-in from right + fade-in for toast notifications.
pub fn animated_toast_entrance(id: impl Into<SharedString>, content: AnyElement) -> AnyElement {
    if !is_enabled() {
        return content;
    }
    let anim_id: SharedString = id.into();
    div()
        .relative()
        .child(content)
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(200)).with_easing(ease_out_cubic),
            |el, delta| el.opacity(delta).left(px((1.0 - delta) * 28.0)),
        )
        .into_any_element()
}

/// Subtle staggered fade + upward slide for grid cards (Browse, Library, Videos).
pub fn animated_card_entrance(
    id: impl Into<SharedString>,
    index: usize,
    content: AnyElement,
) -> AnyElement {
    if !is_enabled() {
        return content;
    }
    let anim_id: SharedString = id.into();
    let delay_ms = (index.min(6) as u64) * 30;
    let active_ms: u64 = 180;
    let total_ms = active_ms + delay_ms;
    let delay_fraction = delay_ms as f32 / total_ms as f32;

    div()
        .w_full()
        .h_full()
        .relative()
        .child(content)
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(total_ms)),
            move |el, delta| {
                let p = staggered_progress(delta, delay_fraction);
                el.opacity(p).top(px((1.0 - p) * 12.0))
            },
        )
        .into_any_element()
}

// -----------------------------------------------------------------------------
// Hover transition elements
// -----------------------------------------------------------------------------

struct HoverAnimState {
    hovered: bool,
    current_t: f32,
    from_t: f32,
    to_t: f32,
    started_at: Option<Instant>,
}

impl Default for HoverAnimState {
    fn default() -> Self {
        Self {
            hovered: false,
            current_t: 0.0,
            from_t: 0.0,
            to_t: 0.0,
            started_at: None,
        }
    }
}

impl HoverAnimState {
    fn advance(&mut self) -> bool {
        if !is_enabled() {
            self.current_t = self.to_t;
            self.from_t = self.to_t;
            self.started_at = None;
            return false;
        }
        let Some(started_at) = self.started_at else {
            self.current_t = self.to_t;
            return false;
        };
        let elapsed = Instant::now().duration_since(started_at);
        let dur = HOVER_TRANSITION_DURATION.as_secs_f32().max(0.001);
        let raw = (elapsed.as_secs_f32() / dur).clamp(0.0, 1.0);
        let eased = ease_out_cubic(raw);
        self.current_t = self.from_t + (self.to_t - self.from_t) * eased;
        if raw >= 1.0 {
            self.current_t = self.to_t;
            self.from_t = self.to_t;
            self.started_at = None;
            false
        } else {
            true
        }
    }

    fn set_hovered(&mut self, hovered: bool) -> bool {
        if self.hovered == hovered {
            return false;
        }
        self.hovered = hovered;
        let target = if hovered { 1.0 } else { 0.0 };
        if is_enabled() {
            self.from_t = self.current_t;
            self.to_t = target;
            self.started_at = Some(Instant::now());
        } else {
            self.current_t = target;
            self.from_t = target;
            self.to_t = target;
            self.started_at = None;
        }
        true
    }
}

struct HoverSurfaceElement {
    id: SharedString,
    normal_bg: Hsla,
    hover_bg: Hsla,
    radius_l_px: f32,
    radius_r_px: f32,
    child: Option<AnyElement>,
}

struct HoverSurfaceLayoutState {
    wrapped: AnyElement,
    state: Rc<RefCell<HoverAnimState>>,
}

struct HoverSurfacePrepaint {
    hitbox: Hitbox,
}

impl IntoElement for HoverSurfaceElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for HoverSurfaceElement {
    type RequestLayoutState = HoverSurfaceLayoutState;
    type PrepaintState = HoverSurfacePrepaint;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(self.id.clone()))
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
        let state: Rc<RefCell<HoverAnimState>> = if let Some(global_id) = id {
            window.with_element_state(global_id, |prev, _window| {
                let s = prev.unwrap_or_else(|| Rc::new(RefCell::new(HoverAnimState::default())));
                (s.clone(), s)
            })
        } else {
            Rc::new(RefCell::new(HoverAnimState::default()))
        };

        let (t, needs_frame) = {
            let mut s = state.borrow_mut();
            let needs_frame = s.advance();
            (s.current_t, needs_frame)
        };
        if needs_frame {
            window.request_animation_frame();
        }

        let inner = self.child.take().unwrap_or_else(|| div().into_any_element());
        let mut wrapped = div()
            .rounded_l(px(self.radius_l_px))
            .rounded_r(px(self.radius_r_px))
            .bg(lerp_color(self.normal_bg, self.hover_bg, t))
            .child(inner)
            .into_any_element();
        let layout_id = wrapped.request_layout(window, cx);
        (layout_id, HoverSurfaceLayoutState { wrapped, state })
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
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        HoverSurfacePrepaint { hitbox }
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
        {
            let hovered = prepaint.hitbox.is_hovered(window);
            let mut s = request_layout.state.borrow_mut();
            if s.set_hovered(hovered) {
                window.request_animation_frame();
            }
        }

        {
            let hitbox = prepaint.hitbox.clone();
            let state = request_layout.state.clone();
            window.on_mouse_event(move |_event: &MouseMoveEvent, phase, window, _cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let hovered = hitbox.is_hovered(window);
                let mut s = state.borrow_mut();
                if s.set_hovered(hovered) {
                    window.refresh();
                }
            });
        }

        request_layout.wrapped.paint(window, cx);
    }
}

/// Smoothly interpolates background color on hover.
pub fn animated_hover_surface(
    id: impl Into<SharedString>,
    normal_bg: Hsla,
    hover_bg: Hsla,
    radius_px: f32,
    content: AnyElement,
) -> AnyElement {
    animated_hover_surface_lr(id, normal_bg, hover_bg, radius_px, radius_px, content)
}

/// Smoothly interpolates background color on hover with independent left and right
/// corner radii (for split buttons).
pub fn animated_hover_surface_lr(
    id: impl Into<SharedString>,
    normal_bg: Hsla,
    hover_bg: Hsla,
    radius_l_px: f32,
    radius_r_px: f32,
    content: AnyElement,
) -> AnyElement {
    HoverSurfaceElement {
        id: id.into(),
        normal_bg,
        hover_bg,
        radius_l_px,
        radius_r_px,
        child: Some(content),
    }
    .into_any_element()
}

struct ColorTransitionState {
    initialized: bool,
    current_bg: Hsla,
    from_bg: Hsla,
    to_bg: Hsla,
    started_at: Option<Instant>,
}

impl Default for ColorTransitionState {
    fn default() -> Self {
        let transparent: Hsla = gpui::rgba(0x00000000).into();
        Self {
            initialized: false,
            current_bg: transparent,
            from_bg: transparent,
            to_bg: transparent,
            started_at: None,
        }
    }
}

struct ColorTransitionElement {
    id: SharedString,
    target_bg: Hsla,
    radius_l_px: f32,
    radius_r_px: f32,
    child: Option<AnyElement>,
}

impl IntoElement for ColorTransitionElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for ColorTransitionElement {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(self.id.clone()))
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
        let state: Rc<RefCell<ColorTransitionState>> = if let Some(global_id) = id {
            window.with_element_state(global_id, |prev, _window| {
                let s = prev
                    .unwrap_or_else(|| Rc::new(RefCell::new(ColorTransitionState::default())));
                (s.clone(), s)
            })
        } else {
            Rc::new(RefCell::new(ColorTransitionState::default()))
        };

        let (bg, needs_frame) = {
            let mut s = state.borrow_mut();
            if !s.initialized || !is_enabled() {
                s.initialized = true;
                s.current_bg = self.target_bg;
                s.from_bg = self.target_bg;
                s.to_bg = self.target_bg;
                s.started_at = None;
                (s.current_bg, false)
            } else {
                if s.to_bg != self.target_bg {
                    s.from_bg = s.current_bg;
                    s.to_bg = self.target_bg;
                    s.started_at = Some(Instant::now());
                }

                if let Some(started_at) = s.started_at {
                    let elapsed = Instant::now().duration_since(started_at);
                    let dur = HOVER_TRANSITION_DURATION.as_secs_f32().max(0.001);
                    let raw = (elapsed.as_secs_f32() / dur).clamp(0.0, 1.0);
                    let eased = ease_out_cubic(raw);
                    s.current_bg = lerp_color(s.from_bg, s.to_bg, eased);
                    if raw >= 1.0 {
                        s.current_bg = s.to_bg;
                        s.from_bg = s.to_bg;
                        s.started_at = None;
                        (s.current_bg, false)
                    } else {
                        (s.current_bg, true)
                    }
                } else {
                    (s.current_bg, false)
                }
            }
        };

        if needs_frame {
            window.request_animation_frame();
        }

        let inner = self.child.take().unwrap_or_else(|| div().into_any_element());
        let mut wrapped = div()
            .rounded_l(px(self.radius_l_px))
            .rounded_r(px(self.radius_r_px))
            .bg(bg)
            .child(inner)
            .into_any_element();

        let layout_id = wrapped.request_layout(window, cx);
        (layout_id, wrapped)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        request_layout.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        request_layout.paint(window, cx);
    }
}

/// Smoothly transitions background color whenever `target_bg` changes
/// (ideal for state-driven hover/active pills & buttons).
pub fn animated_color_transition(
    id: impl Into<SharedString>,
    target_bg: Hsla,
    radius_px: f32,
    content: AnyElement,
) -> AnyElement {
    animated_color_transition_lr(id, target_bg, radius_px, radius_px, content)
}

/// Smoothly transitions background color with independent left and right
/// corner radii (for split buttons).
pub fn animated_color_transition_lr(
    id: impl Into<SharedString>,
    target_bg: Hsla,
    radius_l_px: f32,
    radius_r_px: f32,
    content: AnyElement,
) -> AnyElement {
    ColorTransitionElement {
        id: id.into(),
        target_bg,
        radius_l_px,
        radius_r_px,
        child: Some(content),
    }
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_out_cubic_bounds_and_curve() {
        assert!((ease_out_cubic(0.0) - 0.0).abs() < 1e-6);
        assert!((ease_out_cubic(1.0) - 1.0).abs() < 1e-6);
        assert!(ease_out_cubic(0.5) > 0.5);
    }

    #[test]
    fn lerp_color_preserves_opaque_rgb_when_fading_from_transparent() {
        let transparent: Hsla = gpui::rgba(0x00000000).into();
        let target: Hsla = gpui::rgba(0xcdc8b0ff).into();
        let mid: Rgba = lerp_color(transparent, target, 0.5).into();
        let target_rgba: Rgba = target.into();
        assert!((mid.r - target_rgba.r).abs() < 1e-3);
        assert!((mid.g - target_rgba.g).abs() < 1e-3);
        assert!((mid.b - target_rgba.b).abs() < 1e-3);
        assert!((mid.a - 0.5).abs() < 1e-3);
    }

    #[test]
    fn staggered_progress_holds_zero_during_delay() {
        assert_eq!(staggered_progress(0.0, 0.25), 0.0);
        assert_eq!(staggered_progress(0.25, 0.25), 0.0);
        assert!(staggered_progress(0.5, 0.25) > 0.0);
        assert!((staggered_progress(1.0, 0.25) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn preference_defaults_to_system_and_allows_override() {
        init_from_system(false);
        assert!(!system_enabled());
        assert!(!is_enabled());

        set_preference(None);
        assert!(!is_enabled());

        set_preference(Some(true));
        assert!(is_enabled());

        init_from_system(true);
        assert!(system_enabled());
        assert!(is_enabled());

        set_preference(Some(false));
        assert!(!is_enabled());

        set_preference(None);
        assert!(is_enabled());
    }
}

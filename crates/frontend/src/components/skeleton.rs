use gpui::{
    div, prelude::*, pulsating_between, px, svg, Animation, AnimationExt, AnyElement, SharedString,
    Styled,
};
use std::time::Duration;

pub fn cover_image_skeleton(id: impl Into<SharedString>) -> AnyElement {
    let anim_id: SharedString = id.into();
    let inner = div()
        .size_full()
        .rounded_l(px(14.0))
        .bg(gpui::rgba(0x4e4b4252))
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path("icons/package.svg")
                .size(px(36.0))
                .text_color(gpui::rgba(0x4e4b4280)),
        );

    let inner_el = if crate::animations::is_enabled() {
        inner
            .with_animation(
                anim_id,
                Animation::new(Duration::from_millis(1300))
                    .repeat()
                    .with_easing(pulsating_between(0.35, 0.95)),
                |el, delta| el.opacity(delta),
            )
            .into_any_element()
    } else {
        inner.opacity(0.65).into_any_element()
    };

    div()
        .size_full()
        .rounded_l(px(14.0))
        .bg(gpui::rgba(0x4e4b4238))
        .flex()
        .items_center()
        .justify_center()
        .child(inner_el)
        .into_any_element()
}

pub fn background_image_skeleton(bottom_left: f32, bottom_right: f32) -> AnyElement {
    let inner = div()
        .absolute()
        .inset_0()
        .size_full()
        .rounded_bl(px(bottom_left))
        .rounded_br(px(bottom_right))
        .bg(gpui::rgba(0x4e4b4266));

    let inner_el = if crate::animations::is_enabled() {
        inner
            .with_animation(
                "mod-view-bg-skeleton",
                Animation::new(Duration::from_millis(1600))
                    .repeat()
                    .with_easing(pulsating_between(0.25, 0.75)),
                |el, delta| el.opacity(delta),
            )
            .into_any_element()
    } else {
        inner.opacity(0.5).into_any_element()
    };

    div()
        .absolute()
        .inset_0()
        .size_full()
        .rounded_bl(px(bottom_left))
        .rounded_br(px(bottom_right))
        .bg(gpui::rgba(0x2b2924ff))
        .child(inner_el)
        .into_any_element()
}

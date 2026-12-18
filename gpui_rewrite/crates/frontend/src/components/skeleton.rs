use gpui::{
    div, prelude::*, pulsating_between, px, svg, Animation, AnimationExt, AnyElement, SharedString,
    Styled,
};
use std::time::Duration;

pub fn cover_image_skeleton(id: impl Into<SharedString>) -> AnyElement {
    let anim_id: SharedString = id.into();
    div()
        .size_full()
        .rounded_l(px(14.0))
        .bg(gpui::rgba(0x4e4b4238))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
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
                )
                .with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(1300))
                        .repeat()
                        .with_easing(pulsating_between(0.35, 0.95)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .into_any_element()
}

pub fn background_image_skeleton() -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .size_full()
        .bg(gpui::rgba(0x2b2924ff))
        .child(
            div()
                .absolute()
                .inset_0()
                .size_full()
                .bg(gpui::rgba(0x4e4b4266))
                .with_animation(
                    "mod-view-bg-skeleton",
                    Animation::new(Duration::from_millis(1600))
                        .repeat()
                        .with_easing(pulsating_between(0.25, 0.75)),
                    |el, delta| el.opacity(delta),
                ),
        )
        .into_any_element()
}

use crate::i18n;
use crate::theme;
use gpui::{div, prelude::*, px, svg, Hsla, Styled};

pub fn role_badges(
    has_patreon: bool,
    has_developer: bool,
    has_moderator: bool,
    dark_variant: bool,
) -> gpui::Div {
    let t = i18n::tr();
    let mut row = div().flex().items_center().gap(px(6.0)).flex_wrap();
    if has_patreon {
        row = row.child(role_badge_pill(
            "icons/crown.svg",
            t.role_supporter,
            theme::supporter_badge_bg(),
            gpui::rgba(0xfefce8ff).into(),
        ));
    }
    if has_developer {
        let (bg, fg) = if dark_variant {
            (theme::nier_dark(), theme::nier_light())
        } else {
            (theme::nier_light(), theme::nier_dark())
        };
        row = row.child(role_badge_pill("icons/code.svg", t.role_developer, bg, fg));
    }
    if has_moderator {
        row = row.child(role_badge_pill(
            "icons/shield.svg",
            t.role_moderator,
            theme::moderator_badge_bg(),
            gpui::rgba(0xecfdf5ff).into(),
        ));
    }
    row
}

fn role_badge_pill(icon_path: &'static str, label: &'static str, bg: Hsla, fg: Hsla) -> gpui::Div {
    div()
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(svg().path(icon_path).size(px(11.0)).flex_shrink_0().text_color(fg))
        .child(label)
}

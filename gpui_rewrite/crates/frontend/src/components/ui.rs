pub use crate::components::scrollbar::{
    nested_scroll_box, vertical_scrollbar, vertical_scrollbar_light, ScrollTrackExt,
};
pub use crate::components::toast::swipeable_toast;
use crate::theme;
use gpui::{
    div, prelude::*, pulsating_between, px, svg, Animation, AnimationExt, AnyElement, FontStyle,
    FontWeight, HighlightStyle, Hsla, InteractiveElement, SharedString, Styled, StyledText,
};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ButtonVariant {
    Light,
    Dark,
    DarkOutlined,
    Danger,
    Subtle,
}

pub fn nier_button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    let (bg, fg, hover_bg, border_color) = match (variant, active) {
        (ButtonVariant::Light, false) => (
            theme::nier_light(),
            theme::nier_dark(),
            gpui::rgba(0xded9c5ff).into(),
            theme::nier_dark(),
        ),
        (ButtonVariant::Light, true) => (
            theme::nier_dark(),
            theme::nier_light(),
            theme::nier_dark_hover(),
            theme::nier_light(),
        ),
        (ButtonVariant::Dark, false) => (
            theme::nier_dark(),
            theme::nier_light(),
            theme::nier_dark_hover(),
            theme::nier_dark(),
        ),
        (ButtonVariant::Dark, true) => (
            theme::nier_light(),
            theme::nier_dark(),
            theme::nier_light_95(),
            theme::nier_light(),
        ),
        (ButtonVariant::DarkOutlined, false) => (
            theme::nier_dark(),
            theme::nier_light(),
            theme::nier_dark_hover(),
            theme::nier_light(),
        ),
        (ButtonVariant::DarkOutlined, true) => (
            theme::nier_light(),
            theme::nier_dark(),
            theme::nier_light_95(),
            theme::nier_light(),
        ),
        (ButtonVariant::Danger, _) => (
            theme::danger_bg(),
            theme::white(),
            gpui::rgba(0xb91c1cff).into(),
            theme::danger_bg(),
        ),
        (ButtonVariant::Subtle, false) => (
            theme::pvp_panel_bg(),
            theme::nier_light(),
            theme::active_nav_tint(),
            gpui::rgba(0xcdc8b033).into(),
        ),
        (ButtonVariant::Subtle, true) => (
            theme::nier_light(),
            theme::nier_dark(),
            theme::nier_light_95(),
            theme::nier_light(),
        ),
    };

    let id_str: SharedString = id.into();
    let label_str: SharedString = label.into();

    div()
        .id(id_str)
        .px_3()
        .py_2()
        .rounded(px(8.0))
        .bg(bg)
        .text_color(fg)
        .border_1()
        .border_color(border_color)
        .text_sm()
        .font_weight(gpui::FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .hover(move |s| s.bg(hover_bg))
        .child(label_str)
}

pub fn nier_chip(
    text: impl Into<SharedString>,
    bg: Hsla,
    fg: Hsla,
) -> gpui::Div {
    div()
        .px_2()
        .py(px(2.0))
        .rounded(px(999.0))
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(text.into())
}

/// Shared YoRHa section card with icon header, optional subtitle, optional right-aligned header action,
/// and padded content body. Used across Settings and Troubleshooting views.
pub fn section_card(
    title: impl Into<SharedString>,
    icon_path: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    body: AnyElement,
) -> gpui::Div {
    section_card_inner(title.into(), icon_path.into(), subtitle.into(), None, body)
}

/// Shared YoRHa section card with a right-aligned action element in the header bar.
pub fn section_card_with_action(
    title: impl Into<SharedString>,
    icon_path: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    header_action: AnyElement,
    body: AnyElement,
) -> gpui::Div {
    section_card_inner(
        title.into(),
        icon_path.into(),
        subtitle.into(),
        Some(header_action),
        body,
    )
}

fn section_card_inner(
    title: SharedString,
    icon_path: SharedString,
    subtitle: SharedString,
    header_action: Option<AnyElement>,
    body: AnyElement,
) -> gpui::Div {
    let header_color = gpui::rgba(0x4e4b42d9);

    let mut left_header = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            svg()
                .path(icon_path)
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(header_color),
        )
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(header_color)
                .child(title.to_uppercase()),
        );

    if !subtitle.is_empty() {
        left_header = left_header.child(
            div()
                .text_xs()
                .text_color(gpui::rgba(0x4e4b4299))
                .child(format!("• {subtitle}")),
        );
    }

    let mut header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(gpui::rgba(0x4e4b4226))
        .child(left_header);

    if let Some(act) = header_action {
        header = header.child(act);
    }

    div()
        .w_full()
        .rounded(px(10.0))
        .bg(theme::nier_light_95())
        .shadow_md()
        .flex()
        .flex_col()
        .child(header)
        .child(div().w_full().p_3().child(body))
}

pub fn role_badges(
    has_patreon: bool,
    has_developer: bool,
    has_moderator: bool,
    dark_variant: bool,
) -> gpui::Div {
    let mut row = div().flex().items_center().gap(px(6.0)).flex_wrap();
    if has_patreon {
        row = row.child(role_badge_pill(
            "icons/crown.svg",
            "Supporter",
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
        row = row.child(role_badge_pill("icons/code.svg", "Developer", bg, fg));
    }
    if has_moderator {
        row = row.child(role_badge_pill(
            "icons/shield.svg",
            "Moderator",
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

#[allow(clippy::too_many_arguments, dead_code)]
pub fn modal_shell(
    icon_path: Option<&'static str>,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    width: f32,
    body: AnyElement,
    footer: Option<AnyElement>,
    on_close: Option<Box<dyn Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static>>,
) -> gpui::Div {
    let title_str: SharedString = title.into();
    let title_upper = title_str.to_uppercase();

    let mut title_row = div().flex().items_center().gap_2();
    if let Some(path) = icon_path {
        title_row = title_row.child(
            svg()
                .path(path)
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(theme::nier_dark()),
        );
    }
    title_row = title_row.child(
        div()
            .text_base()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::nier_dark())
            .child(title_upper),
    );

    let mut header = div()
        .px_5()
        .pt_5()
        .pb_3()
        .border_b_1()
        .border_color(gpui::rgba(0x4e4b4226))
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_1()
                .child(title_row)
                .when_some(subtitle, |el, sub| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(gpui::rgba(0x4e4b42b3))
                            .child(sub),
                    )
                }),
        );

    if let Some(close_cb) = on_close {
        header = header.child(
            div()
                .id("modal-close-btn")
                .group("modal-close-btn")
                .w(px(32.0))
                .h(px(32.0))
                .flex_shrink_0()
                .rounded(px(8.0))
                .border_1()
                .border_color(theme::nier_modal_close_border())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark()))
                .on_click(move |ev, win, cx| close_cb(ev, win, cx))
                .child(
                    svg()
                        .path("icons/x.svg")
                        .size(px(16.0))
                        .text_color(theme::nier_dark())
                        .group_hover("modal-close-btn", |s| s.text_color(theme::nier_light())),
                ),
        );
    }

    div()
        .absolute()
        .inset_0()
        .bg(gpui::rgba(0x00000099))
        .occlude()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(width))
                .max_w(px(900.0))
                .max_h(px(500.0))
                .rounded(px(16.0))
                .overflow_hidden()
                .bg(theme::nier_light())
                .text_color(theme::nier_dark())
                .flex()
                .flex_col()
                .shadow_lg()
                .child(header)
                .child(div().flex_1().p_5().overflow_hidden().child(body))
                .when_some(footer, |el, f| {
                    el.child(
                        div()
                            .px_4()
                            .py_3()
                            .border_t_1()
                            .border_color(gpui::rgba(0x4e4b4226))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(f),
                    )
                }),
        )
}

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

/// Parses inline Markdown (`**bold**`, `*italic*`, `` `code` ``) into plain text + GPUI highlights.
fn parse_inline_markdown(input: &str) -> (String, Vec<(std::ops::Range<usize>, HighlightStyle)>) {
    let mut out = String::with_capacity(input.len());
    let mut highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // **bold**
        if input[i..].starts_with("**") {
            if let Some(end_rel) = input[i + 2..].find("**") {
                let start = out.len();
                out.push_str(&input[i + 2..i + 2 + end_rel]);
                let end = out.len();
                if end > start {
                    highlights.push((
                        start..end,
                        HighlightStyle {
                            font_weight: Some(FontWeight::BOLD),
                            ..Default::default()
                        },
                    ));
                }
                i += 2 + end_rel + 2;
                continue;
            }
        }

        // `inline code`
        if bytes[i] == b'`' {
            if let Some(end_rel) = input[i + 1..].find('`') {
                let start = out.len();
                out.push_str(&input[i + 1..i + 1 + end_rel]);
                let end = out.len();
                if end > start {
                    highlights.push((
                        start..end,
                        HighlightStyle {
                            background_color: Some(gpui::rgba(0x4e4b4226).into()),
                            ..Default::default()
                        },
                    ));
                }
                i += 1 + end_rel + 1;
                continue;
            }
        }

        // *italic* (single asterisk, not followed by space)
        if bytes[i] == b'*' && !input[i + 1..].starts_with(' ') {
            if let Some(end_rel) = input[i + 1..].find('*') {
                if end_rel > 0 {
                    let start = out.len();
                    out.push_str(&input[i + 1..i + 1 + end_rel]);
                    let end = out.len();
                    highlights.push((
                        start..end,
                        HighlightStyle {
                            font_style: Some(FontStyle::Italic),
                            ..Default::default()
                        },
                    ));
                    i += 1 + end_rel + 1;
                    continue;
                }
            }
        }

        // Regular UTF-8 char
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    (out, highlights)
}

fn styled_markdown_line(input: &str) -> StyledText {
    let (plain, highlights) = parse_inline_markdown(input);
    StyledText::new(plain).with_highlights(highlights)
}

/// Renders Markdown release notes (headings, bullet/numbered lists, bold, italic, inline code)
/// as a styled GPUI element for light cards such as the update splash screen.
pub fn render_markdown(text: impl Into<SharedString>) -> AnyElement {
    let raw: SharedString = text.into();
    let mut container = div().w_full().flex().flex_col().gap(px(4.0));

    for line in raw.replace("\r\n", "\n").lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("### ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .child(styled_markdown_line(rest.trim())),
            );
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .child(styled_markdown_line(rest.trim())),
            );
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            container = container.child(
                div()
                    .mt_1()
                    .text_base()
                    .font_weight(FontWeight::BOLD)
                    .child(styled_markdown_line(rest.trim())),
            );
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
        {
            let indent = line.len().saturating_sub(line.trim_start().len());
            let pad_left = if indent >= 2 { px(12.0) } else { px(0.0) };
            container = container.child(
                div()
                    .w_full()
                    .pl(pad_left)
                    .flex()
                    .items_start()
                    .gap(px(6.0))
                    .child(div().flex_shrink_0().child("•"))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(styled_markdown_line(rest.trim())),
                    ),
            );
        } else if let Some((num, rest)) = trimmed.split_once(". ").filter(|(n, _)| {
            !n.is_empty() && n.len() <= 3 && n.chars().all(|c| c.is_ascii_digit())
        }) {
            container = container.child(
                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .gap(px(6.0))
                    .child(div().flex_shrink_0().child(format!("{num}.")))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(styled_markdown_line(rest.trim())),
                    ),
            );
        } else {
            container = container.child(div().w_full().child(styled_markdown_line(trimmed)));
        }
    }

    container.into_any_element()
}

use crate::theme;
use gpui::{div, prelude::*, px, svg, AnyElement, SharedString, Styled};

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

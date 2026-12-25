use crate::theme;
use gpui::{div, prelude::*, px, InteractiveElement, SharedString, Styled};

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

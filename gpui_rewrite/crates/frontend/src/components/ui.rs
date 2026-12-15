use crate::theme;
use gpui::{div, prelude::*, px, AnyElement, Hsla, InteractiveElement, SharedString, Styled};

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
            theme::nier_dark(),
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
        .hover(move |s| {
            let mut s = s.bg(hover_bg);
            if variant == ButtonVariant::Light && !active {
                s = s.text_color(theme::nier_light());
            }
            s
        })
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

pub fn role_badges(
    has_patreon: bool,
    has_developer: bool,
    has_moderator: bool,
    dark_variant: bool,
) -> gpui::Div {
    let mut row = div().flex().items_center().gap_1().flex_wrap();
    if has_patreon {
        row = row.child(nier_chip(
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
        row = row.child(nier_chip("Developer", bg, fg));
    }
    if has_moderator {
        row = row.child(nier_chip(
            "Moderator",
            theme::moderator_badge_bg(),
            gpui::rgba(0xecfdf5ff).into(),
        ));
    }
    row
}

pub fn modal_shell(
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    width: f32,
    body: AnyElement,
    footer: Option<AnyElement>,
    on_close: Option<Box<dyn Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static>>,
) -> gpui::Div {
    let mut header = div()
        .flex()
        .items_center()
        .justify_between()
        .pb_3()
        .border_b_1()
        .border_color(gpui::rgba(0x4e4b4233))
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::nier_dark())
                        .child(title.into()),
                )
                .when_some(subtitle, |el, sub| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(theme::nier_card_desc())
                            .child(sub),
                    )
                }),
        );

    if let Some(close_cb) = on_close {
        header = header.child(
            div()
                .id("modal-close-btn")
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme::nier_modal_close_border())
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme::nier_dark())
                .cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark()).text_color(theme::nier_light()))
                .on_click(move |ev, win, cx| close_cb(ev, win, cx))
                .child("✕"),
        );
    }

    div()
        .absolute()
        .inset_0()
        .bg(gpui::rgba(0x00000099))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(width))
                .max_w(px(900.0))
                .max_h(px(480.0))
                .rounded(px(16.0))
                .bg(theme::nier_light())
                .text_color(theme::nier_dark())
                .p_5()
                .flex()
                .flex_col()
                .gap_4()
                .shadow_lg()
                .child(header)
                .child(div().flex_1().overflow_hidden().child(body))
                .when_some(footer, |el, f| {
                    el.child(
                        div()
                            .pt_3()
                            .border_t_1()
                            .border_color(gpui::rgba(0x4e4b4233))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .child(f),
                    )
                }),
        )
}

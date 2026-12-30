use super::base::{is_hovered, large_modal_base, modal_button, NoModalAction};
use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, rgba, svg, AnyElement, App, Entity, Window};
use hot_ui::HotValue;

#[derive(Clone, Debug, HotValue)]
pub struct ChangelogModalProps {
    pub loading: bool,
    pub markdown_body: Option<String>,
    pub error: Option<String>,
}

pub fn render(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, hovered_btn) = {
        let state = state_entity.read(cx);
        (
            ChangelogModalProps {
                loading: state.changelog_loading,
                markdown_body: state.changelog_markdown.clone(),
                error: state.changelog_error.clone(),
            },
            state.hovered_mod_btn_id.clone(),
        )
    };

    let t = i18n::tr();
    let mut slots = UiSlots::new();
    if props.error.is_some() {
        let se_retry = state_entity.clone();
        let retry_btn = modal_button(
            "changelog-retry-btn",
            Some("icons/refresh.svg"),
            t.changelog_retry,
            false,
            false,
            is_hovered(&hovered_btn, "changelog-retry-btn"),
            state_entity.clone(),
            move |_, cx| {
                se_retry.update(cx, |s, cx| {
                    s.hovered_mod_btn_id = None;
                    s.open_changelog_modal(true, cx);
                });
            },
        )
        .into_any_element();
        slots = slots.with("retry_btn", retry_btn);
    }

    let on_action = UiCallback::new(|_: NoModalAction, _, _| {});
    let body = render_changelog_body_view(&props, &mut slots, on_action, window, cx);

    let se_close_btn = state_entity.clone();
    let footer = div()
        .flex()
        .items_center()
        .gap_2()
        .child(modal_button(
            "changelog-modal-close",
            None,
            t.modal_close,
            true,
            false,
            is_hovered(&hovered_btn, "changelog-modal-close"),
            state_entity.clone(),
            move |_, cx| {
                se_close_btn.update(cx, |s, cx| {
                    s.show_changelog_modal = false;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                });
            },
        ))
        .into_any_element();

    let se_close = state_entity.clone();
    large_modal_base(
        Some("icons/book.svg"),
        t.settings_changelog,
        None,
        body,
        Some(footer),
        true,
        Some(Box::new(move |_, cx| {
            se_close.update(cx, |s, cx| {
                s.show_changelog_modal = false;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        })),
        window,
        cx,
    )
}

#[hot_ui::hot_ui]
pub fn render_changelog_body_view(
    props: &ChangelogModalProps,
    slots: &mut UiSlots,
    on_action: UiCallback<NoModalAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (on_action, window, cx);
    let t = i18n::tr();

    if props.loading {
        div()
            .w_full()
            .py_12()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .text_sm()
            .text_color(rgba(0x4e4b42cc))
            .child(
                svg()
                    .path("icons/spinner.svg")
                    .size(px(18.0))
                    .text_color(theme::nier_dark()),
            )
            .child(t.changelog_loading)
            .into_any_element()
    } else if let Some(err) = &props.error {
        let mut col = div()
            .w_full()
            .py_8()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .child(
                div()
                    .text_sm()
                    .text_color(rgba(0xa63a3aff))
                    .child(err.clone()),
            );
        if let Some(retry_btn) = slots.try_take("retry_btn") {
            col = col.child(retry_btn);
        }
        col.into_any_element()
    } else if let Some(md) = props
        .markdown_body
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        div()
            .w_full()
            .text_sm()
            .text_color(theme::nier_dark())
            .child(ui::render_markdown(md.to_string()))
            .into_any_element()
    } else {
        div()
            .w_full()
            .py_8()
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .text_color(rgba(0x4e4b42cc))
            .child(t.changelog_empty)
            .into_any_element()
    }
}

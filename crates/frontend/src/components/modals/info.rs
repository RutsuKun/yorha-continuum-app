use super::base::{is_hovered, modal_base, modal_button, NoModalAction};
use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, AnyElement, App, Entity, Window};
use hot_ui::HotValue;

#[derive(Clone, Debug, HotValue)]
pub struct InfoModalProps {
    pub markdown_body: String,
}

pub fn render(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let (icon_path, title, props, hovered_btn) = {
        let state = state_entity.read(cx);
        let (icon_path, title, content) = state.active_info_modal.as_ref()?;
        (
            icon_path.unwrap_or("icons/info-circle.svg").to_string(),
            title.clone(),
            InfoModalProps {
                markdown_body: content.clone(),
            },
            state.hovered_mod_btn_id.clone(),
        )
    };

    let mut slots = UiSlots::new();
    let on_action = UiCallback::new(|_: NoModalAction, _, _| {});
    let body = render_info_body_view(&props, &mut slots, on_action, window, cx);

    let se_ok = state_entity.clone();
    let footer = modal_button(
        "info-modal-ok",
        None,
        i18n::tr().modal_close,
        true,
        false,
        is_hovered(&hovered_btn, "info-modal-ok"),
        state_entity.clone(),
        move |_, cx| {
            se_ok.update(cx, |s, cx| {
                s.active_info_modal = None;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        },
    )
    .into_any_element();

    let se_close = state_entity.clone();
    Some(modal_base(
        Some(icon_path.as_str()),
        title,
        None,
        680.0,
        body,
        Some(footer),
        true,
        Some(Box::new(move |_, cx| {
            se_close.update(cx, |s, cx| {
                s.active_info_modal = None;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        })),
        window,
        cx,
    ))
}

#[hot_ui::hot_ui]
pub fn render_info_body_view(
    props: &InfoModalProps,
    slots: &mut UiSlots,
    on_action: UiCallback<NoModalAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (slots, on_action, window, cx);

    div()
        .w_full()
        .text_sm()
        .text_color(theme::nier_dark())
        .child(ui::render_markdown(props.markdown_body.clone()))
        .into_any_element()
}

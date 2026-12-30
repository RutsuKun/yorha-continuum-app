use super::base::{modal_base, NoModalAction};
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::state::AppState;
use gpui::{div, prelude::*, AnyElement, App, Entity, Window};
use hot_ui::HotValue;

#[derive(Clone, Debug, HotValue)]
pub struct InitializationModalProps {
    pub message: String,
}

pub fn render(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let message = state_entity.read(cx).initialization_message.clone()?;
    let props = InitializationModalProps { message };
    let mut slots = UiSlots::new();
    let on_action = UiCallback::new(|_: NoModalAction, _, _| {});
    let body = render_initialization_body_view(&props, &mut slots, on_action, window, cx);

    Some(modal_base(
        Some("icons/settings.svg"),
        "Initializing",
        None,
        380.0,
        body,
        None,
        false,
        None,
        window,
        cx,
    ))
}

#[hot_ui::hot_ui]
pub fn render_initialization_body_view(
    props: &InitializationModalProps,
    slots: &mut UiSlots,
    on_action: UiCallback<NoModalAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (slots, on_action, window, cx);

    div()
        .py_4()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(div().text_sm().child(props.message.clone()))
        .into_any_element()
}

use super::base::{is_hovered, modal_base, modal_button};
use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, SharedString, Window,
};
use hot_ui::{HotAction, HotValue};

#[derive(Clone, Debug, HotValue)]
pub struct WineCandidateItem {
    pub label: String,
    pub source_label: String,
    pub path: Option<String>,
    pub is_active: bool,
}

#[derive(Clone, Debug, HotValue)]
pub struct WineSelectModalProps {
    pub candidates: Vec<WineCandidateItem>,
}

#[derive(Clone, Debug, HotAction)]
pub enum WineSelectAction {
    SelectWine(Option<String>),
}

pub fn render(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, hovered_btn) = {
        let state = state_entity.read(cx);
        let current_wine = state
            .config
            .wine_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let candidates = state
            .wine_candidates
            .iter()
            .map(|c| WineCandidateItem {
                label: c.label.clone(),
                source_label: c.source.label().to_uppercase(),
                path: c.path.clone(),
                is_active: current_wine.is_some() && current_wine == c.path.as_deref(),
            })
            .collect();
        (
            WineSelectModalProps { candidates },
            state.hovered_mod_btn_id.clone(),
        )
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: WineSelectAction, _window, cx| match action {
        WineSelectAction::SelectWine(chosen_path) => {
            se.update(cx, |s, cx| {
                s.select_wine_path(chosen_path, true, cx);
            });
        }
    });

    let mut slots = UiSlots::new();
    let body = render_wine_select_body_view(&props, &mut slots, on_action, window, cx);

    let se_cancel = state_entity.clone();
    let footer = modal_button(
        "wine-modal-cancel",
        None,
        i18n::tr().modal_cancel,
        false,
        false,
        is_hovered(&hovered_btn, "wine-modal-cancel"),
        state_entity.clone(),
        move |_, cx| {
            se_cancel.update(cx, |s, cx| {
                s.show_wine_modal = false;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        },
    )
    .into_any_element();

    let se_close = state_entity.clone();
    modal_base(
        Some("icons/terminal-2.svg"),
        i18n::tr().modal_select_wine_title,
        Some(i18n::tr().modal_select_wine_subtitle),
        560.0,
        body,
        Some(footer),
        true,
        Some(Box::new(move |_, cx| {
            se_close.update(cx, |s, cx| {
                s.show_wine_modal = false;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        })),
        window,
        cx,
    )
}

#[hot_ui::hot_ui]
pub fn render_wine_select_body_view(
    props: &WineSelectModalProps,
    slots: &mut UiSlots,
    on_action: UiCallback<WineSelectAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (slots, window, cx);

    let mut list = div().w_full().flex().flex_col().gap_2();
    for (idx, cand) in props.candidates.iter().enumerate() {
        let is_active = cand.is_active;
        let chosen_path = cand.path.clone();
        let cb = on_action.clone();
        let path_label = match &cand.path {
            Some(p) => p.clone(),
            None => "System default".to_string(),
        };
        let mut header_row = div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path("icons/terminal-2.svg")
                            .size(px(16.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .text_sm()
                            .child(cand.label.clone()),
                    )
                    .child(ui::nier_chip(
                        cand.source_label.clone(),
                        theme::nier_dark(),
                        theme::nier_light(),
                    )),
            );

        if is_active {
            header_row = header_row.child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::nier_dark())
                    .child(
                        svg()
                            .path("icons/check.svg")
                            .size(px(14.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(i18n::tr().modal_active),
            );
        }

        list = list.child(
            div()
                .id(SharedString::from(format!("wine-cand-{idx}")))
                .w_full()
                .min_w_0()
                .p_3()
                .rounded(px(10.0))
                .border_1()
                .border_color(if is_active {
                    theme::nier_dark()
                } else {
                    rgba(0x4e4b4233).into()
                })
                .bg(if is_active {
                    rgba(0x4e4b4226)
                } else {
                    rgba(0x4e4b420d)
                })
                .text_color(theme::nier_dark())
                .cursor_pointer()
                .hover(|s| s.bg(rgba(0x4e4b421a)))
                .flex()
                .flex_col()
                .gap_1p5()
                .on_click(move |_, window, cx| {
                    cb.emit(WineSelectAction::SelectWine(chosen_path.clone()), window, cx);
                })
                .child(header_row)
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_xs()
                        .text_color(rgba(0x4e4b42b3))
                        .child(path_label),
                ),
        );
    }

    list.into_any_element()
}

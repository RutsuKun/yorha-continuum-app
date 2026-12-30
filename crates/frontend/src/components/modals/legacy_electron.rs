use super::base::{is_hovered, modal_base, modal_button, NoModalAction};
use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, SharedString, Window,
};
use hot_ui::HotValue;

#[derive(Clone, Debug, HotValue)]
pub struct LegacyElectronItem {
    pub display_name: String,
    pub version: Option<String>,
    pub install_location: Option<String>,
    pub is_per_machine: bool,
}

#[derive(Clone, Debug, HotValue)]
pub struct LegacyElectronModalProps {
    pub installations: Vec<LegacyElectronItem>,
    pub is_uninstalling: bool,
    pub error: Option<String>,
}

pub fn render(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, hovered_btn) = {
        let state = state_entity.read(cx);
        let installations = state
            .legacy_electron_installs
            .iter()
            .map(|inst| LegacyElectronItem {
                display_name: inst.display_name.clone(),
                version: inst.display_version.clone(),
                install_location: inst.install_location.clone(),
                is_per_machine: inst.is_per_machine,
            })
            .collect();
        (
            LegacyElectronModalProps {
                installations,
                is_uninstalling: state.is_uninstalling_legacy_electron,
                error: state.legacy_electron_error.clone(),
            },
            state.hovered_mod_btn_id.clone(),
        )
    };

    let t = i18n::tr();
    let is_uninstalling = props.is_uninstalling;
    let mut slots = UiSlots::new();
    let on_action = UiCallback::new(|_: NoModalAction, _, _| {});
    let body = render_legacy_electron_body_view(&props, &mut slots, on_action, window, cx);

    let uninstall_label = if is_uninstalling {
        t.modal_legacy_electron_uninstalling
    } else {
        t.modal_legacy_electron_uninstall
    };

    let se_uninstall = state_entity.clone();
    let footer = div()
        .flex()
        .items_center()
        .gap_2()
        .child(modal_button(
            "legacy-electron-uninstall",
            Some("icons/trash-outline.svg"),
            uninstall_label,
            true,
            is_uninstalling,
            is_hovered(&hovered_btn, "legacy-electron-uninstall"),
            state_entity,
            move |_, cx| {
                se_uninstall.update(cx, |s, cx| {
                    s.hovered_mod_btn_id = None;
                    s.uninstall_legacy_electron_versions(cx);
                });
            },
        ))
        .into_any_element();

    modal_base(
        Some("icons/alert-triangle.svg"),
        t.modal_legacy_electron_title,
        Some(t.modal_legacy_electron_subtitle),
        540.0,
        body,
        Some(footer),
        false,
        None,
        window,
        cx,
    )
}

#[hot_ui::hot_ui]
pub fn render_legacy_electron_body_view(
    props: &LegacyElectronModalProps,
    slots: &mut UiSlots,
    on_action: UiCallback<NoModalAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (slots, on_action, window, cx);
    let t = i18n::tr();

    let mut body = div().w_full().flex().flex_col().gap_3();

    let mut list = div().w_full().flex().flex_col().gap_2();
    for (idx, inst) in props.installations.iter().enumerate() {
        let scope_label = if inst.is_per_machine {
            t.modal_legacy_electron_scope_system
        } else {
            t.modal_legacy_electron_scope_user
        };

        let mut header_row = div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap_2()
            .child(
                svg()
                    .path("icons/package.svg")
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
                    .child(inst.display_name.clone()),
            );

        if let Some(ver) = &inst.version {
            header_row = header_row.child(ui::nier_chip(
                format!("v{ver}"),
                theme::nier_dark(),
                theme::nier_light(),
            ));
        }

        header_row = header_row.child(ui::nier_chip(
            scope_label,
            rgba(0x4e4b4226).into(),
            theme::nier_dark(),
        ));

        let mut card = div()
            .id(SharedString::from(format!("legacy-electron-{idx}")))
            .w_full()
            .min_w_0()
            .p_3()
            .rounded(px(10.0))
            .border_1()
            .border_color(rgba(0x4e4b4233))
            .bg(rgba(0x4e4b420d))
            .text_color(theme::nier_dark())
            .flex()
            .flex_col()
            .gap_1()
            .child(header_row);

        if let Some(loc) = &inst.install_location {
            card = card.child(
                div()
                    .w_full()
                    .min_w_0()
                    .text_xs()
                    .text_color(rgba(0x4e4b42b3))
                    .child(loc.clone()),
            );
        }

        list = list.child(card);
    }
    body = body.child(list);

    if props.is_uninstalling {
        body = body.child(
            div()
                .w_full()
                .px_3()
                .py_2()
                .rounded(px(8.0))
                .bg(rgba(0x4e4b421a))
                .text_xs()
                .text_color(theme::nier_dark())
                .child(t.modal_legacy_electron_uninstalling_hint),
        );
    }

    if let Some(err) = &props.error {
        body = body.child(
            div()
                .w_full()
                .px_3()
                .py_2()
                .rounded(px(8.0))
                .border_1()
                .border_color(rgba(0x991b1b66))
                .bg(rgba(0x991b1b1a))
                .text_xs()
                .text_color(rgba(0x7f1d1dff))
                .child(err.clone()),
        );
    }

    body.into_any_element()
}

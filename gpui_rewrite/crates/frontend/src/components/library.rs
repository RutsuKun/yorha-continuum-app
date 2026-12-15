use crate::components::ui::{nier_button, nier_chip, ButtonVariant};
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, Entity, SharedString};
use yorha_shared::PlayableModManifest;

pub fn render_library(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let page = div()
        .w_full()
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div()
                .font_family(theme::FONT_NIER)
                .text_size(px(46.0))
                .text_color(theme::nier_light())
                .child("Library"),
        );

    if state.config.installed.mods.is_empty() {
        let se = state_entity.clone();
        return page.child(
            div()
                .w_full()
                .min_h(px(300.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    div()
                        .font_family(theme::FONT_NIER)
                        .text_size(px(34.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::nier_light())
                        .child("No installed mods"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(gpui::rgba(0xf5f2e4c7))
                        .child("Installed mods will appear here."),
                )
                .child(
                    nier_button("library-empty-browse", "Browse mods", ButtonVariant::Light, false)
                        .on_click(move |_, _, cx| {
                            se.update(cx, |s, cx| s.set_current_tab("browse".to_string(), cx));
                        }),
                ),
        );
    }

    let mut grid = div().flex().flex_wrap().gap(px(18.0));

    for installed in &state.config.installed.mods {
        let manifest = state
            .catalog
            .mods
            .iter()
            .find(|m| m.id() == installed.id);

        let title = manifest
            .map(|m| m.name().to_string())
            .unwrap_or_else(|| installed.id.clone());
        let desc = manifest
            .map(|m| m.description().to_string())
            .unwrap_or_else(|| "Manifest is currently unavailable.".to_string());

        let variation_name = match (manifest, installed.variation.as_deref()) {
            (Some(PlayableModManifest::Classic(c)), Some(vid)) => c
                .variations
                .iter()
                .find(|v| v.id == vid)
                .map(|v| v.name.clone()),
            _ => None,
        };

        let mod_id = installed.id.clone();
        let mod_tab = format!("mod-{mod_id}");
        let se_view = state_entity.clone();
        let se_uninst = state_entity.clone();
        let mod_id_uninst = mod_id.clone();

        let mut chips = div().flex().items_center().gap_2().flex_wrap().child(nier_chip(
            format!("v{}", installed.version),
            theme::nier_dark(),
            theme::nier_light(),
        ));
        if let Some(vname) = variation_name {
            chips = chips.child(nier_chip(
                vname,
                gpui::rgba(0x4e4b4226).into(),
                theme::nier_dark(),
            ));
        }
        if manifest.is_none() {
            chips = chips.child(nier_chip(
                "Manifest unavailable",
                theme::warning_bg(),
                theme::white(),
            ));
        }

        let card = div()
            .w(px(475.0))
            .min_h(px(172.0))
            .rounded(px(14.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .overflow_hidden()
            .flex()
            .shadow_md()
            .child(
                div()
                    .w(px(155.0))
                    .h_full()
                    .bg(theme::nier_empty_image_bg())
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(theme::FONT_NIER)
                    .text_xl()
                    .child(title.chars().take(2).collect::<String>()),
            )
            .child(
                div()
                    .flex_1()
                    .p_4()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .font_family(theme::FONT_NIER)
                                    .text_size(px(24.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .child(title),
                            )
                            .child(chips)
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(theme::nier_card_desc())
                                    .child(desc),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                nier_button(
                                    SharedString::from(format!("lib-view-{mod_id}")),
                                    "View",
                                    ButtonVariant::Dark,
                                    false,
                                )
                                .py(px(5.0))
                                .px_3()
                                .on_click(move |_, _, cx| {
                                    se_view.update(cx, |s, cx| s.set_current_tab(mod_tab.clone(), cx));
                                }),
                            )
                            .child(
                                nier_button(
                                    SharedString::from(format!("lib-uninstall-{mod_id}")),
                                    "Uninstall",
                                    ButtonVariant::Danger,
                                    false,
                                )
                                .py(px(5.0))
                                .px_3()
                                .on_click(move |_, _, cx| {
                                    se_uninst.update(cx, |s, cx| {
                                        s.uninstall_mod_by_id(&mod_id_uninst, cx);
                                    });
                                }),
                            ),
                    ),
            );

        grid = grid.child(card);
    }

    page.child(grid)
}

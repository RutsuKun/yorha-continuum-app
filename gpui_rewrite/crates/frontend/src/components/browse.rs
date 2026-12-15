use crate::components::ui::{nier_button, nier_chip, ButtonVariant};
use crate::state::{AppState, ManifestsLoadState};
use crate::theme;
use gpui::{div, prelude::*, px, Entity, SharedString};

pub fn render_browse(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let mut page = div()
        .w_full()
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div()
                .font_family(theme::FONT_NIER)
                .text_size(px(46.0))
                .text_color(theme::nier_light())
                .child("Browse mods"),
        );

    match state.manifests_state {
        ManifestsLoadState::Loading => {
            return page.child(
                div()
                    .text_color(theme::nier_light_muted())
                    .text_sm()
                    .child("Loading manifests..."),
            );
        }
        ManifestsLoadState::Error => {
            return page.child(
                div()
                    .text_color(theme::rose_text())
                    .text_sm()
                    .child("Failed to load mod manifests. Check your internet connection."),
            );
        }
        ManifestsLoadState::Fetched => {}
    }

    let visible_mods: Vec<_> = state
        .catalog
        .mods
        .iter()
        .filter(|m| !m.hidden() || state.is_easter_egg_active)
        .collect();

    let mut grid = div().flex().flex_wrap().gap(px(18.0));

    for manifest in visible_mods {
        let mod_id = manifest.id().to_string();
        let is_installed = state
            .config
            .installed
            .mods
            .iter()
            .any(|i| i.id == mod_id);

        let se = state_entity.clone();
        let mod_tab = format!("mod-{mod_id}");
        let card_id = SharedString::from(format!("browse-card-{mod_id}"));
        let btn_id = SharedString::from(format!("browse-btn-{mod_id}"));

        let card = div()
            .id(card_id)
            .w(px(475.0))
            .min_h(px(172.0))
            .rounded(px(14.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .overflow_hidden()
            .flex()
            .shadow_md()
            .child(
                // Left cover panel
                div()
                    .w(px(155.0))
                    .h_full()
                    .bg(theme::nier_empty_image_bg())
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme::nier_dark())
                    .text_xl()
                    .font_family(theme::FONT_NIER)
                    .child(manifest.name().chars().take(2).collect::<String>()),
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
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_family(theme::FONT_NIER)
                                            .text_size(px(24.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .child(manifest.name().to_string()),
                                    )
                                    .when(is_installed, |el| {
                                        el.child(nier_chip(
                                            "✓ Installed",
                                            theme::success_bg(),
                                            theme::white(),
                                        ))
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(theme::nier_card_desc())
                                    .child(truncate_str(manifest.description(), 145)),
                            ),
                    )
                    .child(
                        div().flex().justify_end().child(
                            nier_button(
                                btn_id,
                                if is_installed { "Manage →" } else { "View →" },
                                ButtonVariant::Dark,
                                false,
                            )
                            .rounded(px(999.0))
                            .py(px(5.0))
                            .px_4()
                            .on_click(move |_, _, cx| {
                                se.update(cx, |s, cx| s.set_current_tab(mod_tab.clone(), cx));
                            }),
                        ),
                    ),
            );

        grid = grid.child(card);
    }

    page = page.child(grid);
    page
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars).collect();
        out.push_str("...");
        out
    }
}

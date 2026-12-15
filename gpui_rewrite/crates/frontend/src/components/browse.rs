use crate::components::ui::cover_image_skeleton;
use crate::state::{AppState, CachedImageState, ManifestsLoadState};
use crate::theme;
use gpui::{div, img, prelude::*, px, svg, Entity, ImageSource, ObjectFit, SharedString};

pub fn render_browse(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let mut page = div()
        .w_full()
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div()
                .font_family(theme::font_nier())
                .text_size(px(48.0))
                .line_height(px(54.0))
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

    let mut grid = div().w_full().grid().grid_cols(2).gap(px(18.0));

    for manifest in visible_mods {
        let mod_id = manifest.id().to_string();
        let is_installed = state
            .config
            .installed
            .mods
            .iter()
            .any(|i| i.id == mod_id);

        let cover_url = manifest
            .assets()
            .background_image
            .clone()
            .filter(|s| !s.trim().is_empty());

        let se = state_entity.clone();
        let mod_tab = format!("mod-{mod_id}");
        let card_id = SharedString::from(format!("browse-card-{mod_id}"));
        let btn_id = SharedString::from(format!("browse-btn-{mod_id}"));

        let cover_state = cover_url
            .as_ref()
            .map(|u| state.cover_image_cache.get(u).cloned().unwrap_or(CachedImageState::Loading));

        let cover = div()
            .w(px(160.0))
            .h_full()
            .flex_shrink_0()
            .rounded_l(px(14.0))
            .overflow_hidden()
            .bg(theme::nier_empty_image_bg())
            .flex()
            .items_center()
            .justify_center()
            .child(match cover_state {
                Some(CachedImageState::Loaded(render_img)) => img(ImageSource::Render(render_img))
                    .size_full()
                    .rounded_l(px(14.0))
                    .object_fit(ObjectFit::Fill)
                    .into_any_element(),
                Some(CachedImageState::Loading) => {
                    cover_image_skeleton(format!("browse-cover-skel-{mod_id}"))
                }
                Some(CachedImageState::Failed) | None => svg()
                    .path("icons/package.svg")
                    .size(px(42.0))
                    .text_color(theme::nier_dark())
                    .into_any_element(),
            });

        let heading = div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(10.0))
            .min_w_0()
            .w_full()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_family(theme::font_nier())
                    .text_size(px(24.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .line_height(px(26.0))
                    .text_color(theme::nier_dark())
                    .child(manifest.name().to_string()),
            )
            .when(is_installed, |el| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded_full()
                        .bg(theme::nier_dark())
                        .text_color(theme::nier_light())
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            svg()
                                .path("icons/check.svg")
                                .size(px(13.0))
                                .flex_shrink_0()
                                .text_color(theme::nier_light()),
                        )
                        .child("Installed"),
                )
            });

        let description = div()
            .mt(px(6.0))
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .line_clamp(3)
            .text_size(px(13.0))
            .line_height(px(17.5))
            .text_color(theme::nier_card_desc())
            .child(manifest.description().to_string());

        let action_btn = div()
            .id(btn_id)
            .h(px(32.0))
            .px(px(14.0))
            .rounded_full()
            .bg(theme::nier_dark())
            .text_color(theme::nier_light())
            .text_sm()
            .font_weight(gpui::FontWeight::BOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .hover(|s| s.bg(theme::nier_dark_hover()))
            .on_click(move |_, _, cx| {
                se.update(cx, |s, cx| s.set_current_tab(mod_tab.clone(), cx));
            })
            .child(
                svg()
                    .path("icons/arrow-right.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child(if is_installed { "Manage" } else { "View" });

        let card = div()
            .id(card_id)
            .w_full()
            .min_w_0()
            .h(px(172.0))
            .rounded(px(14.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .overflow_hidden()
            .flex()
            .shadow_md()
            .child(cover)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p(px(14.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(heading)
                            .child(description),
                    )
                    .child(div().flex().justify_end().items_center().child(action_btn)),
            );

        grid = grid.child(card);
    }

    page = page.child(grid);
    page
}

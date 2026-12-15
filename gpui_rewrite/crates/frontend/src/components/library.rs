use crate::components::ui::cover_image_skeleton;
use crate::state::{AppState, CachedImageState};
use crate::theme;
use gpui::{div, img, prelude::*, px, svg, Entity, ImageSource, ObjectFit, SharedString};
use yorha_shared::PlayableModManifest;

pub fn render_library(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let page = div()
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
                .child("Library"),
        );

    if state.config.installed.mods.is_empty() {
        let se = state_entity.clone();
        return page.child(
            div()
                .w_full()
                .min_h(px(320.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    svg()
                        .path("icons/package.svg")
                        .size(px(48.0))
                        .text_color(theme::nier_light()),
                )
                .child(
                    div()
                        .font_family(theme::font_nier())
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
                    div()
                        .id("library-empty-browse")
                        .h(px(36.0))
                        .px_4()
                        .rounded_full()
                        .bg(theme::nier_dark())
                        .text_color(theme::nier_light())
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(theme::nier_dark_hover()))
                        .on_click(move |_, _, cx| {
                            se.update(cx, |s, cx| s.set_current_tab("browse".to_string(), cx));
                        })
                        .child("Browse mods"),
                ),
        );
    }

    let mut grid = div().w_full().grid().grid_cols(2).gap(px(18.0));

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
            .unwrap_or_else(|| {
                "This installed mod is not available in the current manifest list.".to_string()
            });
        let cover_url = manifest
            .and_then(|m| m.assets().background_image.clone())
            .filter(|s| !s.trim().is_empty());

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

        let cover_state = cover_url
            .as_ref()
            .map(|u| state.cover_image_cache.get(u).cloned().unwrap_or(CachedImageState::Loading));

        let cover = div()
            .w(px(160.0))
            .h_full()
            .min_h(px(180.0))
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
                    cover_image_skeleton(format!("lib-cover-skel-{mod_id}"))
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
                    .child(title),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded_full()
                    .bg(theme::nier_dark())
                    .text_color(theme::nier_light())
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(format!("v{}", installed.version)),
            );

        let description = div()
            .mt(px(6.0))
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .line_clamp(3)
            .text_size(px(13.0))
            .line_height(px(17.5))
            .text_color(theme::nier_card_desc())
            .child(desc);

        let mut meta = div().mt(px(8.0)).flex().flex_wrap().items_center().gap(px(6.0));
        if let Some(vname) = variation_name {
            meta = meta.child(
                div()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded_full()
                    .border_2()
                    .border_color(theme::nier_dark())
                    .text_color(theme::nier_dark())
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        svg()
                            .path("icons/git-branch.svg")
                            .size(px(13.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(vname),
            );
        }
        if manifest.is_none() {
            meta = meta.child(
                div()
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded_full()
                    .bg(theme::warning_bg())
                    .text_color(theme::white())
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        svg()
                            .path("icons/alert-triangle.svg")
                            .size(px(13.0))
                            .flex_shrink_0()
                            .text_color(theme::white()),
                    )
                    .child("Manifest unavailable"),
            );
        }

        let view_btn = div()
            .id(SharedString::from(format!("lib-view-{mod_id}")))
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
                se_view.update(cx, |s, cx| s.set_current_tab(mod_tab.clone(), cx));
            })
            .child(
                svg()
                    .path("icons/arrow-right.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child("View");

        let uninstall_btn = div()
            .id(SharedString::from(format!("lib-uninstall-{mod_id}")))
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
            .hover(|s| s.bg(theme::danger_bg()))
            .on_click(move |_, _, cx| {
                se_uninst.update(cx, |s, cx| {
                    s.uninstall_mod_by_id(&mod_id_uninst, cx);
                });
            })
            .child(
                svg()
                    .path("icons/trash.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child("Uninstall");

        let card = div()
            .w_full()
            .min_w_0()
            .min_h(px(180.0))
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
                            .child(description)
                            .child(meta),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .items_center()
                            .gap(px(8.0))
                            .child(view_btn)
                            .child(uninstall_btn),
                    ),
            );

        grid = grid.child(card);
    }

    page.child(grid)
}

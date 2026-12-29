use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::{AppState, CachedImageState, ManifestsLoadState};
use crate::theme;
use gpui::{
    div, img, prelude::*, px, svg, AnyElement, App, Entity, FontWeight, ImageSource, ObjectFit,
    SharedString, Window,
};
use hot_ui::{HotAction, HotValue};
use yc_shared::PlayableModManifest;

#[derive(Clone, Debug, HotValue)]
pub enum BrowseLoadState {
    Loading,
    Error,
    Fetched,
}

#[derive(Clone, Debug, HotValue)]
pub enum BrowseCoverState {
    Loaded,
    Loading,
    Failed,
    None,
}

#[derive(Clone, Debug, HotValue)]
pub struct BrowseCatalogMod {
    pub mod_id: String,
    pub name: String,
    pub description: String,
    pub hidden: bool,
    pub is_nams: bool,
    pub variation_names: Vec<String>,
    pub required_mods: Vec<String>,
    pub links_count: usize,
    pub videos_count: usize,
    pub cover_slot: String,
    pub cover_state: BrowseCoverState,
}

#[derive(Clone, Debug, HotValue)]
pub struct BrowseProps {
    pub load_state: BrowseLoadState,
    pub is_easter_egg_active: bool,
    pub installed_mod_ids: Vec<String>,
    pub catalog_mods: Vec<BrowseCatalogMod>,
}

#[derive(Clone, Debug, HotAction)]
pub enum BrowseAction {
    OpenMod(String),
}

pub fn render_browse(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, mut slots) = {
        let state = state_entity.read(cx);
        let load_state = match state.manifests_state {
            ManifestsLoadState::Loading => BrowseLoadState::Loading,
            ManifestsLoadState::Error => BrowseLoadState::Error,
            ManifestsLoadState::Fetched => BrowseLoadState::Fetched,
        };

        let installed_mod_ids: Vec<String> = state
            .config
            .installed
            .mods
            .iter()
            .map(|i| i.id.clone())
            .collect();

        let mut slots = UiSlots::new();
        let mut catalog_mods = Vec::new();

        for manifest in &state.catalog.mods {
            let mod_id = manifest.id().to_string();
            let cover_url = manifest
                .assets()
                .background_image
                .clone()
                .filter(|s| !s.trim().is_empty());

            let cached = cover_url.as_ref().map(|u| {
                state
                    .cover_image_cache
                    .get(u)
                    .cloned()
                    .unwrap_or(CachedImageState::Loading)
            });

            let cover_slot = format!("browse-cover-{mod_id}");
            let cover_state = match cached {
                Some(CachedImageState::Loaded(render_img)) => {
                    slots = slots.with(
                        cover_slot.clone(),
                        ui::animated_fade_in(
                            format!("browse-cover-fade-{mod_id}"),
                            220,
                            img(ImageSource::Render(render_img))
                                .size_full()
                                .rounded_l(px(14.0))
                                .object_fit(ObjectFit::Fill)
                                .into_any_element(),
                        ),
                    );
                    BrowseCoverState::Loaded
                }
                Some(CachedImageState::Loading) => BrowseCoverState::Loading,
                Some(CachedImageState::Failed) => BrowseCoverState::Failed,
                None => BrowseCoverState::None,
            };

            let locale = crate::i18n::current_locale().code();
            let (is_nams, variation_names, required_mods) = match manifest {
                PlayableModManifest::Classic(c) => (
                    false,
                    c.variations
                        .iter()
                        .map(|v| v.localized_name(locale).to_string())
                        .collect(),
                    Vec::new(),
                ),
                PlayableModManifest::Nams(n) => (true, Vec::new(), n.required_mods.clone()),
            };

            catalog_mods.push(BrowseCatalogMod {
                mod_id,
                name: manifest.localized_name(locale).to_string(),
                description: manifest.localized_description(locale).to_string(),
                hidden: manifest.hidden(),
                is_nams,
                variation_names,
                required_mods,
                links_count: manifest.links().len(),
                videos_count: manifest.assets().videos.len(),
                cover_slot,
                cover_state,
            });
        }

        (
            BrowseProps {
                load_state,
                is_easter_egg_active: state.is_easter_egg_active,
                installed_mod_ids,
                catalog_mods,
            },
            slots,
        )
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: BrowseAction, _window, cx| match action {
        BrowseAction::OpenMod(mod_id) => {
            se.update(cx, |s, cx| s.set_current_tab(format!("mod-{mod_id}"), cx));
        }
    });

    render_browse_view(&props, &mut slots, on_action, window, cx)
}

#[hot_ui::hot_ui]
pub fn render_browse_view(
    props: &BrowseProps,
    slots: &mut UiSlots,
    on_action: UiCallback<BrowseAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);
    let t = i18n::tr();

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
                .child(t.browse_title),
        );

    match props.load_state {
        BrowseLoadState::Loading => {
            return page
                .child(
                    div()
                        .text_color(theme::nier_light_muted())
                        .text_sm()
                        .child(t.browse_loading),
                )
                .into_any_element();
        }
        BrowseLoadState::Error => {
            return page
                .child(
                    div()
                        .text_color(theme::rose_text())
                        .text_sm()
                        .child(t.browse_error),
                )
                .into_any_element();
        }
        BrowseLoadState::Fetched => {}
    }

    let mut grid = div().w_full().grid().grid_cols(2).gap(px(18.0));

    let mut card_idx: usize = 0;
    for catalog_mod in &props.catalog_mods {
        if catalog_mod.hidden && !props.is_easter_egg_active {
            continue;
        }
        let is_installed = is_mod_installed(&props.installed_mod_ids, &catalog_mod.mod_id);
        let cover_img = slots.try_take(&catalog_mod.cover_slot);
        let card = render_browse_card(
            catalog_mod,
            is_installed,
            cover_img,
            on_action.clone(),
        );
        grid = grid.child(ui::animated_card_entrance(
            SharedString::from(format!("browse-card-anim-{}", catalog_mod.mod_id)),
            card_idx,
            card.into_any_element(),
        ));
        card_idx += 1;
    }

    page = page.child(grid);
    page.into_any_element()
}

fn is_mod_installed(installed_ids: &[String], mod_id: &str) -> bool {
    for id in installed_ids {
        if id == mod_id {
            return true;
        }
    }
    false
}

fn render_browse_card(
    card_item: &BrowseCatalogMod,
    is_installed: bool,
    cover_img: Option<AnyElement>,
    on_action: UiCallback<BrowseAction>,
) -> gpui::Stateful<gpui::Div> {
    let mod_id = card_item.mod_id.clone();
    let card_id = SharedString::from(format!("browse-card-{mod_id}"));
    let btn_id = SharedString::from(format!("browse-btn-{mod_id}"));

    let cover_inner = match card_item.cover_state {
        BrowseCoverState::Loaded => match cover_img {
            Some(el) => el,
            None => render_browse_fallback_icon(),
        },
        BrowseCoverState::Loading => {
            ui::cover_image_skeleton(format!("browse-cover-skel-{mod_id}"))
        }
        BrowseCoverState::Failed | BrowseCoverState::None => render_browse_fallback_icon(),
    };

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
        .child(cover_inner);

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
                .font_family(theme::font_nier())
                .text_size(px(24.0))
                .font_weight(FontWeight::BOLD)
                .line_height(px(26.0))
                .text_color(theme::nier_dark())
                .child(ui::clamped_text(card_item.name.clone(), 1)),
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
                    .font_weight(FontWeight::SEMIBOLD)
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
                    .child(i18n::tr().browse_installed_badge),
            )
        });

    let description = div()
        .mt(px(6.0))
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .text_size(px(13.0))
        .line_height(px(17.5))
        .text_color(theme::nier_card_desc())
        .child(ui::clamped_text(card_item.description.clone(), 3));

    let action_btn_bg_id = SharedString::from(format!("browse-btn-bg-{}", card_item.mod_id));
    let action_btn = ui::animated_hover_surface(
        action_btn_bg_id,
        theme::nier_dark(),
        theme::nier_dark_hover(),
        999.0,
        div()
            .id(btn_id)
            .h(px(32.0))
            .px(px(14.0))
            .rounded_full()
            .text_color(theme::nier_light())
            .text_sm()
            .font_weight(FontWeight::BOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .on_click(move |_, window, cx| {
                on_action.emit(BrowseAction::OpenMod(mod_id.clone()), window, cx);
            })
            .child(
                svg()
                    .path("icons/arrow-right.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child(if is_installed {
                i18n::tr().browse_manage
            } else {
                i18n::tr().browse_view
            })
            .into_any_element(),
    );

    div()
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
        )
}

fn render_browse_fallback_icon() -> AnyElement {
    svg()
        .path("icons/package.svg")
        .size(px(42.0))
        .text_color(theme::nier_dark())
        .into_any_element()
}

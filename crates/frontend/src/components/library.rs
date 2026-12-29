use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::{AppState, CachedImageState};
use crate::theme;
use gpui::{
    div, img, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, ImageSource,
    ObjectFit, SharedString, Window,
};
use hot_ui::{HotAction, HotValue};
use yc_shared::PlayableModManifest;

#[derive(Clone, Debug, HotValue)]
pub enum LibraryCoverState {
    Loaded,
    Loading,
    Failed,
    None,
}

#[derive(Clone, Debug, HotValue)]
pub struct LibraryVariationItem {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct LibraryCatalogMod {
    pub id: String,
    pub name: String,
    pub description: String,
    pub hidden: bool,
    pub is_nams: bool,
    pub variations: Vec<LibraryVariationItem>,
    pub cover_slot: String,
    pub cover_state: LibraryCoverState,
}

#[derive(Clone, Debug, HotValue)]
pub struct LibraryInstalledMod {
    pub id: String,
    pub version: String,
    pub variation: Option<String>,
}

#[derive(Clone, Debug, HotValue)]
pub struct LibraryProps {
    pub installed_mods: Vec<LibraryInstalledMod>,
    pub catalog_mods: Vec<LibraryCatalogMod>,
}

#[derive(Clone, Debug, HotAction)]
pub enum LibraryAction {
    BrowseMods,
    OpenMod(String),
    UninstallMod(String),
}

pub fn render_library(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, mut slots) = {
        let state = state_entity.read(cx);
        let mut slots = UiSlots::new();

        let installed_mods: Vec<LibraryInstalledMod> = state
            .config
            .installed
            .mods
            .iter()
            .map(|inst| LibraryInstalledMod {
                id: inst.id.clone(),
                version: inst.version.clone(),
                variation: inst.variation.clone(),
            })
            .collect();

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

            let cover_slot = format!("lib-cover-{mod_id}");
            let cover_state = match cached {
                Some(CachedImageState::Loaded(render_img)) => {
                    slots = slots.with(
                        cover_slot.clone(),
                        ui::animated_fade_in(
                            format!("lib-cover-fade-{mod_id}"),
                            220,
                            img(ImageSource::Render(render_img))
                                .size_full()
                                .rounded_l(px(14.0))
                                .object_fit(ObjectFit::Fill)
                                .into_any_element(),
                        ),
                    );
                    LibraryCoverState::Loaded
                }
                Some(CachedImageState::Loading) => LibraryCoverState::Loading,
                Some(CachedImageState::Failed) => LibraryCoverState::Failed,
                None => LibraryCoverState::None,
            };

            let locale = crate::i18n::current_locale().code();
            let (is_nams, variations) = match manifest {
                PlayableModManifest::Classic(c) => (
                    false,
                    c.variations
                        .iter()
                        .map(|v| LibraryVariationItem {
                            id: v.id.clone(),
                            name: v.localized_name(locale).to_string(),
                        })
                        .collect(),
                ),
                PlayableModManifest::Nams(_) => (true, Vec::new()),
            };

            catalog_mods.push(LibraryCatalogMod {
                id: mod_id,
                name: manifest.localized_name(locale).to_string(),
                description: manifest.localized_description(locale).to_string(),
                hidden: manifest.hidden(),
                is_nams,
                variations,
                cover_slot,
                cover_state,
            });
        }

        (
            LibraryProps {
                installed_mods,
                catalog_mods,
            },
            slots,
        )
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: LibraryAction, _window, cx| match action {
        LibraryAction::BrowseMods => {
            se.update(cx, |s, cx| s.set_current_tab("browse".to_string(), cx));
        }
        LibraryAction::OpenMod(mod_id) => {
            se.update(cx, |s, cx| s.set_current_tab(format!("mod-{mod_id}"), cx));
        }
        LibraryAction::UninstallMod(mod_id) => {
            se.update(cx, |s, cx| {
                s.uninstall_mod_by_id(&mod_id, cx);
            });
        }
    });

    render_library_view(&props, &mut slots, on_action, window, cx)
}

#[hot_ui::hot_ui]
pub fn render_library_view(
    props: &LibraryProps,
    slots: &mut UiSlots,
    on_action: UiCallback<LibraryAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);
    let t = i18n::tr();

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
                .child(t.library_title),
        );

    if props.installed_mods.is_empty() {
        let cb = on_action.clone();
        return page
            .child(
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
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(t.library_empty_title),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgba(0xf5f2e4c7))
                            .child(t.library_empty_subtitle),
                    )
                    .child(ui::animated_hover_surface(
                        "library-empty-browse-bg",
                        theme::nier_dark(),
                        theme::nier_dark_hover(),
                        999.0,
                        div()
                            .id("library-empty-browse")
                            .h(px(36.0))
                            .px_4()
                            .rounded_full()
                            .text_color(theme::nier_light())
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(move |_, window, cx| {
                                cb.emit(LibraryAction::BrowseMods, window, cx);
                            })
                            .child(t.library_empty_action)
                            .into_any_element(),
                    )),
            )
            .into_any_element();
    }

    let mut grid = div().w_full().grid().grid_cols(2).gap(px(18.0));

    for (card_idx, (installed, manifest)) in
        ordered_library_mods(&props.installed_mods, &props.catalog_mods)
            .into_iter()
            .enumerate()
    {
        let cover_img = match manifest {
            Some(m) => slots.try_take(&m.cover_slot),
            None => None,
        };
        let card = render_library_card(installed, manifest, cover_img, on_action.clone());
        grid = grid.child(ui::animated_card_entrance(
            SharedString::from(format!("lib-card-anim-{}", installed.id)),
            card_idx,
            card.into_any_element(),
        ));
    }

    page.child(grid).into_any_element()
}

fn ordered_library_mods<'a>(
    installed_mods: &'a [LibraryInstalledMod],
    catalog_mods: &'a [LibraryCatalogMod],
) -> Vec<(&'a LibraryInstalledMod, Option<&'a LibraryCatalogMod>)> {
    let mut ordered = Vec::with_capacity(installed_mods.len());

    for catalog_mod in catalog_mods {
        for installed in installed_mods {
            if installed.id == catalog_mod.id {
                ordered.push((installed, Some(catalog_mod)));
            }
        }
    }

    for installed in installed_mods {
        if find_catalog_mod(catalog_mods, &installed.id).is_none() {
            ordered.push((installed, None));
        }
    }

    ordered
}

fn find_catalog_mod<'a>(
    catalog: &'a [LibraryCatalogMod],
    mod_id: &str,
) -> Option<&'a LibraryCatalogMod> {
    for item in catalog {
        if item.id == mod_id {
            return Some(item);
        }
    }
    None
}

fn resolve_variation_name(
    manifest: Option<&LibraryCatalogMod>,
    variation_id: &Option<String>,
) -> Option<String> {
    let m = match manifest {
        Some(m) => m,
        None => return None,
    };
    let vid = match variation_id {
        Some(v) => v,
        None => return None,
    };
    for v in &m.variations {
        if &v.id == vid {
            return Some(v.name.clone());
        }
    }
    None
}

fn render_library_card(
    installed: &LibraryInstalledMod,
    manifest: Option<&LibraryCatalogMod>,
    cover_img: Option<AnyElement>,
    on_action: UiCallback<LibraryAction>,
) -> gpui::Div {
    let mod_id = installed.id.clone();
    let mod_id_uninst = mod_id.clone();
    let cb_view = on_action.clone();
    let cb_uninst = on_action.clone();

    let title = match manifest {
        Some(m) => m.name.clone(),
        None => installed.id.clone(),
    };
    let description_text = match manifest {
        Some(m) => m.description.clone(),
        None => i18n::tr().library_manifest_missing_desc.to_string(),
    };
    let variation_name = resolve_variation_name(manifest, &installed.variation);
    let manifest_missing = manifest.is_none();

    let cover_inner = match manifest {
        Some(m) => match m.cover_state {
            LibraryCoverState::Loaded => match cover_img {
                Some(el) => el,
                None => render_library_fallback_icon(),
            },
            LibraryCoverState::Loading => {
                ui::cover_image_skeleton(format!("lib-cover-skel-{mod_id}"))
            }
            LibraryCoverState::Failed | LibraryCoverState::None => render_library_fallback_icon(),
        },
        None => render_library_fallback_icon(),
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
                .child(ui::clamped_text(title, 1)),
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
                .font_weight(FontWeight::SEMIBOLD)
                .child(format!("v{}", installed.version)),
        );

    let description = div()
        .mt(px(6.0))
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .text_size(px(13.0))
        .line_height(px(17.5))
        .text_color(theme::nier_card_desc())
        .child(ui::clamped_text(description_text, 3));

    let mut meta = div()
        .mt(px(6.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0));
    if let Some(vname) = variation_name {
        meta = meta.child(
            div()
                .max_w_full()
                .overflow_hidden()
                .px(px(6.0))
                .py(px(1.0))
                .rounded_full()
                .border_1()
                .border_color(theme::nier_dark())
                .text_color(theme::nier_dark())
                .text_size(px(11.0))
                .line_height(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .flex()
                .items_center()
                .gap(px(3.0))
                .child(
                    svg()
                        .path("icons/git-branch.svg")
                        .size(px(11.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_dark()),
                )
                .child(vname),
        );
    }
    if manifest_missing {
        meta = meta.child(
            div()
                .px(px(8.0))
                .py(px(3.0))
                .rounded_full()
                .bg(theme::warning_bg())
                .text_color(theme::white())
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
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
                .child(i18n::tr().library_manifest_unavailable),
        );
    }

    let view_btn_bg_id = SharedString::from(format!("lib-view-bg-{mod_id}"));
    let view_btn = ui::animated_hover_surface(
        view_btn_bg_id,
        theme::nier_dark(),
        theme::nier_dark_hover(),
        999.0,
        div()
            .id(SharedString::from(format!("lib-view-{mod_id}")))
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
                cb_view.emit(LibraryAction::OpenMod(mod_id.clone()), window, cx);
            })
            .child(
                svg()
                    .path("icons/arrow-right.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child(i18n::tr().library_view)
            .into_any_element(),
    );

    let uninstall_btn_bg_id = SharedString::from(format!("lib-uninstall-bg-{mod_id_uninst}"));
    let uninstall_btn = ui::animated_hover_surface(
        uninstall_btn_bg_id,
        theme::nier_dark(),
        theme::danger_bg(),
        999.0,
        div()
            .id(SharedString::from(format!("lib-uninstall-{mod_id_uninst}")))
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
                cb_uninst.emit(
                    LibraryAction::UninstallMod(mod_id_uninst.clone()),
                    window,
                    cx,
                );
            })
            .child(
                svg()
                    .path("icons/trash.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child(i18n::tr().library_uninstall)
            .into_any_element(),
    );

    div()
        .w_full()
        .min_w_0()
        .h(px(180.0))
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
                        .overflow_hidden()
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
        )
}

fn render_library_fallback_icon() -> AnyElement {
    svg()
        .path("icons/package.svg")
        .size(px(42.0))
        .text_color(theme::nier_dark())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(id: &str) -> LibraryInstalledMod {
        LibraryInstalledMod {
            id: id.to_string(),
            version: "1.0.0".to_string(),
            variation: None,
        }
    }

    fn catalog(id: &str) -> LibraryCatalogMod {
        LibraryCatalogMod {
            id: id.to_string(),
            name: id.to_string(),
            description: String::new(),
            hidden: false,
            is_nams: false,
            variations: Vec::new(),
            cover_slot: format!("lib-cover-{id}"),
            cover_state: LibraryCoverState::None,
        }
    }

    #[test]
    fn orders_installed_mods_by_manifest_catalog_order() {
        let installed_mods = vec![
            installed("mod-c"),
            installed("missing-1"),
            installed("mod-a"),
            installed("missing-2"),
            installed("mod-b"),
        ];
        let catalog_mods = vec![
            catalog("mod-a"),
            catalog("mod-uninstalled"),
            catalog("mod-b"),
            catalog("mod-c"),
        ];

        let ordered = ordered_library_mods(&installed_mods, &catalog_mods);
        let ids: Vec<&str> = ordered.iter().map(|(inst, _)| inst.id.as_str()).collect();
        let has_manifest: Vec<bool> = ordered.iter().map(|(_, m)| m.is_some()).collect();

        assert_eq!(ids, vec!["mod-a", "mod-b", "mod-c", "missing-1", "missing-2"]);
        assert_eq!(has_manifest, vec![true, true, true, false, false]);
    }
}

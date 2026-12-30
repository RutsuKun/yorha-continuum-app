pub mod base;
pub mod changelog;
pub mod info;
pub mod initialization;
pub mod legacy_electron;
pub mod profile;
pub mod update;
pub mod wine_select;

use crate::state::AppState;
use gpui::{AnyElement, App, Entity, Window};

enum ActiveModalKind {
    None,
    Initialization,
    Update,
    WineSelect,
    LegacyElectron,
    Profile,
    Changelog,
    Info,
}

pub fn render_modals(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let active = {
        let state = state_entity.read(cx);
        let has_live_update_modal = update::should_show_live_update_modal(
            &state.updater_status,
            state.is_game_opened,
            state.is_game_initializing,
        );

        if state.initialization_message.is_some() {
            ActiveModalKind::Initialization
        } else if state.show_update_preview_modal || has_live_update_modal {
            ActiveModalKind::Update
        } else if state.show_wine_modal && !state.wine_candidates.is_empty() {
            ActiveModalKind::WineSelect
        } else if state.show_legacy_electron_modal && !state.legacy_electron_installs.is_empty() {
            ActiveModalKind::LegacyElectron
        } else if state.show_profile_modal {
            ActiveModalKind::Profile
        } else if state.show_changelog_modal {
            ActiveModalKind::Changelog
        } else if state.active_info_modal.is_some() {
            ActiveModalKind::Info
        } else {
            ActiveModalKind::None
        }
    };

    match active {
        ActiveModalKind::None => None,
        ActiveModalKind::Initialization => initialization::render(state_entity, window, cx),
        ActiveModalKind::Update => Some(update::render(state_entity, window, cx)),
        ActiveModalKind::WineSelect => Some(wine_select::render(state_entity, window, cx)),
        ActiveModalKind::LegacyElectron => Some(legacy_electron::render(state_entity, window, cx)),
        ActiveModalKind::Profile => Some(profile::render(state_entity, window, cx)),
        ActiveModalKind::Changelog => Some(changelog::render(state_entity, window, cx)),
        ActiveModalKind::Info => info::render(state_entity, window, cx),
    }
}

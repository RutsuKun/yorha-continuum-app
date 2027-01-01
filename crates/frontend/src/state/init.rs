use super::{AppState, ManifestsLoadState, PvpState};
#[cfg(feature = "self-updater")]
use gpui::Entity;
use gpui::{Context, ScrollHandle};
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use yc_bridge::{BackendBridge, BackendEvent, ToastKind};
#[cfg(feature = "self-updater")]
use yc_shared::UpdateInfo;
use yc_shared::{
    current_release_profile, is_nexus_mods_build, AppConfig, ManifestCatalog, UpdateProgress,
    UpdateStatus, WineRuntimeInfo,
};

const MOD_RELEASE_POLL_INTERVAL: Duration = Duration::from_secs(60);
const APP_UPDATE_POLL_INTERVAL: Duration = Duration::from_secs(5 * 60);

fn is_periodic_update_channel(channel: &str) -> bool {
    matches!(channel, "stable" | "beta")
}

impl AppState {
    pub fn new(
        bridge: BackendBridge,
        #[cfg(feature = "self-updater")] gpui_updater: Option<Entity<gpui_updater::Updater>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let app_data_path = bridge.app_data_path();
        let environment_info = bridge.environment_info();

        let state = Self {
            bridge: bridge.clone(),
            #[cfg(feature = "self-updater")]
            gpui_updater: gpui_updater.clone(),
            config: AppConfig::default(),
            config_loaded: false,
            config_init_finished: false,
            pending_launch_mod_id: None,
            catalog: ManifestCatalog {
                mods: Vec::new(),
                launchers: Vec::new(),
            },
            manifests_state: ManifestsLoadState::Loading,
            current_sub_tab: "mod".to_string(),
            previous_non_mod_tab: None,
            app_data_path,
            environment_info,
            wine_runtime: WineRuntimeInfo::default(),
            wine_app_data_path: None,
            wine_candidates: Vec::new(),
            show_wine_modal: false,
            legacy_electron_installs: Vec::new(),
            show_legacy_electron_modal: false,
            is_uninstalling_legacy_electron: false,
            legacy_electron_error: None,
            auth_user: None,
            access_token: bridge.current_access_token(),
            synced_user_id: bridge.synced_user_id(),
            discord_user: None,
            is_game_opened: bridge.is_game_opened(),
            is_game_initializing: false,
            is_easter_egg_active: false,
            initialization_message: yc_backend::config_store::pending_initialization_message()
                .map(str::to_string),
            release_cache: HashMap::new(),
            checking_release_keys: HashSet::new(),
            download_progress: None,
            mod_busy_label: None,
            is_creating_shortcut: false,
            mod_error: None,
            show_account_menu: false,
            show_language_menu: false,
            hovered_nav_id: None,
            hovered_mod_btn_id: None,
            show_mod_menu: false,
            show_profile_modal: false,
            profile_name_draft: String::new(),
            profile_avatar_draft: None,
            profile_pending_avatar_path: None,
            profile_name_focus: cx.focus_handle(),
            is_saving_profile: false,
            active_info_modal: None,
            show_changelog_modal: false,
            changelog_loading: false,
            changelog_markdown: None,
            changelog_error: None,
            pvp: PvpState {
                leaderboard_page: 1,
                matches_page: 1,
                search_page: 1,
                ..Default::default()
            },
            pvp_search_focus: cx.focus_handle(),
            pvp_leaderboard_scroll: ScrollHandle::new(),
            pvp_matches_scroll: ScrollHandle::new(),
            updater_status: UpdateStatus::NotAvailable,
            updater_info: None,
            localized_update_notes: None,
            updater_progress: UpdateProgress::default(),
            updater_error: None,
            triggered_update_restart: false,
            show_update_preview_modal: false,
            update_preview_loading: false,
            update_preview_notes: None,
            update_preview_version: None,
            update_preview_downloading: false,
            update_preview_percent: 0,
            manual_update_check: false,
            toasts: Vec::new(),
            next_toast_id: 1,
            dragging_toast_id: None,
            blurred_bg_cache: HashMap::new(),
            cover_image_cache: HashMap::new(),
            troubleshooting_report: None,
            troubleshooting_loading: false,
            troubleshooting_manual_mod_id: None,
        };

        // Observe gpui-updater entity if active
        #[cfg(feature = "self-updater")]
        if let Some(updater_entity) = gpui_updater {
            cx.observe(&updater_entity, |this, updater, cx| {
                let u = updater.read(cx);
                match u.status() {
                    gpui_updater::UpdateStatus::Checking => {
                        this.updater_status = UpdateStatus::Checking;
                    }
                    gpui_updater::UpdateStatus::UpToDate => {
                        this.updater_status = UpdateStatus::NotAvailable;
                        if this.manual_update_check {
                            this.manual_update_check = false;
                            this.push_up_to_date_toast(cx);
                        }
                    }
                    gpui_updater::UpdateStatus::Available(ver) => {
                        this.manual_update_check = false;
                        this.triggered_update_restart = false;
                        let notes = u.available().and_then(|r| r.notes.clone());
                        this.updater_info = Some(UpdateInfo {
                            version: ver.to_string(),
                            notes,
                            package_type: None,
                            update_action: Some(yc_shared::UpdateAction::Auto),
                            store_url: None,
                            store_fallback_url: None,
                            store_name: None,
                        });
                        this.updater_status = UpdateStatus::Available;
                        this.refresh_localized_update_notes(cx);
                    }
                    gpui_updater::UpdateStatus::Downloading { downloaded, total } => {
                        this.updater_status = UpdateStatus::Downloading;
                        let pct = total
                            .filter(|t| *t > 0)
                            .map(|t| (*downloaded as f64 / t as f64) * 100.0)
                            .unwrap_or(0.0);
                        this.updater_progress = UpdateProgress {
                            percent: pct,
                            bytes_per_second: 0,
                        };
                    }
                    gpui_updater::UpdateStatus::Installing => {
                        this.updater_status = UpdateStatus::Downloading;
                        this.updater_progress.percent = 100.0;
                    }
                    gpui_updater::UpdateStatus::Staged(_) => {
                        this.updater_status = UpdateStatus::Downloaded;
                        if !this.triggered_update_restart {
                            this.triggered_update_restart = true;
                            this.trigger_update_install(cx);
                        }
                    }
                    gpui_updater::UpdateStatus::Errored(err) => {
                        let msg = err.to_string();
                        yc_backend::logging::log_backend(
                            "WARN",
                            "updater",
                            &format!("Update check failed: {msg}"),
                        );
                        this.updater_error = Some(msg.clone());
                        this.updater_status = UpdateStatus::Error;
                        if this.manual_update_check {
                            this.manual_update_check = false;
                            this.push_update_check_failed_toast(cx);
                        }
                    }
                    _ => {}
                }
                cx.notify();
            })
            .detach();
        }

        // Start backend event pump
        let events_rx = bridge.events();
        cx.spawn(async move |this, cx| {
            while let Ok(ev) = events_rx.recv().await {
                if this
                    .update(cx, |state, cx| state.handle_backend_event(ev, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        // Run initial config migration + manifests load
        let b = bridge.clone();
        cx.spawn(async move |this, cx| {
            let init_res = cx
                .background_executor()
                .spawn(async move { b.initialize_and_load_config() })
                .await;

            let _ = this.update(cx, |state, cx| {
                match init_res {
                    Ok(init) => {
                        state.config = init.config;
                        crate::i18n::set_preference(&state.config.language);
                        crate::animations::set_preference(state.config.animations_enabled);
                        state.config_loaded = true;
                        state.wine_candidates = init.wine_candidates;
                        state.refresh_wine_info();
                        if init.should_open_wine_modal && !state.wine_candidates.is_empty() {
                            state.show_wine_modal = true;
                        }
                    }
                    Err(err) => {
                        yc_backend::logging::log_backend(
                            "ERROR",
                            "config",
                            &format!("Failed to initialize/load config: {err}"),
                        );
                    }
                }
                state.config_init_finished = true;
                state.initialization_message = None;
                cx.notify();
            });

            // Detect legacy Electron installations in background (not used in Nexus builds)
            if !is_nexus_mods_build() {
                let b_legacy = bridge.clone();
                let this_legacy = this.clone();
                cx.spawn(async move |cx| {
                    let installs = cx
                        .background_executor()
                        .spawn(async move { b_legacy.detect_legacy_electron_installations() })
                        .await;
                    if !installs.is_empty() {
                        let _ = this_legacy.update(cx, |state, cx| {
                            state.legacy_electron_installs = installs;
                            state.show_legacy_electron_modal = true;
                            state.legacy_electron_error = None;
                            cx.notify();
                        });
                    }
                })
                .detach();
            }

            // Seed catalog immediately from disk cache or embedded build default
            // so installed mods can be viewed and launched right away even offline.
            let b_offline = bridge.clone();
            let offline_res = cx
                .background_executor()
                .spawn(async move { b_offline.load_offline_manifests() })
                .await;

            if let Ok(cat) = offline_res {
                let _ = this.update(cx, |state, cx| {
                    state.catalog = cat;
                    state.manifests_state = ManifestsLoadState::Fetched;
                    if state.config_loaded {
                        if let Some(mod_id) = state.pending_launch_mod_id.take() {
                            state.launch_shortcut_mod(&mod_id, cx);
                        }
                    }
                    cx.notify();
                });
            }

            // Fetch fresh manifests from network (caches to disk on success)
            let b2 = bridge.clone();
            let manifests_res = cx
                .background_executor()
                .spawn(async move { b2.runtime_handle().block_on(b2.fetch_manifests()) })
                .await;

            let _ = this.update(cx, |state, cx| {
                match manifests_res {
                    Ok(cat) => {
                        state.catalog = cat;
                        state.manifests_state = ManifestsLoadState::Fetched;
                        state.refresh_selected_mod_releases(cx);
                        if state.config_loaded {
                            if let Some(mod_id) = state.pending_launch_mod_id.take() {
                                state.launch_shortcut_mod(&mod_id, cx);
                            }
                        }
                    }
                    Err(err) => {
                        yc_backend::logging::log_backend(
                            "ERROR",
                            "manifests",
                            &format!("Failed to load manifests: {err}"),
                        );
                        if state.manifests_state != ManifestsLoadState::Fetched {
                            state.manifests_state = ManifestsLoadState::Error;
                        }
                    }
                }
                cx.notify();
            });

            // Fetch ranked seasons in background
            let b3 = bridge.clone();
            let seasons_res = cx
                .background_executor()
                .spawn(async move { b3.runtime_handle().block_on(b3.get_ranked_seasons()) })
                .await;
            if let Ok(seasons) = seasons_res {
                let _ = this.update(cx, |state, cx| {
                    state.pvp.seasons = seasons;
                    cx.notify();
                });
            }
        })
        .detach();

        // Periodically refresh release info for the currently selected mod so
        // available updates appear without requiring a view switch.
        if !is_nexus_mods_build() {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(MOD_RELEASE_POLL_INTERVAL)
                        .await;
                    let alive = this.update(cx, |state, cx| {
                        if state.manifests_state == ManifestsLoadState::Fetched
                            && state.mod_busy_label.is_none()
                        {
                            state.refresh_selected_mod_releases(cx);
                        }
                    });
                    if alive.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }

        // Periodically check for app updates on stable and beta channels so
        // long-running sessions are notified of new releases without restarting.
        let should_poll_app_updates = (yc_backend::platform::is_packaged()
            || std::env::var("FORCE_UPDATE_CHECK").ok().as_deref() == Some("1"))
            && is_periodic_update_channel(&current_release_profile().channel);
        if should_poll_app_updates {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(APP_UPDATE_POLL_INTERVAL)
                        .await;
                    let alive = this.update(cx, |state, cx| {
                        if matches!(
                            state.updater_status,
                            UpdateStatus::NotAvailable | UpdateStatus::Error
                        ) {
                            state.trigger_update_check(true, cx);
                        }
                    });
                    if alive.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }

        state
    }

    fn handle_backend_event(&mut self, event: BackendEvent, cx: &mut Context<Self>) {
        match event {
            BackendEvent::GameStatus { opened } => {
                self.is_game_opened = opened;
                if !opened {
                    self.is_game_initializing = false;
                }
            }
            BackendEvent::DiscordUser(u) => {
                self.discord_user = u;
            }
            BackendEvent::UpdaterStatus {
                status,
                info,
                error,
            } => {
                self.updater_status = status.clone();
                if info.is_some() {
                    self.updater_info = info;
                }
                if error.is_some() {
                    self.updater_error = error;
                }
                match status {
                    UpdateStatus::NotAvailable => {
                        if self.manual_update_check {
                            self.manual_update_check = false;
                            self.push_up_to_date_toast(cx);
                        }
                    }
                    UpdateStatus::Available => {
                        self.manual_update_check = false;
                        self.triggered_update_restart = false;
                        self.refresh_localized_update_notes(cx);
                    }
                    UpdateStatus::Downloaded => {
                        if !self.triggered_update_restart {
                            self.triggered_update_restart = true;
                            self.trigger_update_install(cx);
                        }
                    }
                    UpdateStatus::Error => {
                        if self.manual_update_check {
                            self.manual_update_check = false;
                            self.push_update_check_failed_toast(cx);
                        }
                    }
                    UpdateStatus::Exit => {
                        self.manual_update_check = false;
                    }
                    _ => {}
                }
            }
            BackendEvent::UpdaterProgress(p) => {
                self.updater_progress = p;
            }
            BackendEvent::DownloadProgress(p) => {
                self.download_progress = Some(p);
            }
            BackendEvent::AuthChanged {
                user,
                access_token,
                synced_user_id,
            } => {
                let prev_synced = self.synced_user_id.clone();
                let was_logged_in = self.auth_user.is_some();
                self.auth_user = user;
                if !was_logged_in && self.auth_user.is_some() {
                    // Login finished in the browser: bring the app window back to front.
                    Self::activate_and_focus_windows(cx);
                }
                self.access_token = access_token;
                if synced_user_id.is_some() {
                    self.synced_user_id = synced_user_id;
                } else if self.auth_user.is_none() {
                    self.synced_user_id = None;
                }
                if prev_synced.is_none()
                    && self.synced_user_id.is_some()
                    && self.pvp.selected_player.is_none()
                {
                    match self.current_sub_tab.as_str() {
                        "matches" => self.load_matches(cx),
                        "stats" => self.load_stats(cx),
                        _ => {}
                    }
                }
            }
            BackendEvent::LaunchModRequested(mod_id) => {
                if !self.config_loaded || self.manifests_state != ManifestsLoadState::Fetched {
                    self.pending_launch_mod_id = Some(mod_id);
                } else {
                    self.launch_shortcut_mod(&mod_id, cx);
                }
            }
            BackendEvent::ActivateWindow => {
                Self::activate_and_focus_windows(cx);
            }
            BackendEvent::StartingSteam => {
                self.push_toast(
                    ToastKind::Info,
                    crate::i18n::tr().toast_starting_steam.to_string(),
                    cx,
                );
            }
            BackendEvent::Toast { kind, message } => {
                self.push_toast(kind, message, cx);
            }
        }
        cx.notify();
    }

    fn activate_and_focus_windows(cx: &mut Context<Self>) {
        cx.defer(|cx| {
            cx.activate(true);
            for handle in cx.windows() {
                let _ = handle.update(cx, |_, window, _| {
                    crate::assets::restore_and_focus_window(window);
                    window.activate_window();
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periodic_update_channel_matches_only_stable_and_beta() {
        assert!(is_periodic_update_channel("stable"));
        assert!(is_periodic_update_channel("beta"));
        assert!(!is_periodic_update_channel("dev"));
        assert!(!is_periodic_update_channel("nexus"));
        assert!(!is_periodic_update_channel(""));
    }
}

#[cfg(feature = "self-updater")]
use gpui::Entity;
use gpui::{Context, FocusHandle, RenderImage, ScrollHandle};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

const MOD_RELEASE_POLL_INTERVAL: Duration = Duration::from_secs(60);
const APP_UPDATE_POLL_INTERVAL: Duration = Duration::from_secs(5 * 60);

fn is_periodic_update_channel(channel: &str) -> bool {
    matches!(channel, "stable" | "beta")
}
use yc_bridge::{
    BackendBridge, BackendEvent, LegacyElectronInstallation, ToastKind, TroubleshootingReport,
};
use yc_shared::{
    build_mod_launcher_args, current_release_profile, is_nexus_mods_build, AppConfig, AuthFlow,
    AuthUser, DiscordUserWithRoles, DownloadProgress, EnvironmentInfo, LeaderboardPage,
    ManifestCatalog, ManifestRelease, MatchHistoryPage, ModLauncherArgsOptions,
    PlayableModManifest, PlayerInfo, PlayerStats, ProfileUpdatePayload, RankedMode, RankedSeason,
    SearchUserPage, SelectedPvpPlayer, UpdateInfo, UpdateProgress, UpdateStatus, WineRuntimeInfo,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestsLoadState {
    Loading,
    Fetched,
    Error,
}

#[derive(Clone)]
pub enum CachedImageState {
    Loading,
    Loaded(Arc<RenderImage>),
    Failed,
}

#[derive(Debug, Clone)]
pub struct ToastItem {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModActionKind {
    Install,
    Update,
    Uninstall,
}

#[derive(Debug, Clone)]
pub struct ModActionError {
    pub action: ModActionKind,
    pub variation_override: Option<String>,
    pub message: String,
}

impl ModActionError {
    pub fn title(&self) -> &'static str {
        let t = crate::i18n::tr();
        match self.action {
            ModActionKind::Install => t.mod_err_install,
            ModActionKind::Update => t.mod_err_update,
            ModActionKind::Uninstall => t.mod_err_uninstall,
        }
    }
}

pub fn mod_release_cache_key(mod_id: &str, variation_id: Option<&str>) -> String {
    match variation_id {
        Some(v) => format!("mod:{mod_id}:{v}"),
        None => format!("mod:{mod_id}"),
    }
}

pub fn launcher_release_cache_key(launcher_id: &str) -> String {
    format!("launcher:{launcher_id}")
}

#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct PvpState {
    pub seasons: Vec<RankedSeason>,
    pub selected_mode: Option<RankedMode>,
    pub selected_season_id: Option<i32>,
    pub selected_player: Option<SelectedPvpPlayer>,
    pub search_query: String,
    pub search_results: Option<SearchUserPage>,
    pub search_page: i32,
    pub search_loading: bool,
    pub search_open: bool,
    pub search_error: Option<String>,
    pub search_generation: u64,
    pub show_season_dropdown: bool,
    pub leaderboard: Option<LeaderboardPage>,
    pub leaderboard_page: i32,
    pub leaderboard_loading: bool,
    pub matches: Option<MatchHistoryPage>,
    pub matches_page: i32,
    pub matches_loading: bool,
    pub stats: Option<PlayerStats>,
    pub stats_loading: bool,
    pub error: Option<String>,
}

pub struct AppState {
    pub bridge: BackendBridge,
    #[cfg(feature = "self-updater")]
    pub gpui_updater: Option<Entity<gpui_updater::Updater>>,

    // Core config & manifests
    pub config: AppConfig,
    pub config_loaded: bool,
    pub config_init_finished: bool,
    pub pending_launch_mod_id: Option<String>,
    pub catalog: ManifestCatalog,
    pub manifests_state: ManifestsLoadState,
    pub current_sub_tab: String,
    pub previous_non_mod_tab: Option<String>,
    pub app_data_path: String,
    pub environment_info: EnvironmentInfo,

    // Wine & Runtime
    pub wine_runtime: WineRuntimeInfo,
    pub wine_app_data_path: Option<String>,
    pub wine_candidates: Vec<WineRuntimeInfo>,
    pub show_wine_modal: bool,

    // Legacy Electron migration modal
    pub legacy_electron_installs: Vec<LegacyElectronInstallation>,
    pub show_legacy_electron_modal: bool,
    pub is_uninstalling_legacy_electron: bool,
    pub legacy_electron_error: Option<String>,

    // Auth & Discord
    pub auth_user: Option<AuthUser>,
    pub access_token: Option<String>,
    pub synced_user_id: Option<String>,
    pub discord_user: Option<DiscordUserWithRoles>,

    // Game & Mod operations
    pub is_game_opened: bool,
    pub is_game_initializing: bool,
    pub is_easter_egg_active: bool,
    pub initialization_message: Option<String>,
    pub release_cache: HashMap<String, ManifestRelease>,
    checking_release_keys: HashSet<String>,
    pub download_progress: Option<DownloadProgress>,
    pub mod_busy_label: Option<String>,
    pub is_creating_shortcut: bool,
    pub mod_error: Option<ModActionError>,

    // Dropdowns & Modals
    pub show_account_menu: bool,
    pub show_language_menu: bool,
    pub hovered_nav_id: Option<&'static str>,
    pub hovered_mod_btn_id: Option<String>,
    pub show_mod_menu: bool,
    pub show_profile_modal: bool,
    pub profile_name_draft: String,
    pub profile_avatar_draft: Option<String>,
    pub profile_pending_avatar_path: Option<String>,
    pub profile_name_focus: FocusHandle,
    pub is_saving_profile: bool,
    pub active_info_modal: Option<(Option<&'static str>, String, String)>,
    pub show_changelog_modal: bool,
    pub changelog_loading: bool,
    pub changelog_markdown: Option<String>,
    pub changelog_error: Option<String>,

    // PvP Ranked state
    pub pvp: PvpState,
    pub pvp_search_focus: FocusHandle,
    pub pvp_leaderboard_scroll: ScrollHandle,
    pub pvp_matches_scroll: ScrollHandle,

    // Updater state
    pub updater_status: UpdateStatus,
    pub updater_info: Option<UpdateInfo>,
    pub localized_update_notes: Option<(String, String, String)>,
    pub updater_progress: UpdateProgress,
    pub updater_error: Option<String>,
    triggered_update_restart: bool,
    pub show_update_preview_modal: bool,
    pub update_preview_loading: bool,
    pub update_preview_notes: Option<String>,
    pub update_preview_version: Option<String>,
    pub update_preview_downloading: bool,
    pub update_preview_percent: i32,
    manual_update_check: bool,

    // Toasts
    pub toasts: Vec<ToastItem>,
    next_toast_id: u64,
    pub dragging_toast_id: Option<u64>,

    // Blurred background cache (URL -> Loading / Loaded / Failed)
    pub blurred_bg_cache: HashMap<String, CachedImageState>,
    // Cropped card cover cache (URL -> Loading / Loaded / Failed)
    pub cover_image_cache: HashMap<String, CachedImageState>,

    // Troubleshooting & diagnostics
    pub troubleshooting_report: Option<TroubleshootingReport>,
    pub troubleshooting_loading: bool,
    /// `None` = "Run all mods", `Some(mod_id)` = selected installed mod for manual launch command
    pub troubleshooting_manual_mod_id: Option<String>,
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

    pub fn push_toast(&mut self, kind: ToastKind, message: String, cx: &mut Context<Self>) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem { id, kind, message });
        if self.toasts.len() > 4 {
            let excess = self.toasts.len() - 4;
            self.toasts.drain(0..excess);
        }
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(4))
                .await;
            let mut deferred_by_drag = false;
            loop {
                let is_dragging = this
                    .read_with(cx, |state, _| {
                        state.dragging_toast_id == Some(id)
                            && state.toasts.iter().any(|t| t.id == id)
                    })
                    .unwrap_or(false);
                if !is_dragging {
                    break;
                }
                deferred_by_drag = true;
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
            }
            if deferred_by_drag {
                cx.background_executor()
                    .timer(Duration::from_millis(1500))
                    .await;
            }
            let _ = this.update(cx, |state, cx| {
                if state.dragging_toast_id == Some(id) {
                    return;
                }
                let before = state.toasts.len();
                state.toasts.retain(|t| t.id != id);
                if state.toasts.len() != before {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn set_toast_dragging(&mut self, id: u64, dragging: bool) {
        if dragging {
            self.dragging_toast_id = Some(id);
        } else if self.dragging_toast_id == Some(id) {
            self.dragging_toast_id = None;
        }
    }

    pub fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.dragging_toast_id == Some(id) {
            self.dragging_toast_id = None;
        }
        let before = self.toasts.len();
        self.toasts.retain(|t| t.id != id);
        if self.toasts.len() != before {
            cx.notify();
        }
    }

    pub fn has_pending_config_save(&self) -> bool {
        !self.config_init_finished || yc_backend::config_store::has_pending_config_save()
    }

    pub fn save_config(&self) {
        if !self.config_loaded {
            return;
        }
        let _ = self.bridge.save_config(&self.config);
    }

    pub fn animations_enabled(&self) -> bool {
        self.config
            .effective_animations_enabled(crate::animations::system_enabled())
    }

    pub fn toggle_animations(&mut self, cx: &mut Context<Self>) {
        let next = !self.animations_enabled();
        self.config.animations_enabled = Some(next);
        crate::animations::set_preference(Some(next));
        self.save_config();
        cx.notify();
    }

    pub fn uninstall_legacy_electron_versions(&mut self, cx: &mut Context<Self>) {
        if self.is_uninstalling_legacy_electron || self.legacy_electron_installs.is_empty() {
            return;
        }

        let installs = self.legacy_electron_installs.clone();
        let bridge = self.bridge.clone();
        self.is_uninstalling_legacy_electron = true;
        self.legacy_electron_error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { bridge.uninstall_legacy_electron_installations(&installs) })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.is_uninstalling_legacy_electron = false;
                state.legacy_electron_installs = res.remaining;
                if state.legacy_electron_installs.is_empty() {
                    state.show_legacy_electron_modal = false;
                    state.legacy_electron_error = None;
                    state.push_toast(
                        ToastKind::Success,
                        crate::i18n::tr().modal_legacy_electron_success.to_string(),
                        cx,
                    );
                } else {
                    let err_msg = if res.errors.is_empty() {
                        crate::i18n::tr().modal_legacy_electron_failed.to_string()
                    } else {
                        format!(
                            "{}\n{}",
                            crate::i18n::tr().modal_legacy_electron_failed,
                            res.errors.join("\n")
                        )
                    };
                    state.legacy_electron_error = Some(err_msg);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_language(&mut self, language_code: String, cx: &mut Context<Self>) {
        let normalized = match language_code.trim() {
            "system" | "en" | "de" | "th" | "zh-CN" | "ja" | "pl" => {
                language_code.trim().to_string()
            }
            _ => yc_shared::DEFAULT_LANGUAGE.to_string(),
        };
        self.config.language = normalized;
        crate::i18n::set_preference(&self.config.language);
        self.changelog_markdown = None;
        self.changelog_error = None;
        self.refresh_localized_update_notes(cx);
        self.show_language_menu = false;
        self.save_config();
        let toast = crate::i18n::tr().settings_language_updated.to_string();
        self.push_toast(ToastKind::Success, toast, cx);
        cx.notify();
    }

    fn launch_shortcut_mod(&mut self, mod_id: &str, cx: &mut Context<Self>) {
        self.push_toast(
            ToastKind::Info,
            format!("{}: {mod_id}", crate::i18n::tr().toast_launching_shortcut_mod),
            cx,
        );
        self.set_current_tab(format!("mod-{mod_id}"), cx);
        self.launch_current_mod(false, cx);
    }

    pub fn refresh_wine_info(&mut self) {
        if cfg!(target_os = "windows") {
            self.wine_runtime = WineRuntimeInfo::default();
            self.wine_app_data_path = None;
            return;
        }

        let configured_wine = self
            .config
            .wine_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let configured_game = self
            .config
            .game_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        self.wine_runtime = match configured_wine {
            Some(wp) => self.bridge.detect_wine_runtime(configured_game, Some(wp)),
            None => WineRuntimeInfo::default(),
        };
        self.wine_app_data_path = if configured_wine.is_none() && configured_game.is_none() {
            None
        } else {
            self.bridge
                .detect_wine_app_data_path(configured_game, configured_wine)
        };
    }

    pub fn select_wine_path(
        &mut self,
        chosen_path: Option<String>,
        show_toast: bool,
        cx: &mut Context<Self>,
    ) {
        let normalized = chosen_path.and_then(|p| {
            let trimmed = p.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        });

        if !cfg!(target_os = "windows") {
            if let Some(wp) = normalized.as_deref() {
                let mut next_game_path: Option<String> = None;
                if let Some(current_game) = self
                    .config
                    .game_path
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    if self
                        .bridge
                        .verify_game_in_wine_runtime(Some(current_game), Some(wp))
                        .valid
                    {
                        next_game_path = Some(current_game.to_string());
                    }
                }
                if next_game_path.is_none() {
                    next_game_path = self.bridge.detect_game_path_for_wine_runtime(Some(wp));
                }
                self.config.game_path = next_game_path;
            }
        }

        self.config.wine_path = normalized;
        self.save_config();
        self.refresh_wine_info();
        self.show_wine_modal = false;
        self.hovered_mod_btn_id = None;
        if show_toast {
            self.push_toast(
                ToastKind::Success,
                crate::i18n::tr().settings_wine_updated_toast.to_string(),
                cx,
            );
        }
        cx.notify();
    }

    pub fn detect_wine_runtime_interactive(&mut self, cx: &mut Context<Self>) {
        if cfg!(target_os = "windows") {
            return;
        }

        let cands = self.bridge.detect_wine_candidates(None);
        if cands.len() > 1 {
            self.wine_candidates = cands;
            self.show_wine_modal = true;
            self.hovered_mod_btn_id = None;
            cx.notify();
        } else if let Some(first) = cands.into_iter().next() {
            let label = first.label.clone();
            self.select_wine_path(first.path, false, cx);
            self.push_toast(
                ToastKind::Success,
                format!("{}: {label}", crate::i18n::tr().toast_wine_detected),
                cx,
            );
        } else {
            self.push_toast(
                ToastKind::Info,
                crate::i18n::tr().settings_wine_none_detected_toast.to_string(),
                cx,
            );
            cx.notify();
        }
    }

    pub fn update_game_path(
        &mut self,
        path: String,
        toast_message: &str,
        cx: &mut Context<Self>,
    ) {
        self.config.game_path = Some(path.clone());

        if !cfg!(target_os = "windows") {
            let cands = self.bridge.detect_wine_candidates(Some(&path));
            if cands.len() > 1 {
                let current_matches = self
                    .config
                    .wine_path
                    .as_deref()
                    .is_some_and(|wp| cands.iter().any(|c| c.path.as_deref() == Some(wp)));
                if !current_matches {
                    self.config.wine_path = cands[0].path.clone();
                }
                self.wine_candidates = cands;
                self.show_wine_modal = true;
                self.hovered_mod_btn_id = None;
            } else if let Some(first) = cands.into_iter().next() {
                self.config.wine_path = first.path;
            } else {
                let current_valid = self.config.wine_path.as_deref().is_some_and(|wp| {
                    self.bridge
                        .verify_game_in_wine_runtime(Some(&path), Some(wp))
                        .valid
                });
                if !current_valid {
                    let fallback = self.bridge.detect_wine_runtime(Some(&path), None);
                    self.config.wine_path = fallback.path;
                }
            }
        }

        self.save_config();
        self.refresh_wine_info();
        self.push_toast(ToastKind::Success, toast_message.to_string(), cx);
        cx.notify();
    }

    pub fn set_current_tab(&mut self, tab: String, cx: &mut Context<Self>) {
        let next_tab = if is_nexus_mods_build()
            && tab != "mod-nao-pvp"
            && tab != "settings"
            && tab != "troubleshooting"
        {
            "mod-nao-pvp".to_string()
        } else {
            tab
        };

        if next_tab.starts_with("mod-") && !self.config.current_tab.starts_with("mod-") {
            self.previous_non_mod_tab = Some(self.config.current_tab.clone());
        } else if !next_tab.starts_with("mod-") {
            self.previous_non_mod_tab = None;
        }

        self.config.current_tab = next_tab;
        self.current_sub_tab = "mod".to_string();
        self.show_account_menu = false;
        self.show_language_menu = false;
        self.show_mod_menu = false;
        self.hovered_mod_btn_id = None;
        self.mod_error = None;
        self.save_config();
        self.refresh_selected_mod_releases(cx);
        if self.config.current_tab == "troubleshooting" {
            self.refresh_troubleshooting(cx);
        }
        cx.notify();
    }

    pub fn navigate_back_from_mod(&mut self, cx: &mut Context<Self>) {
        let target = resolve_back_from_mod_target(
            self.previous_non_mod_tab.as_deref(),
            !self.config.installed.mods.is_empty(),
        );
        self.set_current_tab(target, cx);
    }

    pub fn set_current_sub_tab(&mut self, sub_tab: &str, cx: &mut Context<Self>) {
        self.current_sub_tab = sub_tab.to_string();
        self.show_account_menu = false;
        self.show_mod_menu = false;
        self.hovered_mod_btn_id = None;
        match sub_tab {
            "troubleshooting" => self.refresh_troubleshooting(cx),
            "leaderboard" => self.load_leaderboard(cx),
            "matches" => {
                if self.pvp.selected_player.is_none()
                    && self.auth_user.is_some()
                    && self.synced_user_id.is_none()
                {
                    let bridge = self.bridge.clone();
                    self.bridge.spawn(async move {
                        bridge.sync_current_user().await;
                    });
                } else {
                    self.load_matches(cx);
                }
            }
            "stats" => {
                if self.pvp.selected_player.is_none()
                    && self.auth_user.is_some()
                    && self.synced_user_id.is_none()
                {
                    let bridge = self.bridge.clone();
                    self.bridge.spawn(async move {
                        bridge.sync_current_user().await;
                    });
                } else {
                    self.load_stats(cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    pub fn current_manifest(&self) -> Option<PlayableModManifest> {
        let mod_id = self.config.current_tab.strip_prefix("mod-")?;
        self.catalog
            .mods
            .iter()
            .find(|m| m.id() == mod_id)
            .cloned()
    }

    fn resolve_mod_release_target(
        &self,
        manifest: &PlayableModManifest,
    ) -> Option<(String, String, String, String)> {
        let installed = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id());

        match manifest {
            PlayableModManifest::Classic(c) => {
                let var = installed
                    .and_then(|e| e.variation.as_deref())
                    .and_then(|vid| c.variations.iter().find(|v| v.id == vid))
                    .or_else(|| manifest.default_variation());
                let v = var?;
                let rel = v.release.clone()?;
                Some((
                    c.id.clone(),
                    mod_release_cache_key(&c.id, Some(&v.id)),
                    rel,
                    v.launcher.clone(),
                ))
            }
            PlayableModManifest::Nams(n) => {
                let rel = n.release.clone()?;
                Some((
                    n.id.clone(),
                    mod_release_cache_key(&n.id, None),
                    rel,
                    n.launcher.clone(),
                ))
            }
        }
    }

    pub fn mod_needs_update(
        &self,
        manifest: &PlayableModManifest,
        variation_id: Option<&str>,
    ) -> bool {
        let Some(installed_mod) = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id())
        else {
            return false;
        };

        let effective_variation_id = match manifest {
            PlayableModManifest::Classic(classic) => variation_id
                .or(installed_mod.variation.as_deref())
                .and_then(|vid| classic.variations.iter().find(|v| v.id == vid))
                .map(|v| v.id.as_str())
                .or_else(|| manifest.default_variation().map(|v| v.id.as_str())),
            PlayableModManifest::Nams(_) => None,
        };

        let mod_cache_key = mod_release_cache_key(manifest.id(), effective_variation_id);
        let mod_needs_update = self
            .release_cache
            .get(&mod_cache_key)
            .map(|rel| installed_mod.version != rel.version)
            .unwrap_or(false);

        let launcher_needs_update = manifest
            .launcher_id(effective_variation_id)
            .and_then(|lid| {
                let inst = self
                    .config
                    .installed
                    .launchers
                    .iter()
                    .find(|l| l.id == lid)?;
                let rel = self.release_cache.get(&launcher_release_cache_key(lid))?;
                Some(inst.version != rel.version)
            })
            .unwrap_or(false);

        mod_needs_update || launcher_needs_update
    }

    pub fn outdated_installed_mods(&self) -> Vec<(PlayableModManifest, Option<String>)> {
        self.config
            .installed
            .mods
            .iter()
            .filter_map(|installed| {
                let manifest = self
                    .catalog
                    .mods
                    .iter()
                    .find(|m| m.id() == installed.id)?;
                if self.mod_needs_update(manifest, installed.variation.as_deref()) {
                    Some((manifest.clone(), installed.variation.clone()))
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn refresh_selected_mod_releases(&mut self, cx: &mut Context<Self>) {
        let mut manifests_to_check: Vec<PlayableModManifest> = Vec::new();
        if let Some(manifest) = self.current_manifest() {
            manifests_to_check.push(manifest);
        }
        if self.config.run_all_mods {
            for installed in &self.config.installed.mods {
                if !manifests_to_check.iter().any(|m| m.id() == installed.id) {
                    if let Some(manifest) =
                        self.catalog.mods.iter().find(|m| m.id() == installed.id)
                    {
                        manifests_to_check.push(manifest.clone());
                    }
                }
            }
        }

        let mut mod_targets: Vec<(String, String, String)> = Vec::new();
        let mut launcher_targets: Vec<(String, String)> = Vec::new();
        let mut seen_launchers: HashSet<String> = HashSet::new();

        for manifest in &manifests_to_check {
            let Some((mod_id, mod_cache_key, mod_release_url, launcher_id)) =
                self.resolve_mod_release_target(manifest)
            else {
                continue;
            };
            if !self.checking_release_keys.insert(mod_cache_key.clone()) {
                continue;
            }
            mod_targets.push((mod_id, mod_cache_key, mod_release_url));
            if seen_launchers.insert(launcher_id.clone()) {
                if let Some(launcher) = self.catalog.launchers.iter().find(|l| l.id == launcher_id)
                {
                    launcher_targets.push((launcher.id.clone(), launcher.release.clone()));
                }
            }
        }

        if mod_targets.is_empty() {
            return;
        }

        let keys_to_clear: Vec<String> = mod_targets.iter().map(|(_, k, _)| k.clone()).collect();
        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let (mod_results, launcher_results) = cx
                .background_executor()
                .spawn(async move {
                    bridge.runtime_handle().block_on(async {
                        let mod_futs = mod_targets.into_iter().map(|(mid, key, url)| {
                            let b = bridge.clone();
                            async move { (key, b.fetch_release(&mid, &url).await.ok()) }
                        });
                        let launcher_futs = launcher_targets.into_iter().map(|(lid, url)| {
                            let b = bridge.clone();
                            async move { (lid.clone(), b.fetch_release(&lid, &url).await.ok()) }
                        });
                        futures::future::join(
                            futures::future::join_all(mod_futs),
                            futures::future::join_all(launcher_futs),
                        )
                        .await
                    })
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                for key in keys_to_clear {
                    state.checking_release_keys.remove(&key);
                }
                let mut changed = false;
                for (key, rel) in mod_results {
                    if let Some(r) = rel {
                        if state.release_cache.get(&key) != Some(&r) {
                            state.release_cache.insert(key, r);
                            changed = true;
                        }
                    }
                }
                for (lid, rel) in launcher_results {
                    if let Some(r) = rel {
                        let key = launcher_release_cache_key(&lid);
                        if state.release_cache.get(&key) != Some(&r) {
                            state.release_cache.insert(key, r);
                            changed = true;
                        }
                    }
                }
                if changed {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn install_or_update_current_mod(
        &mut self,
        variation_override: Option<String>,
        is_update: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        if self.mod_busy_label.is_some() {
            return;
        }
        self.show_mod_menu = false;
        self.mod_error = None;
        self.download_progress = None;
        let t = crate::i18n::tr();
        self.mod_busy_label = Some(if is_update {
            t.mod_updating.to_string()
        } else {
            t.mod_installing.to_string()
        });
        cx.notify();

        let bridge = self.bridge.clone();
        let catalog = self.catalog.clone();
        let config = self.config.clone();
        let variation_override_for_err = variation_override.clone();
        let var_id = variation_override.or_else(|| {
            config
                .installed
                .mods
                .iter()
                .find(|m| m.id == manifest.id())
                .and_then(|m| m.variation.clone())
        });

        let batch_updates =
            if is_update && config.run_all_mods && variation_override_for_err.is_none() {
                self.outdated_installed_mods()
            } else {
                Vec::new()
            };

        cx.spawn(async move |this, cx| {
            let res: (Option<AppConfig>, anyhow::Result<AppConfig>) = cx
                .background_executor()
                .spawn(async move {
                    bridge.runtime_handle().block_on(async {
                        if !batch_updates.is_empty() {
                            let mut cfg = config;
                            for (m, v) in batch_updates {
                                match bridge
                                    .update_mod(&catalog, &m, v.as_deref(), cfg.clone())
                                    .await
                                {
                                    Ok(next_cfg) => cfg = next_cfg,
                                    Err(err) => return (Some(cfg), Err(err)),
                                }
                            }
                            (None, Ok(cfg))
                        } else if is_update {
                            (
                                None,
                                bridge
                                    .update_mod(&catalog, &manifest, var_id.as_deref(), config)
                                    .await,
                            )
                        } else {
                            (
                                None,
                                bridge
                                    .install_mod(&catalog, &manifest, var_id.as_deref(), config)
                                    .await,
                            )
                        }
                    })
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.mod_busy_label = None;
                state.download_progress = None;
                match res {
                    (_, Ok(new_cfg)) => {
                        state.config = new_cfg;
                        state.refresh_selected_mod_releases(cx);
                    }
                    (partial_cfg, Err(err)) => {
                        if let Some(cfg) = partial_cfg {
                            state.config = cfg;
                        }
                        state.mod_error = Some(ModActionError {
                            action: if is_update {
                                ModActionKind::Update
                            } else {
                                ModActionKind::Install
                            },
                            variation_override: variation_override_for_err,
                            message: err.to_string(),
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn uninstall_mod_by_id(&mut self, mod_id: &str, cx: &mut Context<Self>) {
        if self.mod_busy_label.is_some() {
            return;
        }
        self.show_mod_menu = false;
        self.mod_error = None;
        self.download_progress = None;
        self.mod_busy_label = Some(crate::i18n::tr().mod_uninstalling.to_string());
        cx.notify();

        let bridge = self.bridge.clone();
        let catalog = self.catalog.clone();
        let config = self.config.clone();
        let manifest = self.catalog.mods.iter().find(|m| m.id() == mod_id).cloned();
        let shortcut_name = manifest
            .as_ref()
            .map(|m| m.name().to_string())
            .unwrap_or_else(|| mod_id.to_string());
        let mod_id_owned = mod_id.to_string();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge.uninstall_mod(
                        &catalog,
                        manifest.as_ref(),
                        &mod_id_owned,
                        &shortcut_name,
                        config,
                    )
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.mod_busy_label = None;
                state.download_progress = None;
                match res {
                    Ok(new_cfg) => {
                        state.config = new_cfg;
                        state.mod_error = None;
                        state.refresh_selected_mod_releases(cx);
                    }
                    Err(err) => {
                        state.mod_error = Some(ModActionError {
                            action: ModActionKind::Uninstall,
                            variation_override: None,
                            message: err.to_string(),
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn create_desktop_shortcut_for_current_mod(&mut self, cx: &mut Context<Self>) {
        if self.is_creating_shortcut || self.mod_busy_label.is_some() {
            return;
        }
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        if self.config.game_path.is_none() {
            self.push_toast(
                ToastKind::Error,
                crate::i18n::tr().toast_install_mod_and_game_path.to_string(),
                cx,
            );
            return;
        }
        self.show_mod_menu = false;
        self.is_creating_shortcut = true;
        cx.notify();

        let bridge = self.bridge.clone();
        let mod_id = manifest.id().to_string();
        let mod_name = manifest.name().to_string();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { bridge.create_desktop_shortcut(&mod_id, &mod_name) })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.is_creating_shortcut = false;
                if let Err(err) = res {
                    state.push_toast(
                        ToastKind::Error,
                        format!("{}: {err}", crate::i18n::tr().toast_shortcut_failed),
                        cx,
                    );
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn launch_current_mod(&mut self, multiple_instances: bool, cx: &mut Context<Self>) {
        if self.config.run_all_mods && !self.outdated_installed_mods().is_empty() {
            self.install_or_update_current_mod(None, true, cx);
            return;
        }
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        let Some(game_path) = self.config.game_path.clone() else {
            self.push_toast(
                ToastKind::Error,
                crate::i18n::tr().toast_set_game_path_first.to_string(),
                cx,
            );
            return;
        };

        let installed_entry = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id());
        let var_id = installed_entry.and_then(|e| e.variation.as_deref());
        let Some(launcher_id) = manifest.launcher_id(var_id) else {
            return;
        };
        let Some(launcher) = self.catalog.launchers.iter().find(|l| l.id == launcher_id) else {
            return;
        };

        let base_player_info = self.build_player_info(None);
        let instances = if multiple_instances {
            self.config.game_instances_count.max(1)
        } else {
            1
        };

        let was_already_opened = self.is_game_opened;
        let easter_egg = self.is_easter_egg_active;
        self.is_game_initializing = true;
        self.is_game_opened = true;
        cx.notify();

        let bridge = self.bridge.clone();
        let launcher_file = launcher.file.clone();
        let wine_path = self.config.wine_path.clone();
        let catalog_mods = self.catalog.mods.clone();
        let run_all_mods = self.config.run_all_mods;
        let access_token = self.access_token.clone();

        cx.spawn(async move |this, cx| {
            for idx in 0..instances {
                let mut info = base_player_info.clone();
                if instances > 1 {
                    if let Some(name) = info.name.as_mut() {
                        *name = format!("{name} {}", idx + 1);
                    }
                }
                let args = build_mod_launcher_args(
                    &manifest,
                    &catalog_mods,
                    ModLauncherArgsOptions {
                        include_selected_classic_mod: !run_all_mods,
                        count: if instances > 1 { Some(instances) } else { None },
                        player_info: Some(&info),
                        player_access_token: access_token.as_deref(),
                        multinier: instances > 1 || (was_already_opened && easter_egg),
                    },
                );

                let b = bridge.clone();
                let lf = launcher_file.clone();
                let gp = game_path.clone();
                let wp = wine_path.clone();
                let res = cx
                    .background_executor()
                    .spawn(async move { b.run_game(&lf, &gp, wp.as_deref(), &args) })
                    .await;

                if let Err(err) = res {
                    let _ = this.update(cx, |state, cx| {
                        state.is_game_initializing = false;
                        state.is_game_opened = false;
                        state.push_toast(
                            ToastKind::Error,
                            format!("{}: {err}", crate::i18n::tr().toast_failed_launch_game),
                            cx,
                        );
                    });
                    return;
                }

                if idx + 1 < instances {
                    cx.background_executor()
                        .timer(Duration::from_secs(5))
                        .await;
                }
            }

            cx.background_executor()
                .timer(Duration::from_secs(6))
                .await;
            let _ = this.update(cx, |state, cx| {
                state.is_game_initializing = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn build_player_info(&self, _suffix: Option<&str>) -> PlayerInfo {
        let mut role_suffix = String::new();
        if let Some(d) = &self.discord_user {
            if d.has_patreon_role {
                role_suffix.push_str(" (VIP)");
            }
            if d.has_developer_role {
                role_suffix.push_str(" (DEV)");
            }
            if d.has_moderator_role {
                role_suffix.push_str(" (MOD)");
            }
        }

        if let Some(user) = &self.auth_user {
            let base_name = user
                .name
                .clone()
                .or_else(|| user.username.clone())
                .unwrap_or_else(|| "Player".to_string());
            PlayerInfo {
                id: self.synced_user_id.clone(),
                name: Some(format!("{base_name}{role_suffix}")),
                avatar: user.picture.clone(),
                country: user.country.clone(),
            }
        } else if let Some(d) = &self.discord_user {
            let base_name = d
                .user
                .name
                .clone()
                .unwrap_or_else(|| d.user.username.clone());
            PlayerInfo {
                id: None,
                name: Some(format!("{base_name}{role_suffix}")),
                avatar: d.user.avatar.clone(),
                country: None,
            }
        } else {
            PlayerInfo::default()
        }
    }

    // ─── Updater Controls ───────────────────────────────────────────────────

    fn push_up_to_date_toast(&mut self, cx: &mut Context<Self>) {
        let version = current_release_profile().effective_version();
        self.push_toast(
            ToastKind::Success,
            format!(
                "{}{version}{}",
                crate::i18n::tr().toast_version_up_to_date_prefix,
                crate::i18n::tr().toast_version_up_to_date_suffix
            ),
            cx,
        );
    }

    fn push_update_check_failed_toast(&mut self, cx: &mut Context<Self>) {
        let message = crate::i18n::tr().toast_update_check_failed;
        self.push_toast(ToastKind::Error, message.to_string(), cx);
    }

    pub fn refresh_localized_update_notes(&mut self, cx: &mut Context<Self>) {
        if self.updater_status != UpdateStatus::Available || is_nexus_mods_build() {
            return;
        }
        let Some(info) = self.updater_info.as_ref() else {
            return;
        };
        let version = info.version.trim().to_string();
        if version.is_empty() {
            return;
        }
        let locale = crate::i18n::current_locale().code().to_string();
        if locale == "en"
            && info
                .notes
                .as_deref()
                .is_some_and(|n| !n.trim().is_empty())
        {
            self.localized_update_notes = None;
            return;
        }
        if let Some((cached_ver, cached_locale, _)) = &self.localized_update_notes {
            if cached_ver == &version && cached_locale == &locale {
                return;
            }
        }

        let bridge = self.bridge.clone();
        let req_ver = version.clone();
        let req_locale = locale.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        self.bridge.spawn(async move {
            let notes = bridge.fetch_version_release_notes(&req_ver, &req_locale).await;
            let _ = tx.send(notes);
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Some(notes)) = rx.await {
                let _ = this.update(cx, |s, cx| {
                    s.localized_update_notes = Some((version, locale, notes));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn open_changelog_modal(&mut self, force_refresh: bool, cx: &mut Context<Self>) {
        self.show_changelog_modal = true;
        if !force_refresh && self.changelog_markdown.is_some() {
            cx.notify();
            return;
        }
        if self.changelog_loading {
            cx.notify();
            return;
        }
        self.changelog_loading = true;
        self.changelog_error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let locale = crate::i18n::current_locale().code().to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        self.bridge.spawn(async move {
            let res = bridge.fetch_changelog(&locale).await;
            let _ = tx.send(res);
        });

        cx.spawn(async move |this, cx| {
            if let Ok(res) = rx.await {
                let _ = this.update(cx, |s, cx| {
                    s.changelog_loading = false;
                    match res {
                        Ok(md) => {
                            s.changelog_markdown = Some(md);
                            s.changelog_error = None;
                        }
                        Err(err) => {
                            s.changelog_error = Some(err);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn open_update_preview_modal(&mut self, cx: &mut Context<Self>) {
        self.show_update_preview_modal = true;
        self.update_preview_downloading = false;
        self.update_preview_percent = 0;
        self.update_preview_loading = true;
        self.update_preview_notes = None;
        self.update_preview_version = None;
        self.hovered_mod_btn_id = None;
        cx.notify();

        let locale = crate::i18n::current_locale().code().to_string();
        let is_packaged = self.environment_info.is_packaged;
        let bridge = self.bridge.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        self.bridge.spawn(async move {
            let raw_md = if !is_packaged {
                read_local_changelog_for_preview(&locale)
            } else {
                None
            };
            let full_md = match raw_md {
                Some(md) => Some(md),
                None => bridge.fetch_changelog(&locale).await.ok(),
            };
            let parsed = full_md.and_then(|md| extract_latest_changelog_entry(&md));
            let _ = tx.send(parsed);
        });

        cx.spawn(async move |this, cx| {
            if let Ok(parsed) = rx.await {
                let _ = this.update(cx, |s, cx| {
                    s.update_preview_loading = false;
                    if let Some((ver, body)) = parsed {
                        s.update_preview_version = Some(ver);
                        s.update_preview_notes = Some(body);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn close_update_preview_modal(&mut self, cx: &mut Context<Self>) {
        self.show_update_preview_modal = false;
        self.update_preview_downloading = false;
        self.update_preview_percent = 0;
        self.hovered_mod_btn_id = None;
        cx.notify();
    }

    pub fn simulate_update_preview_download(&mut self, cx: &mut Context<Self>) {
        if self.update_preview_downloading {
            return;
        }
        self.update_preview_downloading = true;
        self.update_preview_percent = 0;
        cx.notify();

        cx.spawn(async move |this, cx| {
            for pct in [15, 35, 60, 85, 100] {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let keep_going = this
                    .update(cx, |s, cx| {
                        if !s.show_update_preview_modal || !s.update_preview_downloading {
                            return false;
                        }
                        s.update_preview_percent = pct;
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    return;
                }
            }
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.show_update_preview_modal {
                    s.update_preview_downloading = false;
                    s.update_preview_percent = 0;
                    s.push_toast(
                        ToastKind::Info,
                        crate::i18n::tr().update_modal_preview_toast.to_string(),
                        cx,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn trigger_update_check(&mut self, background: bool, cx: &mut Context<Self>) {
        let _ = cx;
        if !background {
            self.manual_update_check = true;
        }
        #[cfg(feature = "self-updater")]
        {
            let profile = current_release_profile();
            if !profile.is_nexus_build() {
                if let Some(updater) = self.gpui_updater.clone() {
                    updater.update(cx, |u, cx| {
                        #[cfg(target_os = "macos")]
                        if background {
                            if let Some(sparkle) =
                                u.driver_mut::<crate::macos_sparkle::HeadlessSparkleDriver>()
                            {
                                sparkle.check_in_background();
                                return;
                            }
                        }
                        u.check(cx);
                    });
                    return;
                }
            }
        }

        let bridge = self.bridge.clone();
        self.bridge.spawn(async move {
            bridge.check_updates_backend(background).await;
        });
    }

    pub fn trigger_update_download(&mut self, cx: &mut Context<Self>) {
        #[cfg(feature = "self-updater")]
        {
            if is_nexus_mods_build() {
                return;
            }
            if let Some(updater) = self.gpui_updater.clone() {
                updater.update(cx, |u, cx| {
                    u.download_and_install(cx);
                });
            }
        }
        #[cfg(not(feature = "self-updater"))]
        {
            let _ = cx;
        }
    }

    pub fn trigger_update_install(&mut self, cx: &mut Context<Self>) {
        #[cfg(feature = "self-updater")]
        {
            if is_nexus_mods_build() {
                return;
            }
            #[cfg(target_os = "windows")]
            {
                // GPUI's built-in Windows `restart()` spawns `powershell.exe` without
                // `CREATE_NO_WINDOW`, briefly flashing a console window. Relaunch silently
                // using `CREATE_NO_WINDOW` instead.
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                if let Ok(exe_path) = std::env::current_exe() {
                    let pid = std::process::id();
                    let exe_escaped = exe_path.to_string_lossy().replace('\'', "''");
                    let script = format!(
                        "$p={pid}; while (Get-Process -Id $p -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 100 }}; Start-Process -FilePath '{exe_escaped}'"
                    );
                    if std::process::Command::new("powershell.exe")
                        .args([
                            "-NoLogo",
                            "-NoProfile",
                            "-NonInteractive",
                            "-WindowStyle",
                            "Hidden",
                            "-Command",
                            &script,
                        ])
                        .creation_flags(CREATE_NO_WINDOW)
                        .spawn()
                        .is_ok()
                    {
                        // Grant foreground activation permission to the relaunched process
                        // before this window exits so it doesn't open behind other windows.
                        unsafe {
                            let _ = windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(
                                windows_sys::Win32::UI::WindowsAndMessaging::ASFW_ANY,
                            );
                        }
                        cx.quit();
                        return;
                    }
                }
            }

            if let Some(updater) = self.gpui_updater.clone() {
                updater.update(cx, |u, cx| {
                    u.restart(cx);
                });
            }
        }
        #[cfg(not(feature = "self-updater"))]
        {
            let _ = cx;
        }
    }

    // ─── Auth Controls ──────────────────────────────────────────────────────

    pub fn start_auth(&mut self, flow: AuthFlow) {
        let bridge = self.bridge.clone();
        self.bridge.spawn(async move {
            bridge.start_auth_flow(flow).await;
        });
    }

    pub fn pick_profile_avatar(&mut self, cx: &mut Context<Self>) {
        if self.is_saving_profile {
            return;
        }
        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.pick_avatar_image())
                })
                .await;

            let Some(path) = picked else {
                return;
            };

            let ext = std::path::Path::new(&path)
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            let valid_ext = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif");
            let file_size = std::fs::metadata(&path).map(|m| m.len()).ok();

            let _ = this.update(cx, |state, cx| {
                const MAX_AVATAR_FILE_BYTES: u64 = 8 * 1024 * 1024;
                if !valid_ext {
                    state.push_toast(
                        ToastKind::Error,
                        crate::i18n::tr().toast_avatar_invalid_format.to_string(),
                        cx,
                    );
                    cx.notify();
                    return;
                }
                match file_size {
                    Some(size) if size > MAX_AVATAR_FILE_BYTES => {
                        state.push_toast(
                            ToastKind::Error,
                            crate::i18n::tr().toast_avatar_too_large.to_string(),
                            cx,
                        );
                    }
                    Some(_) => {
                        state.profile_pending_avatar_path = Some(path);
                    }
                    None => {
                        state.push_toast(
                            ToastKind::Error,
                            crate::i18n::tr().toast_avatar_read_failed.to_string(),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_profile_changes(&mut self, cx: &mut Context<Self>) {
        if self.is_saving_profile {
            return;
        }
        let trimmed_name = self.profile_name_draft.trim().to_string();
        let payload = ProfileUpdatePayload {
            name: Some(trimmed_name),
            avatar: self.profile_avatar_draft.clone(),
        };
        let pending_avatar_path = self.profile_pending_avatar_path.clone();
        self.is_saving_profile = true;
        cx.notify();

        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.update_profile(payload, pending_avatar_path))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.is_saving_profile = false;
                match res {
                    Ok(r) if r.success => {
                        state.profile_pending_avatar_path = None;
                        state.show_profile_modal = false;
                    }
                    Ok(r) if r.step_up_required => {
                        state.profile_pending_avatar_path = None;
                        state.show_profile_modal = false;
                        state.push_toast(
                            ToastKind::Info,
                            crate::i18n::tr().toast_reauth_required.to_string(),
                            cx,
                        );
                        state.start_auth(AuthFlow::ReAuth);
                    }
                    Ok(r) => {
                        state.push_toast(
                            ToastKind::Error,
                            r.error.unwrap_or_else(|| crate::i18n::tr().toast_profile_update_failed.to_string()),
                            cx,
                        );
                    }
                    Err(err) => {
                        state.push_toast(ToastKind::Error, err.to_string(), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ─── PvP Data Loaders ───────────────────────────────────────────────────

    pub fn load_leaderboard(&mut self, cx: &mut Context<Self>) {
        self.pvp.leaderboard_loading = true;
        self.pvp.error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let mode = self.pvp.selected_mode;
        let season = self.pvp.selected_season_id;
        let page = self.pvp.leaderboard_page.max(1);

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.get_leaderboard(mode, season, page, 20))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.pvp.leaderboard_loading = false;
                match res {
                    Ok(p) => state.pvp.leaderboard = Some(p),
                    Err(e) => state.pvp.error = Some(e.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_matches(&mut self, cx: &mut Context<Self>) {
        let target_id = self
            .pvp
            .selected_player
            .as_ref()
            .map(|p| p.id.clone())
            .or_else(|| self.synced_user_id.clone());
        let Some(uid) = target_id else {
            return;
        };

        self.pvp.matches_loading = true;
        self.pvp.error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let mode = self.pvp.selected_mode;
        let season = self.pvp.selected_season_id;
        let page = self.pvp.matches_page.max(1);

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.get_match_history(&uid, mode, season, page, 20))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.pvp.matches_loading = false;
                match res {
                    Ok(p) => state.pvp.matches = Some(p),
                    Err(e) => state.pvp.error = Some(e.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_stats(&mut self, cx: &mut Context<Self>) {
        let target_id = self
            .pvp
            .selected_player
            .as_ref()
            .map(|p| p.id.clone())
            .or_else(|| self.synced_user_id.clone());
        let Some(uid) = target_id else {
            return;
        };

        self.pvp.stats_loading = true;
        self.pvp.error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let season = self.pvp.selected_season_id;

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.get_player_stats(&uid, season))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.pvp.stats_loading = false;
                match res {
                    Ok(s) => state.pvp.stats = Some(s),
                    Err(e) => state.pvp.error = Some(e.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn trigger_player_search(&mut self, debounce: bool, cx: &mut Context<Self>) {
        let trimmed = self.pvp.search_query.trim().to_string();
        self.pvp.search_generation = self.pvp.search_generation.wrapping_add(1);
        let generation = self.pvp.search_generation;

        if trimmed.is_empty() {
            self.pvp.search_results = None;
            self.pvp.search_error = None;
            self.pvp.search_loading = false;
            self.pvp.search_open = false;
            self.pvp.search_page = 1;
            cx.notify();
            return;
        }

        self.pvp.search_open = true;
        self.pvp.search_loading = true;
        self.pvp.search_error = None;
        let page = self.pvp.search_page.max(1);
        cx.notify();

        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            if debounce {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
            }

            let still_current = this
                .read_with(cx, |state, _| state.pvp.search_generation == generation)
                .unwrap_or(false);
            if !still_current {
                return;
            }

            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.search_user(&trimmed, page, 10))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                if state.pvp.search_generation != generation {
                    return;
                }
                state.pvp.search_loading = false;
                match res {
                    Ok(results) => state.pvp.search_results = Some(results),
                    Err(err) => state.pvp.search_error = Some(err.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn clear_player_search(&mut self, cx: &mut Context<Self>) {
        self.pvp.search_generation = self.pvp.search_generation.wrapping_add(1);
        self.pvp.search_query.clear();
        self.pvp.search_results = None;
        self.pvp.search_error = None;
        self.pvp.search_loading = false;
        self.pvp.search_open = false;
        self.pvp.search_page = 1;
        cx.notify();
    }

    pub fn ensure_blurred_bg(&mut self, url: String, cx: &mut Context<Self>) {
        if self.blurred_bg_cache.contains_key(&url) {
            return;
        }
        self.blurred_bg_cache
            .insert(url.clone(), CachedImageState::Loading);
        let bridge = self.bridge.clone();
        let url_for_fetch = url.clone();

        cx.spawn(async move |this, cx| {
            let blurred = cx
                .background_executor()
                .spawn(async move {
                    if let Some((w, h, bgra)) =
                        crate::image_cache::read_cached_bgra(&url_for_fetch, "bg")
                    {
                        if let Some(img) = crate::assets::render_image_from_bgra(w, h, bgra) {
                            return Some(img);
                        }
                    }

                    if let Some(cached) = crate::image_cache::read_cached(&url_for_fetch) {
                        if let Some((w, h, bgra)) = crate::assets::build_blurred_bgra(&cached) {
                            crate::image_cache::write_cached_bgra(&url_for_fetch, "bg", w, h, &bgra);
                            return crate::assets::render_image_from_bgra(w, h, bgra);
                        }
                        crate::image_cache::remove_cached(&url_for_fetch);
                    }

                    let fetch_url = upgrade_remote_http_to_https(&url_for_fetch);
                    let fetched = bridge.runtime_handle().block_on(async {
                        let resp = reqwest::get(&fetch_url).await.ok()?;
                        if !resp.status().is_success() {
                            return None;
                        }
                        resp.bytes().await.ok()
                    })?;

                    let (w, h, bgra) = crate::assets::build_blurred_bgra(&fetched)?;
                    crate::image_cache::write_cached(&url_for_fetch, &fetched);
                    crate::image_cache::write_cached_bgra(&url_for_fetch, "bg", w, h, &bgra);
                    crate::assets::render_image_from_bgra(w, h, bgra)
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                match blurred {
                    Some(img) => {
                        state
                            .blurred_bg_cache
                            .insert(url, CachedImageState::Loaded(img));
                    }
                    None => {
                        state
                            .blurred_bg_cache
                            .insert(url, CachedImageState::Failed);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn ensure_cover_image(&mut self, url: String, cx: &mut Context<Self>) {
        if self.cover_image_cache.contains_key(&url) {
            return;
        }
        self.cover_image_cache
            .insert(url.clone(), CachedImageState::Loading);
        let bridge = self.bridge.clone();
        let url_for_fetch = url.clone();

        cx.spawn(async move |this, cx| {
            let cover = cx
                .background_executor()
                .spawn(async move {
                    if let Some((w, h, bgra)) =
                        crate::image_cache::read_cached_bgra(&url_for_fetch, "cover")
                    {
                        if let Some(img) = crate::assets::render_image_from_bgra(w, h, bgra) {
                            return Some(img);
                        }
                    }

                    if let Some(cached) = crate::image_cache::read_cached(&url_for_fetch) {
                        if let Some((w, h, bgra)) =
                            crate::assets::build_cover_bgra(&cached, 320, 352)
                        {
                            crate::image_cache::write_cached_bgra(
                                &url_for_fetch,
                                "cover",
                                w,
                                h,
                                &bgra,
                            );
                            return crate::assets::render_image_from_bgra(w, h, bgra);
                        }
                        crate::image_cache::remove_cached(&url_for_fetch);
                    }

                    let fetch_url = upgrade_remote_http_to_https(&url_for_fetch);
                    let fetched = bridge.runtime_handle().block_on(async {
                        let resp = reqwest::get(&fetch_url).await.ok()?;
                        if !resp.status().is_success() {
                            return None;
                        }
                        resp.bytes().await.ok()
                    })?;

                    let (w, h, bgra) = crate::assets::build_cover_bgra(&fetched, 320, 352)?;
                    crate::image_cache::write_cached(&url_for_fetch, &fetched);
                    crate::image_cache::write_cached_bgra(&url_for_fetch, "cover", w, h, &bgra);
                    crate::assets::render_image_from_bgra(w, h, bgra)
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                match cover {
                    Some(img) => {
                        state
                            .cover_image_cache
                            .insert(url, CachedImageState::Loaded(img));
                    }
                    None => {
                        state
                            .cover_image_cache
                            .insert(url, CachedImageState::Failed);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ─── Troubleshooting & Diagnostics ──────────────────────────────────────

    pub fn refresh_troubleshooting(&mut self, cx: &mut Context<Self>) {
        self.troubleshooting_loading = true;
        cx.notify();

        let bridge = self.bridge.clone();
        let config = self.config.clone();
        let catalog = self.catalog.clone();
        let wine_runtime = self.wine_runtime.clone();

        cx.spawn(async move |this, cx| {
            let report = cx
                .background_executor()
                .spawn(async move { bridge.collect_diagnostics(&config, &catalog, &wine_runtime) })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.troubleshooting_report = Some(report);
                state.troubleshooting_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn clear_all_caches(&mut self, cx: &mut Context<Self>) {
        self.blurred_bg_cache.clear();
        self.cover_image_cache.clear();
        self.release_cache.clear();

        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { bridge.clear_cache() })
                .await;

            let _ = this.update(cx, |state, cx| {
                let freed_mb = res.freed_bytes as f64 / (1024.0 * 1024.0);
                let t = crate::i18n::tr();
                let msg = if res.removed_files > 0 {
                    format!(
                        "{} ({} {}, {:.1} {})",
                        t.toast_cache_cleared_prefix,
                        res.removed_files,
                        t.toast_cache_cleared_items,
                        freed_mb,
                        t.toast_cache_cleared_freed
                    )
                } else {
                    t.toast_cache_cleared.to_string()
                };
                state.push_toast(ToastKind::Success, msg, cx);
                state.refresh_troubleshooting(cx);
            });
        })
        .detach();
    }

    /// Computes the manual launch command for the selected installed mod or "Run all mods" (`None`).
    pub fn compute_manual_launch_command(&self) -> Result<String, String> {
        let Some(game_path) = self
            .config
            .game_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        else {
            return Err("Configure your NieR:Automata executable in Settings first.".to_string());
        };

        let run_all = self.troubleshooting_manual_mod_id.is_none();
        let target_mod_id = self
            .troubleshooting_manual_mod_id
            .as_deref()
            .or_else(|| self.config.installed.mods.first().map(|m| m.id.as_str()));

        let Some(mod_id) = target_mod_id else {
            return Err("Install at least one mod to generate a manual launch command.".to_string());
        };

        let Some(manifest) = self.catalog.mods.iter().find(|m| m.id() == mod_id) else {
            return Err(format!(
                "Manifest for installed mod '{mod_id}' is not loaded."
            ));
        };

        let installed_entry = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == mod_id);
        let var_id = installed_entry.and_then(|e| e.variation.as_deref());
        let Some(launcher_id) = manifest.launcher_id(var_id) else {
            return Err(format!("No launcher configured for '{mod_id}'."));
        };
        let Some(launcher) = self.catalog.launchers.iter().find(|l| l.id == launcher_id) else {
            return Err(format!("Launcher manifest '{launcher_id}' not found."));
        };

        let args = build_mod_launcher_args(
            manifest,
            &self.catalog.mods,
            ModLauncherArgsOptions {
                include_selected_classic_mod: !run_all,
                count: None,
                player_info: None,
                player_access_token: None,
                multinier: false,
            },
        );

        Ok(self.bridge.build_manual_launch_command(
            &launcher.file,
            game_path,
            self.config.wine_path.as_deref(),
            &args,
        ))
    }
}

fn resolve_back_from_mod_target(
    previous_non_mod_tab: Option<&str>,
    has_installed_mods: bool,
) -> String {
    previous_non_mod_tab
        .filter(|tab| !tab.is_empty() && !tab.starts_with("mod-"))
        .map(str::to_string)
        .unwrap_or_else(|| {
            if has_installed_mods {
                "library".to_string()
            } else {
                "browse".to_string()
            }
        })
}

fn upgrade_remote_http_to_https(url: &str) -> String {
    if let Some(rest) = url.strip_prefix("http://") {
        if !rest.starts_with("localhost") && !rest.starts_with("127.0.0.1") {
            return format!("https://{rest}");
        }
    }
    url.to_string()
}

fn read_local_changelog_for_preview(locale: &str) -> Option<String> {
    let mut candidates = Vec::new();
    let dir = std::path::PathBuf::from("changelogs");
    candidates.push(dir.join(format!("{locale}.md")));
    if locale != "en" {
        candidates.push(dir.join("en.md"));
    }
    for path in candidates {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if !content.trim().is_empty() {
                return Some(content);
            }
        }
    }
    None
}

fn extract_latest_changelog_entry(markdown: &str) -> Option<(String, String)> {
    let normalized = markdown.replace("\r\n", "\n");
    let mut version: Option<String> = None;
    let mut body_lines: Vec<&str> = Vec::new();

    for line in normalized.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("## ") {
            if version.is_some() {
                break;
            }
            let ver_token = rest
                .trim()
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(|c| c == '[' || c == ']')
                .trim_start_matches('v')
                .to_string();
            if !ver_token.is_empty() {
                version = Some(ver_token);
            }
        } else if version.is_some() {
            body_lines.push(line);
        }
    }

    let ver = version?;
    let body = body_lines.join("\n").trim().to_string();
    Some((ver, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_latest_changelog_entry_reads_first_section() {
        let md = "## 3.1.1 (28.12.2026)\n\n### Features\n\n- Added preview\n\n## 3.0.0 (26.12.2026)\n\n- Older\n";
        let (ver, body) = extract_latest_changelog_entry(md).expect("entry");
        assert_eq!(ver, "3.1.1");
        assert!(body.contains("Added preview"));
        assert!(!body.contains("Older"));
    }

    #[test]
    fn back_from_mod_returns_to_previous_view() {
        assert_eq!(resolve_back_from_mod_target(Some("library"), false), "library");
        assert_eq!(resolve_back_from_mod_target(Some("browse"), true), "browse");
        assert_eq!(resolve_back_from_mod_target(Some("settings"), true), "settings");
    }

    #[test]
    fn back_from_mod_falls_back_when_no_previous_view() {
        assert_eq!(resolve_back_from_mod_target(None, true), "library");
        assert_eq!(resolve_back_from_mod_target(None, false), "browse");
        assert_eq!(resolve_back_from_mod_target(Some("mod-other"), true), "library");
    }

    #[test]
    fn periodic_update_channel_matches_only_stable_and_beta() {
        assert!(is_periodic_update_channel("stable"));
        assert!(is_periodic_update_channel("beta"));
        assert!(!is_periodic_update_channel("dev"));
        assert!(!is_periodic_update_channel("nexus"));
        assert!(!is_periodic_update_channel(""));
    }
}

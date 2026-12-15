use gpui::{Context, Entity};
use std::collections::HashMap;
use std::time::Duration;
use yorha_bridge::{BackendBridge, BackendEvent, ToastKind};
use yorha_shared::{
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

#[derive(Debug, Clone)]
pub struct ToastItem {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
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
    pub gpui_updater: Option<Entity<gpui_updater::Updater>>,

    // Core config & manifests
    pub config: AppConfig,
    pub catalog: ManifestCatalog,
    pub manifests_state: ManifestsLoadState,
    pub current_sub_tab: String,
    pub app_data_path: String,
    pub environment_info: EnvironmentInfo,

    // Wine & Runtime
    pub wine_runtime: WineRuntimeInfo,
    pub wine_app_data_path: Option<String>,
    pub wine_candidates: Vec<WineRuntimeInfo>,
    pub show_wine_modal: bool,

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
    pub download_progress: Option<DownloadProgress>,
    pub mod_busy_label: Option<String>,
    pub mod_error: Option<(String, String)>,

    // Dropdowns & Modals
    pub show_account_menu: bool,
    pub show_mod_menu: bool,
    pub show_profile_modal: bool,
    pub profile_name_draft: String,
    pub profile_avatar_draft: Option<String>,
    pub active_info_modal: Option<(String, String)>,

    // PvP Ranked state
    pub pvp: PvpState,

    // Updater state
    pub updater_status: UpdateStatus,
    pub updater_info: Option<UpdateInfo>,
    pub updater_progress: UpdateProgress,
    pub updater_error: Option<String>,

    // Toasts
    pub toasts: Vec<ToastItem>,
    next_toast_id: u64,
}

impl AppState {
    pub fn new(
        bridge: BackendBridge,
        gpui_updater: Option<Entity<gpui_updater::Updater>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let app_data_path = bridge.app_data_path();
        let environment_info = bridge.environment_info();

        let state = Self {
            bridge: bridge.clone(),
            gpui_updater: gpui_updater.clone(),
            config: AppConfig::default(),
            catalog: ManifestCatalog {
                mods: Vec::new(),
                launchers: Vec::new(),
            },
            manifests_state: ManifestsLoadState::Loading,
            current_sub_tab: "mod".to_string(),
            app_data_path,
            environment_info,
            wine_runtime: WineRuntimeInfo::default(),
            wine_app_data_path: None,
            wine_candidates: Vec::new(),
            show_wine_modal: false,
            auth_user: None,
            access_token: None,
            synced_user_id: None,
            discord_user: None,
            is_game_opened: bridge.is_game_opened(),
            is_game_initializing: false,
            is_easter_egg_active: false,
            initialization_message: Some("Pre-configuration in progress".to_string()),
            release_cache: HashMap::new(),
            download_progress: None,
            mod_busy_label: None,
            mod_error: None,
            show_account_menu: false,
            show_mod_menu: false,
            show_profile_modal: false,
            profile_name_draft: String::new(),
            profile_avatar_draft: None,
            active_info_modal: None,
            pvp: PvpState {
                leaderboard_page: 1,
                matches_page: 1,
                ..Default::default()
            },
            updater_status: UpdateStatus::Checking,
            updater_info: None,
            updater_progress: UpdateProgress::default(),
            updater_error: None,
            toasts: Vec::new(),
            next_toast_id: 1,
        };

        // Observe gpui-updater entity if active
        if let Some(updater_entity) = gpui_updater {
            cx.observe(&updater_entity, |this, updater, cx| {
                let u = updater.read(cx);
                match u.status() {
                    gpui_updater::UpdateStatus::Checking => {
                        this.updater_status = UpdateStatus::Checking;
                    }
                    gpui_updater::UpdateStatus::UpToDate => {
                        this.updater_status = UpdateStatus::NotAvailable;
                    }
                    gpui_updater::UpdateStatus::Available(ver) => {
                        let notes = u.available().and_then(|r| r.notes.clone());
                        this.updater_info = Some(UpdateInfo {
                            version: ver.to_string(),
                            notes,
                            mandatory: false,
                            package_type: None,
                            update_action: Some(yorha_shared::UpdateAction::Auto),
                            store_url: None,
                            store_fallback_url: None,
                            store_name: None,
                        });
                        this.updater_status = UpdateStatus::Available;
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
                    }
                    gpui_updater::UpdateStatus::Errored(err) => {
                        this.updater_error = Some(err.to_string());
                        this.updater_status = UpdateStatus::Error;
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
                if let Ok((cfg, migrated, candidates)) = init_res {
                    if migrated {
                        state.initialization_message = Some("Migration in progress".to_string());
                    }
                    state.config = cfg;
                    state.wine_candidates = candidates;
                    state.refresh_wine_info();
                    if state.wine_candidates.len() > 1 && state.config.wine_path.is_none() {
                        state.show_wine_modal = true;
                    }
                }
                cx.notify();
            });

            // Fetch manifests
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
                    }
                    Err(err) => {
                        yorha_backend::logging::log_backend(
                            "ERROR",
                            "manifests",
                            &format!("Failed to load manifests: {err}"),
                        );
                        state.manifests_state = ManifestsLoadState::Error;
                    }
                }
                state.initialization_message = None;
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
                self.updater_status = status;
                if info.is_some() {
                    self.updater_info = info;
                }
                if error.is_some() {
                    self.updater_error = error;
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
                self.auth_user = user;
                self.access_token = access_token;
                if synced_user_id.is_some() {
                    self.synced_user_id = synced_user_id;
                } else if self.auth_user.is_none() {
                    self.synced_user_id = None;
                }
            }
            BackendEvent::LaunchModRequested(mod_id) => {
                self.push_toast(
                    ToastKind::Info,
                    format!("Launching shortcut mod: {mod_id}"),
                    cx,
                );
                self.set_current_tab(format!("mod-{mod_id}"), cx);
                self.launch_current_mod(false, cx);
            }
            BackendEvent::Toast { kind, message } => {
                self.push_toast(kind, message, cx);
            }
        }
        cx.notify();
    }

    pub fn push_toast(&mut self, kind: ToastKind, message: String, cx: &mut Context<Self>) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem { id, kind, message });
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(4))
                .await;
            let _ = this.update(cx, |state, cx| {
                state.toasts.retain(|t| t.id != id);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_config(&self) {
        let _ = self.bridge.save_config(&self.config);
    }

    pub fn refresh_wine_info(&mut self) {
        self.wine_runtime = self.bridge.detect_wine_runtime(
            self.config.game_path.as_deref(),
            self.config.wine_path.as_deref(),
        );
        self.wine_app_data_path = self.bridge.detect_wine_app_data_path(
            self.config.game_path.as_deref(),
            self.config.wine_path.as_deref(),
        );
    }

    pub fn set_current_tab(&mut self, tab: String, cx: &mut Context<Self>) {
        if is_nexus_mods_build() && tab != "mod-nao-pvp" && tab != "settings" {
            self.config.current_tab = "mod-nao-pvp".to_string();
        } else {
            self.config.current_tab = tab;
        }
        self.current_sub_tab = "mod".to_string();
        self.show_account_menu = false;
        self.show_mod_menu = false;
        self.save_config();
        self.refresh_selected_mod_releases(cx);
        cx.notify();
    }

    pub fn set_current_sub_tab(&mut self, sub_tab: &str, cx: &mut Context<Self>) {
        self.current_sub_tab = sub_tab.to_string();
        self.show_account_menu = false;
        self.show_mod_menu = false;
        match sub_tab {
            "leaderboard" => self.load_leaderboard(cx),
            "matches" => self.load_matches(cx),
            "stats" => self.load_stats(cx),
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

    pub fn refresh_selected_mod_releases(&mut self, cx: &mut Context<Self>) {
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        let installed = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id());

        let (mod_id, mod_release_url, launcher_id) = match &manifest {
            PlayableModManifest::Classic(c) => {
                let var = installed
                    .and_then(|e| e.variation.as_deref())
                    .and_then(|vid| c.variations.iter().find(|v| v.id == vid))
                    .or_else(|| manifest.default_variation());
                let Some(v) = var else { return };
                let Some(rel) = v.release.clone() else { return };
                (c.id.clone(), rel, v.launcher.clone())
            }
            PlayableModManifest::Nams(n) => {
                let Some(rel) = n.release.clone() else { return };
                (n.id.clone(), rel, n.launcher.clone())
            }
        };

        let launcher_release = self
            .catalog
            .launchers
            .iter()
            .find(|l| l.id == launcher_id)
            .map(|l| (l.id.clone(), l.release.clone()));

        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let b1 = bridge.clone();
            let mid = mod_id.clone();
            let murl = mod_release_url.clone();
            let mod_rel = cx
                .background_executor()
                .spawn(async move { b1.runtime_handle().block_on(b1.fetch_release(&mid, &murl)) })
                .await
                .ok();

            let launcher_rel = if let Some((lid, lurl)) = launcher_release {
                let b2 = bridge.clone();
                let lid_c = lid.clone();
                cx.background_executor()
                    .spawn(async move {
                        b2.runtime_handle()
                            .block_on(b2.fetch_release(&lid_c, &lurl))
                    })
                    .await
                    .ok()
                    .map(|r| (lid, r))
            } else {
                None
            };

            let _ = this.update(cx, |state, cx| {
                if let Some(r) = mod_rel {
                    state.release_cache.insert(mod_id, r);
                }
                if let Some((lid, r)) = launcher_rel {
                    state.release_cache.insert(lid, r);
                }
                cx.notify();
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
        self.mod_error = None;
        self.mod_busy_label = Some(if is_update {
            "Updating".to_string()
        } else {
            "Installing".to_string()
        });
        cx.notify();

        let bridge = self.bridge.clone();
        let catalog = self.catalog.clone();
        let config = self.config.clone();
        let var_id = variation_override.or_else(|| {
            config
                .installed
                .mods
                .iter()
                .find(|m| m.id == manifest.id())
                .and_then(|m| m.variation.clone())
        });

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge.runtime_handle().block_on(async {
                        if is_update {
                            bridge
                                .update_mod(&catalog, &manifest, var_id.as_deref(), config)
                                .await
                        } else {
                            bridge
                                .install_mod(&catalog, &manifest, var_id.as_deref(), config)
                                .await
                        }
                    })
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.mod_busy_label = None;
                state.download_progress = None;
                match res {
                    Ok(new_cfg) => {
                        state.config = new_cfg;
                        state.refresh_selected_mod_releases(cx);
                    }
                    Err(err) => {
                        let title = if is_update {
                            "Update failed"
                        } else {
                            "Installation failed"
                        };
                        state.mod_error = Some((title.to_string(), err.to_string()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn uninstall_mod_by_id(&mut self, mod_id: &str, cx: &mut Context<Self>) {
        let manifest = self.catalog.mods.iter().find(|m| m.id() == mod_id).cloned();
        let shortcut_name = manifest
            .as_ref()
            .map(|m| m.name().to_string())
            .unwrap_or_else(|| mod_id.to_string());

        match self.bridge.uninstall_mod(
            &self.catalog,
            manifest.as_ref(),
            mod_id,
            &shortcut_name,
            self.config.clone(),
        ) {
            Ok(new_cfg) => {
                self.config = new_cfg;
                self.mod_error = None;
            }
            Err(err) => {
                self.mod_error = Some(("Uninstall failed".to_string(), err.to_string()));
            }
        }
        cx.notify();
    }

    pub fn launch_current_mod(&mut self, multiple_instances: bool, cx: &mut Context<Self>) {
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        let Some(game_path) = self.config.game_path.clone() else {
            self.push_toast(
                ToastKind::Error,
                "Please set NieR:Automata path in Settings first".to_string(),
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
                        multinier: instances > 1,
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
                            format!("Failed to launch game: {err}"),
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

    pub fn trigger_update_check(&mut self, background: bool, cx: &mut Context<Self>) {
        let profile = current_release_profile();
        if !profile.is_nexus_build() {
            if let Some(updater) = self.gpui_updater.clone() {
                updater.update(cx, |u, cx| {
                    #[cfg(target_os = "macos")]
                    if background {
                        if let Some(sparkle) =
                            u.driver_mut::<gpui_updater_sparkle::SparkleDriver>()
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

        let bridge = self.bridge.clone();
        self.bridge.spawn(async move {
            bridge.check_updates_backend(background).await;
        });
    }

    pub fn trigger_update_download(&mut self, cx: &mut Context<Self>) {
        if let Some(updater) = self.gpui_updater.clone() {
            updater.update(cx, |u, cx| {
                u.download_and_install(cx);
            });
        }
    }

    pub fn trigger_update_install(&mut self, cx: &mut Context<Self>) {
        if let Some(updater) = self.gpui_updater.clone() {
            updater.update(cx, |u, cx| {
                u.restart(cx);
            });
        }
    }

    // ─── Auth Controls ──────────────────────────────────────────────────────

    pub fn start_auth(&mut self, flow: AuthFlow) {
        let bridge = self.bridge.clone();
        self.bridge.spawn(async move {
            bridge.start_auth_flow(flow).await;
        });
    }

    pub fn save_profile_changes(&mut self, cx: &mut Context<Self>) {
        let payload = ProfileUpdatePayload {
            name: Some(self.profile_name_draft.clone()),
            avatar: self.profile_avatar_draft.clone(),
        };
        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.update_profile(payload))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                match res {
                    Ok(r) if r.success => {
                        state.show_profile_modal = false;
                    }
                    Ok(r) if r.step_up_required => {
                        state.push_toast(
                            ToastKind::Info,
                            "Re-authentication required to update profile".to_string(),
                            cx,
                        );
                        state.start_auth(AuthFlow::ReAuth);
                    }
                    Ok(r) => {
                        state.push_toast(
                            ToastKind::Error,
                            r.error.unwrap_or_else(|| "Profile update failed".to_string()),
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
}

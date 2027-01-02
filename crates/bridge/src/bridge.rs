use crate::events::{BackendEvent, ToastKind};
use crate::mod_installer::{install_mod_flow, uninstall_mod_flow, update_mod_flow};
use anyhow::Result;
use async_channel::{Receiver, Sender};
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::runtime::Runtime;
use yc_backend::config_store::{ensure_initialized_and_migrate, load_config, save_config};
use yc_backend::desktop_shortcut::{create_desktop_shortcut, delete_desktop_shortcut};
use yc_backend::diagnostics::{
    build_manual_launch_command, clear_cache, collect_diagnostics, current_cache_size_bytes,
    resolve_game_folder, resolve_launcher_folder, resolve_logs_folder, resolve_nams_config_folder,
    save_diagnostics_report_txt, ClearCacheResult, TroubleshootingReport,
};
use yc_backend::discord_presence::DiscordPresenceService;
use yc_backend::electron_migration::{
    detect_legacy_electron_installations, uninstall_legacy_electron_installations,
    LegacyElectronInstallation, LegacyElectronUninstallResult,
};
use yc_backend::game::{
    detect_game_path_for_wine_runtime, detect_steam_game_path, detect_wine_app_data_path,
    detect_wine_candidates, detect_wine_runtime, run_game_with_hooks,
    verify_game_in_wine_runtime, GameStatusMonitor,
};
use yc_backend::http_api::{HttpApiClient, StoredAuthSession};
use yc_backend::logging::{initialize_logging, log_backend};
use yc_backend::nexus_bundle::get_nexus_bundled_manifest;
use yc_backend::platform::{
    app_data_dir, get_environment_info, get_linux_package_type, get_os_type,
    sync_windows_uninstall_registry_in_background, system_animations_enabled,
};
use yc_backend::updater::{BackendUpdater, UpdaterBackendEvent};
use yc_shared::{
    current_release_profile, is_nexus_mods_build, AppConfig, AuthFlow, DiscordUserWithRoles,
    EnvironmentInfo, LeaderboardPage, ManifestCatalog, ManifestRelease, MatchHistoryPage, OsType,
    PlayableModManifest, PlayerStats, ProfileUpdatePayload, ProfileUpdateResult, RankedMode,
    RankedSeason, SearchUserPage, UpdateStatus, WineRuntimeInfo, WineVerificationResult,
};

#[derive(Debug, Clone)]
pub struct InitConfigResult {
    pub config: AppConfig,
    pub migrated: bool,
    pub wine_candidates: Vec<WineRuntimeInfo>,
    pub should_open_wine_modal: bool,
}

struct BridgeInner {
    runtime: Runtime,
    http: HttpApiClient,
    updater: BackendUpdater,
    discord: DiscordPresenceService,
    game_monitor: GameStatusMonitor,
    event_tx: Sender<BackendEvent>,
    event_rx: Receiver<BackendEvent>,
    auth_session: Mutex<Option<StoredAuthSession>>,
    synced_user_id: Mutex<Option<String>>,
    discord_user_id: Mutex<Option<String>>,
    file_dialog_open: AtomicBool,
}

/// Preload-style typed bridge decoupling the GPUI frontend from the Rust backend.
#[derive(Clone)]
pub struct BackendBridge {
    inner: Arc<BridgeInner>,
}

impl BackendBridge {
    pub fn new() -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("yc-backend")
            .build()
            .expect("Failed to create backend Tokio runtime");

        let (event_tx, event_rx) = async_channel::unbounded();

        Self {
            inner: Arc::new(BridgeInner {
                runtime,
                http: HttpApiClient::new(),
                updater: BackendUpdater::new(),
                discord: DiscordPresenceService::new(),
                game_monitor: GameStatusMonitor::new(),
                event_tx,
                event_rx,
                auth_session: Mutex::new(None),
                synced_user_id: Mutex::new(None),
                discord_user_id: Mutex::new(None),
                file_dialog_open: AtomicBool::new(false),
            }),
        }
    }

    pub fn events(&self) -> Receiver<BackendEvent> {
        self.inner.event_rx.clone()
    }

    pub fn emit_event(&self, event: BackendEvent) {
        let _ = self.inner.event_tx.try_send(event);
    }

    pub fn runtime_handle(&self) -> tokio::runtime::Handle {
        self.inner.runtime.handle().clone()
    }

    /// Starts backend services: logging, Windows uninstall registry sync,
    /// Discord RPC IPC, and game process monitor.
    pub fn bootstrap(&self) {
        initialize_logging();
        sync_windows_uninstall_registry_in_background();

        // Load saved auth session if any
        if let Some(session) = self.inner.http.load_auth_session() {
            let user = session.user.clone();
            let token = session.access_token.clone();
            *self.inner.auth_session.lock() = Some(session);
            self.emit_event(BackendEvent::AuthChanged {
                user,
                access_token: Some(token.clone()),
                synced_user_id: None,
            });
            let bridge = self.clone();
            self.inner.runtime.spawn(async move {
                bridge.sync_current_user().await;
            });
        }

        // Start game status monitor -> updates Discord presence & notifies frontend
        let bridge_for_game = self.clone();
        self.inner.game_monitor.start(move |opened, start_ts| {
            bridge_for_game.inner.discord.set_game_active(opened, start_ts);
            bridge_for_game.emit_event(BackendEvent::GameStatus { opened });
        });

        // Start Discord RPC -> looks up roles via GraphQL & notifies frontend
        let bridge_for_discord = self.clone();
        self.inner.discord.start(move |maybe_user| {
            let Some(user) = maybe_user else {
                *bridge_for_discord.inner.discord_user_id.lock() = None;
                bridge_for_discord.emit_event(BackendEvent::DiscordUser(None));
                return;
            };
            *bridge_for_discord.inner.discord_user_id.lock() = Some(user.id.clone());
            let b = bridge_for_discord.clone();
            bridge_for_discord.inner.runtime.spawn(async move {
                let with_roles = match b.inner.http.check_discord_user(&user.id).await {
                    Ok(Some(res)) => res,
                    _ => DiscordUserWithRoles {
                        user,
                        has_patreon_role: false,
                        has_developer_role: false,
                        has_moderator_role: false,
                    },
                };
                b.emit_event(BackendEvent::DiscordUser(Some(with_roles)));
                b.sync_current_user().await;
            });
        });
    }

    pub fn shutdown(&self) {
        self.inner.game_monitor.stop();
        self.inner.discord.stop();
    }

    pub fn spawn<F>(&self, fut: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        self.inner.runtime.spawn(fut);
    }

    // ─── App Data & Config ──────────────────────────────────────────────────

    pub fn app_data_path(&self) -> String {
        app_data_dir().to_string_lossy().to_string()
    }

    pub fn os_type(&self) -> OsType {
        get_os_type()
    }

    pub fn environment_info(&self) -> EnvironmentInfo {
        get_environment_info()
    }

    pub fn system_animations_enabled(&self) -> bool {
        system_animations_enabled()
    }

    pub fn detect_legacy_electron_installations(&self) -> Vec<LegacyElectronInstallation> {
        detect_legacy_electron_installations()
    }

    pub fn uninstall_legacy_electron_installations(
        &self,
        installations: &[LegacyElectronInstallation],
    ) -> LegacyElectronUninstallResult {
        uninstall_legacy_electron_installations(installations)
    }

    pub fn initialize_and_load_config(&self) -> Result<InitConfigResult> {
        let migrated = ensure_initialized_and_migrate()?;
        let profile = current_release_profile();

        let (mut cfg, mut needs_save) = match load_config()? {
            Some(c) => (c, false),
            None => {
                let detected_game = detect_steam_game_path();
                let mut c = AppConfig::default();
                c.game_path = detected_game;
                c.normalize(profile.is_nexus_build());
                (c, true)
            }
        };

        let mut candidates = Vec::new();
        let mut should_open_wine_modal = false;

        if !cfg!(target_os = "windows") {
            let has_valid_wine = cfg
                .wine_path
                .as_deref()
                .filter(|p| !p.trim().is_empty())
                .is_some_and(|p| std::path::Path::new(p).exists());

            if !has_valid_wine {
                if cfg.wine_path.is_some() {
                    cfg.wine_path = None;
                    needs_save = true;
                }

                // Discover all available Wine runtimes on the machine so users with
                // multiple runtimes (e.g. CrossOver + NotProton, or multiple Proton
                // installs) are always prompted to choose instead of silently filtering
                // out alternatives based on a single auto-detected game path.
                candidates = detect_wine_candidates(None);

                if let Some(game) = cfg.game_path.as_deref() {
                    candidates.sort_by_key(|c| {
                        !verify_game_in_wine_runtime(Some(game), c.path.as_deref()).valid
                    });
                }

                if candidates.len() > 1 {
                    should_open_wine_modal = true;
                } else if candidates.len() == 1 {
                    let chosen = candidates[0].path.clone();
                    cfg.wine_path = chosen.clone();
                    let game_valid = cfg.game_path.as_deref().is_some_and(|g| {
                        verify_game_in_wine_runtime(Some(g), chosen.as_deref()).valid
                    });
                    if !game_valid {
                        if let Some(detected) = detect_game_path_for_wine_runtime(chosen.as_deref())
                        {
                            cfg.game_path = Some(detected);
                        }
                    }
                    needs_save = true;
                }
            } else {
                candidates = detect_wine_candidates(None);
            }
        }

        if needs_save {
            save_config(&cfg)?;
        }

        Ok(InitConfigResult {
            config: cfg,
            migrated,
            wine_candidates: candidates,
            should_open_wine_modal,
        })
    }

    pub fn save_config(&self, config: &AppConfig) -> Result<()> {
        save_config(config)
    }

    // ─── Manifests & Mods ───────────────────────────────────────────────────

    pub fn load_offline_manifests(&self) -> Result<ManifestCatalog> {
        yc_backend::http_api::load_offline_manifests()
    }

    pub async fn fetch_manifests(&self) -> Result<ManifestCatalog> {
        self.inner.http.fetch_manifests().await
    }

    pub async fn fetch_release(&self, manifest_id: &str, url: &str) -> Result<ManifestRelease> {
        if is_nexus_mods_build() {
            if let Ok(Some(bundled)) = get_nexus_bundled_manifest() {
                if let Some(item) = bundled.items.get(manifest_id) {
                    return Ok(item.release.clone());
                }
            }
        }
        self.inner.http.fetch_release(url).await
    }

    pub async fn install_mod(
        &self,
        catalog: &ManifestCatalog,
        manifest: &PlayableModManifest,
        variation_id: Option<&str>,
        config: AppConfig,
    ) -> Result<AppConfig> {
        let updated = install_mod_flow(
            &self.inner.http,
            catalog,
            manifest,
            variation_id,
            config,
            &self.inner.event_tx,
        )
        .await?;
        self.emit_event(BackendEvent::Toast {
            kind: ToastKind::Success,
            message: "Mod installed successfully".to_string(),
        });
        Ok(updated)
    }

    pub async fn update_mod(
        &self,
        catalog: &ManifestCatalog,
        manifest: &PlayableModManifest,
        variation_id: Option<&str>,
        config: AppConfig,
    ) -> Result<AppConfig> {
        let updated = update_mod_flow(
            &self.inner.http,
            catalog,
            manifest,
            variation_id,
            config,
            &self.inner.event_tx,
        )
        .await?;
        self.emit_event(BackendEvent::Toast {
            kind: ToastKind::Success,
            message: "Mod updated successfully".to_string(),
        });
        Ok(updated)
    }

    pub fn uninstall_mod(
        &self,
        catalog: &ManifestCatalog,
        manifest: Option<&PlayableModManifest>,
        mod_id: &str,
        shortcut_name: &str,
        config: AppConfig,
    ) -> Result<AppConfig> {
        let _ = delete_desktop_shortcut(mod_id, shortcut_name);
        let updated = uninstall_mod_flow(catalog, manifest, mod_id, config)?;
        self.emit_event(BackendEvent::Toast {
            kind: ToastKind::Success,
            message: "Mod uninstalled successfully".to_string(),
        });
        Ok(updated)
    }

    // ─── Game & Wine Runtime ────────────────────────────────────────────────

    pub fn detect_steam_game_path(&self) -> Option<String> {
        detect_steam_game_path()
    }

    pub fn detect_wine_candidates(&self, game_path: Option<&str>) -> Vec<WineRuntimeInfo> {
        detect_wine_candidates(game_path)
    }

    pub fn detect_wine_runtime(
        &self,
        game_path: Option<&str>,
        wine_path: Option<&str>,
    ) -> WineRuntimeInfo {
        detect_wine_runtime(game_path, wine_path)
    }

    pub fn verify_game_in_wine_runtime(
        &self,
        game_path: Option<&str>,
        wine_path: Option<&str>,
    ) -> WineVerificationResult {
        verify_game_in_wine_runtime(game_path, wine_path)
    }

    pub fn detect_game_path_for_wine_runtime(&self, wine_path: Option<&str>) -> Option<String> {
        detect_game_path_for_wine_runtime(wine_path)
    }

    pub fn detect_wine_app_data_path(
        &self,
        game_path: Option<&str>,
        wine_path: Option<&str>,
    ) -> Option<String> {
        detect_wine_app_data_path(game_path, wine_path)
    }

    pub async fn pick_game_exe(&self) -> Option<String> {
        if self
            .inner
            .file_dialog_open
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return None;
        }
        struct ResetGuard<'a>(&'a AtomicBool);
        impl Drop for ResetGuard<'_> {
            fn drop(&mut self) {
                self.0.store(false, Ordering::SeqCst);
            }
        }
        let _guard = ResetGuard(&self.inner.file_dialog_open);

        if get_linux_package_type() == yc_shared::LinuxPackageType::Flatpak {
            // Inside Flatpak, picking a single file via XDG Document Portal only
            // exposes that one file under /run/user/<uid>/doc/<id>/ without sibling
            // game files. Pick the game folder instead so the portal grants access
            // to the entire game directory, then resolve NieRAutomata.exe inside it.
            return rfd::AsyncFileDialog::new()
                .set_title("Select NieR:Automata game folder")
                .pick_folder()
                .await
                .map(|h| {
                    let dir = h.path().to_path_buf();
                    resolve_game_exe_in_folder(&dir)
                        .to_string_lossy()
                        .to_string()
                });
        }

        rfd::AsyncFileDialog::new()
            .set_title("Select NieRAutomata.exe")
            .add_filter("Executable", &["exe"])
            .pick_file()
            .await
            .map(|h| h.path().to_string_lossy().to_string())
    }

    pub async fn pick_wine_binary(&self) -> Option<String> {
        if self
            .inner
            .file_dialog_open
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return None;
        }
        struct ResetGuard<'a>(&'a AtomicBool);
        impl Drop for ResetGuard<'_> {
            fn drop(&mut self) {
                self.0.store(false, Ordering::SeqCst);
            }
        }
        let _guard = ResetGuard(&self.inner.file_dialog_open);

        rfd::AsyncFileDialog::new()
            .set_title("Select Wine / Proton / CrossOver binary")
            .pick_file()
            .await
            .map(|h| h.path().to_string_lossy().to_string())
    }

    pub async fn pick_avatar_image(&self) -> Option<String> {
        if self
            .inner
            .file_dialog_open
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return None;
        }
        struct ResetGuard<'a>(&'a AtomicBool);
        impl Drop for ResetGuard<'_> {
            fn drop(&mut self) {
                self.0.store(false, Ordering::SeqCst);
            }
        }
        let _guard = ResetGuard(&self.inner.file_dialog_open);

        rfd::AsyncFileDialog::new()
            .set_title("Select Avatar Image")
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
            .pick_file()
            .await
            .map(|h| h.path().to_string_lossy().to_string())
    }

    pub fn run_game(
        &self,
        launcher_file: &str,
        game_exe_path: &str,
        wine_path: Option<&str>,
        extra_args: &[String],
    ) -> Result<()> {
        let launcher_path = app_data_dir().join(launcher_file);
        let child = run_game_with_hooks(
            &launcher_path.to_string_lossy(),
            game_exe_path,
            wine_path,
            extra_args,
            || self.emit_event(BackendEvent::StartingSteam),
        )?;
        self.inner.game_monitor.track_child(child);
        Ok(())
    }

    pub fn is_game_opened(&self) -> bool {
        self.inner.game_monitor.is_open()
    }

    pub fn create_desktop_shortcut(&self, mod_id: &str, name: &str) -> Result<String> {
        let path = create_desktop_shortcut(mod_id, name)?;
        self.emit_event(BackendEvent::Toast {
            kind: ToastKind::Success,
            message: "Desktop shortcut created".to_string(),
        });
        Ok(path)
    }

    pub fn open_folder(&self, path: &str) {
        let _ = open::that(path);
    }

    pub fn open_external(&self, url: &str) {
        let _ = open::that(url);
    }

    // ─── Updater ────────────────────────────────────────────────────────────

    pub async fn check_updates_backend(&self, background: bool) {
        self.emit_event(BackendEvent::UpdaterStatus {
            status: UpdateStatus::Checking,
            info: None,
            error: None,
        });
        match self.inner.updater.check_for_updates(background).await {
            UpdaterBackendEvent::Status(status, info, error) => {
                self.emit_event(BackendEvent::UpdaterStatus {
                    status,
                    info,
                    error,
                });
            }
            UpdaterBackendEvent::Progress(p) => {
                self.emit_event(BackendEvent::UpdaterProgress(p));
            }
        }
    }

    pub fn open_store_url(&self, target: Option<&str>, fallback: Option<&str>) {
        BackendUpdater::open_store_url(target, fallback);
    }

    pub async fn fetch_changelog(&self, locale: &str) -> Result<String, String> {
        self.inner.updater.fetch_changelog(locale).await
    }

    pub async fn fetch_version_release_notes(&self, version: &str, locale: &str) -> Option<String> {
        self.inner
            .updater
            .fetch_version_release_notes(version, locale)
            .await
    }

    // ─── Auth & GraphQL Ranked API ──────────────────────────────────────────

    pub fn current_access_token(&self) -> Option<String> {
        self.inner
            .auth_session
            .lock()
            .as_ref()
            .map(|s| s.access_token.clone())
    }

    pub fn synced_user_id(&self) -> Option<String> {
        self.inner.synced_user_id.lock().clone()
    }

    pub async fn start_auth_flow(&self, flow: AuthFlow) {
        match self.inner.http.run_logto_auth_flow(flow).await {
            Ok(Some(session)) => {
                let user = session.user.clone();
                let token = session.access_token.clone();
                *self.inner.auth_session.lock() = Some(session);
                self.sync_current_user().await;
                let synced = self.inner.synced_user_id.lock().clone();
                self.emit_event(BackendEvent::AuthChanged {
                    user,
                    access_token: Some(token),
                    synced_user_id: synced,
                });
            }
            Ok(None) => {
                *self.inner.auth_session.lock() = None;
                *self.inner.synced_user_id.lock() = None;
                self.emit_event(BackendEvent::AuthChanged {
                    user: None,
                    access_token: None,
                    synced_user_id: None,
                });
            }
            Err(err) => {
                log_backend("WARN", "auth", &format!("Auth flow {:?} failed: {err}", flow));
                self.emit_event(BackendEvent::Toast {
                    kind: ToastKind::Error,
                    message: format!("Authentication failed: {err}"),
                });
            }
        }
    }

    pub async fn ensure_fresh_access_token(&self, force_refresh: bool) -> Option<String> {
        let session = self.inner.auth_session.lock().clone()?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let is_expired = now >= session.expires_at.saturating_sub(60);
        if !force_refresh && !is_expired {
            return Some(session.access_token);
        }

        match self.inner.http.refresh_auth_session(&session).await {
            Ok(updated) => {
                let token = updated.access_token.clone();
                let user = updated.user.clone();
                *self.inner.auth_session.lock() = Some(updated);
                let synced = self.inner.synced_user_id.lock().clone();
                self.emit_event(BackendEvent::AuthChanged {
                    user,
                    access_token: Some(token.clone()),
                    synced_user_id: synced,
                });
                Some(token)
            }
            Err(err) => {
                log_backend(
                    "WARN",
                    "auth",
                    &format!("Failed to refresh auth session: {err}"),
                );
                if is_expired || force_refresh {
                    self.inner.http.clear_auth_session();
                    *self.inner.auth_session.lock() = None;
                    *self.inner.synced_user_id.lock() = None;
                    self.emit_event(BackendEvent::AuthChanged {
                        user: None,
                        access_token: None,
                        synced_user_id: None,
                    });
                    None
                } else {
                    Some(session.access_token)
                }
            }
        }
    }

    pub async fn sync_current_user(&self) {
        let Some(token) = self.ensure_fresh_access_token(false).await else {
            return;
        };
        let discord_id = self.inner.discord_user_id.lock().clone();
        let sync_result = match self
            .inner
            .http
            .sync_data(&token, discord_id.as_deref())
            .await
        {
            Ok(id) => Ok((token, id)),
            Err(first_err) => {
                // Network failures (API server unreachable) say nothing about token
                // validity; refreshing would only risk logging the user out.
                if format!("{first_err:#}").contains("error sending request") {
                    log_backend(
                        "WARN",
                        "auth",
                        &format!("syncData skipped, API unreachable: {first_err}"),
                    );
                    return;
                }
                log_backend(
                    "WARN",
                    "auth",
                    &format!("syncData failed, attempting token refresh: {first_err}"),
                );
                let Some(refreshed_token) = self.ensure_fresh_access_token(true).await else {
                    return;
                };
                self.inner
                    .http
                    .sync_data(&refreshed_token, discord_id.as_deref())
                    .await
                    .map(|id| (refreshed_token, id))
            }
        };

        match sync_result {
            Ok((active_token, Some(id))) => {
                *self.inner.synced_user_id.lock() = Some(id.clone());
                let user = self
                    .inner
                    .auth_session
                    .lock()
                    .as_ref()
                    .and_then(|s| s.user.clone());
                self.emit_event(BackendEvent::AuthChanged {
                    user,
                    access_token: Some(active_token),
                    synced_user_id: Some(id),
                });
            }
            Ok((_, None)) => {
                log_backend("WARN", "auth", "syncData returned no user id");
            }
            Err(err) => {
                log_backend("WARN", "auth", &format!("syncData failed after retry: {err}"));
            }
        }
    }

    pub async fn update_profile(
        &self,
        mut payload: ProfileUpdatePayload,
        pending_avatar_path: Option<String>,
    ) -> Result<ProfileUpdateResult> {
        let token = self
            .ensure_fresh_access_token(false)
            .await
            .ok_or_else(|| anyhow::anyhow!("Not authenticated"))?;
        if let Some(avatar_path) = pending_avatar_path {
            let uploaded_url = self
                .inner
                .http
                .upload_user_avatar(&token, std::path::Path::new(&avatar_path))
                .await?;
            payload.avatar = Some(uploaded_url);
        }
        let res = self.inner.http.update_user_profile(&token, &payload).await?;
        if res.success {
            if let Ok(updated_user) = self.inner.http.fetch_userinfo(&token).await {
                if let Some(sess) = self.inner.auth_session.lock().as_mut() {
                    sess.user = Some(updated_user.clone());
                    let _ = self.inner.http.save_auth_session(sess);
                }
                let synced = self.inner.synced_user_id.lock().clone();
                self.emit_event(BackendEvent::AuthChanged {
                    user: Some(updated_user),
                    access_token: Some(token),
                    synced_user_id: synced,
                });
            }
            self.emit_event(BackendEvent::Toast {
                kind: ToastKind::Success,
                message: "Profile updated successfully".to_string(),
            });
        }
        Ok(res)
    }

    pub async fn get_ranked_seasons(&self) -> Result<Vec<RankedSeason>> {
        self.inner.http.get_ranked_seasons().await
    }

    pub async fn get_leaderboard(
        &self,
        mode: Option<RankedMode>,
        season_id: Option<i32>,
        page: i32,
        page_size: i32,
    ) -> Result<LeaderboardPage> {
        self.inner
            .http
            .get_leaderboard(mode, season_id, page, page_size)
            .await
    }

    pub async fn get_match_history(
        &self,
        user_id: &str,
        mode: Option<RankedMode>,
        season_id: Option<i32>,
        page: i32,
        page_size: i32,
    ) -> Result<MatchHistoryPage> {
        self.inner
            .http
            .get_match_history_by_user_id(user_id, mode, season_id, page, page_size)
            .await
    }

    pub async fn get_player_stats(
        &self,
        user_id: &str,
        season_id: Option<i32>,
    ) -> Result<PlayerStats> {
        self.inner
            .http
            .get_stats_by_user_id(user_id, season_id)
            .await
    }

    pub async fn search_user(&self, query: &str, page: i32, page_size: i32) -> Result<SearchUserPage> {
        self.inner.http.search_user(query, page, page_size).await
    }

    // ─── Troubleshooting & Diagnostics ──────────────────────────────────────

    pub fn collect_diagnostics(
        &self,
        config: &AppConfig,
        catalog: &ManifestCatalog,
        wine_runtime: &WineRuntimeInfo,
    ) -> TroubleshootingReport {
        collect_diagnostics(config, catalog, wine_runtime)
    }

    pub fn build_manual_launch_command(
        &self,
        launcher_file: &str,
        game_exe_path: &str,
        wine_path: Option<&str>,
        extra_args: &[String],
    ) -> String {
        build_manual_launch_command(launcher_file, game_exe_path, wine_path, extra_args)
    }

    pub fn clear_cache(&self) -> ClearCacheResult {
        clear_cache()
    }

    pub fn current_cache_size_bytes(&self) -> u64 {
        current_cache_size_bytes()
    }

    pub fn open_game_folder(&self, game_path: Option<&str>) -> bool {
        if let Some(dir) = resolve_game_folder(game_path) {
            self.open_folder(&dir.to_string_lossy());
            true
        } else {
            false
        }
    }

    pub fn open_nams_config_folder(&self, game_path: Option<&str>) -> bool {
        if let Some(dir) = resolve_nams_config_folder(game_path) {
            self.open_folder(&dir.to_string_lossy());
            true
        } else {
            false
        }
    }

    pub fn open_logs_folder(&self) {
        let dir = resolve_logs_folder();
        let _ = std::fs::create_dir_all(&dir);
        self.open_folder(&dir.to_string_lossy());
    }

    pub fn open_launcher_folder(&self) {
        let dir = resolve_launcher_folder();
        let _ = std::fs::create_dir_all(&dir);
        self.open_folder(&dir.to_string_lossy());
    }

    pub fn save_diagnostics_report(&self, report: &TroubleshootingReport) -> Result<std::path::PathBuf> {
        save_diagnostics_report_txt(report)
    }
}

impl Default for BackendBridge {
    fn default() -> Self {
        Self::new()
    }
}

/// Resolves `NieRAutomata.exe` (case-insensitive) inside a user-selected folder
/// (used in Flatpak where XDG Document Portal only exposes sibling files when a
/// folder is selected rather than a single file).
fn resolve_game_exe_in_folder(dir: &std::path::Path) -> std::path::PathBuf {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("NieRAutomata.exe"))
            {
                return path;
            }
        }
    }

    let steam_common = dir
        .join("steamapps")
        .join("common")
        .join("NieRAutomata")
        .join("NieRAutomata.exe");
    if steam_common.is_file() {
        return steam_common;
    }

    dir.join("NieRAutomata.exe")
}

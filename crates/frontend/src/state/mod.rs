mod auth;
mod images;
mod init;
mod mods;
mod navigation;
mod pvp;
mod settings;
mod toasts;
mod troubleshooting;
mod types;
mod updater;

pub use types::*;

#[cfg(feature = "self-updater")]
use gpui::Entity;
use gpui::{FocusHandle, ScrollHandle};
use std::collections::{HashMap, HashSet};
use yc_bridge::{BackendBridge, LegacyElectronInstallation, TroubleshootingReport};
use yc_shared::{
    AppConfig, AuthUser, DiscordUserWithRoles, DownloadProgress, EnvironmentInfo, ManifestCatalog,
    ManifestRelease, UpdateInfo, UpdateProgress, UpdateStatus, WineRuntimeInfo,
};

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

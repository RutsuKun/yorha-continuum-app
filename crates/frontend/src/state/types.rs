use gpui::RenderImage;
use std::sync::Arc;
use yc_bridge::ToastKind;
use yc_shared::{
    LeaderboardPage, MatchHistoryPage, PlayerStats, RankedMode, RankedSeason, SearchUserPage,
    SelectedPvpPlayer,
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

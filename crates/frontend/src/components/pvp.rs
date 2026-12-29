use crate::components::{self as ui, ButtonVariant, ScrollTrackExt};
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    deferred, div, img, prelude::*, px, relative, rgba, svg, AnyElement, App, Entity, FontWeight,
    Hsla, KeyDownEvent, MouseButton, ObjectFit, SharedString, SharedUri, Window,
};
use hot_ui::{HotAction, HotValue};
use yc_shared::{ModeStats, RankedMode, SelectedPvpPlayer};

// -----------------------------------------------------------------------------
// Hot-reloadable props & actions
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, HotValue)]
pub enum PvpAvatarRoleBadge {
    None,
    Supporter,
    Dev,
    Mod,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpSearchUserItem {
    pub id: String,
    pub display_name: String,
    pub initials: String,
    pub username_handle: Option<String>,
    pub avatar: Option<String>,
    pub is_hovered: bool,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpSearchPopoverProps {
    pub is_open: bool,
    pub search_error: Option<String>,
    pub search_loading: bool,
    pub has_results: bool,
    pub items: Vec<PvpSearchUserItem>,
    pub page: i32,
    pub total_pages: i32,
    pub total_count: i32,
    pub has_prev: bool,
    pub has_next: bool,
    pub target_sub_tab: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpSeasonItem {
    pub id: i32,
    pub name: String,
    pub is_active: bool,
    pub is_selected: bool,
    pub is_hovered: bool,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpFiltersProps {
    pub show_mode_filter: bool,
    pub is_duel: bool,
    pub is_br: bool,
    pub current_season_label: String,
    pub show_season_dropdown: bool,
    pub is_all_seasons_selected: bool,
    pub is_all_seasons_hovered: bool,
    pub seasons: Vec<PvpSeasonItem>,
}

#[derive(Clone, Debug, HotValue)]
pub enum PvpPageToken {
    Page(i32),
    Ellipsis(usize),
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpPaginationProps {
    pub id_prefix: String,
    pub page: i32,
    pub page_size: i32,
    pub total_count: i32,
    pub total_pages: i32,
    pub has_previous_page: bool,
    pub has_next_page: bool,
    pub is_loading: bool,
    pub tokens: Vec<PvpPageToken>,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpLeaderboardEntryProps {
    pub user_id: String,
    pub rank: i32,
    pub is_self: bool,
    pub player_name: String,
    pub initials: String,
    pub sub_username: Option<String>,
    pub avatar: Option<String>,
    pub role_badge: PvpAvatarRoleBadge,
    pub rating_text: String,
    pub wins: i32,
    pub losses: i32,
    pub draws: i32,
    pub games: i32,
    pub win_rate_text: String,
    pub streak: i32,
    pub best_streak: i32,
    pub last_played: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpLeaderboardProps {
    pub search: PvpSearchPopoverProps,
    pub filters: PvpFiltersProps,
    pub error: Option<String>,
    pub is_loading: bool,
    pub current_page: i32,
    pub entries: Vec<PvpLeaderboardEntryProps>,
    pub pagination: Option<PvpPaginationProps>,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpMatchParticipantProps {
    pub user_id: String,
    pub name: String,
    pub initials: String,
    pub avatar: Option<String>,
    pub placement: Option<i32>,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpMatchItemProps {
    pub match_id: String,
    pub mode_label: String,
    pub season_name: String,
    pub outcome_kind: String,
    pub outcome_label: String,
    pub rating_before_text: String,
    pub rating_after_text: String,
    pub delta_text: String,
    pub delta_sign: i32,
    pub participants: Vec<PvpMatchParticipantProps>,
    pub duration: String,
    pub date: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpMatchesProps {
    pub title: String,
    pub is_viewing_selected_player: bool,
    pub search: PvpSearchPopoverProps,
    pub filters: PvpFiltersProps,
    pub requires_sign_in: bool,
    pub is_syncing_account: bool,
    pub error: Option<String>,
    pub is_loading: bool,
    pub current_page: i32,
    pub items: Vec<PvpMatchItemProps>,
    pub pagination: Option<PvpPaginationProps>,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpModeStatsProps {
    pub rank: Option<i32>,
    pub rating_text: String,
    pub win_rate: f64,
    pub win_rate_text: String,
    pub games: i32,
    pub wins: i32,
    pub losses: i32,
    pub draws: i32,
    pub streak: i32,
    pub best_streak: i32,
    pub last_played: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpStatsDataProps {
    pub rating_text: String,
    pub games: i32,
    pub wins: i32,
    pub losses: i32,
    pub draws: i32,
    pub win_rate: f64,
    pub win_rate_text: String,
    pub best_streak: i32,
    pub last_played: String,
    pub duel: Option<PvpModeStatsProps>,
    pub battle_royale: Option<PvpModeStatsProps>,
}

#[derive(Clone, Debug, HotValue)]
pub struct PvpStatsProps {
    pub title: String,
    pub is_viewing_selected_player: bool,
    pub search: PvpSearchPopoverProps,
    pub filters: PvpFiltersProps,
    pub requires_sign_in: bool,
    pub is_syncing_account: bool,
    pub error: Option<String>,
    pub is_loading: bool,
    pub stats: Option<PvpStatsDataProps>,
}

#[derive(Clone, Debug, HotAction)]
pub enum PvpAction {
    SelectSearchPlayer {
        id: String,
        name: String,
        target_sub_tab: String,
    },
    SearchPrevPage,
    SearchNextPage(i32),
    ToggleModeDuel,
    ToggleModeBattleRoyale,
    ToggleSeasonDropdown,
    SelectSeason(Option<i32>),
    Refresh,
    HoverItem(String, bool),
    ChangePage(i32),
    SelectPlayerSubTab {
        id: String,
        name: String,
        sub_tab: String,
    },
    ClearSelectedPlayer,
    Retry,
}

// -----------------------------------------------------------------------------
// Host-side formatting, state-to-props builders & stateful search input slot
// -----------------------------------------------------------------------------

fn format_unix_timestamp(ts: Option<i64>) -> String {
    i18n::format_timestamp(ts)
}

fn format_mode_label(mode: &str) -> String {
    let t = i18n::tr();
    match mode.to_ascii_lowercase().as_str() {
        "duel" => t.pvp_duel.to_string(),
        "battle_royale" | "battleroyale" => t.pvp_battle_royale.to_string(),
        _ => mode.to_string(),
    }
}

fn format_duration(duration_secs: Option<i64>) -> String {
    let Some(total) = duration_secs.filter(|&v| v >= 0) else {
        return "—".to_string();
    };
    let t = i18n::tr();
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!(
            "{hours}{} {minutes}{} {seconds}{}",
            t.pvp_unit_hour, t.pvp_unit_min, t.pvp_unit_sec
        )
    } else if minutes > 0 {
        format!("{minutes}{} {seconds}{}", t.pvp_unit_min, t.pvp_unit_sec)
    } else {
        format!("{seconds}{}", t.pvp_unit_sec)
    }
}

fn format_outcome_label(outcome: &str, placement: Option<i32>) -> String {
    let t = i18n::tr();
    let normalized = match outcome.trim().to_ascii_lowercase().as_str() {
        "win" | "won" => t.pvp_outcome_win.to_string(),
        "loss" | "lost" => t.pvp_outcome_loss.to_string(),
        "draw" | "tie" => t.pvp_outcome_draw.to_string(),
        "forfeit" => t.pvp_outcome_forfeit.to_string(),
        "cancelled" | "canceled" => t.pvp_outcome_cancelled.to_string(),
        _ => {
            let mut chars = outcome.chars();
            match chars.next() {
                Some(first) => format!(
                    "{}{}",
                    first.to_uppercase(),
                    chars.as_str().to_lowercase()
                ),
                None => "—".to_string(),
            }
        }
    };
    match placement {
        Some(p) => format!("{normalized} (#{p})"),
        None => normalized,
    }
}

fn compute_initials(display_name: &str) -> String {
    display_name
        .chars()
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn clean_avatar(avatar: Option<&str>) -> Option<String> {
    avatar
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
}

fn detect_role_badge(roles: &[String]) -> PvpAvatarRoleBadge {
    let has_supporter = roles
        .iter()
        .any(|r| r.eq_ignore_ascii_case("patreon") || r.eq_ignore_ascii_case("supporter"));
    if has_supporter {
        return PvpAvatarRoleBadge::Supporter;
    }
    let has_dev = roles
        .iter()
        .any(|r| r.eq_ignore_ascii_case("dev") || r.eq_ignore_ascii_case("developer"));
    if has_dev {
        return PvpAvatarRoleBadge::Dev;
    }
    let has_mod = roles
        .iter()
        .any(|r| r.eq_ignore_ascii_case("moderator") || r.eq_ignore_ascii_case("mod"));
    if has_mod {
        return PvpAvatarRoleBadge::Mod;
    }
    PvpAvatarRoleBadge::None
}

fn build_page_tokens(current_page: i32, total_pages: i32) -> Vec<PvpPageToken> {
    if total_pages <= 7 {
        return (1..=total_pages).map(PvpPageToken::Page).collect();
    }

    let mut tokens = vec![PvpPageToken::Page(1)];
    let start = (current_page - 1).max(2);
    let end = (current_page + 1).min(total_pages - 1);

    if start > 2 {
        tokens.push(PvpPageToken::Ellipsis(0));
    }
    for p in start..=end {
        tokens.push(PvpPageToken::Page(p));
    }
    if end < total_pages - 1 {
        tokens.push(PvpPageToken::Ellipsis(1));
    }
    tokens.push(PvpPageToken::Page(total_pages));
    tokens
}

fn build_search_input_box(
    state_entity: Entity<AppState>,
    state: &AppState,
    window: &Window,
) -> AnyElement {
    let is_focused = state.pvp_search_focus.is_focused(window);
    let focus_handle = state.pvp_search_focus.clone();
    let se_key = state_entity.clone();
    let se_click = state_entity;

    div()
        .id("pvp-search-player-input")
        .track_focus(&state.pvp_search_focus)
        .w(px(192.0))
        .h(px(40.0))
        .px(px(10.0))
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(if is_focused {
            rgba(0xcdc8b073)
        } else {
            rgba(0xcdc8b033)
        })
        .flex()
        .items_center()
        .gap_2()
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, win, cx| {
            win.focus(&focus_handle, cx);
            se_click.update(cx, |s, cx| {
                s.pvp.show_season_dropdown = false;
                if !s.pvp.search_query.trim().is_empty() {
                    s.pvp.search_open = true;
                }
                cx.notify();
            });
            cx.stop_propagation();
        })
        .on_key_down(move |ev: &KeyDownEvent, win, cx| {
            let key = ev.keystroke.key.as_str();
            let ctrl_or_cmd = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
            match key {
                "backspace" => {
                    se_key.update(cx, |s, cx| {
                        if ctrl_or_cmd {
                            s.pvp.search_query.clear();
                        } else {
                            s.pvp.search_query.pop();
                        }
                        s.pvp.search_page = 1;
                        s.trigger_player_search(true, cx);
                    });
                    cx.stop_propagation();
                }
                "escape" => {
                    win.blur(cx);
                    se_key.update(cx, |s, cx| {
                        s.pvp.search_open = false;
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
                "v" if ctrl_or_cmd => {
                    if let Some(item) = cx.read_from_clipboard() {
                        if let Some(text) = item.text() {
                            let clean: String = text
                                .chars()
                                .filter(|c| !c.is_control())
                                .take(64)
                                .collect();
                            if !clean.is_empty() {
                                se_key.update(cx, |s, cx| {
                                    s.pvp.search_query.push_str(&clean);
                                    s.pvp.search_page = 1;
                                    s.trigger_player_search(true, cx);
                                });
                            }
                        }
                    }
                    cx.stop_propagation();
                }
                _ => {
                    if !ctrl_or_cmd {
                        if let Some(ch) = &ev.keystroke.key_char {
                            let filtered: String =
                                ch.chars().filter(|c| !c.is_control()).collect();
                            if !filtered.is_empty() {
                                se_key.update(cx, |s, cx| {
                                    if s.pvp.search_query.chars().count() < 64 {
                                        s.pvp.search_query.push_str(&filtered);
                                        s.pvp.search_page = 1;
                                        s.trigger_player_search(true, cx);
                                    }
                                });
                                cx.stop_propagation();
                            }
                        }
                    }
                }
            }
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_xs()
                .flex()
                .items_center()
                .child(if state.pvp.search_query.is_empty() {
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .when(is_focused, |el| {
                            el.child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .w(px(1.5))
                                    .h(px(14.0))
                                    .bg(theme::nier_light()),
                            )
                        })
                        .child(
                            div()
                                .text_color(rgba(0xcdc8b080))
                                .child(i18n::tr().pvp_search_player),
                        )
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .items_center()
                        .text_color(theme::nier_light())
                        .child(state.pvp.search_query.clone())
                        .when(is_focused, |el| {
                            el.child(
                                div()
                                    .ml(px(1.0))
                                    .w(px(1.5))
                                    .h(px(14.0))
                                    .bg(theme::nier_light()),
                            )
                        })
                        .into_any_element()
                }),
        )
        .child(
            svg()
                .path("icons/search.svg")
                .size(px(15.0))
                .flex_shrink_0()
                .text_color(rgba(0xcdc8b0a6)),
        )
        .into_any_element()
}

fn build_search_popover_props(
    state: &AppState,
    target_sub_tab: &'static str,
) -> PvpSearchPopoverProps {
    let has_query = !state.pvp.search_query.trim().is_empty();
    let is_open = state.pvp.search_open && has_query;
    let (has_results, items, page, total_pages, total_count, has_prev, has_next) =
        if let Some(results) = &state.pvp.search_results {
            let items: Vec<PvpSearchUserItem> = results
                .items
                .iter()
                .map(|user| {
                    let display_name = user
                        .name
                        .clone()
                        .or_else(|| user.username.clone())
                        .unwrap_or_else(|| user.id.chars().take(8).collect());
                    let username_handle = user
                        .username
                        .as_deref()
                        .filter(|u| !u.is_empty() && *u != display_name.as_str())
                        .map(|u| format!("@{u}"));
                    let item_id = format!("pvp-search-user-{}", user.id);
                    let is_hovered =
                        state.hovered_mod_btn_id.as_deref() == Some(item_id.as_str());
                    PvpSearchUserItem {
                        id: user.id.clone(),
                        initials: compute_initials(&display_name),
                        display_name,
                        username_handle,
                        avatar: clean_avatar(user.avatar.as_deref()),
                        is_hovered,
                    }
                })
                .collect();
            (
                true,
                items,
                results.page,
                results.total_pages.max(1),
                results.total_count,
                results.has_previous_page && !state.pvp.search_loading,
                results.has_next_page && !state.pvp.search_loading,
            )
        } else {
            (false, Vec::new(), 1, 1, 0, false, false)
        };

    PvpSearchPopoverProps {
        is_open,
        search_error: state.pvp.search_error.clone(),
        search_loading: state.pvp.search_loading,
        has_results,
        items,
        page,
        total_pages,
        total_count,
        has_prev,
        has_next,
        target_sub_tab: target_sub_tab.to_string(),
    }
}

fn build_filters_props(state: &AppState, show_mode_filter: bool) -> PvpFiltersProps {
    let current_season_label = state
        .pvp
        .selected_season_id
        .and_then(|id| state.pvp.seasons.iter().find(|s| s.id == id))
        .map(|s| s.name.clone())
        .unwrap_or_else(|| i18n::tr().pvp_all_seasons.to_string());

    let seasons = state
        .pvp
        .seasons
        .iter()
        .map(|season| {
            let item_id = format!("pvp-season-{}", season.id);
            PvpSeasonItem {
                id: season.id,
                name: season.name.clone(),
                is_active: season.is_active,
                is_selected: state.pvp.selected_season_id == Some(season.id),
                is_hovered: state.hovered_mod_btn_id.as_deref() == Some(item_id.as_str()),
            }
        })
        .collect();

    PvpFiltersProps {
        show_mode_filter,
        is_duel: state.pvp.selected_mode == Some(RankedMode::Duel),
        is_br: state.pvp.selected_mode == Some(RankedMode::BattleRoyale),
        current_season_label,
        show_season_dropdown: state.pvp.show_season_dropdown,
        is_all_seasons_selected: state.pvp.selected_season_id.is_none(),
        is_all_seasons_hovered: state.hovered_mod_btn_id.as_deref() == Some("pvp-season-all"),
        seasons,
    }
}

fn build_pagination_props(
    id_prefix: &'static str,
    page: i32,
    page_size: i32,
    total_count: i32,
    total_pages: i32,
    has_previous_page: bool,
    has_next_page: bool,
    is_loading: bool,
) -> PvpPaginationProps {
    let clamped_total = total_pages.max(1);
    PvpPaginationProps {
        id_prefix: id_prefix.to_string(),
        page,
        page_size,
        total_count,
        total_pages: clamped_total,
        has_previous_page,
        has_next_page,
        is_loading,
        tokens: build_page_tokens(page, clamped_total),
    }
}

fn build_mode_stats_props(m: &ModeStats) -> PvpModeStatsProps {
    PvpModeStatsProps {
        rank: m.rank.filter(|&r| r > 0),
        rating_text: format!("{:.0}", m.rating),
        win_rate: m.win_rate,
        win_rate_text: format!("{:.1}%", m.win_rate),
        games: m.games,
        wins: m.wins,
        losses: m.losses,
        draws: m.draws,
        streak: m.streak,
        best_streak: m.best_streak,
        last_played: format_unix_timestamp(m.last_played_at),
    }
}

fn static_pvp_sub_tab(sub: &str) -> &'static str {
    match sub {
        "leaderboard" => "leaderboard",
        "matches" => "matches",
        "stats" => "stats",
        _ => "matches",
    }
}

fn on_leaderboard_page_change(state: &mut AppState, page: i32, cx: &mut gpui::Context<AppState>) {
    state.pvp.leaderboard_page = page;
    state
        .pvp_leaderboard_scroll
        .set_offset(gpui::point(px(0.0), px(0.0)));
    state.load_leaderboard(cx);
}

fn on_matches_page_change(state: &mut AppState, page: i32, cx: &mut gpui::Context<AppState>) {
    state.pvp.matches_page = page;
    state
        .pvp_matches_scroll
        .set_offset(gpui::point(px(0.0), px(0.0)));
    state.load_matches(cx);
}

fn handle_common_pvp_action(
    se: &Entity<AppState>,
    action: PvpAction,
    window: &mut Window,
    cx: &mut App,
    on_reload: fn(&mut AppState, &mut gpui::Context<AppState>),
    on_page_change: Option<fn(&mut AppState, i32, &mut gpui::Context<AppState>)>,
    reset_matches_on_clear: bool,
) {
    match action {
        PvpAction::SelectSearchPlayer {
            id,
            name,
            target_sub_tab,
        } => {
            window.blur(cx);
            let sub = static_pvp_sub_tab(&target_sub_tab);
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.pvp.selected_player = Some(SelectedPvpPlayer { id, name });
                s.pvp.matches_page = 1;
                s.clear_player_search(cx);
                s.set_current_sub_tab(sub, cx);
            });
        }
        PvpAction::SearchPrevPage => {
            se.update(cx, |s, cx| {
                s.pvp.search_page = (s.pvp.search_page - 1).max(1);
                s.trigger_player_search(false, cx);
            });
        }
        PvpAction::SearchNextPage(total_pages) => {
            se.update(cx, |s, cx| {
                s.pvp.search_page = (s.pvp.search_page + 1).min(total_pages.max(1));
                s.trigger_player_search(false, cx);
            });
        }
        PvpAction::ToggleModeDuel => {
            se.update(cx, |s, cx| {
                s.pvp.selected_mode = if s.pvp.selected_mode == Some(RankedMode::Duel) {
                    None
                } else {
                    Some(RankedMode::Duel)
                };
                s.pvp.leaderboard_page = 1;
                s.pvp.matches_page = 1;
                on_reload(s, cx);
            });
        }
        PvpAction::ToggleModeBattleRoyale => {
            se.update(cx, |s, cx| {
                s.pvp.selected_mode = if s.pvp.selected_mode == Some(RankedMode::BattleRoyale) {
                    None
                } else {
                    Some(RankedMode::BattleRoyale)
                };
                s.pvp.leaderboard_page = 1;
                s.pvp.matches_page = 1;
                on_reload(s, cx);
            });
        }
        PvpAction::ToggleSeasonDropdown => {
            window.blur(cx);
            se.update(cx, |s, cx| {
                s.pvp.search_open = false;
                s.pvp.show_season_dropdown = !s.pvp.show_season_dropdown;
                cx.notify();
            });
        }
        PvpAction::SelectSeason(season_id) => {
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.pvp.selected_season_id = season_id;
                s.pvp.show_season_dropdown = false;
                s.pvp.leaderboard_page = 1;
                s.pvp.matches_page = 1;
                on_reload(s, cx);
            });
        }
        PvpAction::Refresh | PvpAction::Retry => {
            se.update(cx, |s, cx| on_reload(s, cx));
        }
        PvpAction::HoverItem(item_id, hovered) => {
            se.update(cx, |s, cx| {
                if hovered {
                    if s.hovered_mod_btn_id.as_deref() != Some(item_id.as_str()) {
                        s.hovered_mod_btn_id = Some(item_id);
                        cx.notify();
                    }
                } else if s.hovered_mod_btn_id.as_deref() == Some(item_id.as_str()) {
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                }
            });
        }
        PvpAction::ChangePage(page) => {
            if let Some(handler) = on_page_change {
                se.update(cx, |s, cx| handler(s, page, cx));
            }
        }
        PvpAction::SelectPlayerSubTab { id, name, sub_tab } => {
            let sub = static_pvp_sub_tab(&sub_tab);
            se.update(cx, |s, cx| {
                s.pvp.selected_player = Some(SelectedPvpPlayer { id, name });
                if sub == "matches" {
                    s.pvp.matches_page = 1;
                }
                s.set_current_sub_tab(sub, cx);
            });
        }
        PvpAction::ClearSelectedPlayer => {
            se.update(cx, |s, cx| {
                s.pvp.selected_player = None;
                if reset_matches_on_clear {
                    s.pvp.matches_page = 1;
                }
                on_reload(s, cx);
            });
        }
    }
}

// -----------------------------------------------------------------------------
// Public host entrypoints
// -----------------------------------------------------------------------------

pub fn render_pvp_leaderboard(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, mut slots) = {
        let state = state_entity.read(cx);
        let slots = UiSlots::new().with(
            "pvp_search_input",
            build_search_input_box(state_entity.clone(), state, window),
        );

        let entries: Vec<PvpLeaderboardEntryProps> = state
            .pvp
            .leaderboard
            .as_ref()
            .map(|p| {
                p.items
                    .iter()
                    .map(|entry| {
                        let is_self =
                            state.synced_user_id.as_deref() == Some(entry.user.id.as_str());
                        let player_name = entry
                            .user
                            .name
                            .clone()
                            .or_else(|| entry.user.username.clone())
                            .unwrap_or_else(|| i18n::tr().pvp_unknown_player.to_string());
                        let sub_username = entry
                            .user
                            .username
                            .as_deref()
                            .filter(|u| !u.is_empty() && *u != player_name.as_str())
                            .map(|u| format!("@{u}"));
                        PvpLeaderboardEntryProps {
                            user_id: entry.user.id.clone(),
                            rank: entry.rank,
                            is_self,
                            initials: compute_initials(&player_name),
                            player_name,
                            sub_username,
                            avatar: clean_avatar(entry.user.avatar.as_deref()),
                            role_badge: detect_role_badge(&entry.user.roles),
                            rating_text: format!("{:.0}", entry.rating),
                            wins: entry.wins,
                            losses: entry.losses,
                            draws: entry.draws,
                            games: entry.games,
                            win_rate_text: format!("{:.1}%", entry.win_rate),
                            streak: entry.streak,
                            best_streak: entry.best_streak,
                            last_played: format_unix_timestamp(entry.last_played_at),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let pagination = state
            .pvp
            .leaderboard
            .as_ref()
            .filter(|p| p.total_count > 0)
            .map(|p| {
                build_pagination_props(
                    "lb",
                    p.page,
                    p.page_size,
                    p.total_count,
                    p.total_pages,
                    p.has_previous_page,
                    p.has_next_page,
                    state.pvp.leaderboard_loading,
                )
            });

        let props = PvpLeaderboardProps {
            search: build_search_popover_props(state, "matches"),
            filters: build_filters_props(state, true),
            error: state.pvp.error.clone(),
            is_loading: state.pvp.leaderboard_loading,
            current_page: state.pvp.leaderboard_page,
            entries,
            pagination,
        };

        (props, slots)
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: PvpAction, window, cx| {
        handle_common_pvp_action(
            &se,
            action,
            window,
            cx,
            AppState::load_leaderboard,
            Some(on_leaderboard_page_change),
            false,
        );
    });

    render_pvp_leaderboard_view(&props, &mut slots, on_action, window, cx)
}

pub fn render_pvp_matches(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, mut slots) = {
        let state = state_entity.read(cx);
        let slots = UiSlots::new().with(
            "pvp_search_input",
            build_search_input_box(state_entity.clone(), state, window),
        );

        let is_viewing_selected_player = state
            .pvp
            .selected_player
            .as_ref()
            .map(|p| state.synced_user_id.as_deref() != Some(p.id.as_str()))
            .unwrap_or(false);

        let target_user_id = state
            .pvp
            .selected_player
            .as_ref()
            .map(|p| p.id.clone())
            .or_else(|| state.synced_user_id.clone());

        let title = if is_viewing_selected_player {
            match &state.pvp.selected_player {
                Some(p) => format!("{} — {}", p.name, i18n::tr().nav_matches),
                None => i18n::tr().nav_matches.to_string(),
            }
        } else {
            i18n::tr().nav_matches.to_string()
        };

        let items: Vec<PvpMatchItemProps> = state
            .pvp
            .matches
            .as_ref()
            .map(|p| {
                p.items
                    .iter()
                    .map(|item| {
                        let self_participant = item
                            .participants
                            .iter()
                            .find(|p| Some(p.user_id.as_str()) == target_user_id.as_deref());
                        let outcome = self_participant
                            .map(|p| p.outcome.as_str())
                            .or(item.status.as_deref())
                            .unwrap_or("—");
                        let placement = self_participant.and_then(|p| p.placement);

                        let season_name = item
                            .season_id
                            .map(|sid| {
                                state
                                    .pvp
                                    .seasons
                                    .iter()
                                    .find(|s| s.id == sid)
                                    .map(|s| s.name.clone())
                                    .unwrap_or_else(|| {
                                        format!("{} #{sid}", i18n::tr().pvp_season_prefix)
                                    })
                            })
                            .unwrap_or_else(|| "—".to_string());

                        let rating_before = item.rating_before.unwrap_or(0.0);
                        let rating_after = item.rating_after.unwrap_or(0.0);
                        let delta = item.rating_delta.unwrap_or(0.0);
                        let delta_rounded = delta.round() as i64;
                        let (delta_text, delta_sign) = if delta_rounded > 0 {
                            (format!("(+{delta_rounded})"), 1)
                        } else if delta_rounded < 0 {
                            (format!("({delta_rounded})"), -1)
                        } else {
                            ("(0)".to_string(), 0)
                        };

                        let other_participants: Vec<_> = item
                            .participants
                            .iter()
                            .filter(|p| Some(p.user_id.as_str()) != target_user_id.as_deref())
                            .collect();
                        let participant_list: Vec<_> = if !other_participants.is_empty() {
                            other_participants
                        } else {
                            item.participants.iter().collect()
                        };

                        let participants: Vec<PvpMatchParticipantProps> = participant_list
                            .into_iter()
                            .map(|participant| {
                                let p_name = participant
                                    .user
                                    .as_ref()
                                    .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
                                    .unwrap_or_else(|| {
                                        participant.user_id.chars().take(8).collect()
                                    });
                                let p_avatar = participant
                                    .user
                                    .as_ref()
                                    .and_then(|u| u.avatar.as_deref());
                                PvpMatchParticipantProps {
                                    user_id: participant.user_id.clone(),
                                    initials: compute_initials(&p_name),
                                    name: p_name,
                                    avatar: clean_avatar(p_avatar),
                                    placement: participant.placement,
                                }
                            })
                            .collect();

                        PvpMatchItemProps {
                            match_id: item.match_id.clone(),
                            mode_label: format_mode_label(&item.mode),
                            season_name,
                            outcome_kind: outcome.to_ascii_lowercase(),
                            outcome_label: format_outcome_label(outcome, placement),
                            rating_before_text: format!("{rating_before:.0}"),
                            rating_after_text: format!("{rating_after:.0}"),
                            delta_text,
                            delta_sign,
                            participants,
                            duration: format_duration(item.duration_secs),
                            date: format_unix_timestamp(item.ended_at.or(item.started_at)),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let pagination = state
            .pvp
            .matches
            .as_ref()
            .filter(|p| p.total_count > 0)
            .map(|p| {
                build_pagination_props(
                    "matches",
                    p.page,
                    p.page_size,
                    p.total_count,
                    p.total_pages,
                    p.has_previous_page,
                    p.has_next_page,
                    state.pvp.matches_loading,
                )
            });

        let props = PvpMatchesProps {
            title,
            is_viewing_selected_player,
            search: build_search_popover_props(state, "matches"),
            filters: build_filters_props(state, true),
            requires_sign_in: state.pvp.selected_player.is_none() && state.auth_user.is_none(),
            is_syncing_account: target_user_id.is_none(),
            error: state.pvp.error.clone(),
            is_loading: state.pvp.matches_loading,
            current_page: state.pvp.matches_page,
            items,
            pagination,
        };

        (props, slots)
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: PvpAction, window, cx| {
        handle_common_pvp_action(
            &se,
            action,
            window,
            cx,
            AppState::load_matches,
            Some(on_matches_page_change),
            true,
        );
    });

    render_pvp_matches_view(&props, &mut slots, on_action, window, cx)
}

pub fn render_pvp_stats(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, mut slots) = {
        let state = state_entity.read(cx);
        let slots = UiSlots::new().with(
            "pvp_search_input",
            build_search_input_box(state_entity.clone(), state, window),
        );

        let is_viewing_selected_player = state
            .pvp
            .selected_player
            .as_ref()
            .map(|p| state.synced_user_id.as_deref() != Some(p.id.as_str()))
            .unwrap_or(false);

        let target_user_id = state
            .pvp
            .selected_player
            .as_ref()
            .map(|p| p.id.clone())
            .or_else(|| state.synced_user_id.clone());

        let title = if is_viewing_selected_player {
            match &state.pvp.selected_player {
                Some(p) => format!("{} — {}", p.name, i18n::tr().nav_stats),
                None => i18n::tr().nav_stats.to_string(),
            }
        } else {
            i18n::tr().nav_stats.to_string()
        };

        let stats = state.pvp.stats.as_ref().map(|s| PvpStatsDataProps {
            rating_text: format!("{:.0}", s.rating),
            games: s.games,
            wins: s.wins,
            losses: s.losses,
            draws: s.draws,
            win_rate: s.win_rate,
            win_rate_text: format!("{:.1}%", s.win_rate),
            best_streak: s.best_streak,
            last_played: format_unix_timestamp(s.last_played_at),
            duel: s.duel.as_ref().map(build_mode_stats_props),
            battle_royale: s.battle_royale.as_ref().map(build_mode_stats_props),
        });

        let props = PvpStatsProps {
            title,
            is_viewing_selected_player,
            search: build_search_popover_props(state, "stats"),
            filters: build_filters_props(state, false),
            requires_sign_in: state.pvp.selected_player.is_none() && state.auth_user.is_none(),
            is_syncing_account: target_user_id.is_none(),
            error: state.pvp.error.clone(),
            is_loading: state.pvp.stats_loading,
            stats,
        };

        (props, slots)
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: PvpAction, window, cx| {
        handle_common_pvp_action(
            &se,
            action,
            window,
            cx,
            AppState::load_stats,
            None,
            false,
        );
    });

    render_pvp_stats_view(&props, &mut slots, on_action, window, cx)
}

// -----------------------------------------------------------------------------
// Hot-reloadable shared UI helpers
// -----------------------------------------------------------------------------

fn render_outcome_chip(outcome_kind: &str, outcome_label: &str) -> gpui::Div {
    let (bg, fg): (Hsla, Hsla) = match outcome_kind {
        "win" => (rgba(0x10b98133).into(), theme::emerald_text()),
        "loss" | "forfeit" => (rgba(0xf43f5e33).into(), theme::rose_text()),
        "draw" => (rgba(0xf59e0b33).into(), theme::amber_text()),
        _ => (rgba(0xcdc8b01f).into(), theme::nier_light()),
    };

    div()
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .child(outcome_label.to_string())
}

fn render_player_avatar(
    initials: &str,
    avatar: &Option<String>,
    role_badge: &PvpAvatarRoleBadge,
    size_px: f32,
) -> gpui::Div {
    let inner = div()
        .size(px(size_px))
        .rounded_full()
        .overflow_hidden()
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .child(if let Some(url) = avatar {
            img(SharedUri::from(url.clone()))
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .text_size(px(if size_px >= 32.0 { 11.0 } else { 10.0 }))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(initials.to_string())
                .into_any_element()
        });

    let mut wrapper = div()
        .relative()
        .size(px(size_px))
        .flex_shrink_0()
        .child(inner);

    let badge: Option<(&str, Hsla, Hsla)> = match role_badge {
        PvpAvatarRoleBadge::Supporter => Some((
            "icons/crown.svg",
            theme::supporter_badge_bg(),
            rgba(0xfefce8ff).into(),
        )),
        PvpAvatarRoleBadge::Dev => Some((
            "icons/code.svg",
            theme::nier_dark(),
            theme::nier_light(),
        )),
        PvpAvatarRoleBadge::Mod => Some((
            "icons/shield.svg",
            theme::moderator_badge_bg(),
            rgba(0xecfdf5ff).into(),
        )),
        PvpAvatarRoleBadge::None => None,
    };

    if let Some((icon_path, bg, fg)) = badge {
        wrapper = wrapper.child(
            div()
                .absolute()
                .right(px(-2.0))
                .bottom(px(-2.0))
                .size(px(16.0))
                .rounded_full()
                .bg(bg)
                .shadow_sm()
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path(icon_path).size(px(10.0)).text_color(fg)),
        );
    }

    wrapper
}

fn render_search_popover(
    props: &PvpSearchPopoverProps,
    slots: &mut UiSlots,
    on_action: UiCallback<PvpAction>,
) -> gpui::Div {
    let mut wrapper = div().relative();
    if let Some(input_el) = slots.try_take("pvp_search_input") {
        wrapper = wrapper.child(input_el);
    }

    if props.is_open {
        let mut popover = div()
            .id("pvp-search-popover")
            .w_full()
            .rounded(px(12.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .border_1()
            .border_color(rgba(0x4e4b4233))
            .shadow_lg()
            .overflow_hidden()
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        if let Some(err) = &props.search_error {
            popover = popover.child(
                div()
                    .p_3()
                    .text_xs()
                    .text_color(theme::danger_bg())
                    .child(err.clone()),
            );
        } else if props.search_loading && props.items.is_empty() {
            popover = popover.child(
                div()
                    .py_5()
                    .flex()
                    .justify_center()
                    .text_xs()
                    .text_color(rgba(0x4e4b42b3))
                    .child(i18n::tr().pvp_searching),
            );
        } else if props.has_results {
            if props.items.is_empty() {
                popover = popover.child(
                    div()
                        .py_5()
                        .flex()
                        .justify_center()
                        .text_xs()
                        .text_color(rgba(0x4e4b42b3))
                        .child(i18n::tr().pvp_no_players_found),
                );
            } else {
                let mut list = div()
                    .id("pvp-search-results-list")
                    .p_1()
                    .pr(px(14.0))
                    .max_h(px(240.0))
                    .overflow_y_scroll()
                    .track_scroll_id("pvp-search-results-list")
                    .flex()
                    .flex_col()
                    .gap(px(2.0));

                for user in &props.items {
                    let uid = user.id.clone();
                    let uname_sel = user.display_name.clone();
                    let target_sub = props.target_sub_tab.clone();
                    let item_id = format!("pvp-search-user-{}", user.id);
                    let hover_id = item_id.clone();
                    let is_hovered = user.is_hovered;
                    let cb_hover = on_action.clone();
                    let cb_click = on_action.clone();

                    let mut text_col = div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(if is_hovered {
                                    theme::nier_light()
                                } else {
                                    theme::nier_dark()
                                })
                                .truncate()
                                .child(user.display_name.clone()),
                        );

                    if let Some(handle) = &user.username_handle {
                        text_col = text_col.child(
                            div()
                                .text_size(px(11.0))
                                .text_color(if is_hovered {
                                    rgba(0xcdc8b0cc)
                                } else {
                                    rgba(0x4e4b42b3)
                                })
                                .truncate()
                                .child(handle.clone()),
                        );
                    }

                    list = list.child(
                        div()
                            .id(SharedString::from(item_id))
                            .px_2()
                            .py(px(6.0))
                            .rounded(px(8.0))
                            .bg(if is_hovered {
                                theme::nier_dark()
                            } else {
                                rgba(0x00000000).into()
                            })
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .on_hover(move |hovered, window, cx| {
                                cb_hover.emit(
                                    PvpAction::HoverItem(hover_id.clone(), *hovered),
                                    window,
                                    cx,
                                );
                            })
                            .on_click(move |_, window, cx| {
                                cb_click.emit(
                                    PvpAction::SelectSearchPlayer {
                                        id: uid.clone(),
                                        name: uname_sel.clone(),
                                        target_sub_tab: target_sub.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            })
                            .child(render_player_avatar(
                                &user.initials,
                                &user.avatar,
                                &PvpAvatarRoleBadge::None,
                                28.0,
                            ))
                            .child(text_col),
                    );
                }

                popover = popover.child(
                    div()
                        .relative()
                        .w_full()
                        .child(list)
                        .child(ui::vertical_scrollbar_light("pvp-search-results-list")),
                );

                if props.total_count > 0 {
                    let has_prev = props.has_prev;
                    let has_next = props.has_next;
                    let total_pages = props.total_pages;
                    let cb_prev = on_action.clone();
                    let cb_next = on_action.clone();

                    let mut prev_btn = div()
                        .id("pvp-search-prev")
                        .size(px(24.0))
                        .rounded(px(6.0))
                        .bg(rgba(0x4e4b421a))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path("icons/chevron-left.svg")
                                .size(px(14.0))
                                .text_color(theme::nier_dark()),
                        );
                    if !has_prev {
                        prev_btn = prev_btn.opacity(0.4);
                    } else {
                        prev_btn = prev_btn
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::nier_dark()))
                            .on_click(move |_, window, cx| {
                                cb_prev.emit(PvpAction::SearchPrevPage, window, cx);
                            });
                    }

                    let mut next_btn = div()
                        .id("pvp-search-next")
                        .size(px(24.0))
                        .rounded(px(6.0))
                        .bg(rgba(0x4e4b421a))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path("icons/chevron-right.svg")
                                .size(px(14.0))
                                .text_color(theme::nier_dark()),
                        );
                    if !has_next {
                        next_btn = next_btn.opacity(0.4);
                    } else {
                        next_btn = next_btn
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::nier_dark()))
                            .on_click(move |_, window, cx| {
                                cb_next.emit(PvpAction::SearchNextPage(total_pages), window, cx);
                            });
                    }

                    popover = popover.child(
                        div()
                            .px(px(10.0))
                            .py(px(6.0))
                            .bg(rgba(0x4e4b421a))
                            .border_t_1()
                            .border_color(rgba(0x4e4b4226))
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgba(0x4e4b42bf))
                            .child(format!(
                                "{} {} / {} ({})",
                                i18n::tr().pvp_page,
                                props.page,
                                total_pages,
                                props.total_count
                            ))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(prev_btn)
                                    .child(next_btn),
                            ),
                    );
                }
            }
        }

        wrapper = wrapper.child(
            deferred(
                div()
                    .absolute()
                    .top(px(44.0))
                    .right_0()
                    .w(px(288.0))
                    .child(ui::animated_dropdown(
                        "pvp-search-popover-anim",
                        popover.into_any_element(),
                    )),
            )
            .with_priority(15),
        );
    }

    wrapper
}

fn render_pvp_filters(
    props: &PvpFiltersProps,
    on_action: UiCallback<PvpAction>,
) -> gpui::Div {
    let mut bar = div().flex().items_center().gap(px(12.0));

    if props.show_mode_filter {
        let is_duel = props.is_duel;
        let is_br = props.is_br;
        let cb_duel = on_action.clone();
        let cb_br = on_action.clone();

        let duel_fg: Hsla = if is_duel {
            theme::nier_dark()
        } else {
            rgba(0xcdc8b0d9).into()
        };
        let br_fg: Hsla = if is_br {
            theme::nier_dark()
        } else {
            rgba(0xcdc8b0d9).into()
        };

        let mut duel_btn = div()
            .id("pvp-mode-duel")
            .h(px(32.0))
            .px_3()
            .rounded(px(8.0))
            .bg(if is_duel {
                theme::nier_light()
            } else {
                rgba(0x00000000).into()
            })
            .text_color(duel_fg)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(px(6.0))
            .on_click(move |_, window, cx| {
                cb_duel.emit(PvpAction::ToggleModeDuel, window, cx);
            })
            .child(
                svg()
                    .path("icons/swords.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(duel_fg),
            )
            .child(i18n::tr().pvp_duel);
        if !is_duel {
            duel_btn = duel_btn.hover(|s| s.bg(rgba(0xcdc8b026)));
        }

        let mut br_btn = div()
            .id("pvp-mode-br")
            .h(px(32.0))
            .px_3()
            .rounded(px(8.0))
            .bg(if is_br {
                theme::nier_light()
            } else {
                rgba(0x00000000).into()
            })
            .text_color(br_fg)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(px(6.0))
            .on_click(move |_, window, cx| {
                cb_br.emit(PvpAction::ToggleModeBattleRoyale, window, cx);
            })
            .child(
                svg()
                    .path("icons/users.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(br_fg),
            )
            .child(i18n::tr().pvp_battle_royale);
        if !is_br {
            br_btn = br_btn.hover(|s| s.bg(rgba(0xcdc8b026)));
        }

        bar = bar.child(
            div()
                .h(px(40.0))
                .p_1()
                .rounded(px(12.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(rgba(0xcdc8b033))
                .flex()
                .items_center()
                .gap_1()
                .child(duel_btn)
                .child(br_btn),
        );
    }

    let cb_toggle = on_action.clone();
    let mut season_wrap = div().relative().child(
        div()
            .id("pvp-season-toggle")
            .h(px(40.0))
            .px_3()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(rgba(0xcdc8b033))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::nier_light())
            .cursor_pointer()
            .hover(|s| s.bg(rgba(0xcdc8b026)))
            .flex()
            .items_center()
            .gap_2()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cb_toggle.emit(PvpAction::ToggleSeasonDropdown, window, cx);
            })
            .child(
                svg()
                    .path("icons/calendar-event.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child(props.current_season_label.clone())
            .child(
                svg()
                    .path("icons/chevron-down.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(rgba(0xcdc8b0bf)),
            ),
    );

    if props.show_season_dropdown {
        let mut menu = div()
            .id("pvp-season-dropdown-menu")
            .w_full()
            .max_h(px(280.0))
            .overflow_y_scroll()
            .rounded(px(12.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .p_1()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        let is_all = props.is_all_seasons_selected;
        let all_active = is_all || props.is_all_seasons_hovered;
        let cb_all_hover = on_action.clone();
        let cb_all_click = on_action.clone();

        let mut all_row = div()
            .id("pvp-season-all")
            .px_2()
            .py(px(6.0))
            .rounded(px(6.0))
            .bg(if all_active {
                theme::nier_dark()
            } else {
                rgba(0x00000000).into()
            })
            .text_color(if all_active {
                theme::nier_light()
            } else {
                theme::nier_dark()
            })
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_between()
            .on_hover(move |hovered, window, cx| {
                cb_all_hover.emit(
                    PvpAction::HoverItem("pvp-season-all".to_string(), *hovered),
                    window,
                    cx,
                );
            })
            .on_click(move |_, window, cx| {
                cb_all_click.emit(PvpAction::SelectSeason(None), window, cx);
            })
            .child(i18n::tr().pvp_all_seasons);

        if is_all {
            all_row = all_row.child(
                svg()
                    .path("icons/check.svg")
                    .size(px(14.0))
                    .text_color(theme::nier_light()),
            );
        }

        menu = menu.child(all_row);

        for season in &props.seasons {
            let sid = season.id;
            let is_selected = season.is_selected;
            let is_active = is_selected || season.is_hovered;
            let item_id = format!("pvp-season-{sid}");
            let hover_id = item_id.clone();
            let cb_s_hover = on_action.clone();
            let cb_s_click = on_action.clone();

            let mut label_wrap = div().flex().items_center().gap_2().child(
                div()
                    .text_color(if is_active {
                        theme::nier_light()
                    } else {
                        theme::nier_dark()
                    })
                    .child(season.name.clone()),
            );

            if season.is_active {
                label_wrap = label_wrap.child(ui::nier_chip(
                    i18n::tr().modal_active,
                    theme::success_bg(),
                    theme::white(),
                ));
            }

            let mut season_row = div()
                .id(SharedString::from(item_id))
                .px_2()
                .py(px(6.0))
                .rounded(px(6.0))
                .bg(if is_active {
                    theme::nier_dark()
                } else {
                    rgba(0x00000000).into()
                })
                .text_color(if is_active {
                    theme::nier_light()
                } else {
                    theme::nier_dark()
                })
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .on_hover(move |hovered, window, cx| {
                    cb_s_hover.emit(
                        PvpAction::HoverItem(hover_id.clone(), *hovered),
                        window,
                        cx,
                    );
                })
                .on_click(move |_, window, cx| {
                    cb_s_click.emit(PvpAction::SelectSeason(Some(sid)), window, cx);
                })
                .child(label_wrap);

            if is_selected {
                season_row = season_row.child(
                    svg()
                        .path("icons/check.svg")
                        .size(px(14.0))
                        .text_color(theme::nier_light()),
                );
            }

            menu = menu.child(season_row);
        }

        season_wrap = season_wrap.child(
            deferred(
                div()
                    .absolute()
                    .top(px(44.0))
                    .right_0()
                    .w(px(208.0))
                    .child(ui::animated_dropdown(
                        "pvp-season-dropdown-anim",
                        menu.into_any_element(),
                    )),
            )
            .with_priority(15),
        );
    }

    let cb_refresh = on_action.clone();
    bar.child(season_wrap).child(
        div()
            .id("pvp-refresh")
            .size(px(40.0))
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(rgba(0xcdc8b033))
            .cursor_pointer()
            .hover(|s| s.bg(rgba(0xcdc8b026)))
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |_, window, cx| {
                cb_refresh.emit(PvpAction::Refresh, window, cx);
            })
            .child(
                svg()
                    .path("icons/refresh.svg")
                    .size(px(16.0))
                    .text_color(theme::nier_light()),
            ),
    )
}

fn render_pvp_pagination(
    props: &PvpPaginationProps,
    on_action: UiCallback<PvpAction>,
) -> gpui::Div {
    let page = props.page;
    let total_count = props.total_count;
    let total_pages = if props.total_pages > 1 {
        props.total_pages
    } else {
        1
    };
    let start_item = (page - 1) * props.page_size + 1;
    let raw_end = page * props.page_size;
    let end_item = if raw_end < total_count {
        raw_end
    } else {
        total_count
    };

    let mut footer = div()
        .w_full()
        .flex_shrink_0()
        .px_4()
        .py_3()
        .border_t_1()
        .border_color(rgba(0xcdc8b026))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .text_xs()
        .text_color(rgba(0xcdc8b0bf))
        .child(i18n::format_showing(start_item, end_item, total_count));

    if total_pages > 1 {
        let has_prev = props.has_previous_page && !props.is_loading;
        let has_next = props.has_next_page && !props.is_loading;
        let id_prefix = props.id_prefix.clone();
        let cb_prev = on_action.clone();
        let cb_next = on_action.clone();

        let prev_page = if page - 1 > 1 { page - 1 } else { 1 };
        let mut prev_btn = div()
            .id(SharedString::from(format!("{id_prefix}-prev")))
            .px_2()
            .h(px(32.0))
            .rounded(px(8.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path("icons/chevron-left.svg")
                    .size(px(15.0))
                    .text_color(theme::nier_light()),
            );
        if !has_prev {
            prev_btn = prev_btn.opacity(0.4);
        } else {
            prev_btn = prev_btn
                .cursor_pointer()
                .hover(|s| s.bg(rgba(0xcdc8b026)))
                .on_click(move |_, window, cx| {
                    cb_prev.emit(PvpAction::ChangePage(prev_page), window, cx);
                });
        }

        let mut controls = div().flex().items_center().gap_1().child(prev_btn);

        for token in &props.tokens {
            match token {
                PvpPageToken::Page(p_ref) => {
                    let p = *p_ref;
                    let is_active = p == page;
                    let cb_page = on_action.clone();
                    let mut page_btn = div()
                        .id(SharedString::from(format!("{id_prefix}-page-{p}")))
                        .px(px(10.0))
                        .min_w(px(32.0))
                        .h(px(32.0))
                        .rounded(px(8.0))
                        .bg(if is_active {
                            theme::nier_light()
                        } else {
                            rgba(0x00000000).into()
                        })
                        .text_color(if is_active {
                            theme::nier_dark()
                        } else {
                            rgba(0xcdc8b0d9).into()
                        })
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(format!("{p}"));

                    if !is_active && !props.is_loading {
                        page_btn = page_btn
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0xcdc8b026)))
                            .on_click(move |_, window, cx| {
                                cb_page.emit(PvpAction::ChangePage(p), window, cx);
                            });
                    }
                    controls = controls.child(page_btn);
                }
                PvpPageToken::Ellipsis(idx_ref) => {
                    let idx = *idx_ref;
                    controls = controls.child(
                        div()
                            .id(SharedString::from(format!("{id_prefix}-ellipsis-{idx}")))
                            .px_1()
                            .text_color(rgba(0xcdc8b099))
                            .child("…"),
                    );
                }
            }
        }

        let next_page = if page + 1 < total_pages {
            page + 1
        } else {
            total_pages
        };
        let mut next_btn = div()
            .id(SharedString::from(format!("{id_prefix}-next")))
            .px_2()
            .h(px(32.0))
            .rounded(px(8.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path("icons/chevron-right.svg")
                    .size(px(15.0))
                    .text_color(theme::nier_light()),
            );
        if !has_next {
            next_btn = next_btn.opacity(0.4);
        } else {
            next_btn = next_btn
                .cursor_pointer()
                .hover(|s| s.bg(rgba(0xcdc8b026)))
                .on_click(move |_, window, cx| {
                    cb_next.emit(PvpAction::ChangePage(next_page), window, cx);
                });
        }

        controls = controls.child(next_btn);
        footer = footer.child(controls);
    }

    footer
}

fn render_rank_badge(rank: i32) -> gpui::Div {
    let mut badge = div()
        .px_2()
        .py(px(2.0))
        .rounded(px(6.0))
        .min_w(px(32.0))
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .flex()
        .items_center()
        .justify_center();

    badge = match rank {
        1 => badge
            .bg(rgba(0xfbbf2440))
            .text_color(rgba(0xfde68aff))
            .border_1()
            .border_color(rgba(0xfcd34d66)),
        2 => badge
            .bg(rgba(0xd4d4d840))
            .text_color(rgba(0xf4f4f5ff))
            .border_1()
            .border_color(rgba(0xe4e4e766)),
        3 => badge
            .bg(rgba(0xfb923c40))
            .text_color(rgba(0xfed7aaff))
            .border_1()
            .border_color(rgba(0xfdba7466)),
        _ => badge.text_color(rgba(0xcdc8b0d9)),
    };

    badge.child(format!("#{rank}"))
}

fn render_record_inline(wins: i32, losses: i32, draws: i32) -> gpui::Div {
    let t = i18n::tr();
    div()
        .flex()
        .items_center()
        .text_xs()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::emerald_text())
                .child(format!("{wins}{}", t.pvp_abbr_win)),
        )
        .child(div().px(px(4.0)).text_color(rgba(0xcdc8b073)).child("/"))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::rose_text())
                .child(format!("{losses}{}", t.pvp_abbr_loss)),
        )
        .child(div().px(px(4.0)).text_color(rgba(0xcdc8b073)).child("/"))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(0xcdc8b0cc))
                .child(format!("{draws}{}", t.pvp_abbr_draw)),
        )
}

fn render_win_rate_bar(win_rate: f64, height_px: f32) -> gpui::Div {
    let clamped = if win_rate < 0.0 {
        0.0
    } else if win_rate > 100.0 {
        100.0
    } else {
        win_rate
    };
    let pct = (clamped / 100.0) as f32;
    div()
        .w_full()
        .h(px(height_px))
        .rounded_full()
        .bg(rgba(0xcdc8b01a))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(pct))
                .rounded_full()
                .bg(rgba(0x34d399cc)),
        )
}

fn mini_stat(label: &str, val: &str) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .p_3()
        .rounded(px(8.0))
        .bg(theme::pvp_subcard_bg())
        .border_1()
        .border_color(rgba(0xcdc8b01a))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(rgba(0xcdc8b099))
                .child(label.to_string()),
        )
        .child(
            div()
                .text_size(px(24.0))
                .line_height(px(28.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(val.to_string()),
        )
}

fn mode_stats_card(
    title: &str,
    icon_path: &str,
    empty_label: &str,
    mode: &Option<PvpModeStatsProps>,
) -> gpui::Div {
    let mut card = div()
        .flex_1()
        .min_w_0()
        .p_5()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(rgba(0xcdc8b033))
        .flex()
        .flex_col()
        .gap_4();

    let rank_opt = match mode {
        Some(m) => m.rank,
        None => None,
    };

    let rank_badge = match rank_opt {
        Some(r) => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(rgba(0xcdc8b026))
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::nier_light())
            .child(format!("{} #{r}", i18n::tr().pvp_rank)),
        None => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(rgba(0xcdc8b01a))
            .text_xs()
            .text_color(rgba(0xcdc8b099))
            .child(i18n::tr().pvp_unranked),
    };

    card = card.child(
        div()
            .pb_3()
            .border_b_1()
            .border_color(rgba(0xcdc8b026))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        svg()
                            .path(icon_path.to_string())
                            .size(px(20.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_light()),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(title.to_string()),
                    ),
            )
            .child(rank_badge),
    );

    if let Some(m) = mode {
        let games_str = format!("{}", m.games);
        card = card
            .child(
                div()
                    .w_full()
                    .flex()
                    .gap_3()
                    .child(mini_stat(i18n::tr().pvp_col_rating, &m.rating_text))
                    .child(mini_stat(i18n::tr().pvp_col_win_rate, &m.win_rate_text))
                    .child(mini_stat(i18n::tr().pvp_stat_games, &games_str)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .child(div().text_color(rgba(0xcdc8b0b3)).child(i18n::tr().pvp_record))
                            .child(render_record_inline(m.wins, m.losses, m.draws)),
                    )
                    .child(render_win_rate_bar(m.win_rate, 8.0)),
            )
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(rgba(0xcdc8b01a))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .text_xs()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_color(rgba(0xcdc8b099))
                                    .child(i18n::tr().pvp_current_best_streak),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::nier_light())
                                            .child(format!("{}", m.streak)),
                                    )
                                    .child(
                                        div()
                                            .text_color(rgba(0xcdc8b08c))
                                            .child(format!(
                                                "({} {})",
                                                i18n::tr().pvp_best_prefix,
                                                m.best_streak
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(2.0))
                            .child(div().text_color(rgba(0xcdc8b099)).child(i18n::tr().pvp_last_played))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgba(0xcdc8b0d9))
                                    .child(m.last_played.clone()),
                            ),
                    ),
            );
    } else {
        card = card.child(
            div()
                .flex_1()
                .py_10()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(rgba(0xcdc8b099))
                .child(empty_label.to_string()),
        );
    }

    card
}

// -----------------------------------------------------------------------------
// Hot-reloadable PvP views
// -----------------------------------------------------------------------------

#[hot_ui::hot_ui]
pub fn render_pvp_leaderboard_view(
    props: &PvpLeaderboardProps,
    slots: &mut UiSlots,
    on_action: UiCallback<PvpAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let header = div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .h(px(40.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    svg()
                        .path("icons/trophy.svg")
                        .size(px(26.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_light()),
                )
                .child(
                    div()
                        .font_family(theme::font_nier())
                        .text_size(px(26.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::nier_light())
                        .mt(px(4.0))
                        .child(i18n::tr().pvp_leaderboard),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(render_search_popover(
                    &props.search,
                    slots,
                    on_action.clone(),
                ))
                .child(render_pvp_filters(&props.filters, on_action.clone())),
        );

    let mut panel = div()
        .flex_1()
        .min_h_0()
        .w_full()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(rgba(0xcdc8b033))
        .overflow_hidden()
        .flex()
        .flex_col();

    if let Some(err) = &props.error {
        let cb_retry = on_action.clone();
        panel = panel.child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .p_8()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::rose_text())
                        .child(err.clone()),
                )
                .child(
                    ui::nier_button(
                        "lb-retry",
                        i18n::tr().mod_retry,
                        ButtonVariant::Light,
                        false,
                    )
                        .py(px(6.0))
                        .px_4()
                        .text_xs()
                        .on_click(move |_, window, cx| {
                            cb_retry.emit(PvpAction::Retry, window, cx);
                        }),
                ),
        );
    } else {
        // Fixed table column header
        panel = panel.child(
            div()
                .w_full()
                .flex_shrink_0()
                .rounded_t(px(11.0))
                .bg(theme::pvp_header_bg())
                .border_b_1()
                .border_color(rgba(0xcdc8b026))
                .px_4()
                .py_3()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(0xcdc8b0b3))
                .flex()
                .items_center()
                .gap_3()
                .child(div().w(px(48.0)).flex().justify_center().child("#"))
                .child(div().flex_1().min_w(px(166.0)).child(i18n::tr().pvp_col_player))
                .child(div().w(px(62.0)).flex().justify_end().child(i18n::tr().pvp_col_rating))
                .child(div().w(px(136.0)).flex().justify_end().child(i18n::tr().pvp_col_wld))
                .child(div().w(px(66.0)).flex().justify_end().child(i18n::tr().pvp_col_win_rate))
                .child(div().w(px(92.0)).flex().justify_end().child(i18n::tr().pvp_col_streak))
                .child(div().w(px(148.0)).flex().justify_end().child(i18n::tr().pvp_col_last_played))
                .child(div().w(px(66.0)).flex().justify_end().child(i18n::tr().pvp_col_actions)),
        );

        // Scrollable table body
        let lb_scroll_id = format!("pvp-leaderboard-scroll-body-p{}", props.current_page);
        let mut body = div()
            .id(SharedString::from(lb_scroll_id.clone()))
            .size_full()
            .overflow_y_scroll()
            .track_scroll_id(lb_scroll_id.clone())
            .flex()
            .flex_col();

        if props.is_loading && props.entries.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(rgba(0xcdc8b0b3))
                    .child(i18n::tr().pvp_loading_leaderboard),
            );
        } else if props.entries.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(rgba(0xcdc8b0b3))
                    .child(i18n::tr().pvp_no_leaderboard_entries),
            );
        } else {
            for entry in &props.entries {
                let pid_row = entry.user_id.clone();
                let pname_row = entry.player_name.clone();
                let cb_row = on_action.clone();

                let pid_m = entry.user_id.clone();
                let pname_m = entry.player_name.clone();
                let cb_m = on_action.clone();

                let pid_s = entry.user_id.clone();
                let pname_s = entry.player_name.clone();
                let cb_s = on_action.clone();

                let mut name_row = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::nier_light())
                            .child(entry.player_name.clone()),
                    );

                if entry.is_self {
                    name_row = name_row.child(
                        div()
                            .px_2()
                            .py(px(1.0))
                            .rounded_full()
                            .bg(rgba(0xcdc8b033))
                            .text_color(theme::nier_light())
                            .text_size(px(10.0))
                            .font_weight(FontWeight::BOLD)
                            .child(i18n::tr().pvp_you),
                    );
                }

                let mut player_info = div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(name_row);

                if let Some(handle) = &entry.sub_username {
                    player_info = player_info.child(
                        div()
                            .text_xs()
                            .text_color(rgba(0xcdc8b099))
                            .truncate()
                            .child(handle.clone()),
                    );
                }

                body = body.child(
                    div()
                        .id(SharedString::from(format!(
                            "lb-row-{}-{}",
                            entry.user_id, entry.rank
                        )))
                        .w_full()
                        .px_4()
                        .py_3()
                        .border_b_1()
                        .border_color(rgba(0xcdc8b01a))
                        .bg(if entry.is_self {
                            rgba(0xcdc8b026)
                        } else {
                            rgba(0x00000000)
                        })
                        .hover(|s| s.bg(rgba(0xcdc8b01a)))
                        .cursor_pointer()
                        .text_color(theme::nier_light())
                        .flex()
                        .items_center()
                        .gap_3()
                        .on_click(move |_, window, cx| {
                            cb_row.emit(
                                PvpAction::SelectPlayerSubTab {
                                    id: pid_row.clone(),
                                    name: pname_row.clone(),
                                    sub_tab: "matches".to_string(),
                                },
                                window,
                                cx,
                            );
                        })
                        // Rank column
                        .child(
                            div()
                                .w(px(48.0))
                                .flex()
                                .justify_center()
                                .child(render_rank_badge(entry.rank)),
                        )
                        // Player column
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(166.0))
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(render_player_avatar(
                                    &entry.initials,
                                    &entry.avatar,
                                    &entry.role_badge,
                                    32.0,
                                ))
                                .child(player_info),
                        )
                        // Rating column
                        .child(
                            div()
                                .w(px(62.0))
                                .flex()
                                .justify_end()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::nier_light())
                                .child(entry.rating_text.clone()),
                        )
                        // W / L / D column
                        .child(
                            div()
                                .w(px(136.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .text_xs()
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::emerald_text())
                                        .child(format!("{}{}", entry.wins, i18n::tr().pvp_abbr_win)),
                                )
                                .child(
                                    div()
                                        .px(px(3.0))
                                        .text_color(rgba(0xcdc8b080))
                                        .child("/"),
                                )
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::rose_text())
                                        .child(format!(
                                            "{}{}",
                                            entry.losses,
                                            i18n::tr().pvp_abbr_loss
                                        )),
                                )
                                .child(
                                    div()
                                        .px(px(3.0))
                                        .text_color(rgba(0xcdc8b080))
                                        .child("/"),
                                )
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba(0xcdc8b0bf))
                                        .child(format!(
                                            "{}{}",
                                            entry.draws,
                                            i18n::tr().pvp_abbr_draw
                                        )),
                                )
                                .child(
                                    div()
                                        .pl(px(5.0))
                                        .text_color(rgba(0xcdc8b080))
                                        .child(format!("({})", entry.games)),
                                ),
                        )
                        // Win Rate column
                        .child(
                            div()
                                .w(px(66.0))
                                .flex()
                                .justify_end()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::nier_light())
                                .child(entry.win_rate_text.clone()),
                        )
                        // Streak column
                        .child(
                            div()
                                .w(px(92.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap(px(4.0))
                                .text_xs()
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba(0xcdc8b0d9))
                                        .child(format!("{}", entry.streak)),
                                )
                                .child(
                                    div()
                                        .text_color(rgba(0xcdc8b08c))
                                        .child(format!(
                                            "({} {})",
                                            i18n::tr().pvp_best_prefix,
                                            entry.best_streak
                                        )),
                                ),
                        )
                        // Last Played column
                        .child(
                            div()
                                .w(px(148.0))
                                .flex()
                                .justify_end()
                                .text_xs()
                                .text_color(rgba(0xcdc8b0bf))
                                .whitespace_nowrap()
                                .child(entry.last_played.clone()),
                        )
                        // Actions column
                        .child(
                            div()
                                .w(px(66.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap(px(6.0))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "lb-matches-{}",
                                            entry.user_id
                                        )))
                                        .size(px(28.0))
                                        .rounded(px(8.0))
                                        .bg(rgba(0xcdc8b01a))
                                        .border_1()
                                        .border_color(rgba(0xcdc8b026))
                                        .hover(|s| s.bg(rgba(0xcdc8b040)))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(move |_, window, cx| {
                                            cx.stop_propagation();
                                            cb_m.emit(
                                                PvpAction::SelectPlayerSubTab {
                                                    id: pid_m.clone(),
                                                    name: pname_m.clone(),
                                                    sub_tab: "matches".to_string(),
                                                },
                                                window,
                                                cx,
                                            );
                                        })
                                        .child(
                                            svg()
                                                .path("icons/swords.svg")
                                                .size(px(14.0))
                                                .text_color(theme::nier_light()),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "lb-stats-{}",
                                            entry.user_id
                                        )))
                                        .size(px(28.0))
                                        .rounded(px(8.0))
                                        .bg(rgba(0xcdc8b01a))
                                        .border_1()
                                        .border_color(rgba(0xcdc8b026))
                                        .hover(|s| s.bg(rgba(0xcdc8b040)))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(move |_, window, cx| {
                                            cx.stop_propagation();
                                            cb_s.emit(
                                                PvpAction::SelectPlayerSubTab {
                                                    id: pid_s.clone(),
                                                    name: pname_s.clone(),
                                                    sub_tab: "stats".to_string(),
                                                },
                                                window,
                                                cx,
                                            );
                                        })
                                        .child(
                                            svg()
                                                .path("icons/chart-bar.svg")
                                                .size(px(14.0))
                                                .text_color(theme::nier_light()),
                                        ),
                                ),
                        ),
                );
            }
        }

        panel = panel.child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(body)
                .child(ui::vertical_scrollbar(lb_scroll_id)),
        );

        // Fixed pagination footer
        if let Some(page) = &props.pagination {
            panel = panel.child(render_pvp_pagination(page, on_action.clone()));
        }
    }

    div()
        .size_full()
        .min_h_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap_4()
        .child(header)
        .child(panel)
        .into_any_element()
}

#[hot_ui::hot_ui]
pub fn render_pvp_matches_view(
    props: &PvpMatchesProps,
    slots: &mut UiSlots,
    on_action: UiCallback<PvpAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let mut left_hdr = div()
        .h(px(40.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            svg()
                .path("icons/swords.svg")
                .size(px(26.0))
                .flex_shrink_0()
                .text_color(theme::nier_light()),
        )
        .child(
            div()
                .font_family(theme::font_nier())
                .text_size(px(26.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_light())
                .mt(px(4.0))
                .child(props.title.clone()),
        );

    if props.is_viewing_selected_player {
        let cb_mine = on_action.clone();
        left_hdr = left_hdr.child(
            div()
                .id("pvp-my-matches")
                .ml_2()
                .h(px(32.0))
                .px_3()
                .rounded(px(12.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(rgba(0xcdc8b033))
                .hover(|s| s.bg(rgba(0xcdc8b026)))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::nier_light())
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(6.0))
                .on_click(move |_, window, cx| {
                    cb_mine.emit(PvpAction::ClearSelectedPlayer, window, cx);
                })
                .child(
                    svg()
                        .path("icons/arrow-left.svg")
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_light()),
                )
                .child(i18n::tr().pvp_my_matches),
        );
    }

    let header = div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(left_hdr)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(render_search_popover(
                    &props.search,
                    slots,
                    on_action.clone(),
                ))
                .child(render_pvp_filters(&props.filters, on_action.clone())),
        );

    let mut panel = div()
        .flex_1()
        .min_h_0()
        .w_full()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(rgba(0xcdc8b033))
        .overflow_hidden()
        .flex()
        .flex_col();

    if props.requires_sign_in {
        panel = panel.child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .p_8()
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::nier_light())
                        .child(i18n::tr().pvp_sign_in_required),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgba(0xcdc8b0b3))
                        .child(i18n::tr().pvp_sign_in_matches_desc),
                ),
        );
    } else if props.is_syncing_account {
        panel = panel.child(
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .p_8()
                .text_sm()
                .text_color(rgba(0xcdc8b0bf))
                .child(i18n::tr().pvp_syncing_account),
        );
    } else if let Some(err) = &props.error {
        let cb_retry = on_action.clone();
        panel = panel.child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .p_8()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::rose_text())
                        .child(err.clone()),
                )
                .child(
                    ui::nier_button("matches-retry", i18n::tr().mod_retry, ButtonVariant::Light, false)
                        .py(px(6.0))
                        .px_4()
                        .text_xs()
                        .on_click(move |_, window, cx| {
                            cb_retry.emit(PvpAction::Retry, window, cx);
                        }),
                ),
        );
    } else {
        // Fixed table column header
        panel = panel.child(
            div()
                .w_full()
                .flex_shrink_0()
                .rounded_t(px(11.0))
                .bg(theme::pvp_header_bg())
                .border_b_1()
                .border_color(rgba(0xcdc8b026))
                .px_4()
                .py_3()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(0xcdc8b0b3))
                .flex()
                .items_center()
                .gap_3()
                .child(div().w(px(96.0)).child(i18n::tr().pvp_col_mode))
                .child(div().w(px(90.0)).child(i18n::tr().pvp_col_season))
                .child(div().w(px(108.0)).child(i18n::tr().pvp_col_outcome))
                .child(div().w(px(124.0)).flex().justify_end().child(i18n::tr().pvp_col_rating))
                .child(div().flex_1().min_w(px(180.0)).child(i18n::tr().pvp_col_players))
                .child(div().w(px(72.0)).flex().justify_end().child(i18n::tr().pvp_col_duration))
                .child(div().w(px(148.0)).flex().justify_end().child(i18n::tr().pvp_col_date)),
        );

        // Scrollable table body
        let matches_scroll_id = format!("pvp-matches-scroll-body-p{}", props.current_page);
        let mut body = div()
            .id(SharedString::from(matches_scroll_id.clone()))
            .size_full()
            .overflow_y_scroll()
            .track_scroll_id(matches_scroll_id.clone())
            .flex()
            .flex_col();

        if props.is_loading && props.items.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(rgba(0xcdc8b0b3))
                    .child(i18n::tr().pvp_loading_matches),
            );
        } else if props.items.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(rgba(0xcdc8b0b3))
                    .child(i18n::tr().pvp_no_matches_found),
            );
        } else {
            for item in &props.items {
                let delta_color: Hsla = if item.delta_sign > 0 {
                    theme::emerald_text()
                } else if item.delta_sign < 0 {
                    theme::rose_text()
                } else {
                    rgba(0xcdc8b099).into()
                };

                let mut players_wrap = div().flex().flex_wrap().items_center().gap(px(6.0));
                for participant in &item.participants {
                    let p_uid = participant.user_id.clone();
                    let p_name_sel = participant.name.clone();
                    let cb_p = on_action.clone();

                    let mut chip = div()
                        .id(SharedString::from(format!(
                            "match-p-{}-{}",
                            item.match_id, participant.user_id
                        )))
                        .pl_1()
                        .pr(px(10.0))
                        .py(px(2.0))
                        .rounded_full()
                        .bg(rgba(0xcdc8b01a))
                        .border_1()
                        .border_color(rgba(0xcdc8b026))
                        .hover(|s| s.bg(rgba(0xcdc8b033)))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_xs()
                        .on_click(move |_, window, cx| {
                            cb_p.emit(
                                PvpAction::SelectPlayerSubTab {
                                    id: p_uid.clone(),
                                    name: p_name_sel.clone(),
                                    sub_tab: "stats".to_string(),
                                },
                                window,
                                cx,
                            );
                        })
                        .child(render_player_avatar(
                            &participant.initials,
                            &participant.avatar,
                            &PvpAvatarRoleBadge::None,
                            20.0,
                        ));

                    if let Some(pl) = participant.placement {
                        chip = chip.child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgba(0xcdc8b0bf))
                                .child(format!("#{pl}")),
                        );
                    }

                    chip = chip.child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::nier_light())
                            .child(participant.name.clone()),
                    );

                    players_wrap = players_wrap.child(chip);
                }

                body = body.child(
                    div()
                        .id(SharedString::from(format!("match-row-{}", item.match_id)))
                        .w_full()
                        .px_4()
                        .py_3()
                        .border_b_1()
                        .border_color(rgba(0xcdc8b01a))
                        .hover(|s| s.bg(rgba(0xcdc8b01a)))
                        .text_color(theme::nier_light())
                        .flex()
                        .items_center()
                        .gap_3()
                        // Mode
                        .child(
                            div().w(px(96.0)).flex().items_center().child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded_full()
                                    .bg(rgba(0xcdc8b026))
                                    .text_xs()
                                    .text_color(theme::nier_light())
                                    .whitespace_nowrap()
                                    .child(item.mode_label.clone()),
                            ),
                        )
                        // Season
                        .child(
                            div()
                                .w(px(90.0))
                                .text_xs()
                                .text_color(rgba(0xcdc8b0d9))
                                .whitespace_nowrap()
                                .truncate()
                                .child(item.season_name.clone()),
                        )
                        // Outcome
                        .child(
                            div()
                                .w(px(108.0))
                                .flex()
                                .items_center()
                                .child(render_outcome_chip(
                                    &item.outcome_kind,
                                    &item.outcome_label,
                                )),
                        )
                        // Rating
                        .child(
                            div()
                                .w(px(124.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .text_xs()
                                .whitespace_nowrap()
                                .child(
                                    div()
                                        .text_color(rgba(0xcdc8b0bf))
                                        .child(item.rating_before_text.clone()),
                                )
                                .child(
                                    div()
                                        .px(px(4.0))
                                        .text_color(rgba(0xcdc8b080))
                                        .child("→"),
                                )
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme::nier_light())
                                        .child(item.rating_after_text.clone()),
                                )
                                .child(
                                    div()
                                        .pl(px(5.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(delta_color)
                                        .child(item.delta_text.clone()),
                                ),
                        )
                        // Players
                        .child(div().flex_1().min_w(px(180.0)).child(players_wrap))
                        // Duration
                        .child(
                            div()
                                .w(px(72.0))
                                .flex()
                                .justify_end()
                                .text_xs()
                                .text_color(rgba(0xcdc8b0cc))
                                .whitespace_nowrap()
                                .child(item.duration.clone()),
                        )
                        // Date
                        .child(
                            div()
                                .w(px(148.0))
                                .flex()
                                .justify_end()
                                .text_xs()
                                .text_color(rgba(0xcdc8b0bf))
                                .whitespace_nowrap()
                                .child(item.date.clone()),
                        ),
                );
            }
        }

        panel = panel.child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(body)
                .child(ui::vertical_scrollbar(matches_scroll_id)),
        );

        // Fixed pagination footer
        if let Some(page) = &props.pagination {
            panel = panel.child(render_pvp_pagination(page, on_action.clone()));
        }
    }

    div()
        .size_full()
        .min_h_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap_4()
        .child(header)
        .child(panel)
        .into_any_element()
}

#[hot_ui::hot_ui]
pub fn render_pvp_stats_view(
    props: &PvpStatsProps,
    slots: &mut UiSlots,
    on_action: UiCallback<PvpAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let mut left_hdr = div()
        .h(px(40.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            svg()
                .path("icons/chart-bar.svg")
                .size(px(26.0))
                .flex_shrink_0()
                .text_color(theme::nier_light()),
        )
        .child(
            div()
                .font_family(theme::font_nier())
                .text_size(px(26.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_light())
                .mt(px(4.0))
                .child(props.title.clone()),
        );

    if props.is_viewing_selected_player {
        let cb_mine = on_action.clone();
        left_hdr = left_hdr.child(
            div()
                .id("pvp-my-stats")
                .ml_2()
                .h(px(32.0))
                .px_3()
                .rounded(px(12.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(rgba(0xcdc8b033))
                .hover(|s| s.bg(rgba(0xcdc8b026)))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::nier_light())
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(6.0))
                .on_click(move |_, window, cx| {
                    cb_mine.emit(PvpAction::ClearSelectedPlayer, window, cx);
                })
                .child(
                    svg()
                        .path("icons/arrow-left.svg")
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_light()),
                )
                .child(i18n::tr().pvp_my_stats),
        );
    }

    let header = div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(left_hdr)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(render_search_popover(
                    &props.search,
                    slots,
                    on_action.clone(),
                ))
                .child(render_pvp_filters(&props.filters, on_action.clone())),
        );

    let content = if props.requires_sign_in {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(rgba(0xcdc8b033))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_8()
            .child(
                div()
                    .text_base()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::nier_light())
                    .child(i18n::tr().pvp_sign_in_required),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgba(0xcdc8b0b3))
                    .child(i18n::tr().pvp_sign_in_stats_desc),
            )
            .into_any_element()
    } else if props.is_syncing_account {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(rgba(0xcdc8b033))
            .flex()
            .items_center()
            .justify_center()
            .p_8()
            .text_sm()
            .text_color(rgba(0xcdc8b0bf))
            .child(i18n::tr().pvp_syncing_account)
            .into_any_element()
    } else if let Some(err) = &props.error {
        let cb_retry = on_action.clone();
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(rgba(0xcdc8b033))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .p_8()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::rose_text())
                    .child(err.clone()),
            )
            .child(
                ui::nier_button("stats-retry", i18n::tr().mod_retry, ButtonVariant::Light, false)
                    .py(px(6.0))
                    .px_4()
                    .text_xs()
                    .on_click(move |_, window, cx| {
                        cb_retry.emit(PvpAction::Retry, window, cx);
                    }),
            )
            .into_any_element()
    } else if props.is_loading && props.stats.is_none() {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(rgba(0xcdc8b033))
            .flex()
            .items_center()
            .justify_center()
            .p_8()
            .text_sm()
            .text_color(rgba(0xcdc8b0bf))
            .child(i18n::tr().pvp_loading_stats)
            .into_any_element()
    } else if let Some(stats) = &props.stats {
        let kpi_row = div()
            .w_full()
            .flex()
            .gap_3()
            // 1. Global Rating
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .p_4()
                    .rounded(px(12.0))
                    .bg(theme::pvp_panel_bg())
                    .border_1()
                    .border_color(rgba(0xcdc8b033))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgba(0xcdc8b0a6))
                            .child(i18n::tr().pvp_global_rating)
                            .child(
                                svg()
                                    .path("icons/trophy.svg")
                                    .size(px(16.0))
                                    .text_color(theme::amber_text()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(30.0))
                            .line_height(px(34.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(stats.rating_text.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgba(0xcdc8b08c))
                            .child(i18n::tr().pvp_unified_elo),
                    ),
            )
            // 2. Matches
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .p_4()
                    .rounded(px(12.0))
                    .bg(theme::pvp_panel_bg())
                    .border_1()
                    .border_color(rgba(0xcdc8b033))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgba(0xcdc8b0a6))
                            .child(i18n::tr().pvp_matches)
                            .child(
                                svg()
                                    .path("icons/swords.svg")
                                    .size(px(16.0))
                                    .text_color(rgba(0xcdc8b0bf)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(30.0))
                            .line_height(px(34.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(format!("{}", stats.games)),
                    )
                    .child(render_record_inline(stats.wins, stats.losses, stats.draws)),
            )
            // 3. Win Rate
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .p_4()
                    .rounded(px(12.0))
                    .bg(theme::pvp_panel_bg())
                    .border_1()
                    .border_color(rgba(0xcdc8b033))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgba(0xcdc8b0a6))
                            .child(i18n::tr().pvp_col_win_rate)
                            .child(
                                svg()
                                    .path("icons/chart-bar.svg")
                                    .size(px(16.0))
                                    .text_color(theme::emerald_text()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(30.0))
                            .line_height(px(34.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(stats.win_rate_text.clone()),
                    )
                    .child(render_win_rate_bar(stats.win_rate, 6.0)),
            )
            // 4. Best Streak
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .p_4()
                    .rounded(px(12.0))
                    .bg(theme::pvp_panel_bg())
                    .border_1()
                    .border_color(rgba(0xcdc8b033))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgba(0xcdc8b0a6))
                            .child(i18n::tr().pvp_best_streak)
                            .child(
                                svg()
                                    .path("icons/flame.svg")
                                    .size(px(16.0))
                                    .text_color(rgba(0xfdba74ff)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(30.0))
                            .line_height(px(34.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(format!("{}", stats.best_streak)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgba(0xcdc8b08c))
                            .truncate()
                            .child(format!("{}: {}", i18n::tr().pvp_last_played_prefix, stats.last_played)),
                    ),
            );

        let modes_row = div()
            .w_full()
            .flex()
            .gap_4()
            .child(mode_stats_card(
                i18n::tr().pvp_duel,
                "icons/swords.svg",
                i18n::tr().pvp_no_duel_matches,
                &stats.duel,
            ))
            .child(mode_stats_card(
                i18n::tr().pvp_battle_royale,
                "icons/users.svg",
                i18n::tr().pvp_no_br_matches,
                &stats.battle_royale,
            ));

        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                div()
                    .id("pvp-stats-scroll-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll_id("pvp-stats-scroll-body")
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(kpi_row)
                    .child(modes_row),
            )
            .child(ui::vertical_scrollbar("pvp-stats-scroll-body"))
            .into_any_element()
    } else {
        div().flex_1().into_any_element()
    };

    div()
        .size_full()
        .min_h_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap_4()
        .child(header)
        .child(content)
        .into_any_element()
}

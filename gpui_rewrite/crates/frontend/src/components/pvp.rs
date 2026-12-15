use crate::components::ui::{nier_button, nier_chip, role_badges, ButtonVariant};
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, Entity, SharedString};
use yorha_shared::{ModeStats, RankedMode, SelectedPvpPlayer};

fn render_pvp_filters(
    state_entity: Entity<AppState>,
    state: &AppState,
    show_mode_filter: bool,
    on_reload: fn(&mut AppState, &mut gpui::Context<AppState>),
) -> gpui::Div {
    let mut bar = div().flex().items_center().gap_2();

    if show_mode_filter {
        let se_duel = state_entity.clone();
        let se_br = state_entity.clone();
        let is_duel = state.pvp.selected_mode == Some(RankedMode::Duel);
        let is_br = state.pvp.selected_mode == Some(RankedMode::BattleRoyale);

        bar = bar.child(
            div()
                .p_1()
                .rounded(px(10.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(gpui::rgba(0xcdc8b033))
                .flex()
                .gap_1()
                .child(
                    nier_button("pvp-mode-duel", "Duel", ButtonVariant::Subtle, is_duel)
                        .py(px(4.0))
                        .px_3()
                        .text_xs()
                        .on_click(move |_, _, cx| {
                            se_duel.update(cx, |s, cx| {
                                s.pvp.selected_mode = if s.pvp.selected_mode == Some(RankedMode::Duel) {
                                    None
                                } else {
                                    Some(RankedMode::Duel)
                                };
                                s.pvp.leaderboard_page = 1;
                                s.pvp.matches_page = 1;
                                on_reload(s, cx);
                            });
                        }),
                )
                .child(
                    nier_button("pvp-mode-br", "Battle Royale", ButtonVariant::Subtle, is_br)
                        .py(px(4.0))
                        .px_3()
                        .text_xs()
                        .on_click(move |_, _, cx| {
                            se_br.update(cx, |s, cx| {
                                s.pvp.selected_mode =
                                    if s.pvp.selected_mode == Some(RankedMode::BattleRoyale) {
                                        None
                                    } else {
                                        Some(RankedMode::BattleRoyale)
                                    };
                                s.pvp.leaderboard_page = 1;
                                s.pvp.matches_page = 1;
                                on_reload(s, cx);
                            });
                        }),
                ),
        );
    }

    // Season selector dropdown
    let current_season_label = state
        .pvp
        .selected_season_id
        .and_then(|id| state.pvp.seasons.iter().find(|s| s.id == id))
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "All Seasons".to_string());

    let se_toggle = state_entity.clone();
    let mut season_wrap = div().relative().child(
        nier_button(
            "pvp-season-toggle",
            format!("{current_season_label} ▾"),
            ButtonVariant::Subtle,
            false,
        )
        .py(px(6.0))
        .px_3()
        .text_xs()
        .on_click(move |_, _, cx| {
            se_toggle.update(cx, |s, cx| {
                s.pvp.show_season_dropdown = !s.pvp.show_season_dropdown;
                cx.notify();
            });
        }),
    );

    if state.pvp.show_season_dropdown {
        let mut menu = div()
            .absolute()
            .top(px(38.0))
            .right_0()
            .w(px(190.0))
            .rounded(px(10.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .shadow_lg();

        let se_all = state_entity.clone();
        menu = menu.child(
            div()
                .id("pvp-season-all")
                .px_2()
                .py_1()
                .rounded(px(6.0))
                .text_xs()
                .cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark()).text_color(theme::nier_light()))
                .on_click(move |_, _, cx| {
                    se_all.update(cx, |s, cx| {
                        s.pvp.selected_season_id = None;
                        s.pvp.show_season_dropdown = false;
                        s.pvp.leaderboard_page = 1;
                        s.pvp.matches_page = 1;
                        on_reload(s, cx);
                    });
                })
                .child("All Seasons"),
        );

        for season in &state.pvp.seasons {
            let sid = season.id;
            let se_s = state_entity.clone();
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("pvp-season-{sid}")))
                    .px_2()
                    .py_1()
                    .rounded(px(6.0))
                    .text_xs()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::nier_dark()).text_color(theme::nier_light()))
                    .flex()
                    .items_center()
                    .justify_between()
                    .on_click(move |_, _, cx| {
                        se_s.update(cx, |s, cx| {
                            s.pvp.selected_season_id = Some(sid);
                            s.pvp.show_season_dropdown = false;
                            s.pvp.leaderboard_page = 1;
                            s.pvp.matches_page = 1;
                            on_reload(s, cx);
                        });
                    })
                    .child(season.name.clone())
                    .when(season.is_active, |el| {
                        el.child(nier_chip("Active", theme::success_bg(), theme::white()))
                    }),
            );
        }

        season_wrap = season_wrap.child(menu);
    }

    let se_refresh = state_entity.clone();
    bar.child(season_wrap).child(
        nier_button("pvp-refresh", "↻", ButtonVariant::Subtle, false)
            .py(px(6.0))
            .px_3()
            .text_xs()
            .on_click(move |_, _, cx| {
                se_refresh.update(cx, |s, cx| on_reload(s, cx));
            }),
    )
}

pub fn render_pvp_leaderboard(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .font_family(theme::FONT_NIER)
                .text_size(px(30.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child("Leaderboard"),
        )
        .child(render_pvp_filters(
            state_entity.clone(),
            state,
            true,
            AppState::load_leaderboard,
        ));

    let mut panel = div()
        .w_full()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b033))
        .overflow_hidden()
        .flex()
        .flex_col();

    // Table header
    panel = panel.child(
        div()
            .w_full()
            .bg(theme::pvp_header_bg())
            .px_4()
            .py_2()
            .text_xs()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::nier_light_muted())
            .flex()
            .items_center()
            .gap_3()
            .child(div().w(px(40.0)).child("#"))
            .child(div().flex_1().child("Player"))
            .child(div().w(px(75.0)).child("Rating"))
            .child(div().w(px(105.0)).child("W / L / D"))
            .child(div().w(px(75.0)).child("Win Rate"))
            .child(div().w(px(80.0)).child("Streak"))
            .child(div().w(px(125.0)).child("Actions")),
    );

    if state.pvp.leaderboard_loading {
        panel = panel.child(
            div()
                .p_6()
                .text_sm()
                .text_color(theme::nier_light_muted())
                .child("Loading leaderboard..."),
        );
    } else if let Some(err) = &state.pvp.error {
        panel = panel.child(div().p_6().text_sm().text_color(theme::rose_text()).child(err.clone()));
    } else if let Some(page) = &state.pvp.leaderboard {
        if page.items.is_empty() {
            panel = panel.child(
                div()
                    .p_6()
                    .text_sm()
                    .text_color(theme::nier_light_muted())
                    .child("No leaderboard entries found."),
            );
        } else {
            for entry in &page.items {
                let is_self = state.synced_user_id.as_deref() == Some(entry.user.id.as_str());
                let player_name = entry
                    .user
                    .name
                    .clone()
                    .or_else(|| entry.user.username.clone())
                    .unwrap_or_else(|| "Unknown".to_string());

                let has_supporter = entry.user.roles.iter().any(|r| r.eq_ignore_ascii_case("patreon") || r.eq_ignore_ascii_case("supporter"));
                let has_dev = entry.user.roles.iter().any(|r| r.eq_ignore_ascii_case("developer"));
                let has_mod = entry.user.roles.iter().any(|r| r.eq_ignore_ascii_case("moderator"));

                let pid = entry.user.id.clone();
                let pname = player_name.clone();
                let se_m = state_entity.clone();
                let se_s = state_entity.clone();
                let pid2 = pid.clone();
                let pname2 = pname.clone();

                let rank_color = match entry.rank {
                    1 => theme::amber_text(),
                    2 => theme::white(),
                    3 => gpui::rgba(0xfdba74ff).into(),
                    _ => theme::nier_light(),
                };

                panel = panel.child(
                    div()
                        .w_full()
                        .px_4()
                        .py_2()
                        .border_t_1()
                        .border_color(gpui::rgba(0xcdc8b01a))
                        .bg(if is_self {
                            gpui::rgba(0xcdc8b026)
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .text_xs()
                        .text_color(theme::nier_light())
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .w(px(40.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rank_color)
                                .child(format!("#{}", entry.rank)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .child(player_name),
                                )
                                .when(is_self, |el| {
                                    el.child(nier_chip("You", theme::nier_light(), theme::nier_dark()))
                                })
                                .child(role_badges(has_supporter, has_dev, has_mod, false)),
                        )
                        .child(
                            div()
                                .w(px(75.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme::amber_text())
                                .child(format!("{:.0}", entry.rating)),
                        )
                        .child(
                            div()
                                .w(px(105.0))
                                .child(format!("{}/{}/{} ({})", entry.wins, entry.losses, entry.draws, entry.games)),
                        )
                        .child(div().w(px(75.0)).child(format!("{:.1}%", entry.win_rate * 100.0)))
                        .child(
                            div()
                                .w(px(80.0))
                                .child(format!("{} (best {})", entry.streak, entry.best_streak)),
                        )
                        .child(
                            div()
                                .w(px(125.0))
                                .flex()
                                .gap_1()
                                .child(
                                    nier_button(
                                        SharedString::from(format!("lb-matches-{}", entry.user.id)),
                                        "Matches",
                                        ButtonVariant::Subtle,
                                        false,
                                    )
                                    .py(px(3.0))
                                    .px_2()
                                    .text_xs()
                                    .on_click(move |_, _, cx| {
                                        se_m.update(cx, |s, cx| {
                                            s.pvp.selected_player = Some(SelectedPvpPlayer {
                                                id: pid.clone(),
                                                name: pname.clone(),
                                            });
                                            s.pvp.matches_page = 1;
                                            s.set_current_sub_tab("matches", cx);
                                        });
                                    }),
                                )
                                .child(
                                    nier_button(
                                        SharedString::from(format!("lb-stats-{}", entry.user.id)),
                                        "Stats",
                                        ButtonVariant::Subtle,
                                        false,
                                    )
                                    .py(px(3.0))
                                    .px_2()
                                    .text_xs()
                                    .on_click(move |_, _, cx| {
                                        se_s.update(cx, |s, cx| {
                                            s.pvp.selected_player = Some(SelectedPvpPlayer {
                                                id: pid2.clone(),
                                                name: pname2.clone(),
                                            });
                                            s.set_current_sub_tab("stats", cx);
                                        });
                                    }),
                                ),
                        ),
                );
            }

            // Pagination footer
            let se_prev = state_entity.clone();
            let se_next = state_entity.clone();
            let has_prev = page.has_previous_page;
            let has_next = page.has_next_page;
            panel = panel.child(
                div()
                    .w_full()
                    .px_4()
                    .py_3()
                    .border_t_1()
                    .border_color(gpui::rgba(0xcdc8b026))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(theme::nier_light_muted())
                    .child(format!(
                        "Page {} of {} ({} players)",
                        page.page,
                        page.total_pages.max(1),
                        page.total_count
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                nier_button("lb-prev", "← Prev", ButtonVariant::Subtle, false)
                                    .py(px(4.0))
                                    .px_3()
                                    .text_xs()
                                    .on_click(move |_, _, cx| {
                                        if has_prev {
                                            se_prev.update(cx, |s, cx| {
                                                s.pvp.leaderboard_page =
                                                    (s.pvp.leaderboard_page - 1).max(1);
                                                s.load_leaderboard(cx);
                                            });
                                        }
                                    }),
                            )
                            .child(
                                nier_button("lb-next", "Next →", ButtonVariant::Subtle, false)
                                    .py(px(4.0))
                                    .px_3()
                                    .text_xs()
                                    .on_click(move |_, _, cx| {
                                        if has_next {
                                            se_next.update(cx, |s, cx| {
                                                s.pvp.leaderboard_page += 1;
                                                s.load_leaderboard(cx);
                                            });
                                        }
                                    }),
                            ),
                    ),
            );
        }
    }

    div().w_full().flex().flex_col().gap_4().child(header).child(panel)
}

pub fn render_pvp_matches(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let title = match &state.pvp.selected_player {
        Some(p) => format!("{}'s Matches", p.name),
        None => "Matches".to_string(),
    };

    let mut left_hdr = div().flex().items_center().gap_3().child(
        div()
            .font_family(theme::FONT_NIER)
            .text_size(px(30.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::nier_light())
            .child(title),
    );

    if state.pvp.selected_player.is_some() {
        let se_mine = state_entity.clone();
        left_hdr = left_hdr.child(
            nier_button("pvp-my-matches", "My Matches", ButtonVariant::Light, false)
                .py(px(4.0))
                .px_3()
                .text_xs()
                .on_click(move |_, _, cx| {
                    se_mine.update(cx, |s, cx| {
                        s.pvp.selected_player = None;
                        s.pvp.matches_page = 1;
                        s.load_matches(cx);
                    });
                }),
        );
    }

    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .child(left_hdr)
        .child(render_pvp_filters(
            state_entity.clone(),
            state,
            true,
            AppState::load_matches,
        ));

    if state.pvp.selected_player.is_none() && state.synced_user_id.is_none() {
        return div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(
                div()
                    .p_6()
                    .rounded(px(12.0))
                    .bg(theme::pvp_panel_bg())
                    .text_sm()
                    .text_color(theme::nier_light())
                    .child(if state.auth_user.is_some() {
                        "Syncing account data..."
                    } else {
                        "Sign in required to view your match history."
                    }),
            );
    }

    let mut panel = div()
        .w_full()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b033))
        .overflow_hidden()
        .flex()
        .flex_col();

    panel = panel.child(
        div()
            .w_full()
            .bg(theme::pvp_header_bg())
            .px_4()
            .py_2()
            .text_xs()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::nier_light_muted())
            .flex()
            .gap_3()
            .child(div().w(px(100.0)).child("Mode"))
            .child(div().w(px(100.0)).child("Outcome"))
            .child(div().w(px(160.0)).child("Rating"))
            .child(div().flex_1().child("Players"))
            .child(div().w(px(80.0)).child("Duration")),
    );

    if state.pvp.matches_loading {
        panel = panel.child(div().p_6().text_sm().text_color(theme::nier_light_muted()).child("Loading matches..."));
    } else if let Some(page) = &state.pvp.matches {
        for item in &page.items {
            let delta = item.rating_delta.unwrap_or(0.0);
            let delta_str = if delta >= 0.0 {
                format!("+{delta:.0}")
            } else {
                format!("{delta:.0}")
            };
            let rating_str = format!(
                "{:.0} → {:.0} ({delta_str})",
                item.rating_before.unwrap_or(0.0),
                item.rating_after.unwrap_or(0.0)
            );
            let dur = item
                .duration_secs
                .map(|s| format!("{}m {}s", s / 60, s % 60))
                .unwrap_or_else(|| "—".to_string());

            let outcome = item
                .participants
                .first()
                .map(|p| p.outcome.as_str())
                .unwrap_or("—");
            let outcome_bg = match outcome.to_lowercase().as_str() {
                "win" => theme::success_bg(),
                "loss" | "forfeit" => theme::danger_bg(),
                _ => theme::warning_bg(),
            };

            let players_str = item
                .participants
                .iter()
                .filter_map(|p| {
                    p.user
                        .as_ref()
                        .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
                })
                .collect::<Vec<_>>()
                .join(", ");

            panel = panel.child(
                div()
                    .w_full()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(gpui::rgba(0xcdc8b01a))
                    .text_xs()
                    .text_color(theme::nier_light())
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().w(px(100.0)).child(item.mode.clone()))
                    .child(div().w(px(100.0)).child(nier_chip(outcome.to_string(), outcome_bg, theme::white())))
                    .child(
                        div()
                            .w(px(160.0))
                            .text_color(if delta >= 0.0 {
                                theme::emerald_text()
                            } else {
                                theme::rose_text()
                            })
                            .child(rating_str),
                    )
                    .child(div().flex_1().child(players_str))
                    .child(div().w(px(80.0)).child(dur)),
            );
        }
    }

    div().w_full().flex().flex_col().gap_4().child(header).child(panel)
}

pub fn render_pvp_stats(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let title = match &state.pvp.selected_player {
        Some(p) => format!("{}'s Stats", p.name),
        None => "Stats".to_string(),
    };

    let mut left_hdr = div().flex().items_center().gap_3().child(
        div()
            .font_family(theme::FONT_NIER)
            .text_size(px(30.0))
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::nier_light())
            .child(title),
    );

    if state.pvp.selected_player.is_some() {
        let se_mine = state_entity.clone();
        left_hdr = left_hdr.child(
            nier_button("pvp-my-stats", "My Stats", ButtonVariant::Light, false)
                .py(px(4.0))
                .px_3()
                .text_xs()
                .on_click(move |_, _, cx| {
                    se_mine.update(cx, |s, cx| {
                        s.pvp.selected_player = None;
                        s.load_stats(cx);
                    });
                }),
        );
    }

    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .child(left_hdr)
        .child(render_pvp_filters(
            state_entity,
            state,
            false,
            AppState::load_stats,
        ));

    if state.pvp.stats_loading {
        return div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(div().p_6().text_sm().text_color(theme::nier_light_muted()).child("Loading stats..."));
    }

    let Some(stats) = &state.pvp.stats else {
        return div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(
                div()
                    .p_6()
                    .rounded(px(12.0))
                    .bg(theme::pvp_panel_bg())
                    .text_sm()
                    .text_color(theme::nier_light())
                    .child("Sign in or select a player from the Leaderboard to view stats."),
            );
    };

    let kpi_row = div()
        .w_full()
        .flex()
        .gap_3()
        .child(kpi_card("Global Rating", format!("{:.0}", stats.rating), theme::amber_text()))
        .child(kpi_card(
            "Matches",
            format!("{} ({}W/{}L/{}D)", stats.games, stats.wins, stats.losses, stats.draws),
            theme::nier_light(),
        ))
        .child(kpi_card(
            "Win Rate",
            format!("{:.1}%", stats.win_rate * 100.0),
            theme::emerald_text(),
        ))
        .child(kpi_card(
            "Best Streak",
            format!("{}", stats.best_streak),
            gpui::rgba(0xfdba74ff).into(),
        ));

    let modes_row = div()
        .w_full()
        .flex()
        .gap_4()
        .child(mode_stats_card("Duel", stats.duel.as_ref()))
        .child(mode_stats_card("Battle Royale", stats.battle_royale.as_ref()));

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_4()
        .child(header)
        .child(kpi_row)
        .child(modes_row)
}

fn kpi_card(label: &str, value: String, accent: gpui::Hsla) -> gpui::Div {
    div()
        .flex_1()
        .p_4()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b033))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(theme::nier_light_muted())
                .child(label.to_string()),
        )
        .child(
            div()
                .text_xl()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(accent)
                .child(value),
        )
}

fn mode_stats_card(title: &str, mode: Option<&ModeStats>) -> gpui::Div {
    let mut card = div()
        .flex_1()
        .p_4()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b033))
        .flex()
        .flex_col()
        .gap_3();

    let rank_badge = match mode.and_then(|m| m.rank) {
        Some(r) => nier_chip(format!("Rank #{r}"), theme::nier_light(), theme::nier_dark()),
        None => nier_chip("Unranked", theme::pvp_subcard_bg(), theme::nier_light_muted()),
    };

    card = card.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .font_family(theme::FONT_NIER)
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme::nier_light())
                    .child(title.to_string()),
            )
            .child(rank_badge),
    );

    if let Some(m) = mode {
        card = card.child(
            div()
                .flex()
                .gap_2()
                .child(mini_stat("Rating", format!("{:.0}", m.rating)))
                .child(mini_stat("Win Rate", format!("{:.1}%", m.win_rate * 100.0)))
                .child(mini_stat("Games", format!("{}", m.games))),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme::nier_light_muted())
                .child(format!(
                    "Record: {}W / {}L / {}D • Streak: {} (Best {})",
                    m.wins, m.losses, m.draws, m.streak, m.best_streak
                )),
        );
    } else {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme::nier_light_muted())
                .child("No matches played in this mode yet."),
        );
    }

    card
}

fn mini_stat(label: &str, val: String) -> gpui::Div {
    div()
        .flex_1()
        .p_2()
        .rounded(px(8.0))
        .bg(theme::pvp_subcard_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b01a))
        .flex()
        .flex_col()
        .child(div().text_xs().text_color(theme::nier_light_muted()).child(label.to_string()))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(val),
        )
}

use crate::components::ui::{nier_button, nier_chip, ButtonVariant};
use crate::state::AppState;
use crate::theme;
use gpui::{
    deferred, div, img, prelude::*, px, svg, Entity, Hsla, KeyDownEvent, MouseButton, ObjectFit,
    SharedString, SharedUri, Window,
};
use yorha_shared::{ModeStats, RankedMode, SelectedPvpPlayer};

fn format_unix_timestamp(ts: Option<i64>) -> String {
    let Some(secs) = ts.filter(|&v| v > 0) else {
        return "—".to_string();
    };
    let Some(utc) = chrono::DateTime::from_timestamp(secs, 0) else {
        return "—".to_string();
    };
    utc.with_timezone(&chrono::Local)
        .format("%b %d, %Y, %I:%M %p")
        .to_string()
}

fn format_mode_label(mode: &str) -> String {
    match mode.to_ascii_lowercase().as_str() {
        "duel" => "Duel".to_string(),
        "battle_royale" | "battleroyale" => "Battle Royale".to_string(),
        _ => mode.to_string(),
    }
}

fn format_duration(duration_secs: Option<i64>) -> String {
    let Some(total) = duration_secs.filter(|&v| v >= 0) else {
        return "—".to_string();
    };
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}h {minutes}m {seconds}s")
    } else if minutes > 0 {
        format!("{minutes}m {seconds}s")
    } else {
        format!("{seconds}s")
    }
}

fn format_outcome_label(outcome: &str, placement: Option<i32>) -> String {
    let mut chars = outcome.chars();
    let normalized = match chars.next() {
        Some(first) => format!(
            "{}{}",
            first.to_uppercase(),
            chars.as_str().to_lowercase()
        ),
        None => "—".to_string(),
    };
    match placement {
        Some(p) => format!("{normalized} (#{p})"),
        None => normalized,
    }
}

fn render_outcome_chip(outcome: &str, placement: Option<i32>) -> gpui::Div {
    let (bg, fg): (Hsla, Hsla) = match outcome.to_ascii_lowercase().as_str() {
        "win" => (gpui::rgba(0x10b98133).into(), theme::emerald_text()),
        "loss" | "forfeit" => (gpui::rgba(0xf43f5e33).into(), theme::rose_text()),
        "draw" => (gpui::rgba(0xf59e0b33).into(), theme::amber_text()),
        _ => (gpui::rgba(0xcdc8b01f).into(), theme::nier_light()),
    };

    div()
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .child(format_outcome_label(outcome, placement))
}

fn detect_roles(roles: &[String]) -> (bool, bool, bool) {
    let has_supporter = roles
        .iter()
        .any(|r| r.eq_ignore_ascii_case("patreon") || r.eq_ignore_ascii_case("supporter"));
    let has_dev = roles
        .iter()
        .any(|r| r.eq_ignore_ascii_case("dev") || r.eq_ignore_ascii_case("developer"));
    let has_mod = roles
        .iter()
        .any(|r| r.eq_ignore_ascii_case("moderator") || r.eq_ignore_ascii_case("mod"));
    (has_supporter, has_dev, has_mod)
}

fn render_player_avatar(
    display_name: &str,
    avatar: Option<&str>,
    roles: &[String],
    size_px: f32,
    show_role_badge: bool,
) -> gpui::Div {
    let initials: String = display_name
        .chars()
        .take(2)
        .collect::<String>()
        .to_uppercase();

    let avatar_src = avatar.filter(|s| !s.trim().is_empty());

    let inner = div()
        .size(px(size_px))
        .rounded_full()
        .overflow_hidden()
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .child(if let Some(url) = avatar_src {
            img(SharedUri::from(url.to_string()))
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .text_size(px(if size_px >= 32.0 { 11.0 } else { 10.0 }))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(initials)
                .into_any_element()
        });

    let mut wrapper = div()
        .relative()
        .size(px(size_px))
        .flex_shrink_0()
        .child(inner);

    if show_role_badge {
        let (has_p, has_d, has_m) = detect_roles(roles);
        let badge: Option<(&'static str, Hsla, Hsla)> = if has_p {
            Some((
                "icons/crown.svg",
                theme::supporter_badge_bg(),
                gpui::rgba(0xfefce8ff).into(),
            ))
        } else if has_d {
            Some(("icons/code.svg", theme::nier_dark(), theme::nier_light()))
        } else if has_m {
            Some((
                "icons/shield.svg",
                theme::moderator_badge_bg(),
                gpui::rgba(0xecfdf5ff).into(),
            ))
        } else {
            None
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
    }

    wrapper
}

fn render_search_player(
    state_entity: Entity<AppState>,
    state: &AppState,
    window: &Window,
    target_sub_tab: &'static str,
) -> gpui::Div {
    let is_focused = state.pvp_search_focus.is_focused(window);
    let focus_handle = state.pvp_search_focus.clone();
    let has_query = !state.pvp.search_query.trim().is_empty();
    let se_key = state_entity.clone();
    let se_click = state_entity.clone();

    let input_box = div()
        .id("pvp-search-player-input")
        .track_focus(&state.pvp_search_focus)
        .w(px(192.0))
        .h(px(40.0))
        .px(px(10.0))
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(if is_focused {
            gpui::rgba(0xcdc8b073)
        } else {
            gpui::rgba(0xcdc8b033)
        })
        .flex()
        .items_center()
        .gap_2()
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, win, cx| {
            win.focus(&focus_handle);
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
                    win.blur();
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
                                .text_color(gpui::rgba(0xcdc8b080))
                                .child("Search player..."),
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
                .text_color(gpui::rgba(0xcdc8b0a6)),
        );

    let mut wrapper = div().relative().child(input_box);

    if state.pvp.search_open && has_query {
        let mut popover = div()
            .id("pvp-search-popover")
            .absolute()
            .top(px(44.0))
            .right_0()
            .w(px(288.0))
            .rounded(px(12.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .border_1()
            .border_color(gpui::rgba(0x4e4b4233))
            .shadow_lg()
            .overflow_hidden()
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        if let Some(err) = &state.pvp.search_error {
            popover = popover.child(
                div()
                    .p_3()
                    .text_xs()
                    .text_color(theme::danger_bg())
                    .child(err.clone()),
            );
        } else if state.pvp.search_loading
            && state
                .pvp
                .search_results
                .as_ref()
                .map(|r| r.items.is_empty())
                .unwrap_or(true)
        {
            popover = popover.child(
                div()
                    .py_5()
                    .flex()
                    .justify_center()
                    .text_xs()
                    .text_color(gpui::rgba(0x4e4b42b3))
                    .child("Searching..."),
            );
        } else if let Some(results) = &state.pvp.search_results {
            if results.items.is_empty() {
                popover = popover.child(
                    div()
                        .py_5()
                        .flex()
                        .justify_center()
                        .text_xs()
                        .text_color(gpui::rgba(0x4e4b42b3))
                        .child("No players found"),
                );
            } else {
                let mut list = div()
                    .id("pvp-search-results-list")
                    .p_1()
                    .max_h(px(240.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(2.0));

                for user in &results.items {
                    let display_name = user
                        .name
                        .clone()
                        .or_else(|| user.username.clone())
                        .unwrap_or_else(|| user.id.chars().take(8).collect());
                    let show_username = user
                        .username
                        .as_deref()
                        .filter(|u| !u.is_empty() && *u != display_name.as_str())
                        .map(|u| format!("@{u}"));
                    let uid = user.id.clone();
                    let uname_sel = display_name.clone();
                    let se_sel = state_entity.clone();

                    let item_id = format!("pvp-search-user-{}", user.id);
                    let is_hovered = state.hovered_mod_btn_id.as_deref() == Some(item_id.as_str());
                    let se_hover = state_entity.clone();
                    let hover_id = item_id.clone();

                    list = list.child(
                        div()
                            .id(SharedString::from(item_id))
                            .px_2()
                            .py(px(6.0))
                            .rounded(px(8.0))
                            .bg(if is_hovered {
                                theme::nier_dark()
                            } else {
                                gpui::rgba(0x00000000).into()
                            })
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .on_hover(move |hovered, _, cx| {
                                se_hover.update(cx, |s, cx| {
                                    if *hovered {
                                        if s.hovered_mod_btn_id.as_deref()
                                            != Some(hover_id.as_str())
                                        {
                                            s.hovered_mod_btn_id = Some(hover_id.clone());
                                            cx.notify();
                                        }
                                    } else if s.hovered_mod_btn_id.as_deref()
                                        == Some(hover_id.as_str())
                                    {
                                        s.hovered_mod_btn_id = None;
                                        cx.notify();
                                    }
                                });
                            })
                            .on_click(move |_, win, cx| {
                                win.blur();
                                se_sel.update(cx, |s, cx| {
                                    s.hovered_mod_btn_id = None;
                                    s.pvp.selected_player = Some(SelectedPvpPlayer {
                                        id: uid.clone(),
                                        name: uname_sel.clone(),
                                    });
                                    s.pvp.matches_page = 1;
                                    s.clear_player_search(cx);
                                    s.set_current_sub_tab(target_sub_tab, cx);
                                });
                            })
                            .child(render_player_avatar(
                                &display_name,
                                user.avatar.as_deref(),
                                &user.roles,
                                28.0,
                                false,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(if is_hovered {
                                                theme::nier_light()
                                            } else {
                                                theme::nier_dark()
                                            })
                                            .truncate()
                                            .child(display_name),
                                    )
                                    .when_some(show_username, |el, handle| {
                                        el.child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(if is_hovered {
                                                    gpui::rgba(0xcdc8b0cc)
                                                } else {
                                                    gpui::rgba(0x4e4b42b3)
                                                })
                                                .truncate()
                                                .child(handle),
                                        )
                                    }),
                            ),
                    );
                }

                popover = popover.child(list);

                if results.total_count > 0 {
                    let has_prev = results.has_previous_page && !state.pvp.search_loading;
                    let has_next = results.has_next_page && !state.pvp.search_loading;
                    let se_prev = state_entity.clone();
                    let se_next = state_entity.clone();
                    let total_pages = results.total_pages.max(1);

                    popover = popover.child(
                        div()
                            .px(px(10.0))
                            .py(px(6.0))
                            .bg(gpui::rgba(0x4e4b421a))
                            .border_t_1()
                            .border_color(gpui::rgba(0x4e4b4226))
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(gpui::rgba(0x4e4b42bf))
                            .child(format!(
                                "Page {} / {} ({})",
                                results.page, total_pages, results.total_count
                            ))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .id("pvp-search-prev")
                                            .size(px(24.0))
                                            .rounded(px(6.0))
                                            .bg(gpui::rgba(0x4e4b421a))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .when(!has_prev, |el| el.opacity(0.4))
                                            .when(has_prev, |el| {
                                                el.cursor_pointer()
                                                    .hover(|s| s.bg(theme::nier_dark()))
                                                    .on_click(move |_, _, cx| {
                                                        se_prev.update(cx, |s, cx| {
                                                            s.pvp.search_page =
                                                                (s.pvp.search_page - 1).max(1);
                                                            s.trigger_player_search(false, cx);
                                                        });
                                                    })
                                            })
                                            .child(
                                                svg()
                                                    .path("icons/chevron-left.svg")
                                                    .size(px(14.0))
                                                    .text_color(theme::nier_dark()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("pvp-search-next")
                                            .size(px(24.0))
                                            .rounded(px(6.0))
                                            .bg(gpui::rgba(0x4e4b421a))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .when(!has_next, |el| el.opacity(0.4))
                                            .when(has_next, |el| {
                                                el.cursor_pointer()
                                                    .hover(|s| s.bg(theme::nier_dark()))
                                                    .on_click(move |_, _, cx| {
                                                        se_next.update(cx, |s, cx| {
                                                            s.pvp.search_page = (s.pvp.search_page
                                                                + 1)
                                                            .min(total_pages);
                                                            s.trigger_player_search(false, cx);
                                                        });
                                                    })
                                            })
                                            .child(
                                                svg()
                                                    .path("icons/chevron-right.svg")
                                                    .size(px(14.0))
                                                    .text_color(theme::nier_dark()),
                                            ),
                                    ),
                            ),
                    );
                }
            }
        }

        wrapper = wrapper.child(deferred(popover).with_priority(15));
    }

    wrapper
}

fn render_pvp_filters(
    state_entity: Entity<AppState>,
    state: &AppState,
    show_mode_filter: bool,
    on_reload: fn(&mut AppState, &mut gpui::Context<AppState>),
) -> gpui::Div {
    let mut bar = div().flex().items_center().gap(px(12.0));

    if show_mode_filter {
        let se_duel = state_entity.clone();
        let se_br = state_entity.clone();
        let is_duel = state.pvp.selected_mode == Some(RankedMode::Duel);
        let is_br = state.pvp.selected_mode == Some(RankedMode::BattleRoyale);

        let duel_fg = if is_duel {
            theme::nier_dark()
        } else {
            gpui::rgba(0xcdc8b0d9).into()
        };
        let br_fg = if is_br {
            theme::nier_dark()
        } else {
            gpui::rgba(0xcdc8b0d9).into()
        };

        bar = bar.child(
            div()
                .h(px(40.0))
                .p_1()
                .rounded(px(12.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(gpui::rgba(0xcdc8b033))
                .flex()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .id("pvp-mode-duel")
                        .h(px(32.0))
                        .px_3()
                        .rounded(px(8.0))
                        .bg(if is_duel {
                            theme::nier_light()
                        } else {
                            gpui::rgba(0x00000000).into()
                        })
                        .text_color(duel_fg)
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .when(!is_duel, |el| el.hover(|s| s.bg(gpui::rgba(0xcdc8b026))))
                        .on_click(move |_, _, cx| {
                            se_duel.update(cx, |s, cx| {
                                s.pvp.selected_mode =
                                    if s.pvp.selected_mode == Some(RankedMode::Duel) {
                                        None
                                    } else {
                                        Some(RankedMode::Duel)
                                    };
                                s.pvp.leaderboard_page = 1;
                                s.pvp.matches_page = 1;
                                on_reload(s, cx);
                            });
                        })
                        .child(
                            svg()
                                .path("icons/swords.svg")
                                .size(px(15.0))
                                .flex_shrink_0()
                                .text_color(duel_fg),
                        )
                        .child("Duel"),
                )
                .child(
                    div()
                        .id("pvp-mode-br")
                        .h(px(32.0))
                        .px_3()
                        .rounded(px(8.0))
                        .bg(if is_br {
                            theme::nier_light()
                        } else {
                            gpui::rgba(0x00000000).into()
                        })
                        .text_color(br_fg)
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .when(!is_br, |el| el.hover(|s| s.bg(gpui::rgba(0xcdc8b026))))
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
                        })
                        .child(
                            svg()
                                .path("icons/users.svg")
                                .size(px(15.0))
                                .flex_shrink_0()
                                .text_color(br_fg),
                        )
                        .child("Battle Royale"),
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
        div()
            .id("pvp-season-toggle")
            .h(px(40.0))
            .px_3()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(gpui::rgba(0xcdc8b033))
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme::nier_light())
            .cursor_pointer()
            .hover(|s| s.bg(gpui::rgba(0xcdc8b026)))
            .flex()
            .items_center()
            .gap_2()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, win, cx| {
                win.blur();
                se_toggle.update(cx, |s, cx| {
                    s.pvp.search_open = false;
                    s.pvp.show_season_dropdown = !s.pvp.show_season_dropdown;
                    cx.notify();
                });
            })
            .child(
                svg()
                    .path("icons/calendar-event.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .child(current_season_label)
            .child(
                svg()
                    .path("icons/chevron-down.svg")
                    .size(px(15.0))
                    .flex_shrink_0()
                    .text_color(gpui::rgba(0xcdc8b0bf)),
            ),
    );

    if state.pvp.show_season_dropdown {
        let mut menu = div()
            .id("pvp-season-dropdown-menu")
            .absolute()
            .top(px(44.0))
            .right_0()
            .w(px(208.0))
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

        let is_all = state.pvp.selected_season_id.is_none();
        let all_hovered = state.hovered_mod_btn_id.as_deref() == Some("pvp-season-all");
        let all_active = is_all || all_hovered;
        let se_all = state_entity.clone();
        let se_all_hover = state_entity.clone();
        menu = menu.child(
            div()
                .id("pvp-season-all")
                .px_2()
                .py(px(6.0))
                .rounded(px(6.0))
                .bg(if all_active {
                    theme::nier_dark()
                } else {
                    gpui::rgba(0x00000000).into()
                })
                .text_color(if all_active {
                    theme::nier_light()
                } else {
                    theme::nier_dark()
                })
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .on_hover(move |hovered, _, cx| {
                    se_all_hover.update(cx, |s, cx| {
                        if *hovered {
                            if s.hovered_mod_btn_id.as_deref() != Some("pvp-season-all") {
                                s.hovered_mod_btn_id = Some("pvp-season-all".to_string());
                                cx.notify();
                            }
                        } else if s.hovered_mod_btn_id.as_deref() == Some("pvp-season-all") {
                            s.hovered_mod_btn_id = None;
                            cx.notify();
                        }
                    });
                })
                .on_click(move |_, _, cx| {
                    se_all.update(cx, |s, cx| {
                        s.hovered_mod_btn_id = None;
                        s.pvp.selected_season_id = None;
                        s.pvp.show_season_dropdown = false;
                        s.pvp.leaderboard_page = 1;
                        s.pvp.matches_page = 1;
                        on_reload(s, cx);
                    });
                })
                .child("All Seasons")
                .when(is_all, |el| {
                    el.child(
                        svg()
                            .path("icons/check.svg")
                            .size(px(14.0))
                            .text_color(theme::nier_light()),
                    )
                }),
        );

        for season in &state.pvp.seasons {
            let sid = season.id;
            let is_selected = state.pvp.selected_season_id == Some(sid);
            let item_id = format!("pvp-season-{sid}");
            let is_hovered = state.hovered_mod_btn_id.as_deref() == Some(item_id.as_str());
            let is_active = is_selected || is_hovered;
            let se_s = state_entity.clone();
            let se_s_hover = state_entity.clone();
            let hover_id = item_id.clone();

            menu = menu.child(
                div()
                    .id(SharedString::from(item_id))
                    .px_2()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(if is_active {
                        theme::nier_dark()
                    } else {
                        gpui::rgba(0x00000000).into()
                    })
                    .text_color(if is_active {
                        theme::nier_light()
                    } else {
                        theme::nier_dark()
                    })
                    .text_xs()
                    .font_weight(gpui::FontWeight::BOLD)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .on_hover(move |hovered, _, cx| {
                        se_s_hover.update(cx, |s, cx| {
                            if *hovered {
                                if s.hovered_mod_btn_id.as_deref() != Some(hover_id.as_str()) {
                                    s.hovered_mod_btn_id = Some(hover_id.clone());
                                    cx.notify();
                                }
                            } else if s.hovered_mod_btn_id.as_deref() == Some(hover_id.as_str()) {
                                s.hovered_mod_btn_id = None;
                                cx.notify();
                            }
                        });
                    })
                    .on_click(move |_, _, cx| {
                        se_s.update(cx, |s, cx| {
                            s.hovered_mod_btn_id = None;
                            s.pvp.selected_season_id = Some(sid);
                            s.pvp.show_season_dropdown = false;
                            s.pvp.leaderboard_page = 1;
                            s.pvp.matches_page = 1;
                            on_reload(s, cx);
                        });
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_color(if is_active {
                                        theme::nier_light()
                                    } else {
                                        theme::nier_dark()
                                    })
                                    .child(season.name.clone()),
                            )
                            .when(season.is_active, |el| {
                                el.child(nier_chip("Active", theme::success_bg(), theme::white()))
                            }),
                    )
                    .when(is_selected, |el| {
                        el.child(
                            svg()
                                .path("icons/check.svg")
                                .size(px(14.0))
                                .text_color(theme::nier_light()),
                        )
                    }),
            );
        }

        season_wrap = season_wrap.child(deferred(menu).with_priority(15));
    }

    let se_refresh = state_entity.clone();
    bar.child(season_wrap).child(
        div()
            .id("pvp-refresh")
            .size(px(40.0))
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(gpui::rgba(0xcdc8b033))
            .cursor_pointer()
            .hover(|s| s.bg(gpui::rgba(0xcdc8b026)))
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |_, _, cx| {
                se_refresh.update(cx, |s, cx| on_reload(s, cx));
            })
            .child(
                svg()
                    .path("icons/refresh.svg")
                    .size(px(16.0))
                    .text_color(theme::nier_light()),
            ),
    )
}

#[derive(Clone, Copy)]
enum PageToken {
    Page(i32),
    Ellipsis(usize),
}

fn build_page_tokens(current_page: i32, total_pages: i32) -> Vec<PageToken> {
    if total_pages <= 7 {
        return (1..=total_pages).map(PageToken::Page).collect();
    }

    let mut tokens = vec![PageToken::Page(1)];
    let start = (current_page - 1).max(2);
    let end = (current_page + 1).min(total_pages - 1);

    if start > 2 {
        tokens.push(PageToken::Ellipsis(0));
    }
    for p in start..=end {
        tokens.push(PageToken::Page(p));
    }
    if end < total_pages - 1 {
        tokens.push(PageToken::Ellipsis(1));
    }
    tokens.push(PageToken::Page(total_pages));
    tokens
}

#[allow(clippy::too_many_arguments)]
fn render_pvp_pagination(
    state_entity: Entity<AppState>,
    id_prefix: &'static str,
    page: i32,
    page_size: i32,
    total_count: i32,
    total_pages: i32,
    has_previous_page: bool,
    has_next_page: bool,
    is_loading: bool,
    on_page_change: fn(&mut AppState, i32, &mut gpui::Context<AppState>),
) -> gpui::Div {
    let start_item = (page - 1) * page_size + 1;
    let end_item = (page * page_size).min(total_count);
    let total_pages = total_pages.max(1);

    let mut footer = div()
        .w_full()
        .flex_shrink_0()
        .px_4()
        .py_3()
        .border_t_1()
        .border_color(gpui::rgba(0xcdc8b026))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .text_xs()
        .text_color(gpui::rgba(0xcdc8b0bf))
        .child(format!("Showing {start_item}–{end_item} of {total_count}"));

    if total_pages > 1 {
        let has_prev = has_previous_page && !is_loading;
        let has_next = has_next_page && !is_loading;
        let se_prev = state_entity.clone();
        let se_next = state_entity.clone();

        let mut controls = div().flex().items_center().gap_1().child(
            div()
                .id(SharedString::from(format!("{id_prefix}-prev")))
                .px_2()
                .h(px(32.0))
                .rounded(px(8.0))
                .flex()
                .items_center()
                .justify_center()
                .when(!has_prev, |el| el.opacity(0.4))
                .when(has_prev, |el| {
                    el.cursor_pointer()
                        .hover(|s| s.bg(gpui::rgba(0xcdc8b026)))
                        .on_click(move |_, _, cx| {
                            se_prev.update(cx, |s, cx| {
                                on_page_change(s, (page - 1).max(1), cx);
                            });
                        })
                })
                .child(
                    svg()
                        .path("icons/chevron-left.svg")
                        .size(px(15.0))
                        .text_color(theme::nier_light()),
                ),
        );

        for token in build_page_tokens(page, total_pages) {
            match token {
                PageToken::Page(p) => {
                    let is_active = p == page;
                    let se_page = state_entity.clone();
                    controls = controls.child(
                        div()
                            .id(SharedString::from(format!("{id_prefix}-page-{p}")))
                            .px(px(10.0))
                            .min_w(px(32.0))
                            .h(px(32.0))
                            .rounded(px(8.0))
                            .bg(if is_active {
                                theme::nier_light()
                            } else {
                                gpui::rgba(0x00000000).into()
                            })
                            .text_color(if is_active {
                                theme::nier_dark()
                            } else {
                                gpui::rgba(0xcdc8b0d9).into()
                            })
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(!is_active && !is_loading, |el| {
                                el.cursor_pointer()
                                    .hover(|s| s.bg(gpui::rgba(0xcdc8b026)))
                                    .on_click(move |_, _, cx| {
                                        se_page.update(cx, |s, cx| {
                                            on_page_change(s, p, cx);
                                        });
                                    })
                            })
                            .child(p.to_string()),
                    );
                }
                PageToken::Ellipsis(idx) => {
                    controls = controls.child(
                        div()
                            .id(SharedString::from(format!("{id_prefix}-ellipsis-{idx}")))
                            .px_1()
                            .text_color(gpui::rgba(0xcdc8b099))
                            .child("…"),
                    );
                }
            }
        }

        controls = controls.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-next")))
                .px_2()
                .h(px(32.0))
                .rounded(px(8.0))
                .flex()
                .items_center()
                .justify_center()
                .when(!has_next, |el| el.opacity(0.4))
                .when(has_next, |el| {
                    el.cursor_pointer()
                        .hover(|s| s.bg(gpui::rgba(0xcdc8b026)))
                        .on_click(move |_, _, cx| {
                            se_next.update(cx, |s, cx| {
                                on_page_change(s, (page + 1).min(total_pages), cx);
                            });
                        })
                })
                .child(
                    svg()
                        .path("icons/chevron-right.svg")
                        .size(px(15.0))
                        .text_color(theme::nier_light()),
                ),
        );

        footer = footer.child(controls);
    }

    footer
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

fn render_rank_badge(rank: i32) -> gpui::Div {
    let mut badge = div()
        .px_2()
        .py(px(2.0))
        .rounded(px(6.0))
        .min_w(px(32.0))
        .text_xs()
        .font_weight(gpui::FontWeight::BOLD)
        .flex()
        .items_center()
        .justify_center();

    badge = match rank {
        1 => badge
            .bg(gpui::rgba(0xfbbf2440))
            .text_color(gpui::rgba(0xfde68aff))
            .border_1()
            .border_color(gpui::rgba(0xfcd34d66)),
        2 => badge
            .bg(gpui::rgba(0xd4d4d840))
            .text_color(gpui::rgba(0xf4f4f5ff))
            .border_1()
            .border_color(gpui::rgba(0xe4e4e766)),
        3 => badge
            .bg(gpui::rgba(0xfb923c40))
            .text_color(gpui::rgba(0xfed7aaff))
            .border_1()
            .border_color(gpui::rgba(0xfdba7466)),
        _ => badge.text_color(gpui::rgba(0xcdc8b0d9)),
    };

    badge.child(format!("#{rank}"))
}

pub fn render_pvp_leaderboard(
    state_entity: Entity<AppState>,
    state: &AppState,
    window: &Window,
) -> gpui::Div {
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
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::nier_light())
                        .mt(px(4.0))
                        .child("Leaderboard"),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(render_search_player(
                    state_entity.clone(),
                    state,
                    window,
                    "matches",
                ))
                .child(render_pvp_filters(
                    state_entity.clone(),
                    state,
                    true,
                    AppState::load_leaderboard,
                )),
        );

    let mut panel = div()
        .flex_1()
        .min_h_0()
        .w_full()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b033))
        .overflow_hidden()
        .flex()
        .flex_col();

    if let Some(err) = &state.pvp.error {
        let se_retry = state_entity.clone();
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
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::rose_text())
                        .child(err.clone()),
                )
                .child(
                    nier_button("lb-retry", "Retry", ButtonVariant::Light, false)
                        .py(px(6.0))
                        .px_4()
                        .text_xs()
                        .on_click(move |_, _, cx| {
                            se_retry.update(cx, |s, cx| s.load_leaderboard(cx));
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
                .border_color(gpui::rgba(0xcdc8b026))
                .px_4()
                .py_3()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgba(0xcdc8b0b3))
                .flex()
                .items_center()
                .gap_3()
                .child(div().w(px(48.0)).flex().justify_center().child("#"))
                .child(div().flex_1().min_w(px(180.0)).child("PLAYER"))
                .child(div().w(px(62.0)).flex().justify_end().child("RATING"))
                .child(div().w(px(136.0)).flex().justify_end().child("W / L / D"))
                .child(div().w(px(66.0)).flex().justify_end().child("WIN RATE"))
                .child(div().w(px(78.0)).flex().justify_end().child("STREAK"))
                .child(div().w(px(148.0)).flex().justify_end().child("LAST PLAYED"))
                .child(div().w(px(66.0)).flex().justify_end().child("ACTIONS")),
        );

        let items = state
            .pvp
            .leaderboard
            .as_ref()
            .map(|p| p.items.as_slice())
            .unwrap_or(&[]);

        // Scrollable table body
        let mut body = div()
            .id("pvp-leaderboard-scroll-body")
            .track_scroll(&state.pvp_leaderboard_scroll)
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .flex_col();

        if state.pvp.leaderboard_loading && items.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(gpui::rgba(0xcdc8b0b3))
                    .child("Loading leaderboard..."),
            );
        } else if items.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(gpui::rgba(0xcdc8b0b3))
                    .child("No leaderboard entries found for the selected filters."),
            );
        } else {
            for entry in items {
                let is_self = state.synced_user_id.as_deref() == Some(entry.user.id.as_str());
                let player_name = entry
                    .user
                    .name
                    .clone()
                    .or_else(|| entry.user.username.clone())
                    .unwrap_or_else(|| "Unknown".to_string());
                let sub_username = entry
                    .user
                    .username
                    .as_deref()
                    .filter(|u| !u.is_empty() && *u != player_name.as_str())
                    .map(|u| format!("@{u}"));

                let pid_row = entry.user.id.clone();
                let pname_row = player_name.clone();
                let se_row = state_entity.clone();

                let pid_m = entry.user.id.clone();
                let pname_m = player_name.clone();
                let se_m = state_entity.clone();

                let pid_s = entry.user.id.clone();
                let pname_s = player_name.clone();
                let se_s = state_entity.clone();

                let last_played = format_unix_timestamp(entry.last_played_at);

                body = body.child(
                    div()
                        .id(SharedString::from(format!(
                            "lb-row-{}-{}",
                            entry.user.id, entry.rank
                        )))
                        .w_full()
                        .px_4()
                        .py_3()
                        .border_b_1()
                        .border_color(gpui::rgba(0xcdc8b01a))
                        .bg(if is_self {
                            gpui::rgba(0xcdc8b026)
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .hover(|s| s.bg(gpui::rgba(0xcdc8b01a)))
                        .cursor_pointer()
                        .text_color(theme::nier_light())
                        .flex()
                        .items_center()
                        .gap_3()
                        .on_click(move |_, _, cx| {
                            se_row.update(cx, |s, cx| {
                                s.pvp.selected_player = Some(SelectedPvpPlayer {
                                    id: pid_row.clone(),
                                    name: pname_row.clone(),
                                });
                                s.pvp.matches_page = 1;
                                s.set_current_sub_tab("matches", cx);
                            });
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
                                .min_w(px(180.0))
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(render_player_avatar(
                                    &player_name,
                                    entry.user.avatar.as_deref(),
                                    &entry.user.roles,
                                    32.0,
                                    true,
                                ))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .text_color(theme::nier_light())
                                                        .child(player_name),
                                                )
                                                .when(is_self, |el| {
                                                    el.child(
                                                        div()
                                                            .px_2()
                                                            .py(px(1.0))
                                                            .rounded_full()
                                                            .bg(gpui::rgba(0xcdc8b033))
                                                            .text_color(theme::nier_light())
                                                            .text_size(px(10.0))
                                                            .font_weight(gpui::FontWeight::BOLD)
                                                            .child("You"),
                                                    )
                                                }),
                                        )
                                        .when_some(sub_username, |el, handle| {
                                            el.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(gpui::rgba(0xcdc8b099))
                                                    .truncate()
                                                    .child(handle),
                                            )
                                        }),
                                ),
                        )
                        // Rating column
                        .child(
                            div()
                                .w(px(62.0))
                                .flex()
                                .justify_end()
                                .text_sm()
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme::nier_light())
                                .child(format!("{:.0}", entry.rating)),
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
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme::emerald_text())
                                        .child(format!("{}W", entry.wins)),
                                )
                                .child(
                                    div()
                                        .px(px(3.0))
                                        .text_color(gpui::rgba(0xcdc8b080))
                                        .child("/"),
                                )
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme::rose_text())
                                        .child(format!("{}L", entry.losses)),
                                )
                                .child(
                                    div()
                                        .px(px(3.0))
                                        .text_color(gpui::rgba(0xcdc8b080))
                                        .child("/"),
                                )
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(gpui::rgba(0xcdc8b0bf))
                                        .child(format!("{}D", entry.draws)),
                                )
                                .child(
                                    div()
                                        .pl(px(5.0))
                                        .text_color(gpui::rgba(0xcdc8b080))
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
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme::nier_light())
                                .child(format!("{:.1}%", entry.win_rate)),
                        )
                        // Streak column
                        .child(
                            div()
                                .w(px(78.0))
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap(px(4.0))
                                .text_xs()
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(gpui::rgba(0xcdc8b0d9))
                                        .child(format!("{}", entry.streak)),
                                )
                                .child(
                                    div()
                                        .text_color(gpui::rgba(0xcdc8b08c))
                                        .child(format!("(best {})", entry.best_streak)),
                                ),
                        )
                        // Last Played column
                        .child(
                            div()
                                .w(px(148.0))
                                .flex()
                                .justify_end()
                                .text_xs()
                                .text_color(gpui::rgba(0xcdc8b0bf))
                                .whitespace_nowrap()
                                .child(last_played),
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
                                            entry.user.id
                                        )))
                                        .size(px(28.0))
                                        .rounded(px(8.0))
                                        .bg(gpui::rgba(0xcdc8b01a))
                                        .border_1()
                                        .border_color(gpui::rgba(0xcdc8b026))
                                        .hover(|s| s.bg(gpui::rgba(0xcdc8b040)))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            se_m.update(cx, |s, cx| {
                                                s.pvp.selected_player = Some(SelectedPvpPlayer {
                                                    id: pid_m.clone(),
                                                    name: pname_m.clone(),
                                                });
                                                s.pvp.matches_page = 1;
                                                s.set_current_sub_tab("matches", cx);
                                            });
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
                                            entry.user.id
                                        )))
                                        .size(px(28.0))
                                        .rounded(px(8.0))
                                        .bg(gpui::rgba(0xcdc8b01a))
                                        .border_1()
                                        .border_color(gpui::rgba(0xcdc8b026))
                                        .hover(|s| s.bg(gpui::rgba(0xcdc8b040)))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            se_s.update(cx, |s, cx| {
                                                s.pvp.selected_player = Some(SelectedPvpPlayer {
                                                    id: pid_s.clone(),
                                                    name: pname_s.clone(),
                                                });
                                                s.set_current_sub_tab("stats", cx);
                                            });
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

        panel = panel.child(body);

        // Fixed pagination footer
        if let Some(page) = &state.pvp.leaderboard {
            if page.total_count > 0 {
                panel = panel.child(render_pvp_pagination(
                    state_entity.clone(),
                    "lb",
                    page.page,
                    page.page_size,
                    page.total_count,
                    page.total_pages,
                    page.has_previous_page,
                    page.has_next_page,
                    state.pvp.leaderboard_loading,
                    on_leaderboard_page_change,
                ));
            }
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
}

pub fn render_pvp_matches(
    state_entity: Entity<AppState>,
    state: &AppState,
    window: &Window,
) -> gpui::Div {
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
            Some(p) => format!("{}'s Matches", p.name),
            None => "Matches".to_string(),
        }
    } else {
        "Matches".to_string()
    };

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
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_light())
                .mt(px(4.0))
                .child(title),
        );

    if is_viewing_selected_player {
        let se_mine = state_entity.clone();
        left_hdr = left_hdr.child(
            div()
                .id("pvp-my-matches")
                .ml_2()
                .h(px(32.0))
                .px_3()
                .rounded(px(12.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(gpui::rgba(0xcdc8b033))
                .hover(|s| s.bg(gpui::rgba(0xcdc8b026)))
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme::nier_light())
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(6.0))
                .on_click(move |_, _, cx| {
                    se_mine.update(cx, |s, cx| {
                        s.pvp.selected_player = None;
                        s.pvp.matches_page = 1;
                        s.load_matches(cx);
                    });
                })
                .child(
                    svg()
                        .path("icons/arrow-left.svg")
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_light()),
                )
                .child("My Matches"),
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
                .child(render_search_player(
                    state_entity.clone(),
                    state,
                    window,
                    "matches",
                ))
                .child(render_pvp_filters(
                    state_entity.clone(),
                    state,
                    true,
                    AppState::load_matches,
                )),
        );

    let mut panel = div()
        .flex_1()
        .min_h_0()
        .w_full()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b033))
        .overflow_hidden()
        .flex()
        .flex_col();

    if state.pvp.selected_player.is_none() && state.auth_user.is_none() {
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
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::nier_light())
                        .child("Sign in required"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(gpui::rgba(0xcdc8b0b3))
                        .child("Sign in with your YoRHa account to view your ranked match history."),
                ),
        );
    } else if target_user_id.is_none() {
        panel = panel.child(
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .p_8()
                .text_sm()
                .text_color(gpui::rgba(0xcdc8b0bf))
                .child("Syncing account data..."),
        );
    } else if let Some(err) = &state.pvp.error {
        let se_retry = state_entity.clone();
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
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::rose_text())
                        .child(err.clone()),
                )
                .child(
                    nier_button("matches-retry", "Retry", ButtonVariant::Light, false)
                        .py(px(6.0))
                        .px_4()
                        .text_xs()
                        .on_click(move |_, _, cx| {
                            se_retry.update(cx, |s, cx| s.load_matches(cx));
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
                .border_color(gpui::rgba(0xcdc8b026))
                .px_4()
                .py_3()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgba(0xcdc8b0b3))
                .flex()
                .items_center()
                .gap_3()
                .child(div().w(px(96.0)).child("MODE"))
                .child(div().w(px(90.0)).child("SEASON"))
                .child(div().w(px(88.0)).child("OUTCOME"))
                .child(div().w(px(124.0)).flex().justify_end().child("RATING"))
                .child(div().flex_1().min_w(px(200.0)).child("PLAYERS"))
                .child(div().w(px(72.0)).flex().justify_end().child("DURATION"))
                .child(div().w(px(148.0)).flex().justify_end().child("DATE")),
        );

        let items = state
            .pvp
            .matches
            .as_ref()
            .map(|p| p.items.as_slice())
            .unwrap_or(&[]);

        // Scrollable table body
        let mut body = div()
            .id("pvp-matches-scroll-body")
            .track_scroll(&state.pvp_matches_scroll)
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .flex_col();

        if state.pvp.matches_loading && items.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(gpui::rgba(0xcdc8b0b3))
                    .child("Loading matches..."),
            );
        } else if items.is_empty() {
            body = body.child(
                div()
                    .py(px(56.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_sm()
                    .text_color(gpui::rgba(0xcdc8b0b3))
                    .child("No matches found for the selected filters."),
            );
        } else {
            for item in items {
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
                            .unwrap_or_else(|| format!("Season #{sid}"))
                    })
                    .unwrap_or_else(|| "—".to_string());

                let rating_before = item.rating_before.unwrap_or(0.0);
                let rating_after = item.rating_after.unwrap_or(0.0);
                let delta = item.rating_delta.unwrap_or(0.0);
                let delta_rounded = delta.round() as i64;
                let (delta_str, delta_color): (String, Hsla) = if delta_rounded > 0 {
                    (format!("(+{delta_rounded})"), theme::emerald_text())
                } else if delta_rounded < 0 {
                    (format!("({delta_rounded})"), theme::rose_text())
                } else {
                    ("(0)".to_string(), gpui::rgba(0xcdc8b099).into())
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

                let mut players_wrap = div().flex().flex_wrap().items_center().gap(px(6.0));
                for participant in participant_list {
                    let p_name = participant
                        .user
                        .as_ref()
                        .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
                        .unwrap_or_else(|| participant.user_id.chars().take(8).collect());
                    let p_avatar = participant
                        .user
                        .as_ref()
                        .and_then(|u| u.avatar.as_deref());
                    let p_uid = participant.user_id.clone();
                    let p_name_sel = p_name.clone();
                    let se_p = state_entity.clone();

                    players_wrap = players_wrap.child(
                        div()
                            .id(SharedString::from(format!(
                                "match-p-{}-{}",
                                item.match_id, participant.user_id
                            )))
                            .pl_1()
                            .pr(px(10.0))
                            .py(px(2.0))
                            .rounded_full()
                            .bg(gpui::rgba(0xcdc8b01a))
                            .border_1()
                            .border_color(gpui::rgba(0xcdc8b026))
                            .hover(|s| s.bg(gpui::rgba(0xcdc8b033)))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .text_xs()
                            .on_click(move |_, _, cx| {
                                se_p.update(cx, |s, cx| {
                                    s.pvp.selected_player = Some(SelectedPvpPlayer {
                                        id: p_uid.clone(),
                                        name: p_name_sel.clone(),
                                    });
                                    s.set_current_sub_tab("stats", cx);
                                });
                            })
                            .child(render_player_avatar(&p_name, p_avatar, &[], 20.0, false))
                            .when_some(participant.placement, |el, pl| {
                                el.child(
                                    div()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(gpui::rgba(0xcdc8b0bf))
                                        .child(format!("#{pl}")),
                                )
                            })
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(theme::nier_light())
                                    .child(p_name),
                            ),
                    );
                }

                let dur = format_duration(item.duration_secs);
                let date_str = format_unix_timestamp(item.ended_at.or(item.started_at));

                body = body.child(
                    div()
                        .id(SharedString::from(format!("match-row-{}", item.match_id)))
                        .w_full()
                        .px_4()
                        .py_3()
                        .border_b_1()
                        .border_color(gpui::rgba(0xcdc8b01a))
                        .hover(|s| s.bg(gpui::rgba(0xcdc8b01a)))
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
                                    .bg(gpui::rgba(0xcdc8b026))
                                    .text_xs()
                                    .text_color(theme::nier_light())
                                    .whitespace_nowrap()
                                    .child(format_mode_label(&item.mode)),
                            ),
                        )
                        // Season
                        .child(
                            div()
                                .w(px(90.0))
                                .text_xs()
                                .text_color(gpui::rgba(0xcdc8b0d9))
                                .whitespace_nowrap()
                                .truncate()
                                .child(season_name),
                        )
                        // Outcome
                        .child(
                            div()
                                .w(px(88.0))
                                .flex()
                                .items_center()
                                .child(render_outcome_chip(outcome, placement)),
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
                                        .text_color(gpui::rgba(0xcdc8b0bf))
                                        .child(format!("{rating_before:.0}")),
                                )
                                .child(
                                    div()
                                        .px(px(4.0))
                                        .text_color(gpui::rgba(0xcdc8b080))
                                        .child("→"),
                                )
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(theme::nier_light())
                                        .child(format!("{rating_after:.0}")),
                                )
                                .child(
                                    div()
                                        .pl(px(5.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(delta_color)
                                        .child(delta_str),
                                ),
                        )
                        // Players
                        .child(div().flex_1().min_w(px(200.0)).child(players_wrap))
                        // Duration
                        .child(
                            div()
                                .w(px(72.0))
                                .flex()
                                .justify_end()
                                .text_xs()
                                .text_color(gpui::rgba(0xcdc8b0cc))
                                .whitespace_nowrap()
                                .child(dur),
                        )
                        // Date
                        .child(
                            div()
                                .w(px(148.0))
                                .flex()
                                .justify_end()
                                .text_xs()
                                .text_color(gpui::rgba(0xcdc8b0bf))
                                .whitespace_nowrap()
                                .child(date_str),
                        ),
                );
            }
        }

        panel = panel.child(body);

        // Fixed pagination footer
        if let Some(page) = &state.pvp.matches {
            if page.total_count > 0 {
                panel = panel.child(render_pvp_pagination(
                    state_entity.clone(),
                    "matches",
                    page.page,
                    page.page_size,
                    page.total_count,
                    page.total_pages,
                    page.has_previous_page,
                    page.has_next_page,
                    state.pvp.matches_loading,
                    on_matches_page_change,
                ));
            }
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
}

fn render_record_inline(wins: i32, losses: i32, draws: i32) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .text_xs()
        .child(
            div()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme::emerald_text())
                .child(format!("{wins}W")),
        )
        .child(
            div()
                .px(px(4.0))
                .text_color(gpui::rgba(0xcdc8b073))
                .child("/"),
        )
        .child(
            div()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme::rose_text())
                .child(format!("{losses}L")),
        )
        .child(
            div()
                .px(px(4.0))
                .text_color(gpui::rgba(0xcdc8b073))
                .child("/"),
        )
        .child(
            div()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgba(0xcdc8b0cc))
                .child(format!("{draws}D")),
        )
}

fn render_win_rate_bar(win_rate: f64, height_px: f32) -> gpui::Div {
    let pct = (win_rate.clamp(0.0, 100.0) / 100.0) as f32;
    div()
        .w_full()
        .h(px(height_px))
        .rounded_full()
        .bg(gpui::rgba(0xcdc8b01a))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(pct))
                .rounded_full()
                .bg(gpui::rgba(0x34d399cc)),
        )
}

pub fn render_pvp_stats(
    state_entity: Entity<AppState>,
    state: &AppState,
    window: &Window,
) -> gpui::Div {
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
            Some(p) => format!("{}'s Stats", p.name),
            None => "Stats".to_string(),
        }
    } else {
        "Stats".to_string()
    };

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
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_light())
                .mt(px(4.0))
                .child(title),
        );

    if is_viewing_selected_player {
        let se_mine = state_entity.clone();
        left_hdr = left_hdr.child(
            div()
                .id("pvp-my-stats")
                .ml_2()
                .h(px(32.0))
                .px_3()
                .rounded(px(12.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(gpui::rgba(0xcdc8b033))
                .hover(|s| s.bg(gpui::rgba(0xcdc8b026)))
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme::nier_light())
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(6.0))
                .on_click(move |_, _, cx| {
                    se_mine.update(cx, |s, cx| {
                        s.pvp.selected_player = None;
                        s.load_stats(cx);
                    });
                })
                .child(
                    svg()
                        .path("icons/arrow-left.svg")
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_light()),
                )
                .child("My Stats"),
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
                .child(render_search_player(
                    state_entity.clone(),
                    state,
                    window,
                    "stats",
                ))
                .child(render_pvp_filters(
                    state_entity.clone(),
                    state,
                    false,
                    AppState::load_stats,
                )),
        );

    let content = if state.pvp.selected_player.is_none() && state.auth_user.is_none() {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(gpui::rgba(0xcdc8b033))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_8()
            .child(
                div()
                    .text_base()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme::nier_light())
                    .child("Sign in required"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(gpui::rgba(0xcdc8b0b3))
                    .child("Sign in with your YoRHa account to view your ranked statistics."),
            )
            .into_any_element()
    } else if target_user_id.is_none() {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(gpui::rgba(0xcdc8b033))
            .flex()
            .items_center()
            .justify_center()
            .p_8()
            .text_sm()
            .text_color(gpui::rgba(0xcdc8b0bf))
            .child("Syncing account data...")
            .into_any_element()
    } else if let Some(err) = &state.pvp.error {
        let se_retry = state_entity.clone();
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(gpui::rgba(0xcdc8b033))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .p_8()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme::rose_text())
                    .child(err.clone()),
            )
            .child(
                nier_button("stats-retry", "Retry", ButtonVariant::Light, false)
                    .py(px(6.0))
                    .px_4()
                    .text_xs()
                    .on_click(move |_, _, cx| {
                        se_retry.update(cx, |s, cx| s.load_stats(cx));
                    }),
            )
            .into_any_element()
    } else if state.pvp.stats_loading && state.pvp.stats.is_none() {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(12.0))
            .bg(theme::pvp_panel_bg())
            .border_1()
            .border_color(gpui::rgba(0xcdc8b033))
            .flex()
            .items_center()
            .justify_center()
            .p_8()
            .text_sm()
            .text_color(gpui::rgba(0xcdc8b0bf))
            .child("Loading statistics...")
            .into_any_element()
    } else if let Some(stats) = &state.pvp.stats {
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
                    .border_color(gpui::rgba(0xcdc8b033))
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
                            .text_color(gpui::rgba(0xcdc8b0a6))
                            .child("GLOBAL RATING")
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
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(format!("{:.0}", stats.rating)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(gpui::rgba(0xcdc8b08c))
                            .child("Unified Elo rating"),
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
                    .border_color(gpui::rgba(0xcdc8b033))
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
                            .text_color(gpui::rgba(0xcdc8b0a6))
                            .child("MATCHES")
                            .child(
                                svg()
                                    .path("icons/swords.svg")
                                    .size(px(16.0))
                                    .text_color(gpui::rgba(0xcdc8b0bf)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(30.0))
                            .line_height(px(34.0))
                            .font_weight(gpui::FontWeight::BOLD)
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
                    .border_color(gpui::rgba(0xcdc8b033))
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
                            .text_color(gpui::rgba(0xcdc8b0a6))
                            .child("WIN RATE")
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
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(format!("{:.1}%", stats.win_rate)),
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
                    .border_color(gpui::rgba(0xcdc8b033))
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
                            .text_color(gpui::rgba(0xcdc8b0a6))
                            .child("BEST STREAK")
                            .child(
                                svg()
                                    .path("icons/flame.svg")
                                    .size(px(16.0))
                                    .text_color(gpui::rgba(0xfdba74ff)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(30.0))
                            .line_height(px(34.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(format!("{}", stats.best_streak)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(gpui::rgba(0xcdc8b08c))
                            .truncate()
                            .child(format!(
                                "Last played: {}",
                                format_unix_timestamp(stats.last_played_at)
                            )),
                    ),
            );

        let modes_row = div()
            .w_full()
            .flex()
            .gap_4()
            .child(mode_stats_card("Duel", "icons/swords.svg", stats.duel.as_ref()))
            .child(mode_stats_card(
                "Battle Royale",
                "icons/users.svg",
                stats.battle_royale.as_ref(),
            ));

        div()
            .id("pvp-stats-scroll-body")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .child(kpi_row)
            .child(modes_row)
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
}

fn mode_stats_card(title: &str, icon_path: &'static str, mode: Option<&ModeStats>) -> gpui::Div {
    let mut card = div()
        .flex_1()
        .min_w_0()
        .p_5()
        .rounded(px(12.0))
        .bg(theme::pvp_panel_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b033))
        .flex()
        .flex_col()
        .gap_4();

    let rank_badge = match mode.and_then(|m| m.rank).filter(|&r| r > 0) {
        Some(r) => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(gpui::rgba(0xcdc8b026))
            .text_xs()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::nier_light())
            .child(format!("Rank #{r}")),
        None => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(gpui::rgba(0xcdc8b01a))
            .text_xs()
            .text_color(gpui::rgba(0xcdc8b099))
            .child("Unranked"),
    };

    card = card.child(
        div()
            .pb_3()
            .border_b_1()
            .border_color(gpui::rgba(0xcdc8b026))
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
                            .path(icon_path)
                            .size(px(20.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_light()),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(title.to_string()),
                    ),
            )
            .child(rank_badge),
    );

    if let Some(m) = mode {
        card = card
            .child(
                div()
                    .w_full()
                    .flex()
                    .gap_3()
                    .child(mini_stat("RATING", format!("{:.0}", m.rating)))
                    .child(mini_stat("WIN RATE", format!("{:.1}%", m.win_rate)))
                    .child(mini_stat("GAMES", format!("{}", m.games))),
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
                            .child(div().text_color(gpui::rgba(0xcdc8b0b3)).child("Record"))
                            .child(render_record_inline(m.wins, m.losses, m.draws)),
                    )
                    .child(render_win_rate_bar(m.win_rate, 8.0)),
            )
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(gpui::rgba(0xcdc8b01a))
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
                                    .text_color(gpui::rgba(0xcdc8b099))
                                    .child("Current / Best Streak"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(theme::nier_light())
                                            .child(format!("{}", m.streak)),
                                    )
                                    .child(
                                        div()
                                            .text_color(gpui::rgba(0xcdc8b08c))
                                            .child(format!("(best {})", m.best_streak)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(2.0))
                            .child(div().text_color(gpui::rgba(0xcdc8b099)).child("Last Played"))
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(gpui::rgba(0xcdc8b0d9))
                                    .child(format_unix_timestamp(m.last_played_at)),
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
                .text_color(gpui::rgba(0xcdc8b099))
                .child(format!("No {} matches played yet.", title.to_lowercase())),
        );
    }

    card
}

fn mini_stat(label: &str, val: String) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .p_3()
        .rounded(px(8.0))
        .bg(theme::pvp_subcard_bg())
        .border_1()
        .border_color(gpui::rgba(0xcdc8b01a))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(gpui::rgba(0xcdc8b099))
                .child(label.to_string()),
        )
        .child(
            div()
                .text_size(px(24.0))
                .line_height(px(28.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(val),
        )
}

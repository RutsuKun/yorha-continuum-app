use crate::components::ui::role_badges;
use crate::state::AppState;
use crate::theme;
use gpui::{
    deferred, div, img, prelude::*, px, svg, Entity, Hsla, MouseButton, ObjectFit, SharedString,
    SharedUri, WindowControlArea,
};
use yorha_shared::{is_nexus_mods_build, AuthFlow, OsType};

pub fn render_top_navigation(
    state_entity: Entity<AppState>,
    state: &AppState,
) -> gpui::Div {
    let os = state.bridge.os_type();
    let is_macos = os == OsType::Macos;
    let use_native_windows_controls = theme::use_native_windows_controls();
    let is_nexus = is_nexus_mods_build();
    let current_tab = state.config.current_tab.clone();
    let current_sub = state.current_sub_tab.clone();
    let hovered_id = state.hovered_nav_id;

    let is_mod_tab = current_tab.starts_with("mod-");
    let is_nao_pvp = current_tab == "mod-nao-pvp";
    let is_ranked_sub = is_mod_tab
        && is_nao_pvp
        && matches!(current_sub.as_str(), "leaderboard" | "matches" | "stats");

    let nav_bg = theme::top_nav_bg();
    let nav_fg = theme::top_nav_fg();

    let mut nav_items = div().flex().items_center().gap(px(8.0)).px(px(8.0));

    if is_ranked_sub {
        // Back button to Mod view
        let se = state_entity.clone();
        nav_items = nav_items.child(nav_back_btn("nav-back-ranked", nav_fg, move |cx| {
            se.update(cx, |s, cx| s.set_current_sub_tab("mod", cx));
        }));

        for (id, icon, label, sub) in [
            ("nav-leaderboard", "icons/trophy.svg", "Leaderboard", "leaderboard"),
            ("nav-matches", "icons/swords.svg", "Matches", "matches"),
            ("nav-stats", "icons/chart-bar.svg", "Stats", "stats"),
        ] {
            let se = state_entity.clone();
            let active = current_sub == sub;
            nav_items = nav_items.child(nav_btn(
                state_entity.clone(),
                id,
                icon,
                label,
                active,
                hovered_id == Some(id),
                nav_fg,
                move |cx| {
                    se.update(cx, |s, cx| s.set_current_sub_tab(sub, cx));
                },
            ));
        }
    } else if is_mod_tab {
        if !is_nexus {
            let se = state_entity.clone();
            let has_installed = !state.config.installed.mods.is_empty();
            nav_items = nav_items.child(nav_back_btn("nav-back-mod", nav_fg, move |cx| {
                let target = if has_installed { "library" } else { "browse" };
                se.update(cx, |s, cx| {
                    s.set_current_tab(target.to_string(), cx);
                    s.set_current_sub_tab("mod", cx);
                });
            }));
        }

        let se = state_entity.clone();
        nav_items = nav_items.child(nav_btn(
            state_entity.clone(),
            "nav-mod-home",
            "icons/home.svg",
            "Mod",
            current_sub == "mod",
            hovered_id == Some("nav-mod-home"),
            nav_fg,
            move |cx| se.update(cx, |s, cx| s.set_current_sub_tab("mod", cx)),
        ));

        if is_nao_pvp {
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                state_entity.clone(),
                "nav-mod-ranked",
                "icons/trophy.svg",
                "Ranked",
                false,
                hovered_id == Some("nav-mod-ranked"),
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_sub_tab("leaderboard", cx)),
            ));
        }

        let has_videos = state
            .current_manifest()
            .map(|m| !m.assets().videos.is_empty())
            .unwrap_or(false);
        if has_videos {
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                state_entity.clone(),
                "nav-mod-videos",
                "icons/video.svg",
                "Videos",
                current_sub == "videos",
                hovered_id == Some("nav-mod-videos"),
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_sub_tab("videos", cx)),
            ));
        }

        let se = state_entity.clone();
        nav_items = nav_items.child(nav_btn(
            state_entity.clone(),
            "nav-mod-settings",
            "icons/settings.svg",
            "Settings",
            current_sub == "settings",
            hovered_id == Some("nav-mod-settings"),
            nav_fg,
            move |cx| se.update(cx, |s, cx| s.set_current_sub_tab("settings", cx)),
        ));
    } else {
        if is_nexus {
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                state_entity.clone(),
                "nav-nexus-mod",
                "icons/home.svg",
                "Mod",
                current_tab == "mod-nao-pvp",
                hovered_id == Some("nav-nexus-mod"),
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_tab("mod-nao-pvp".to_string(), cx)),
            ));
        } else {
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                state_entity.clone(),
                "nav-browse",
                "icons/layout-grid.svg",
                "Browse",
                current_tab == "browse",
                hovered_id == Some("nav-browse"),
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_tab("browse".to_string(), cx)),
            ));
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                state_entity.clone(),
                "nav-library",
                "icons/books.svg",
                "Library",
                current_tab == "library",
                hovered_id == Some("nav-library"),
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_tab("library".to_string(), cx)),
            ));
        }

        let se = state_entity.clone();
        nav_items = nav_items.child(nav_btn(
            state_entity.clone(),
            "nav-settings",
            "icons/settings.svg",
            "Settings",
            current_tab == "settings",
            hovered_id == Some("nav-settings"),
            nav_fg,
            move |cx| se.update(cx, |s, cx| s.set_current_tab("settings".to_string(), cx)),
        ));
    }

    // Account button / dropdown on right
    let account_section = render_account_area(state_entity.clone(), state, nav_fg);

    // Window controls on non-macOS: native Windows caption controls on Windows,
    // custom NieR-styled buttons on other platforms.
    let mut right_controls = div()
        .h_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(account_section);
    if !is_macos {
        let se_close = state_entity.clone();
        if use_native_windows_controls {
            right_controls = right_controls.child(
                div()
                    .h_full()
                    .flex()
                    .child(windows_native_control_btn(
                        "win-native-minimize",
                        "icons/win-minimize.svg",
                        nav_fg,
                        false,
                        |_, window, _| {
                            window.minimize_window();
                        },
                    ))
                    .child(windows_native_control_btn(
                        "win-native-close",
                        "icons/win-close.svg",
                        nav_fg,
                        true,
                        move |_, window, cx| {
                            crate::screens::main_screen::close_main_window_when_saved(
                                se_close.clone(),
                                window,
                                true,
                                cx,
                            );
                        },
                    )),
            );
        } else {
            right_controls = right_controls.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(window_control_btn(
                        "win-minimize",
                        "icons/minimize.svg",
                        |_, window, _| {
                            window.minimize_window();
                        },
                    ))
                    .child(window_control_btn(
                        "win-close",
                        "icons/x.svg",
                        move |_, window, cx| {
                            crate::screens::main_screen::close_main_window_when_saved(
                                se_close.clone(),
                                window,
                                true,
                                cx,
                            );
                        },
                    )),
            );
        }
    }

    div()
        .w_full()
        .h(px(theme::TOP_NAV_HEIGHT))
        .bg(nav_bg)
        .pl(px(if is_macos {
            theme::MACOS_TRAFFIC_LIGHT_SAFE_AREA
        } else {
            10.0
        }))
        .pr(px(if use_native_windows_controls { 0.0 } else { 14.0 }))
        .flex()
        .items_center()
        .relative()
        .child(
            div()
                .w(px(32.0))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .window_control_area(WindowControlArea::Drag)
                .child(
                    svg()
                        .path("app-icon.svg")
                        .w(px(26.0))
                        .h(px(30.0))
                        .text_color(theme::nier_light()),
                ),
        )
        .child(nav_items)
        .child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        )
        .child(right_controls)
}

#[allow(clippy::too_many_arguments)]
fn nav_btn(
    state_entity: Entity<AppState>,
    id: &'static str,
    icon_path: &'static str,
    label: &'static str,
    active: bool,
    hovered: bool,
    fg: Hsla,
    on_press: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let is_inverted = !active && hovered;
    let effective_bg: Hsla = if active {
        theme::active_nav_tint()
    } else if is_inverted {
        theme::nier_light()
    } else {
        gpui::rgba(0x00000000).into()
    };
    let effective_fg = if is_inverted {
        theme::nier_dark()
    } else {
        fg
    };

    let se_hover = state_entity.clone();
    div()
        .id(SharedString::from(id))
        .h(px(32.0))
        .px(px(12.0))
        .rounded(px(16.0))
        .bg(effective_bg)
        .text_color(effective_fg)
        .text_sm()
        .font_weight(gpui::FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(6.0))
        .on_hover(move |is_hovered, _, cx| {
            se_hover.update(cx, |s, cx| {
                if *is_hovered {
                    if s.hovered_nav_id != Some(id) {
                        s.hovered_nav_id = Some(id);
                        cx.notify();
                    }
                } else if s.hovered_nav_id == Some(id) {
                    s.hovered_nav_id = None;
                    cx.notify();
                }
            });
        })
        .on_click(move |_, _, cx| on_press(cx))
        .child(
            svg()
                .path(icon_path)
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(effective_fg),
        )
        .child(label)
}

fn nav_back_btn(
    id: &'static str,
    fg: Hsla,
    on_press: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .group(id)
        .w(px(32.0))
        .h(px(32.0))
        .rounded_full()
        .border_2()
        .border_color(fg)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(theme::nier_light()))
        .on_click(move |_, _, cx| on_press(cx))
        .child(
            svg()
                .path("icons/chevron-left.svg")
                .size(px(16.0))
                .text_color(fg)
                .group_hover(id, |s| s.text_color(theme::nier_dark())),
        )
}

fn windows_native_control_btn(
    id: &'static str,
    icon_path: &'static str,
    fg: Hsla,
    is_close: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let hover_bg: Hsla = if is_close {
        gpui::rgba(0xc42b1cff).into()
    } else {
        gpui::rgba(0xffffff1a).into()
    };
    let active_bg: Hsla = if is_close {
        gpui::rgba(0xb22719ff).into()
    } else {
        gpui::rgba(0xffffff10).into()
    };

    div()
        .id(SharedString::from(id))
        .group(id)
        .w(px(46.0))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_default()
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .on_click(on_click)
        .child(
            svg()
                .path(icon_path)
                .size(px(10.0))
                .text_color(fg)
                .when(is_close, |el| {
                    el.group_hover(id, |s| s.text_color(theme::white()))
                }),
        )
}

fn window_control_btn(
    id: &'static str,
    icon_path: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .group(id)
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(8.0))
        .bg(theme::nier_light())
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(theme::nier_dark()))
        .on_click(on_click)
        .child(
            svg()
                .path(icon_path)
                .size(px(18.0))
                .text_color(theme::nier_dark())
                .group_hover(id, |s| s.text_color(theme::nier_light())),
        )
}

#[allow(clippy::too_many_arguments)]
fn dropdown_menu_item(
    state_entity: Entity<AppState>,
    id: &'static str,
    icon_path: &'static str,
    label: &'static str,
    hovered: bool,
    danger: bool,
    on_click: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let (bg, fg): (Hsla, Hsla) = if hovered {
        if danger {
            (theme::danger_bg(), theme::white())
        } else {
            (theme::nier_dark(), theme::nier_light())
        }
    } else {
        (gpui::rgba(0x00000000).into(), theme::nier_dark())
    };

    let se_hover = state_entity.clone();
    div()
        .id(SharedString::from(id))
        .px_2()
        .py(px(6.0))
        .rounded(px(6.0))
        .bg(bg)
        .text_color(fg)
        .text_sm()
        .font_weight(gpui::FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(6.0))
        .on_hover(move |is_hovered, _, cx| {
            se_hover.update(cx, |s, cx| {
                if *is_hovered {
                    if s.hovered_nav_id != Some(id) {
                        s.hovered_nav_id = Some(id);
                        cx.notify();
                    }
                } else if s.hovered_nav_id == Some(id) {
                    s.hovered_nav_id = None;
                    cx.notify();
                }
            });
        })
        .on_click(move |_, _, cx| on_click(cx))
        .child(
            svg()
                .path(icon_path)
                .size(px(14.0))
                .flex_shrink_0()
                .text_color(fg),
        )
        .child(label)
}

fn render_account_area(
    state_entity: Entity<AppState>,
    state: &AppState,
    fg: Hsla,
) -> gpui::Div {
    let logged_in = state.auth_user.is_some() || state.discord_user.is_some();
    let hovered_id = state.hovered_nav_id;

    if !logged_in {
        let se = state_entity.clone();
        return div().child(
            div()
                .id("nav-login-btn")
                .group("nav-login-btn")
                .w(px(40.0))
                .h(px(32.0))
                .rounded_full()
                .bg(theme::nier_light())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark()))
                .on_click(move |_, _, cx| {
                    se.update(cx, |s, _| s.start_auth(AuthFlow::SignIn));
                })
                .child(
                    svg()
                        .path("icons/key.svg")
                        .size(px(16.0))
                        .text_color(theme::nier_dark())
                        .group_hover("nav-login-btn", |s| s.text_color(theme::nier_light())),
                ),
        );
    }

    let display_name = state
        .auth_user
        .as_ref()
        .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
        .or_else(|| {
            state.discord_user.as_ref().map(|d| {
                d.user
                    .name
                    .clone()
                    .unwrap_or_else(|| d.user.username.clone())
            })
        })
        .unwrap_or_else(|| "Account".to_string());

    let avatar_src = state
        .auth_user
        .as_ref()
        .and_then(|u| u.picture.clone())
        .or_else(|| {
            state
                .discord_user
                .as_ref()
                .and_then(|d| d.user.avatar.clone())
        })
        .filter(|s| !s.trim().is_empty());

    let initials: String = display_name.chars().take(2).collect::<String>().to_uppercase();

    let avatar_inner = div()
        .size(px(28.0))
        .rounded_full()
        .overflow_hidden()
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .child(if let Some(url) = avatar_src {
            img(SharedUri::from(url))
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(initials)
                .into_any_element()
        });

    let role_avatar_badge = state.discord_user.as_ref().and_then(|d| {
        if d.has_patreon_role {
            Some((
                "icons/crown.svg",
                theme::supporter_badge_bg(),
                gpui::rgba(0xfefce8ff).into(),
            ))
        } else if d.has_developer_role {
            Some(("icons/code.svg", theme::nier_dark(), theme::nier_light()))
        } else if d.has_moderator_role {
            Some((
                "icons/shield.svg",
                theme::moderator_badge_bg(),
                gpui::rgba(0xecfdf5ff).into(),
            ))
        } else {
            None
        }
    });

    let mut avatar_wrapper = div()
        .relative()
        .size(px(28.0))
        .flex_shrink_0()
        .child(avatar_inner);

    if let Some((badge_icon, badge_bg, badge_fg)) = role_avatar_badge {
        avatar_wrapper = avatar_wrapper.child(
            div()
                .absolute()
                .right(px(-1.0))
                .bottom(px(-1.0))
                .size(px(13.0))
                .rounded_full()
                .bg(badge_bg)
                .shadow_sm()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(badge_icon)
                        .size(px(9.0))
                        .text_color(badge_fg),
                ),
        );
    }

    let account_hovered = hovered_id == Some("nav-account-trigger");
    let account_bg: Hsla = if account_hovered {
        theme::nier_light()
    } else {
        gpui::rgba(0x00000000).into()
    };
    let account_fg = if account_hovered {
        theme::nier_dark()
    } else {
        fg
    };

    let se_hover = state_entity.clone();
    let se_toggle = state_entity.clone();
    let mut container = div().relative().child(
        div()
            .id("nav-account-trigger")
            .h(px(32.0))
            .pl_0()
            .pr(px(12.0))
            .rounded(px(16.0))
            .bg(account_bg)
            .border_2()
            .border_color(fg)
            .text_color(account_fg)
            .text_sm()
            .font_weight(gpui::FontWeight::BOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(px(6.0))
            .on_hover(move |is_hovered, _, cx| {
                se_hover.update(cx, |s, cx| {
                    if *is_hovered {
                        if s.hovered_nav_id != Some("nav-account-trigger") {
                            s.hovered_nav_id = Some("nav-account-trigger");
                            cx.notify();
                        }
                    } else if s.hovered_nav_id == Some("nav-account-trigger") {
                        s.hovered_nav_id = None;
                        cx.notify();
                    }
                });
            })
            .on_click(move |_, _, cx| {
                se_toggle.update(cx, |s, cx| {
                    s.show_account_menu = !s.show_account_menu;
                    if !s.show_account_menu {
                        s.hovered_nav_id = None;
                    }
                    cx.notify();
                });
            })
            .child(avatar_wrapper)
            .child(display_name),
    );

    if state.show_account_menu {
        let mut menu = div()
            .id("nav-account-dropdown")
            .absolute()
            .top(px(38.0))
            .right_0()
            .w(px(230.0))
            .rounded(px(12.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .border_1()
            .border_color(theme::nier_dark())
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            });

        menu = menu.child(
            div()
                .px_2()
                .py_1()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme::nier_card_desc())
                .child("YoRHa Account"),
        );

        if state.auth_user.is_some() {
            let se_prof = state_entity.clone();
            menu = menu.child(dropdown_menu_item(
                state_entity.clone(),
                "menu-profile",
                "icons/user.svg",
                "Profile",
                hovered_id == Some("menu-profile"),
                false,
                move |cx| {
                    se_prof.update(cx, |s, cx| {
                        s.show_account_menu = false;
                        s.hovered_nav_id = None;
                        s.profile_name_draft = s
                            .auth_user
                            .as_ref()
                            .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
                            .unwrap_or_default();
                        s.profile_avatar_draft =
                            s.auth_user.as_ref().and_then(|u| u.picture.clone());
                        s.show_profile_modal = true;
                        cx.notify();
                    });
                },
            ));

            let se_out = state_entity.clone();
            menu = menu.child(dropdown_menu_item(
                state_entity.clone(),
                "menu-logout",
                "icons/logout.svg",
                "Logout",
                hovered_id == Some("menu-logout"),
                true,
                move |cx| {
                    se_out.update(cx, |s, cx| {
                        s.show_account_menu = false;
                        s.hovered_nav_id = None;
                        s.start_auth(AuthFlow::SignOut);
                        cx.notify();
                    });
                },
            ));
        } else {
            let se_in = state_entity.clone();
            menu = menu.child(dropdown_menu_item(
                state_entity.clone(),
                "menu-login",
                "icons/key.svg",
                "Login",
                hovered_id == Some("menu-login"),
                false,
                move |cx| {
                    se_in.update(cx, |s, cx| {
                        s.show_account_menu = false;
                        s.hovered_nav_id = None;
                        s.start_auth(AuthFlow::SignIn);
                        cx.notify();
                    });
                },
            ));

            if state.discord_user.is_some() {
                let se_disc = state_entity.clone();
                menu = menu.child(dropdown_menu_item(
                    state_entity.clone(),
                    "menu-login-discord",
                    "icons/brand-discord.svg",
                    "Login with Discord",
                    hovered_id == Some("menu-login-discord"),
                    false,
                    move |cx| {
                        se_disc.update(cx, |s, cx| {
                            s.show_account_menu = false;
                            s.hovered_nav_id = None;
                            s.start_auth(AuthFlow::SignInDiscord);
                            cx.notify();
                        });
                    },
                ));
            }
        }

        if let Some(d) = &state.discord_user {
            let dname = d
                .user
                .name
                .clone()
                .unwrap_or_else(|| d.user.username.clone());
            menu = menu
                .child(div().h(px(1.0)).bg(gpui::rgba(0x4e4b4233)).my_1())
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::nier_card_desc())
                        .child("Discord Account"),
                )
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(format!("{dname} ({})", d.user.username)),
                        )
                        .child(role_badges(
                            d.has_patreon_role,
                            d.has_developer_role,
                            d.has_moderator_role,
                            true,
                        )),
                );
        }

        container = container.child(deferred(menu).with_priority(10));
    }

    container
}

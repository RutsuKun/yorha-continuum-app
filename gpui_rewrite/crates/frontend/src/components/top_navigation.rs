use crate::components::ui::{nier_button, role_badges, ButtonVariant};
use crate::state::AppState;
use crate::theme;
use gpui::{div, img, prelude::*, px, Entity, SharedString};
use yorha_shared::{is_nexus_mods_build, AuthFlow, OsType};

pub fn render_top_navigation(
    state_entity: Entity<AppState>,
    state: &AppState,
) -> gpui::Div {
    let os = state.bridge.os_type();
    let is_macos = os == OsType::Macos;
    let is_nexus = is_nexus_mods_build();
    let current_tab = state.config.current_tab.clone();
    let current_sub = state.current_sub_tab.clone();

    let is_mod_tab = current_tab.starts_with("mod-");
    let is_nao_pvp = current_tab == "mod-nao-pvp";
    let is_ranked_sub = is_mod_tab
        && is_nao_pvp
        && matches!(current_sub.as_str(), "leaderboard" | "matches" | "stats");

    let nav_bg = theme::top_nav_bg();
    let nav_fg = theme::top_nav_fg();

    let mut nav_items = div().flex().items_center().gap_2();

    if is_ranked_sub {
        // Back button to Mod view
        let se = state_entity.clone();
        nav_items = nav_items.child(nav_btn("nav-back-ranked", "←", false, nav_fg, move |cx| {
            se.update(cx, |s, cx| s.set_current_sub_tab("mod", cx));
        }));

        for (id, label, sub) in [
            ("nav-leaderboard", "Leaderboard", "leaderboard"),
            ("nav-matches", "Matches", "matches"),
            ("nav-stats", "Stats", "stats"),
        ] {
            let se = state_entity.clone();
            let active = current_sub == sub;
            nav_items = nav_items.child(nav_btn(id, label, active, nav_fg, move |cx| {
                se.update(cx, |s, cx| s.set_current_sub_tab(sub, cx));
            }));
        }
    } else if is_mod_tab {
        if !is_nexus {
            let se = state_entity.clone();
            let has_installed = !state.config.installed.mods.is_empty();
            nav_items = nav_items.child(nav_btn("nav-back-mod", "←", false, nav_fg, move |cx| {
                let target = if has_installed { "library" } else { "browse" };
                se.update(cx, |s, cx| s.set_current_tab(target.to_string(), cx));
            }));
        }

        let se = state_entity.clone();
        nav_items = nav_items.child(nav_btn(
            "nav-mod-home",
            "Mod",
            current_sub == "mod",
            nav_fg,
            move |cx| se.update(cx, |s, cx| s.set_current_sub_tab("mod", cx)),
        ));

        if is_nao_pvp {
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                "nav-mod-ranked",
                "Ranked",
                false,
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
                "nav-mod-videos",
                "Videos",
                current_sub == "videos",
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_sub_tab("videos", cx)),
            ));
        }

        let se = state_entity.clone();
        nav_items = nav_items.child(nav_btn(
            "nav-mod-settings",
            "Settings",
            current_sub == "settings",
            nav_fg,
            move |cx| se.update(cx, |s, cx| s.set_current_sub_tab("settings", cx)),
        ));
    } else {
        if is_nexus {
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                "nav-nexus-mod",
                "Mod",
                current_tab == "mod-nao-pvp",
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_tab("mod-nao-pvp".to_string(), cx)),
            ));
        } else {
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                "nav-browse",
                "Browse",
                current_tab == "browse",
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_tab("browse".to_string(), cx)),
            ));
            let se = state_entity.clone();
            nav_items = nav_items.child(nav_btn(
                "nav-library",
                "Library",
                current_tab == "library",
                nav_fg,
                move |cx| se.update(cx, |s, cx| s.set_current_tab("library".to_string(), cx)),
            ));
        }

        let se = state_entity.clone();
        nav_items = nav_items.child(nav_btn(
            "nav-settings",
            "Settings",
            current_tab == "settings",
            nav_fg,
            move |cx| se.update(cx, |s, cx| s.set_current_tab("settings".to_string(), cx)),
        ));
    }

    // Account button / dropdown on right
    let account_section = render_account_area(state_entity.clone(), state, nav_fg);

    // Custom window controls on non-macOS
    let mut right_controls = div().ml_auto().flex().items_center().gap_3().child(account_section);
    if !is_macos {
        right_controls = right_controls.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    nier_button("win-minimize", "─", ButtonVariant::Light, false)
                        .w(px(32.0))
                        .h(px(32.0))
                        .p_0()
                        .on_click(|_, window, _| window.minimize_window()),
                )
                .child(
                    nier_button("win-close", "✕", ButtonVariant::Light, false)
                        .w(px(32.0))
                        .h(px(32.0))
                        .p_0()
                        .on_click(|_, window, cx| {
                            window.remove_window();
                            cx.quit();
                        }),
                ),
        );
    }

    div()
        .w_full()
        .h(px(theme::TOP_NAV_HEIGHT))
        .bg(nav_bg)
        .px_3()
        .pl(px(if is_macos {
            theme::MACOS_TRAFFIC_LIGHT_SAFE_AREA
        } else {
            14.0
        }))
        .flex()
        .items_center()
        .gap_4()
        .relative()
        .child(
            div()
                .w(px(36.0))
                .h(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .child(img("app-icon.svg").w(px(32.0)).h(px(32.0))),
        )
        .child(nav_items)
        .child(right_controls)
}

fn nav_btn(
    id: &'static str,
    label: &'static str,
    active: bool,
    fg: gpui::Hsla,
    on_press: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Div {
    let mut wrapper = div()
        .relative()
        .flex()
        .flex_col()
        .items_center();

    if active {
        wrapper = wrapper.child(
            div()
                .w(px(24.0))
                .h(px(5.0))
                .rounded_b(px(6.0))
                .bg(fg)
                .mb(px(2.0)),
        );
    }

    wrapper.child(
        div()
            .id(SharedString::from(id))
            .px_4()
            .py_2()
            .rounded(px(20.0))
            .bg(if active {
                theme::active_nav_tint()
            } else {
                gpui::rgba(0x00000000).into()
            })
            .text_color(fg)
            .text_sm()
            .font_weight(gpui::FontWeight::BOLD)
            .cursor_pointer()
            .hover(|s| s.bg(theme::active_nav_tint()))
            .on_click(move |_, _, cx| on_press(cx))
            .child(label),
    )
}

fn render_account_area(
    state_entity: Entity<AppState>,
    state: &AppState,
    fg: gpui::Hsla,
) -> gpui::Div {
    let logged_in = state.auth_user.is_some() || state.discord_user.is_some();

    if !logged_in {
        let se = state_entity.clone();
        return div().child(
            nier_button("nav-login-btn", "Sign In", ButtonVariant::Light, false)
                .rounded(px(999.0))
                .h(px(36.0))
                .on_click(move |_, _, cx| {
                    se.update(cx, |s, _| s.start_auth(AuthFlow::SignIn));
                }),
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

    let se_toggle = state_entity.clone();
    let mut container = div().relative().child(
        div()
            .id("nav-account-trigger")
            .px_3()
            .py(px(6.0))
            .rounded(px(20.0))
            .border_2()
            .border_color(fg)
            .text_color(fg)
            .text_sm()
            .font_weight(gpui::FontWeight::BOLD)
            .cursor_pointer()
            .hover(|s| s.bg(theme::active_nav_tint()))
            .flex()
            .items_center()
            .gap_2()
            .on_click(move |_, _, cx| {
                se_toggle.update(cx, |s, cx| {
                    s.show_account_menu = !s.show_account_menu;
                    cx.notify();
                });
            })
            .child(display_name)
            .child("▾"),
    );

    if state.show_account_menu {
        let mut menu = div()
            .absolute()
            .top(px(46.0))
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
            .shadow_lg();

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
            menu = menu.child(
                div()
                    .id("menu-profile")
                    .px_2()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .text_sm()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::nier_dark()).text_color(theme::nier_light()))
                    .on_click(move |_, _, cx| {
                        se_prof.update(cx, |s, cx| {
                            s.show_account_menu = false;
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
                    })
                    .child("Profile"),
            );

            let se_out = state_entity.clone();
            menu = menu.child(
                div()
                    .id("menu-logout")
                    .px_2()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .text_sm()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::danger_bg()).text_color(theme::white()))
                    .on_click(move |_, _, cx| {
                        se_out.update(cx, |s, cx| {
                            s.show_account_menu = false;
                            s.start_auth(AuthFlow::SignOut);
                            cx.notify();
                        });
                    })
                    .child("Logout"),
            );
        } else {
            let se_in = state_entity.clone();
            menu = menu.child(
                div()
                    .id("menu-login")
                    .px_2()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .text_sm()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::nier_dark()).text_color(theme::nier_light()))
                    .on_click(move |_, _, cx| {
                        se_in.update(cx, |s, cx| {
                            s.show_account_menu = false;
                            s.start_auth(AuthFlow::SignIn);
                            cx.notify();
                        });
                    })
                    .child("Login"),
            );

            if state.discord_user.is_some() {
                let se_disc = state_entity.clone();
                menu = menu.child(
                    div()
                        .id("menu-login-discord")
                        .px_2()
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .text_sm()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::nier_dark()).text_color(theme::nier_light()))
                        .on_click(move |_, _, cx| {
                            se_disc.update(cx, |s, cx| {
                                s.show_account_menu = false;
                                s.start_auth(AuthFlow::SignInDiscord);
                                cx.notify();
                            });
                        })
                        .child("Login with Discord"),
                );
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
                                .child(format!("{dname} (@{})", d.user.username)),
                        )
                        .child(role_badges(
                            d.has_patreon_role,
                            d.has_developer_role,
                            d.has_moderator_role,
                            true,
                        )),
                );
        }

        container = container.child(menu);
    }

    container
}

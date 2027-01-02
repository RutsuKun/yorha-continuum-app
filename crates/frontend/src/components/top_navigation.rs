use crate::components as ui;
use crate::hot_bridge::UiCallback;
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    deferred, div, img, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, Hsla,
    MouseButton, ObjectFit, SharedString, SharedUri, Window, WindowControlArea,
};
use hot_ui::{HotAction, HotValue};
use yc_shared::{is_nexus_mods_build, AuthFlow, OsType};

#[derive(Clone, Debug, HotValue)]
pub struct TopNavProps {
    pub is_macos: bool,
    pub use_native_windows_controls: bool,
    pub is_nexus: bool,
    pub current_tab: String,
    pub current_sub: String,
    pub hovered_id: Option<String>,
    pub has_installed_mods: bool,
    pub has_videos: bool,
    pub logged_in: bool,
    pub has_auth_user: bool,
    pub has_discord_user: bool,
    pub display_name: String,
    pub initials: String,
    pub avatar_src: Option<String>,
    pub has_patreon_role: bool,
    pub has_developer_role: bool,
    pub has_moderator_role: bool,
    pub discord_display_name: String,
    pub discord_username: String,
    pub show_account_menu: bool,
    pub window_corners: theme::WindowCornerRadii,
}

#[derive(Clone, Debug, HotAction)]
pub enum TopNavAction {
    SetTab(String),
    SetSubTab(String),
    BackFromMod,
    Hover(String, bool),
    MinimizeWindow,
    CloseWindow,
    StartWindowMove,
    StartAuthSignIn,
    StartAuthSignInDiscord,
    StartAuthSignOut,
    ToggleAccountMenu,
    OpenProfileModal,
}

fn static_nav_id(id: &str) -> Option<&'static str> {
    match id {
        "nav-leaderboard" => Some("nav-leaderboard"),
        "nav-matches" => Some("nav-matches"),
        "nav-stats" => Some("nav-stats"),
        "nav-mod-home" => Some("nav-mod-home"),
        "nav-mod-ranked" => Some("nav-mod-ranked"),
        "nav-mod-videos" => Some("nav-mod-videos"),
        "nav-mod-settings" => Some("nav-mod-settings"),
        "nav-mod-troubleshooting" => Some("nav-mod-troubleshooting"),
        "nav-nexus-mod" => Some("nav-nexus-mod"),
        "nav-browse" => Some("nav-browse"),
        "nav-library" => Some("nav-library"),
        "nav-settings" => Some("nav-settings"),
        "nav-troubleshooting" => Some("nav-troubleshooting"),
        "nav-account-trigger" => Some("nav-account-trigger"),
        "menu-profile" => Some("menu-profile"),
        "menu-logout" => Some("menu-logout"),
        "menu-login" => Some("menu-login"),
        "menu-login-discord" => Some("menu-login-discord"),
        _ => None,
    }
}

pub fn render_top_navigation(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let props = {
        let state = state_entity.read(cx);
        let os = state.bridge.os_type();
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
            .unwrap_or_else(|| i18n::tr().account_default.to_string());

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

        let initials: String = display_name
            .chars()
            .take(2)
            .collect::<String>()
            .to_uppercase();

        let (has_patreon_role, has_developer_role, has_moderator_role, discord_display_name, discord_username) =
            if let Some(d) = &state.discord_user {
                (
                    d.has_patreon_role,
                    d.has_developer_role,
                    d.has_moderator_role,
                    d.user
                        .name
                        .clone()
                        .unwrap_or_else(|| d.user.username.clone()),
                    d.user.username.clone(),
                )
            } else {
                (false, false, false, String::new(), String::new())
            };

        TopNavProps {
            is_macos: os == OsType::Macos,
            use_native_windows_controls: theme::use_native_windows_controls(),
            is_nexus: is_nexus_mods_build(),
            current_tab: state.config.current_tab.clone(),
            current_sub: state.current_sub_tab.clone(),
            hovered_id: state.hovered_nav_id.map(|s| s.to_string()),
            has_installed_mods: !state.config.installed.mods.is_empty(),
            has_videos: state
                .current_manifest()
                .map(|m| !m.assets().videos.is_empty())
                .unwrap_or(false),
            logged_in: state.auth_user.is_some() || state.discord_user.is_some(),
            has_auth_user: state.auth_user.is_some(),
            has_discord_user: state.discord_user.is_some(),
            display_name,
            initials,
            avatar_src,
            has_patreon_role,
            has_developer_role,
            has_moderator_role,
            discord_display_name,
            discord_username,
            show_account_menu: state.show_account_menu,
            window_corners: theme::main_window_corner_radii(window),
        }
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: TopNavAction, window, cx| match action {
        TopNavAction::SetTab(tab) => {
            se.update(cx, |s, cx| s.set_current_tab(tab, cx));
        }
        TopNavAction::SetSubTab(sub) => {
            let static_sub: &'static str = match sub.as_str() {
                "leaderboard" => "leaderboard",
                "matches" => "matches",
                "stats" => "stats",
                "videos" => "videos",
                "settings" => "settings",
                "troubleshooting" => "troubleshooting",
                _ => "mod",
            };
            se.update(cx, |s, cx| s.set_current_sub_tab(static_sub, cx));
        }
        TopNavAction::BackFromMod => {
            se.update(cx, |s, cx| {
                s.navigate_back_from_mod(cx);
            });
        }
        TopNavAction::Hover(id, is_hovered) => {
            let Some(sid) = static_nav_id(&id) else {
                return;
            };
            se.update(cx, |s, cx| {
                if is_hovered {
                    if s.hovered_nav_id != Some(sid) {
                        s.hovered_nav_id = Some(sid);
                        cx.notify();
                    }
                } else if s.hovered_nav_id == Some(sid) {
                    s.hovered_nav_id = None;
                    cx.notify();
                }
            });
        }
        TopNavAction::MinimizeWindow => {
            window.minimize_window();
        }
        TopNavAction::CloseWindow => {
            crate::screens::main_screen::close_main_window_when_saved(
                se.clone(),
                window,
                true,
                cx,
            );
        }
        TopNavAction::StartWindowMove => {
            #[cfg(target_os = "linux")]
            window.start_window_move();
        }
        TopNavAction::StartAuthSignIn => {
            se.update(cx, |s, cx| {
                s.show_account_menu = false;
                s.hovered_nav_id = None;
                s.start_auth(AuthFlow::SignIn);
                cx.notify();
            });
        }
        TopNavAction::StartAuthSignInDiscord => {
            se.update(cx, |s, cx| {
                s.show_account_menu = false;
                s.hovered_nav_id = None;
                s.start_auth(AuthFlow::SignInDiscord);
                cx.notify();
            });
        }
        TopNavAction::StartAuthSignOut => {
            se.update(cx, |s, cx| {
                s.show_account_menu = false;
                s.hovered_nav_id = None;
                s.start_auth(AuthFlow::SignOut);
                cx.notify();
            });
        }
        TopNavAction::ToggleAccountMenu => {
            se.update(cx, |s, cx| {
                s.show_account_menu = !s.show_account_menu;
                if !s.show_account_menu {
                    s.hovered_nav_id = None;
                }
                cx.notify();
            });
        }
        TopNavAction::OpenProfileModal => {
            se.update(cx, |s, cx| {
                s.show_account_menu = false;
                s.hovered_nav_id = None;
                s.profile_name_draft = s
                    .auth_user
                    .as_ref()
                    .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
                    .unwrap_or_default();
                s.profile_avatar_draft = s.auth_user.as_ref().and_then(|u| u.picture.clone());
                s.profile_pending_avatar_path = None;
                s.show_profile_modal = true;
                cx.notify();
            });
        }
    });

    render_top_navigation_view(&props, on_action, window, cx)
}

#[hot_ui::hot_ui]
pub fn render_top_navigation_view(
    props: &TopNavProps,
    on_action: UiCallback<TopNavAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);
    let t = i18n::tr();

    let is_mod_tab = props.current_tab.starts_with("mod-");
    let is_nao_pvp = props.current_tab == "mod-nao-pvp";
    let is_ranked_sub = is_mod_tab
        && is_nao_pvp
        && (props.current_sub == "leaderboard"
            || props.current_sub == "matches"
            || props.current_sub == "stats");

    let nav_bg = theme::top_nav_bg();
    let nav_fg = theme::top_nav_fg();

    let mut nav_items = div().flex().items_center().gap(px(8.0)).px(px(8.0));

    if is_ranked_sub {
        nav_items = nav_items.child(nav_back_btn(
            "nav-back-ranked",
            nav_fg,
            TopNavAction::SetSubTab("mod".to_string()),
            on_action.clone(),
        ));

        for (id, icon, label, sub) in [
            ("nav-leaderboard", "icons/trophy.svg", t.nav_leaderboard, "leaderboard"),
            ("nav-matches", "icons/swords.svg", t.nav_matches, "matches"),
            ("nav-stats", "icons/chart-bar.svg", t.nav_stats, "stats"),
        ] {
            let active = props.current_sub == sub;
            let hovered = is_hovered_id(&props.hovered_id, id);
            nav_items = nav_items.child(nav_btn(
                id,
                icon,
                label,
                active,
                hovered,
                nav_fg,
                TopNavAction::SetSubTab(sub.to_string()),
                on_action.clone(),
            ));
        }
    } else if is_mod_tab {
        if !props.is_nexus {
            nav_items = nav_items.child(nav_back_btn(
                "nav-back-mod",
                nav_fg,
                TopNavAction::BackFromMod,
                on_action.clone(),
            ));
        }

        nav_items = nav_items.child(nav_btn(
            "nav-mod-home",
            "icons/home.svg",
            t.nav_mod,
            props.current_sub == "mod",
            is_hovered_id(&props.hovered_id, "nav-mod-home"),
            nav_fg,
            TopNavAction::SetSubTab("mod".to_string()),
            on_action.clone(),
        ));

        if is_nao_pvp {
            nav_items = nav_items.child(nav_btn(
                "nav-mod-ranked",
                "icons/trophy.svg",
                t.nav_ranked,
                false,
                is_hovered_id(&props.hovered_id, "nav-mod-ranked"),
                nav_fg,
                TopNavAction::SetSubTab("leaderboard".to_string()),
                on_action.clone(),
            ));
        }

        if props.has_videos {
            nav_items = nav_items.child(nav_btn(
                "nav-mod-videos",
                "icons/video.svg",
                t.nav_videos,
                props.current_sub == "videos",
                is_hovered_id(&props.hovered_id, "nav-mod-videos"),
                nav_fg,
                TopNavAction::SetSubTab("videos".to_string()),
                on_action.clone(),
            ));
        }

        nav_items = nav_items.child(nav_btn(
            "nav-mod-settings",
            "icons/settings.svg",
            t.nav_settings,
            props.current_sub == "settings",
            is_hovered_id(&props.hovered_id, "nav-mod-settings"),
            nav_fg,
            TopNavAction::SetSubTab("settings".to_string()),
            on_action.clone(),
        ));

        nav_items = nav_items.child(nav_btn(
            "nav-mod-troubleshooting",
            "icons/alert-square-rounded.svg",
            t.nav_troubleshooting,
            props.current_sub == "troubleshooting",
            is_hovered_id(&props.hovered_id, "nav-mod-troubleshooting"),
            nav_fg,
            TopNavAction::SetSubTab("troubleshooting".to_string()),
            on_action.clone(),
        ));
    } else {
        if props.is_nexus {
            nav_items = nav_items.child(nav_btn(
                "nav-nexus-mod",
                "icons/home.svg",
                t.nav_mod,
                props.current_tab == "mod-nao-pvp",
                is_hovered_id(&props.hovered_id, "nav-nexus-mod"),
                nav_fg,
                TopNavAction::SetTab("mod-nao-pvp".to_string()),
                on_action.clone(),
            ));
        } else {
            nav_items = nav_items.child(nav_btn(
                "nav-library",
                "icons/books.svg",
                t.nav_library,
                props.current_tab == "library",
                is_hovered_id(&props.hovered_id, "nav-library"),
                nav_fg,
                TopNavAction::SetTab("library".to_string()),
                on_action.clone(),
            ));
            nav_items = nav_items.child(nav_btn(
                "nav-browse",
                "icons/layout-grid.svg",
                t.nav_browse,
                props.current_tab == "browse",
                is_hovered_id(&props.hovered_id, "nav-browse"),
                nav_fg,
                TopNavAction::SetTab("browse".to_string()),
                on_action.clone(),
            ));
        }

        nav_items = nav_items.child(nav_btn(
            "nav-settings",
            "icons/settings.svg",
            t.nav_settings,
            props.current_tab == "settings",
            is_hovered_id(&props.hovered_id, "nav-settings"),
            nav_fg,
            TopNavAction::SetTab("settings".to_string()),
            on_action.clone(),
        ));

        nav_items = nav_items.child(nav_btn(
            "nav-troubleshooting",
            "icons/alert-square-rounded.svg",
            t.nav_troubleshooting,
            props.current_tab == "troubleshooting",
            is_hovered_id(&props.hovered_id, "nav-troubleshooting"),
            nav_fg,
            TopNavAction::SetTab("troubleshooting".to_string()),
            on_action.clone(),
        ));
    }

    let account_section = render_account_area(props, nav_fg, on_action.clone());

    let mut right_controls = div()
        .h_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(account_section);

    if !props.is_macos {
        if props.use_native_windows_controls {
            right_controls = right_controls.child(
                deferred(
                    div()
                        .h_full()
                        .flex()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(windows_native_control_btn(
                            "win-native-minimize",
                            "icons/win-minimize.svg",
                            nav_fg,
                            false,
                            TopNavAction::MinimizeWindow,
                            on_action.clone(),
                        ))
                        .child(windows_native_control_btn(
                            "win-native-close",
                            "icons/win-close.svg",
                            nav_fg,
                            true,
                            TopNavAction::CloseWindow,
                            on_action.clone(),
                        )),
                )
                .with_priority(50),
            );
        } else {
            right_controls = right_controls.child(
                deferred(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(window_control_btn(
                            "win-minimize",
                            "icons/minimize.svg",
                            TopNavAction::MinimizeWindow,
                            on_action.clone(),
                        ))
                        .child(window_control_btn(
                            "win-close",
                            "icons/x.svg",
                            TopNavAction::CloseWindow,
                            on_action.clone(),
                        )),
                )
                .with_priority(50),
            );
        }
    }

    let cb_drag_icon = on_action.clone();
    let cb_drag_spacer = on_action.clone();

    div()
        .w_full()
        .h(px(theme::TOP_NAV_HEIGHT))
        .rounded_tl(px(props.window_corners.top_left))
        .rounded_tr(px(props.window_corners.top_right))
        .bg(nav_bg)
        .pl(px(if props.is_macos {
            theme::MACOS_TRAFFIC_LIGHT_SAFE_AREA
        } else {
            10.0
        }))
        .pr(px(if props.use_native_windows_controls {
            0.0
        } else {
            14.0
        }))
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
                .when(!cfg!(target_os = "linux"), |el| {
                    el.window_control_area(WindowControlArea::Drag)
                })
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    if event.click_count == 1 {
                        cb_drag_icon.emit(TopNavAction::StartWindowMove, window, cx);
                    }
                })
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
                .when(!cfg!(target_os = "linux"), |el| {
                    el.window_control_area(WindowControlArea::Drag)
                })
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    if event.click_count == 1 {
                        cb_drag_spacer.emit(TopNavAction::StartWindowMove, window, cx);
                    }
                }),
        )
        .child(right_controls)
        .into_any_element()
}

fn is_hovered_id(hovered: &Option<String>, id: &str) -> bool {
    match hovered {
        Some(h) => h == id,
        None => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn nav_btn(
    id: &str,
    icon_path: &str,
    label: &str,
    active: bool,
    hovered: bool,
    fg: Hsla,
    action: TopNavAction,
    on_action: UiCallback<TopNavAction>,
) -> AnyElement {
    let is_inverted = !active && hovered;
    let effective_bg: Hsla = if active {
        theme::active_nav_tint()
    } else if is_inverted {
        theme::nier_light()
    } else {
        rgba(0x00000000).into()
    };
    let effective_fg = if is_inverted { theme::nier_dark() } else { fg };

    let id_hover = id.to_string();
    let cb_hover = on_action.clone();
    let btn = div()
        .id(SharedString::from(id.to_string()))
        .h(px(32.0))
        .px(px(12.0))
        .rounded(px(16.0))
        .text_color(effective_fg)
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(6.0))
        .on_hover(move |is_hovered, window, cx| {
            cb_hover.emit(TopNavAction::Hover(id_hover.clone(), *is_hovered), window, cx);
        })
        .on_click(move |_, window, cx| {
            on_action.emit(action.clone(), window, cx);
        })
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(effective_fg),
        )
        .child(label.to_string());

    ui::animated_color_transition(
        SharedString::from(format!("nav-bg-{id}")),
        effective_bg,
        16.0,
        btn.into_any_element(),
    )
}

fn nav_back_btn(
    id: &str,
    fg: Hsla,
    action: TopNavAction,
    on_action: UiCallback<TopNavAction>,
) -> AnyElement {
    let id_str = SharedString::from(id.to_string());
    let btn = div()
        .id(id_str.clone())
        .group(id_str.clone())
        .w(px(32.0))
        .h(px(32.0))
        .rounded_full()
        .border_2()
        .border_color(fg)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            on_action.emit(action.clone(), window, cx);
        })
        .child(
            svg()
                .path("icons/chevron-left.svg")
                .size(px(16.0))
                .text_color(fg)
                .group_hover(id_str, |s| s.text_color(theme::nier_dark())),
        );

    ui::animated_hover_surface(
        SharedString::from(format!("nav-back-bg-{id}")),
        rgba(0x00000000).into(),
        theme::nier_light(),
        999.0,
        btn.into_any_element(),
    )
}

fn windows_native_control_btn(
    id: &str,
    icon_path: &str,
    fg: Hsla,
    is_close: bool,
    action: TopNavAction,
    on_action: UiCallback<TopNavAction>,
) -> gpui::Stateful<gpui::Div> {
    let hover_bg: Hsla = if is_close {
        rgba(0xc42b1cff).into()
    } else {
        rgba(0xffffff1a).into()
    };
    let active_bg: Hsla = if is_close {
        rgba(0xb22719ff).into()
    } else {
        rgba(0xffffff10).into()
    };
    let id_str = SharedString::from(id.to_string());

    div()
        .id(id_str.clone())
        .group(id_str.clone())
        .w(px(46.0))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_default()
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .on_click(move |_, window, cx| {
            on_action.emit(action.clone(), window, cx);
        })
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(10.0))
                .text_color(fg)
                .when(is_close, |el| {
                    el.group_hover(id_str, |s| s.text_color(theme::white()))
                }),
        )
}

fn window_control_btn(
    id: &str,
    icon_path: &str,
    action: TopNavAction,
    on_action: UiCallback<TopNavAction>,
) -> gpui::Stateful<gpui::Div> {
    let id_str = SharedString::from(id.to_string());
    div()
        .id(id_str.clone())
        .group(id_str.clone())
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(8.0))
        .bg(theme::nier_light())
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(theme::nier_dark()))
        .on_click(move |_, window, cx| {
            on_action.emit(action.clone(), window, cx);
        })
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(18.0))
                .text_color(theme::nier_dark())
                .group_hover(id_str, |s| s.text_color(theme::nier_light())),
        )
}

#[allow(clippy::too_many_arguments)]
fn dropdown_menu_item(
    id: &str,
    icon_path: &str,
    label: &str,
    hovered: bool,
    danger: bool,
    action: TopNavAction,
    on_action: UiCallback<TopNavAction>,
) -> AnyElement {
    let (bg, fg): (Hsla, Hsla) = if hovered {
        if danger {
            (theme::danger_bg(), theme::white())
        } else {
            (theme::nier_dark(), theme::nier_light())
        }
    } else {
        (rgba(0x00000000).into(), theme::nier_dark())
    };

    let id_hover = id.to_string();
    let cb_hover = on_action.clone();
    let item = div()
        .id(SharedString::from(id.to_string()))
        .px_2()
        .py(px(6.0))
        .rounded(px(6.0))
        .text_color(fg)
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(6.0))
        .on_hover(move |is_hovered, window, cx| {
            cb_hover.emit(TopNavAction::Hover(id_hover.clone(), *is_hovered), window, cx);
        })
        .on_click(move |_, window, cx| {
            on_action.emit(action.clone(), window, cx);
        })
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(14.0))
                .flex_shrink_0()
                .text_color(fg),
        )
        .child(label.to_string());

    ui::animated_color_transition(
        SharedString::from(format!("nav-menu-bg-{id}")),
        bg,
        6.0,
        item.into_any_element(),
    )
}

fn render_account_area(
    props: &TopNavProps,
    fg: Hsla,
    on_action: UiCallback<TopNavAction>,
) -> gpui::Div {
    if !props.logged_in {
        let cb = on_action.clone();
        let login_btn = div()
            .id("nav-login-btn")
            .group("nav-login-btn")
            .w(px(40.0))
            .h(px(32.0))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                cb.emit(TopNavAction::StartAuthSignIn, window, cx);
            })
            .child(
                svg()
                    .path("icons/key.svg")
                    .size(px(16.0))
                    .text_color(theme::nier_dark())
                    .group_hover("nav-login-btn", |s| s.text_color(theme::nier_light())),
            );
        return div().child(ui::animated_hover_surface(
            "nav-login-btn-bg",
            theme::nier_light(),
            theme::nier_dark(),
            999.0,
            login_btn.into_any_element(),
        ));
    }

    let avatar_inner = div()
        .size(px(28.0))
        .rounded_full()
        .overflow_hidden()
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .child(if let Some(url) = &props.avatar_src {
            img(SharedUri::from(url.clone()))
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(props.initials.clone())
                .into_any_element()
        });

    let mut avatar_wrapper = div()
        .relative()
        .size(px(28.0))
        .flex_shrink_0()
        .child(avatar_inner);

    if props.has_patreon_role {
        avatar_wrapper = avatar_wrapper.child(role_avatar_pill(
            "icons/crown.svg",
            theme::supporter_badge_bg(),
            rgba(0xfefce8ff).into(),
        ));
    } else if props.has_developer_role {
        avatar_wrapper = avatar_wrapper.child(role_avatar_pill(
            "icons/code.svg",
            theme::nier_dark(),
            theme::nier_light(),
        ));
    } else if props.has_moderator_role {
        avatar_wrapper = avatar_wrapper.child(role_avatar_pill(
            "icons/shield.svg",
            theme::moderator_badge_bg(),
            rgba(0xecfdf5ff).into(),
        ));
    }

    let account_hovered = is_hovered_id(&props.hovered_id, "nav-account-trigger");
    let account_bg: Hsla = if account_hovered {
        theme::nier_light()
    } else {
        rgba(0x00000000).into()
    };
    let account_fg = if account_hovered {
        theme::nier_dark()
    } else {
        fg
    };

    let cb_hover = on_action.clone();
    let cb_toggle = on_action.clone();
    let account_trigger = div()
        .id("nav-account-trigger")
        .h(px(32.0))
        .pl_0()
        .pr(px(12.0))
        .rounded(px(16.0))
        .border_2()
        .border_color(fg)
        .text_color(account_fg)
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(6.0))
        .on_hover(move |is_hovered, window, cx| {
            cb_hover.emit(
                TopNavAction::Hover("nav-account-trigger".to_string(), *is_hovered),
                window,
                cx,
            );
        })
        .on_click(move |_, window, cx| {
            cb_toggle.emit(TopNavAction::ToggleAccountMenu, window, cx);
        })
        .child(avatar_wrapper)
        .child(props.display_name.clone());

    let mut container = div().relative().child(ui::animated_color_transition(
        "nav-account-trigger-bg",
        account_bg,
        16.0,
        account_trigger.into_any_element(),
    ));

    if props.show_account_menu {
        let t = i18n::tr();
        let mut menu = div()
            .id("nav-account-dropdown")
            .w_full()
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
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_card_desc())
                .child(t.account_yorha),
        );

        if props.has_auth_user {
            menu = menu.child(dropdown_menu_item(
                "menu-profile",
                "icons/user.svg",
                t.account_profile,
                is_hovered_id(&props.hovered_id, "menu-profile"),
                false,
                TopNavAction::OpenProfileModal,
                on_action.clone(),
            ));

            menu = menu.child(dropdown_menu_item(
                "menu-logout",
                "icons/logout.svg",
                t.account_logout,
                is_hovered_id(&props.hovered_id, "menu-logout"),
                true,
                TopNavAction::StartAuthSignOut,
                on_action.clone(),
            ));
        } else {
            menu = menu.child(dropdown_menu_item(
                "menu-login",
                "icons/key.svg",
                t.account_login,
                is_hovered_id(&props.hovered_id, "menu-login"),
                false,
                TopNavAction::StartAuthSignIn,
                on_action.clone(),
            ));

            if props.has_discord_user {
                menu = menu.child(dropdown_menu_item(
                    "menu-login-discord",
                    "icons/brand-discord.svg",
                    t.account_login_discord,
                    is_hovered_id(&props.hovered_id, "menu-login-discord"),
                    false,
                    TopNavAction::StartAuthSignInDiscord,
                    on_action.clone(),
                ));
            }
        }

        if props.has_discord_user {
            menu = menu
                .child(div().h(px(1.0)).bg(rgba(0x4e4b4233)).my_1())
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::nier_card_desc())
                        .child(t.account_discord),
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
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!(
                                    "{} ({})",
                                    props.discord_display_name, props.discord_username
                                )),
                        )
                        .child(ui::role_badges(
                            props.has_patreon_role,
                            props.has_developer_role,
                            props.has_moderator_role,
                            true,
                        )),
                );
        }

        container = container.child(
            deferred(
                div()
                    .absolute()
                    .top(px(38.0))
                    .right_0()
                    .w(px(230.0))
                    .child(ui::animated_dropdown(
                        "nav-account-dropdown-anim",
                        menu.into_any_element(),
                    )),
            )
            .with_priority(10),
        );
    }

    container
}

fn role_avatar_pill(icon_path: &str, badge_bg: Hsla, badge_fg: Hsla) -> gpui::Div {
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
                .path(SharedString::from(icon_path.to_string()))
                .size(px(9.0))
                .text_color(badge_fg),
        )
}

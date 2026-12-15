use crate::components::ui::{modal_shell, nier_chip, role_badges};
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, img, prelude::*, px, svg, Entity, Hsla, KeyDownEvent, MouseButton, ObjectFit,
    SharedString, SharedUri, Window,
};

pub fn render_modals(
    state_entity: Entity<AppState>,
    state: &AppState,
    window: &Window,
) -> Option<gpui::Div> {
    let hovered_btn = state.hovered_mod_btn_id.as_deref();

    // 1. Initialization / Migration modal (non-dismissable)
    if let Some(msg) = &state.initialization_message {
        let body = div()
            .py_4()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(div().text_sm().child(msg.clone()))
            .into_any_element();
        return Some(modal_shell(
            Some("icons/settings.svg"),
            "Initializing",
            None,
            380.0,
            body,
            None,
            None,
        ));
    }

    // 2. Wine Selection Modal
    if state.show_wine_modal {
        let mut list = div().flex().flex_col().gap_2();
        for (idx, cand) in state.wine_candidates.iter().enumerate() {
            let is_active = state.config.wine_path == cand.path;
            let se = state_entity.clone();
            let chosen_path = cand.path.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("wine-cand-{idx}")))
                    .p_3()
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(if is_active {
                        theme::nier_dark()
                    } else {
                        gpui::rgba(0x4e4b4233).into()
                    })
                    .bg(if is_active {
                        gpui::rgba(0x4e4b4226)
                    } else {
                        gpui::rgba(0x4e4b420d)
                    })
                    .text_color(theme::nier_dark())
                    .cursor_pointer()
                    .hover(|s| s.bg(gpui::rgba(0x4e4b421a)))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .on_click(move |_, _, cx| {
                        se.update(cx, |s, cx| {
                            s.config.wine_path = chosen_path.clone();
                            s.save_config();
                            s.refresh_wine_info();
                            s.show_wine_modal = false;
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_sm()
                                    .child(cand.label.clone()),
                            )
                            .child(nier_chip(
                                cand.source.label(),
                                theme::nier_dark(),
                                theme::nier_light(),
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(gpui::rgba(0x4e4b42b3))
                            .child(cand.path.clone().unwrap_or_else(|| "System default".to_string())),
                    ),
            );
        }

        let se_cancel = state_entity.clone();
        let se_close = state_entity.clone();
        let footer = modal_button(
            state_entity.clone(),
            "wine-modal-cancel",
            None,
            "Cancel",
            false,
            false,
            hovered_btn == Some("wine-modal-cancel"),
            move |cx| {
                se_cancel.update(cx, |s, cx| {
                    s.show_wine_modal = false;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                });
            },
        )
        .into_any_element();

        return Some(modal_shell(
            Some("icons/terminal-2.svg"),
            "Select Wine Runtime",
            Some("Multiple Wine runtimes were detected. Please select which runtime you would like to use:".into()),
            560.0,
            list.into_any_element(),
            Some(footer),
            Some(Box::new(move |_, _, cx| {
                se_close.update(cx, |s, cx| {
                    s.show_wine_modal = false;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                });
            })),
        ));
    }

    // 3. Profile Manage Modal
    if state.show_profile_modal {
        let username = state
            .auth_user
            .as_ref()
            .and_then(|u| u.username.clone());
        let original_name = state
            .auth_user
            .as_ref()
            .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
            .unwrap_or_default();
        let original_avatar = state
            .auth_user
            .as_ref()
            .and_then(|u| u.picture.clone());

        let draft_name_trimmed = state.profile_name_draft.trim();
        let display_name = if !draft_name_trimmed.is_empty() {
            draft_name_trimmed.to_string()
        } else if !original_name.is_empty() {
            original_name.clone()
        } else {
            "YoRHa User".to_string()
        };

        let avatar_src = state
            .profile_avatar_draft
            .as_ref()
            .filter(|s| !s.trim().is_empty())
            .cloned()
            .or_else(|| original_avatar.clone().filter(|s| !s.trim().is_empty()));

        let has_changes = state.profile_name_draft.trim() != original_name.trim()
            || state.profile_avatar_draft != original_avatar;

        let (has_p, has_d, has_m) = state
            .discord_user
            .as_ref()
            .map(|d| (d.has_patreon_role, d.has_developer_role, d.has_moderator_role))
            .unwrap_or((false, false, false));

        let initials: String = display_name.chars().take(2).collect::<String>().to_uppercase();

        let avatar_inner = div()
            .size(px(52.0))
            .rounded_full()
            .overflow_hidden()
            .border_2()
            .border_color(gpui::rgba(0x4e4b4240))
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
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme::nier_light())
                    .child(initials)
                    .into_any_element()
            });

        let role_avatar_badge = if has_p {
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

        let mut avatar_wrapper = div()
            .relative()
            .size(px(52.0))
            .flex_shrink_0()
            .child(avatar_inner);

        if let Some((badge_icon, badge_bg, badge_fg)) = role_avatar_badge {
            avatar_wrapper = avatar_wrapper.child(
                div()
                    .absolute()
                    .right_0()
                    .bottom_0()
                    .size(px(18.0))
                    .rounded_full()
                    .bg(badge_bg)
                    .shadow_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg().path(badge_icon).size(px(12.0)).text_color(badge_fg)),
            );
        }

        let mut preview = div()
            .p(px(14.0))
            .rounded(px(12.0))
            .bg(gpui::rgba(0x4e4b421a))
            .border_1()
            .border_color(gpui::rgba(0x4e4b4226))
            .flex()
            .items_center()
            .gap(px(14.0))
            .child(avatar_wrapper)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_sm()
                            .text_color(theme::nier_dark())
                            .child(display_name),
                    )
                    .when_some(username.clone(), |el, uname| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(gpui::rgba(0x4e4b42a6))
                                .child(format!("@{uname}")),
                        )
                    })
                    .child(div().mt_1().child(role_badges(has_p, has_d, has_m, true))),
            );

        if let Some(d) = &state.discord_user {
            let dname = d
                .user
                .name
                .clone()
                .unwrap_or_else(|| d.user.username.clone());
            let davatar = d.user.avatar.clone();
            let se_use_disc = state_entity.clone();
            preview = preview.child(
                modal_button(
                    state_entity.clone(),
                    "profile-use-discord",
                    Some("icons/brand-discord-filled.svg"),
                    "Use Discord",
                    false,
                    state.is_saving_profile,
                    hovered_btn == Some("profile-use-discord"),
                    move |cx| {
                        se_use_disc.update(cx, |s, cx| {
                            s.profile_name_draft = dname.clone();
                            s.profile_avatar_draft = davatar.clone();
                            cx.notify();
                        });
                    },
                )
                .h(px(32.0))
                .px(px(10.0))
                .text_xs(),
            );
        }

        // Interactive Display Name input
        let is_focused = state.profile_name_focus.is_focused(window);
        let focus_handle = state.profile_name_focus.clone();
        let se_key = state_entity.clone();
        let is_saving = state.is_saving_profile;
        let placeholder_text = username
            .clone()
            .unwrap_or_else(|| "Enter display name".to_string());

        let input_box = div()
            .id("profile-display-name-input")
            .track_focus(&state.profile_name_focus)
            .w_full()
            .h(px(40.0))
            .px_3()
            .rounded(px(8.0))
            .border_1()
            .border_color(if is_focused {
                theme::nier_dark()
            } else {
                gpui::rgba(0x4e4b424d).into()
            })
            .bg(gpui::rgba(0xffffffd9))
            .text_sm()
            .text_color(theme::nier_dark())
            .flex()
            .items_center()
            .when(!is_saving, |el| el.cursor_text())
            .when(is_saving, |el| el.opacity(0.6))
            .on_mouse_down(MouseButton::Left, move |_, win, cx| {
                if !is_saving {
                    win.focus(&focus_handle);
                }
                cx.stop_propagation();
            })
            .on_key_down(move |ev: &KeyDownEvent, _, cx| {
                if is_saving {
                    return;
                }
                let key = ev.keystroke.key.as_str();
                let ctrl_or_cmd = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
                match key {
                    "backspace" => {
                        se_key.update(cx, |s, cx| {
                            if ctrl_or_cmd {
                                s.profile_name_draft.clear();
                            } else {
                                s.profile_name_draft.pop();
                            }
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                    "escape" => {
                        se_key.update(cx, |s, cx| {
                            s.show_profile_modal = false;
                            s.hovered_mod_btn_id = None;
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                    "enter" => {
                        if has_changes {
                            se_key.update(cx, |s, cx| s.save_profile_changes(cx));
                        }
                        cx.stop_propagation();
                    }
                    "v" if ctrl_or_cmd => {
                        if let Some(item) = cx.read_from_clipboard() {
                            if let Some(text) = item.text() {
                                let cleaned: String = text
                                    .chars()
                                    .filter(|c| !c.is_control())
                                    .take(64)
                                    .collect();
                                if !cleaned.is_empty() {
                                    se_key.update(cx, |s, cx| {
                                        s.profile_name_draft.push_str(&cleaned);
                                        cx.notify();
                                    });
                                }
                            }
                        }
                        cx.stop_propagation();
                    }
                    _ => {
                        if !ctrl_or_cmd && !ev.keystroke.modifiers.alt {
                            if let Some(ch) = &ev.keystroke.key_char {
                                if !ch.chars().all(|c| c.is_control()) {
                                    let ch_owned = ch.clone();
                                    se_key.update(cx, |s, cx| {
                                        if s.profile_name_draft.chars().count() < 64 {
                                            s.profile_name_draft.push_str(&ch_owned);
                                            cx.notify();
                                        }
                                    });
                                    cx.stop_propagation();
                                }
                            }
                        }
                    }
                }
            })
            .child(if state.profile_name_draft.is_empty() && !is_focused {
                div()
                    .text_color(gpui::rgba(0x4e4b4280))
                    .child(placeholder_text)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .items_center()
                    .child(state.profile_name_draft.clone())
                    .when(is_focused, |el| {
                        el.child(
                            div()
                                .ml(px(1.0))
                                .w(px(1.5))
                                .h(px(16.0))
                                .bg(theme::nier_dark()),
                        )
                    })
                    .into_any_element()
            });

        let body = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(preview)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::nier_dark())
                            .child("DISPLAY NAME"),
                    )
                    .child(input_box)
                    .child(
                        div()
                            .text_xs()
                            .text_color(gpui::rgba(0x4e4b42b3))
                            .child("Overwrites your username in-game and on PvP leaderboards."),
                    ),
            )
            .into_any_element();

        let se_cancel = state_entity.clone();
        let se_save = state_entity.clone();
        let se_close = state_entity.clone();
        let save_disabled = state.is_saving_profile || !has_changes;
        let save_label = if state.is_saving_profile {
            "Saving..."
        } else {
            "Save Changes"
        };
        let footer = div()
            .flex()
            .items_center()
            .gap_2()
            .child(modal_button(
                state_entity.clone(),
                "profile-cancel",
                None,
                "Cancel",
                false,
                state.is_saving_profile,
                hovered_btn == Some("profile-cancel"),
                move |cx| {
                    se_cancel.update(cx, |s, cx| {
                        s.show_profile_modal = false;
                        s.hovered_mod_btn_id = None;
                        cx.notify();
                    });
                },
            ))
            .child(modal_button(
                state_entity.clone(),
                "profile-save",
                Some("icons/check.svg"),
                save_label,
                true,
                save_disabled,
                hovered_btn == Some("profile-save"),
                move |cx| {
                    se_save.update(cx, |s, cx| {
                        s.hovered_mod_btn_id = None;
                        s.save_profile_changes(cx);
                    });
                },
            ))
            .into_any_element();

        return Some(modal_shell(
            Some("icons/user-filled.svg"),
            "Profile Settings",
            Some("Customize how your YoRHa account appears in-game and on leaderboards.".into()),
            430.0,
            body,
            Some(footer),
            Some(Box::new(move |_, _, cx| {
                se_close.update(cx, |s, cx| {
                    if !s.is_saving_profile {
                        s.show_profile_modal = false;
                        s.hovered_mod_btn_id = None;
                        cx.notify();
                    }
                });
            })),
        ));
    }

    // 4. Manifest Info Modal (strips simple HTML tags for clean native rendering)
    if let Some((icon_path, title, html)) = &state.active_info_modal {
        let plain = strip_html_tags(html);
        let se_close = state_entity.clone();
        let se_ok = state_entity.clone();
        let body = div()
            .text_sm()
            .text_color(theme::nier_dark())
            .child(plain)
            .into_any_element();
        let footer = modal_button(
            state_entity.clone(),
            "info-modal-ok",
            None,
            "Close",
            true,
            false,
            hovered_btn == Some("info-modal-ok"),
            move |cx| {
                se_ok.update(cx, |s, cx| {
                    s.active_info_modal = None;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                });
            },
        )
        .into_any_element();

        return Some(modal_shell(
            Some(icon_path.unwrap_or("icons/info-circle.svg")),
            title.clone(),
            None,
            620.0,
            body,
            Some(footer),
            Some(Box::new(move |_, _, cx| {
                se_close.update(cx, |s, cx| {
                    s.active_info_modal = None;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                });
            })),
        ));
    }

    None
}

#[allow(clippy::too_many_arguments)]
fn modal_button(
    state_entity: Entity<AppState>,
    id: &'static str,
    icon_path: Option<&'static str>,
    label: &'static str,
    dark: bool,
    disabled: bool,
    hovered: bool,
    on_press: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let active_hover = hovered && !disabled;
    let (bg, fg, border): (Hsla, Hsla, Hsla) = match (dark, active_hover) {
        (true, false) => (theme::nier_dark(), theme::nier_light(), theme::nier_dark()),
        (true, true) => (
            theme::nier_dark_hover(),
            theme::nier_light(),
            theme::nier_dark(),
        ),
        (false, false) => (
            gpui::rgba(0x00000000).into(),
            theme::nier_dark(),
            gpui::rgba(0x4e4b424d).into(),
        ),
        (false, true) => (theme::nier_dark(), theme::nier_light(), theme::nier_dark()),
    };

    let se_hover = state_entity.clone();
    let mut btn = div()
        .id(SharedString::from(id))
        .h(px(34.0))
        .px_4()
        .rounded(px(8.0))
        .bg(bg)
        .text_color(fg)
        .border_1()
        .border_color(border)
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .when(disabled, |el| el.opacity(0.5))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .on_hover(move |is_hovered, _, cx| {
                    se_hover.update(cx, |s, cx| {
                        if *is_hovered {
                            if s.hovered_mod_btn_id.as_deref() != Some(id) {
                                s.hovered_mod_btn_id = Some(id.to_string());
                                cx.notify();
                            }
                        } else if s.hovered_mod_btn_id.as_deref() == Some(id) {
                            s.hovered_mod_btn_id = None;
                            cx.notify();
                        }
                    });
                })
                .on_click(move |_, _, cx| on_press(cx))
        });

    if let Some(path) = icon_path {
        btn = btn.child(svg().path(path).size(px(15.0)).flex_shrink_0().text_color(fg));
    }

    btn.child(label)
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

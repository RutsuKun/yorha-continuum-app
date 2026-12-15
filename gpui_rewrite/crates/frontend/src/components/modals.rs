use crate::components::ui::{modal_shell, nier_button, nier_chip, role_badges, ButtonVariant};
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, Entity, SharedString};

pub fn render_modals(state_entity: Entity<AppState>, state: &AppState) -> Option<gpui::Div> {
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
        return Some(modal_shell("Initializing", None, 380.0, body, None, None));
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
                    .bg(if is_active {
                        theme::nier_dark()
                    } else {
                        gpui::rgba(0x4e4b421a).into()
                    })
                    .text_color(if is_active {
                        theme::nier_light()
                    } else {
                        theme::nier_dark()
                    })
                    .cursor_pointer()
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
                            .child(cand.path.clone().unwrap_or_else(|| "System default".to_string())),
                    ),
            );
        }

        let se_cancel = state_entity.clone();
        let se_close = state_entity.clone();
        let footer = nier_button("wine-modal-cancel", "Cancel", ButtonVariant::Dark, false)
            .on_click(move |_, _, cx| {
                se_cancel.update(cx, |s, cx| {
                    s.show_wine_modal = false;
                    cx.notify();
                });
            })
            .into_any_element();

        return Some(modal_shell(
            "Select Wine Runtime",
            Some("Choose the compatibility runtime used to launch NieR:Automata".into()),
            560.0,
            list.into_any_element(),
            Some(footer),
            Some(Box::new(move |_, _, cx| {
                se_close.update(cx, |s, cx| {
                    s.show_wine_modal = false;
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
            .and_then(|u| u.username.clone())
            .unwrap_or_else(|| "user".to_string());
        let (has_p, has_d, has_m) = state
            .discord_user
            .as_ref()
            .map(|d| (d.has_patreon_role, d.has_developer_role, d.has_moderator_role))
            .unwrap_or((false, false, false));

        let se_use_disc = state_entity.clone();
        let mut preview = div()
            .p_3()
            .rounded(px(12.0))
            .bg(gpui::rgba(0x4e4b421a))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_base()
                            .child(state.profile_name_draft.clone()),
                    )
                    .child(div().text_xs().child(format!("@{username}")))
                    .child(role_badges(has_p, has_d, has_m, true)),
            );

        if let Some(d) = &state.discord_user {
            let dname = d
                .user
                .name
                .clone()
                .unwrap_or_else(|| d.user.username.clone());
            let davatar = d.user.avatar.clone();
            preview = preview.child(
                nier_button("profile-use-discord", "Use Discord", ButtonVariant::Dark, false)
                    .py(px(5.0))
                    .px_3()
                    .text_xs()
                    .on_click(move |_, _, cx| {
                        se_use_disc.update(cx, |s, cx| {
                            s.profile_name_draft = dname.clone();
                            s.profile_avatar_draft = davatar.clone();
                            cx.notify();
                        });
                    }),
            );
        }

        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(preview)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("Display Name"),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(theme::nier_dark())
                            .bg(theme::white())
                            .text_sm()
                            .child(if state.profile_name_draft.is_empty() {
                                "(Click Use Discord or manage in YoRHa Account)".to_string()
                            } else {
                                state.profile_name_draft.clone()
                            }),
                    ),
            )
            .into_any_element();

        let se_cancel = state_entity.clone();
        let se_save = state_entity.clone();
        let se_close = state_entity.clone();
        let footer = div()
            .flex()
            .gap_2()
            .child(
                nier_button("profile-cancel", "Cancel", ButtonVariant::Light, false).on_click(
                    move |_, _, cx| {
                        se_cancel.update(cx, |s, cx| {
                            s.show_profile_modal = false;
                            cx.notify();
                        });
                    },
                ),
            )
            .child(
                nier_button("profile-save", "Save Changes", ButtonVariant::Dark, false).on_click(
                    move |_, _, cx| {
                        se_save.update(cx, |s, cx| s.save_profile_changes(cx));
                    },
                ),
            )
            .into_any_element();

        return Some(modal_shell(
            "Profile Settings",
            None,
            440.0,
            body,
            Some(footer),
            Some(Box::new(move |_, _, cx| {
                se_close.update(cx, |s, cx| {
                    s.show_profile_modal = false;
                    cx.notify();
                });
            })),
        ));
    }

    // 4. Manifest Info Modal (strips simple HTML tags for clean native rendering)
    if let Some((title, html)) = &state.active_info_modal {
        let plain = strip_html_tags(html);
        let se_close = state_entity.clone();
        let se_ok = state_entity.clone();
        let body = div()
            .text_sm()
            .text_color(theme::nier_dark())
            .child(plain)
            .into_any_element();
        let footer = nier_button("info-modal-ok", "Close", ButtonVariant::Dark, false)
            .on_click(move |_, _, cx| {
                se_ok.update(cx, |s, cx| {
                    s.active_info_modal = None;
                    cx.notify();
                });
            })
            .into_any_element();

        return Some(modal_shell(
            title.clone(),
            None,
            620.0,
            body,
            Some(footer),
            Some(Box::new(move |_, _, cx| {
                se_close.update(cx, |s, cx| {
                    s.active_info_modal = None;
                    cx.notify();
                });
            })),
        ));
    }

    None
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

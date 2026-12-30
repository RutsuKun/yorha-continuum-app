use super::base::{is_hovered, modal_base, modal_button, modal_button_sized, set_hovered_btn};
use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, img, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, Hsla, KeyDownEvent,
    MouseButton, ObjectFit, SharedString, SharedUri, Window,
};
use hot_ui::{HotAction, HotValue};

#[derive(Clone, Debug, HotValue)]
pub struct ProfileModalProps {
    pub display_name: String,
    pub username: Option<String>,
    pub avatar_src: Option<String>,
    pub pending_avatar_path: Option<String>,
    pub pending_avatar_name: Option<String>,
    pub initials: String,
    pub has_patreon: bool,
    pub has_developer: bool,
    pub has_moderator: bool,
    pub has_discord: bool,
    pub is_saving: bool,
    pub has_changes: bool,
    pub hovered_btn: Option<String>,
}

#[derive(Clone, Debug, HotAction)]
pub enum ProfileModalAction {
    PickProfileAvatar,
    HoverBtn(String, bool),
}

pub fn render(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (props, mut slots) = {
        let state = state_entity.read(cx);
        let hovered_btn = state.hovered_mod_btn_id.clone();

        let username = state.auth_user.as_ref().and_then(|u| u.username.clone());
        let original_name = state
            .auth_user
            .as_ref()
            .and_then(|u| u.name.clone().or_else(|| u.username.clone()))
            .unwrap_or_default();
        let original_avatar = state.auth_user.as_ref().and_then(|u| u.picture.clone());

        let draft_name_trimmed = state.profile_name_draft.trim();
        let display_name = if !draft_name_trimmed.is_empty() {
            draft_name_trimmed.to_string()
        } else if !original_name.is_empty() {
            original_name.clone()
        } else {
            i18n::tr().modal_yorha_user.to_string()
        };

        let avatar_src = state
            .profile_avatar_draft
            .as_ref()
            .filter(|s| !s.trim().is_empty())
            .cloned();
        let pending_avatar_path = state.profile_pending_avatar_path.clone();
        let pending_avatar_name = pending_avatar_path.as_deref().and_then(|p| {
            std::path::Path::new(p)
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        });

        let has_changes = state.profile_name_draft.trim() != original_name.trim()
            || state.profile_avatar_draft != original_avatar
            || pending_avatar_path.is_some();

        let (has_patreon, has_developer, has_moderator) = state
            .discord_user
            .as_ref()
            .map(|d| (d.has_patreon_role, d.has_developer_role, d.has_moderator_role))
            .unwrap_or((false, false, false));

        let initials: String = display_name
            .chars()
            .take(2)
            .collect::<String>()
            .to_uppercase();

        // Stateful focused text input kept in UiSlots so typing & focus survive hot reloads
        let is_focused = state.profile_name_focus.is_focused(window);
        let focus_handle = state.profile_name_focus.clone();
        let se_key = state_entity.clone();
        let is_saving = state.is_saving_profile;
        let placeholder_text = username
            .clone()
            .unwrap_or_else(|| i18n::tr().modal_display_name_placeholder.to_string());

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
                rgba(0x4e4b424d).into()
            })
            .bg(rgba(0xffffffd9))
            .text_sm()
            .text_color(theme::nier_dark())
            .flex()
            .items_center()
            .when(!is_saving, |el| el.cursor_text())
            .when(is_saving, |el| el.opacity(0.6))
            .on_mouse_down(MouseButton::Left, move |_, win, cx| {
                if !is_saving {
                    win.focus(&focus_handle, cx);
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
                            s.profile_pending_avatar_path = None;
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
                    .text_color(rgba(0x4e4b4280))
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

        let mut slots = UiSlots::new().with("profile_name_input", input_box.into_any_element());

        let has_discord = state.discord_user.is_some();
        if has_discord {
            let se_discord = state_entity.clone();
            let discord_btn = modal_button_sized(
                "profile-use-discord",
                Some("icons/brand-discord-filled.svg"),
                i18n::tr().modal_use_discord,
                false,
                is_saving,
                is_hovered(&hovered_btn, "profile-use-discord"),
                32.0,
                10.0,
                true,
                state_entity.clone(),
                move |_, cx| {
                    se_discord.update(cx, |s, cx| {
                        if let Some(d) = &s.discord_user {
                            s.profile_name_draft = d
                                .user
                                .name
                                .clone()
                                .unwrap_or_else(|| d.user.username.clone());
                            if d.user.avatar.is_some() {
                                s.profile_pending_avatar_path = None;
                                s.profile_avatar_draft = d.user.avatar.clone();
                            }
                            cx.notify();
                        }
                    });
                },
            );
            slots = slots.with("use_discord_btn", discord_btn);
        }

        let has_avatar = pending_avatar_path.is_some() || avatar_src.is_some();
        if has_avatar {
            let se_remove = state_entity.clone();
            let remove_btn = modal_button_sized(
                "profile-remove-avatar",
                Some("icons/trash-outline.svg"),
                i18n::tr().modal_remove,
                false,
                is_saving,
                is_hovered(&hovered_btn, "profile-remove-avatar"),
                36.0,
                12.0,
                true,
                state_entity.clone(),
                move |_, cx| {
                    se_remove.update(cx, |s, cx| {
                        if !s.is_saving_profile {
                            s.profile_pending_avatar_path = None;
                            s.profile_avatar_draft = None;
                            s.hovered_mod_btn_id = None;
                            cx.notify();
                        }
                    });
                },
            );
            slots = slots.with("remove_avatar_btn", remove_btn);
        }

        (
            ProfileModalProps {
                display_name,
                username,
                avatar_src,
                pending_avatar_path,
                pending_avatar_name,
                initials,
                has_patreon,
                has_developer,
                has_moderator,
                has_discord,
                is_saving,
                has_changes,
                hovered_btn,
            },
            slots,
        )
    };

    let se_action = state_entity.clone();
    let on_action = UiCallback::new(move |action: ProfileModalAction, _window, cx| match action {
        ProfileModalAction::PickProfileAvatar => {
            se_action.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.pick_profile_avatar(cx);
            });
        }
        ProfileModalAction::HoverBtn(id, hovered) => {
            set_hovered_btn(&se_action, &id, hovered, cx);
        }
    });

    let body = render_profile_body_view(&props, &mut slots, on_action, window, cx);

    let save_disabled = props.is_saving || !props.has_changes;
    let save_label = if props.is_saving {
        i18n::tr().modal_saving
    } else {
        i18n::tr().modal_save_changes
    };

    let se_cancel = state_entity.clone();
    let se_save = state_entity.clone();
    let footer = div()
        .flex()
        .items_center()
        .gap_2()
        .child(modal_button(
            "profile-cancel",
            None,
            i18n::tr().modal_cancel,
            false,
            props.is_saving,
            is_hovered(&props.hovered_btn, "profile-cancel"),
            state_entity.clone(),
            move |_, cx| {
                se_cancel.update(cx, |s, cx| {
                    if !s.is_saving_profile {
                        s.show_profile_modal = false;
                        s.profile_pending_avatar_path = None;
                        s.hovered_mod_btn_id = None;
                        cx.notify();
                    }
                });
            },
        ))
        .child(modal_button(
            "profile-save",
            Some("icons/check.svg"),
            save_label,
            true,
            save_disabled,
            is_hovered(&props.hovered_btn, "profile-save"),
            state_entity.clone(),
            move |_, cx| {
                se_save.update(cx, |s, cx| {
                    s.hovered_mod_btn_id = None;
                    s.save_profile_changes(cx);
                });
            },
        ))
        .into_any_element();

    let se_close = state_entity.clone();
    modal_base(
        Some("icons/user-filled.svg"),
        i18n::tr().modal_profile_title,
        Some(i18n::tr().modal_profile_subtitle),
        430.0,
        body,
        Some(footer),
        !props.is_saving,
        Some(Box::new(move |_, cx| {
            se_close.update(cx, |s, cx| {
                if !s.is_saving_profile {
                    s.show_profile_modal = false;
                    s.profile_pending_avatar_path = None;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                }
            });
        })),
        window,
        cx,
    )
}

#[hot_ui::hot_ui]
pub fn render_profile_body_view(
    props: &ProfileModalProps,
    slots: &mut UiSlots,
    on_action: UiCallback<ProfileModalAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let avatar_inner = div()
        .size(px(52.0))
        .rounded_full()
        .overflow_hidden()
        .border_2()
        .border_color(rgba(0x4e4b4240))
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .child(if let Some(local_path) = &props.pending_avatar_path {
            img(std::path::PathBuf::from(local_path))
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else if let Some(url) = &props.avatar_src {
            img(SharedUri::from(url.clone()))
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_light())
                .child(props.initials.clone())
                .into_any_element()
        });

    let mut avatar_wrapper = div()
        .relative()
        .size(px(52.0))
        .flex_shrink_0()
        .child(avatar_inner);

    if props.has_patreon {
        avatar_wrapper = avatar_wrapper.child(profile_avatar_badge(
            "icons/crown.svg",
            theme::supporter_badge_bg(),
            rgba(0xfefce8ff).into(),
        ));
    } else if props.has_developer {
        avatar_wrapper = avatar_wrapper.child(profile_avatar_badge(
            "icons/code.svg",
            theme::nier_dark(),
            theme::nier_light(),
        ));
    } else if props.has_moderator {
        avatar_wrapper = avatar_wrapper.child(profile_avatar_badge(
            "icons/shield.svg",
            theme::moderator_badge_bg(),
            rgba(0xecfdf5ff).into(),
        ));
    }

    let mut preview = div()
        .p(px(14.0))
        .rounded(px(12.0))
        .bg(rgba(0x4e4b421a))
        .border_1()
        .border_color(rgba(0x4e4b4226))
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
                        .font_weight(FontWeight::BOLD)
                        .text_sm()
                        .text_color(theme::nier_dark())
                        .child(props.display_name.clone()),
                )
                .when_some(props.username.clone(), |el, uname| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(rgba(0x4e4b42a6))
                            .child(format!("@{uname}")),
                    )
                })
                .child(div().mt_1().child(ui::role_badges(
                    props.has_patreon,
                    props.has_developer,
                    props.has_moderator,
                    true,
                ))),
        );

    if props.has_discord {
        if let Some(discord_btn) = slots.try_take("use_discord_btn") {
            preview = preview.child(discord_btn);
        }
    }

    let input_el = match slots.try_take("profile_name_input") {
        Some(el) => el,
        None => div().into_any_element(),
    };

    let upload_label = if props.pending_avatar_path.is_some() {
        i18n::tr().modal_change_image
    } else {
        i18n::tr().modal_upload_image
    };
    let upload_hovered = is_hovered_local(&props.hovered_btn, "profile-upload-avatar")
        && !props.is_saving;
    let upload_bg: Hsla = if upload_hovered {
        rgba(0xffffffff).into()
    } else {
        rgba(0xffffffb3).into()
    };
    let cb_upload_hover = on_action.clone();
    let cb_upload_click = on_action.clone();
    let upload_btn = div()
        .id("profile-upload-avatar")
        .h(px(36.0))
        .px_3()
        .rounded(px(8.0))
        .bg(upload_bg)
        .text_color(theme::nier_dark())
        .border_1()
        .border_color(rgba(0x4e4b424d))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .when(props.is_saving, |el| el.opacity(0.5))
        .when(!props.is_saving, |el| {
            el.cursor_pointer()
                .on_hover(move |hovered, window, cx| {
                    cb_upload_hover.emit(
                        ProfileModalAction::HoverBtn(
                            "profile-upload-avatar".to_string(),
                            *hovered,
                        ),
                        window,
                        cx,
                    );
                })
                .on_click(move |_, window, cx| {
                    cb_upload_click.emit(ProfileModalAction::PickProfileAvatar, window, cx);
                })
        })
        .child(
            svg()
                .path("icons/upload.svg")
                .size(px(14.0))
                .flex_shrink_0()
                .text_color(theme::nier_dark()),
        )
        .child(upload_label);

    let mut avatar_actions = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(upload_btn);

    if let Some(remove_btn) = slots.try_take("remove_avatar_btn") {
        avatar_actions = avatar_actions.child(remove_btn);
    }

    let avatar_helper = match &props.pending_avatar_name {
        Some(name) => format!("{}: {name}", i18n::tr().modal_avatar_selected),
        None => i18n::tr().modal_avatar_hint.to_string(),
    };

    let avatar_section = div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(theme::nier_dark())
                .child(i18n::tr().modal_avatar),
        )
        .child(avatar_actions)
        .child(
            div()
                .text_xs()
                .text_color(rgba(0x4e4b42b3))
                .truncate()
                .child(avatar_helper),
        );

    div()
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
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::nier_dark())
                        .child(i18n::tr().modal_display_name),
                )
                .child(input_el)
                .child(
                    div()
                        .text_xs()
                        .text_color(rgba(0x4e4b42b3))
                        .child(i18n::tr().modal_display_name_hint),
                ),
        )
        .child(avatar_section)
        .into_any_element()
}

fn is_hovered_local(hovered: &Option<String>, id: &str) -> bool {
    match hovered {
        Some(h) => h == id,
        None => false,
    }
}

fn profile_avatar_badge(icon_path: &str, badge_bg: Hsla, badge_fg: Hsla) -> gpui::Div {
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
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(12.0))
                .text_color(badge_fg),
        )
}

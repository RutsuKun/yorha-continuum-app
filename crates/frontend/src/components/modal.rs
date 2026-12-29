use crate::components::{self as ui, ScrollTrackExt};
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, img, percentage, prelude::*, px, rgba, svg, Animation, AnimationExt, AnyElement, App,
    Entity, FontWeight, Hsla, KeyDownEvent, MouseButton, ObjectFit, SharedString, SharedUri,
    Transformation, Window,
};
use hot_ui::{HotAction, HotValue};
use std::time::Duration;
use yc_shared::{current_release_profile, LinuxPackageType, UpdateAction, UpdateStatus};

#[derive(Clone, Debug, HotValue)]
pub struct WineCandidateItem {
    pub label: String,
    pub source_label: String,
    pub path: Option<String>,
    pub is_active: bool,
}

#[derive(Clone, Debug, HotValue)]
pub struct LegacyElectronItem {
    pub display_name: String,
    pub version: Option<String>,
    pub install_location: Option<String>,
    pub is_per_machine: bool,
}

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
}

#[derive(Clone, Debug, HotValue)]
pub enum ActiveModal {
    None,
    Initialization {
        message: String,
    },
    WineSelect {
        candidates: Vec<WineCandidateItem>,
    },
    LegacyElectron {
        installations: Vec<LegacyElectronItem>,
        is_uninstalling: bool,
        error: Option<String>,
    },
    Profile(ProfileModalProps),
    Info {
        icon_path: String,
        title: String,
        markdown_body: String,
    },
    Changelog {
        loading: bool,
        markdown_body: Option<String>,
        error: Option<String>,
    },
    Update {
        is_preview: bool,
        loading: bool,
        is_downloading: bool,
        percent: i32,
        current_ver: String,
        target_ver: String,
        is_auto: bool,
        badge_label: Option<String>,
        notes_markdown: String,
        store_btn_text: String,
    },
}

#[derive(Clone, Debug, HotValue)]
pub struct ModalsProps {
    pub modal: ActiveModal,
    pub hovered_btn: Option<String>,
    pub close_on_backdrop_click: bool,
}

#[derive(Clone, Debug, HotAction)]
pub enum ModalAction {
    SelectWine(Option<String>),
    CloseWineModal,
    UninstallLegacyElectron,
    UseDiscordProfile,
    PickProfileAvatar,
    RemoveProfileAvatar,
    CloseProfileModal,
    SaveProfile,
    CloseInfoModal,
    CloseChangelogModal,
    RefreshChangelog,
    DismissUpdateModal,
    DownloadUpdate,
    OpenUpdateStore,
    QuitApp,
    HoverBtn(String, bool),
}

fn should_show_live_update_modal(
    updater_status: &UpdateStatus,
    is_game_opened: bool,
    is_game_initializing: bool,
) -> bool {
    match updater_status {
        UpdateStatus::Downloading | UpdateStatus::Downloaded => true,
        UpdateStatus::Available => !is_game_opened && !is_game_initializing,
        _ => false,
    }
}

pub fn render_modals(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let (props, mut slots, has_modal) = {
        let state = state_entity.read(cx);
        let hovered_btn = state.hovered_mod_btn_id.clone();
        let mut slots = UiSlots::new();

        let has_live_update_modal = should_show_live_update_modal(
            &state.updater_status,
            state.is_game_opened,
            state.is_game_initializing,
        );

        let modal = if let Some(msg) = &state.initialization_message {
            ActiveModal::Initialization {
                message: msg.clone(),
            }
        } else if state.show_update_preview_modal || has_live_update_modal {
            let profile = current_release_profile();
            let current_ver = profile.effective_version();
            if state.show_update_preview_modal {
                let is_downloading = state.update_preview_downloading;
                if is_downloading {
                    slots = slots.with(
                        "update_btn_spinner",
                        animated_spinner("update-modal-btn-spinner", 14.0, theme::nier_light()),
                    );
                }
                let target_ver = state
                    .update_preview_version
                    .clone()
                    .unwrap_or_else(|| current_ver.clone());
                let notes_markdown = state
                    .update_preview_notes
                    .as_deref()
                    .map(normalize_update_notes)
                    .unwrap_or_default();
                ActiveModal::Update {
                    is_preview: true,
                    loading: state.update_preview_loading,
                    is_downloading,
                    percent: state.update_preview_percent,
                    current_ver,
                    target_ver,
                    is_auto: true,
                    badge_label: Some(i18n::tr().update_modal_preview_badge.to_string()),
                    notes_markdown,
                    store_btn_text: String::new(),
                }
            } else {
                let info = state.updater_info.as_ref();
                let is_downloading = matches!(
                    state.updater_status,
                    UpdateStatus::Downloading | UpdateStatus::Downloaded
                );
                if is_downloading {
                    slots = slots.with(
                        "update_btn_spinner",
                        animated_spinner("update-modal-btn-spinner", 14.0, theme::nier_light()),
                    );
                }
                let action = info
                    .and_then(|i| i.update_action.clone())
                    .unwrap_or(UpdateAction::Auto);
                let package_type = info.and_then(|i| i.package_type.clone());
                let badge_label = match (&action, &package_type) {
                    (UpdateAction::Nexus, _) => Some("Nexus Mods".to_string()),
                    (_, Some(LinuxPackageType::Flatpak)) => Some("Flathub / Flatpak".to_string()),
                    (_, Some(LinuxPackageType::Snap)) => Some("Snap Store".to_string()),
                    (_, Some(LinuxPackageType::AppImage)) => {
                        Some("AppImage (Auto-update)".to_string())
                    }
                    (_, Some(_)) => Some("Linux Package".to_string()),
                    _ => None,
                };
                let store_btn_text = if action == UpdateAction::Nexus {
                    "Open Nexus Mods".to_string()
                } else if package_type == Some(LinuxPackageType::Flatpak) {
                    "Update via Flathub".to_string()
                } else if package_type == Some(LinuxPackageType::Snap) {
                    "Update via Snap Store".to_string()
                } else if action == UpdateAction::Manual {
                    "Download Update".to_string()
                } else {
                    format!(
                        "Open {}",
                        info.and_then(|i| i.store_name.clone())
                            .unwrap_or_else(|| "Store".to_string())
                    )
                };
                let active_locale = i18n::current_locale().code();
                let localized_for_current = state
                    .localized_update_notes
                    .as_ref()
                    .filter(|(ver, loc, _)| {
                        loc == active_locale && info.is_some_and(|i| i.version == *ver)
                    })
                    .map(|(_, _, notes)| notes.as_str());
                let notes_markdown = localized_for_current
                    .or_else(|| info.and_then(|i| i.notes.as_deref()))
                    .map(normalize_update_notes)
                    .unwrap_or_default();

                ActiveModal::Update {
                    is_preview: false,
                    loading: false,
                    is_downloading,
                    percent: state.updater_progress.percent.round() as i32,
                    current_ver,
                    target_ver: info
                        .map(|i| i.version.clone())
                        .unwrap_or_else(|| "new".to_string()),
                    is_auto: action == UpdateAction::Auto,
                    badge_label,
                    notes_markdown,
                    store_btn_text,
                }
            }
        } else if state.show_wine_modal && !state.wine_candidates.is_empty() {
            let current_wine = state
                .config
                .wine_path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let candidates = state
                .wine_candidates
                .iter()
                .map(|c| WineCandidateItem {
                    label: c.label.clone(),
                    source_label: c.source.label().to_uppercase(),
                    path: c.path.clone(),
                    is_active: current_wine.is_some() && current_wine == c.path.as_deref(),
                })
                .collect();
            ActiveModal::WineSelect { candidates }
        } else if state.show_legacy_electron_modal && !state.legacy_electron_installs.is_empty() {
            let installations = state
                .legacy_electron_installs
                .iter()
                .map(|inst| LegacyElectronItem {
                    display_name: inst.display_name.clone(),
                    version: inst.display_version.clone(),
                    install_location: inst.install_location.clone(),
                    is_per_machine: inst.is_per_machine,
                })
                .collect();
            ActiveModal::LegacyElectron {
                installations,
                is_uninstalling: state.is_uninstalling_legacy_electron,
                error: state.legacy_electron_error.clone(),
            }
        } else if state.show_profile_modal {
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
                        win.focus(&focus_handle);
                    }
                    cx.stop_propagation();
                })
                .on_key_down(move |ev: &KeyDownEvent, _, cx| {
                    if is_saving {
                        return;
                    }
                    let key = ev.keystroke.key.as_str();
                    let ctrl_or_cmd =
                        ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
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

            slots = slots.with("profile_name_input", input_box.into_any_element());

            ActiveModal::Profile(ProfileModalProps {
                display_name,
                username,
                avatar_src,
                pending_avatar_path,
                pending_avatar_name,
                initials,
                has_patreon,
                has_developer,
                has_moderator,
                has_discord: state.discord_user.is_some(),
                is_saving: state.is_saving_profile,
                has_changes,
            })
        } else if state.show_changelog_modal {
            ActiveModal::Changelog {
                loading: state.changelog_loading,
                markdown_body: state.changelog_markdown.clone(),
                error: state.changelog_error.clone(),
            }
        } else if let Some((icon_path, title, content)) = &state.active_info_modal {
            ActiveModal::Info {
                icon_path: icon_path.unwrap_or("icons/info-circle.svg").to_string(),
                title: title.clone(),
                markdown_body: content.clone(),
            }
        } else {
            ActiveModal::None
        };

        let has_modal = !matches!(modal, ActiveModal::None);
        let close_on_backdrop_click = match &modal {
            ActiveModal::None
            | ActiveModal::Initialization { .. }
            | ActiveModal::LegacyElectron { .. } => false,
            ActiveModal::WineSelect { .. }
            | ActiveModal::Info { .. }
            | ActiveModal::Changelog { .. } => true,
            ActiveModal::Update { is_preview, .. } => *is_preview,
            ActiveModal::Profile(prof) => !prof.is_saving,
        };
        (
            ModalsProps {
                modal,
                hovered_btn,
                close_on_backdrop_click,
            },
            slots,
            has_modal,
        )
    };

    if !has_modal {
        return None;
    }

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: ModalAction, _window, cx| match action {
        ModalAction::SelectWine(chosen_path) => {
            se.update(cx, |s, cx| {
                s.select_wine_path(chosen_path, true, cx);
            });
        }
        ModalAction::CloseWineModal => {
            se.update(cx, |s, cx| {
                s.show_wine_modal = false;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        }
        ModalAction::UninstallLegacyElectron => {
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.uninstall_legacy_electron_versions(cx);
            });
        }
        ModalAction::UseDiscordProfile => {
            se.update(cx, |s, cx| {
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
        }
        ModalAction::PickProfileAvatar => {
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.pick_profile_avatar(cx);
            });
        }
        ModalAction::RemoveProfileAvatar => {
            se.update(cx, |s, cx| {
                if !s.is_saving_profile {
                    s.profile_pending_avatar_path = None;
                    s.profile_avatar_draft = None;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                }
            });
        }
        ModalAction::CloseProfileModal => {
            se.update(cx, |s, cx| {
                if !s.is_saving_profile {
                    s.show_profile_modal = false;
                    s.profile_pending_avatar_path = None;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                }
            });
        }
        ModalAction::SaveProfile => {
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.save_profile_changes(cx);
            });
        }
        ModalAction::CloseInfoModal => {
            se.update(cx, |s, cx| {
                s.active_info_modal = None;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        }
        ModalAction::CloseChangelogModal => {
            se.update(cx, |s, cx| {
                s.show_changelog_modal = false;
                s.hovered_mod_btn_id = None;
                cx.notify();
            });
        }
        ModalAction::RefreshChangelog => {
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.open_changelog_modal(true, cx);
            });
        }
        ModalAction::DismissUpdateModal => {
            se.update(cx, |s, cx| {
                if s.show_update_preview_modal {
                    s.close_update_preview_modal(cx);
                }
            });
        }
        ModalAction::DownloadUpdate => {
            se.update(cx, |s, cx| {
                if s.show_update_preview_modal {
                    s.simulate_update_preview_download(cx);
                } else {
                    s.trigger_update_download(cx);
                }
            });
        }
        ModalAction::OpenUpdateStore => {
            let (is_preview, store_url, fallback_url) = {
                let s = se.read(cx);
                (
                    s.show_update_preview_modal,
                    s.updater_info.as_ref().and_then(|i| i.store_url.clone()),
                    s.updater_info
                        .as_ref()
                        .and_then(|i| i.store_fallback_url.clone()),
                )
            };
            if is_preview {
                se.update(cx, |s, cx| {
                    s.push_toast(
                        yc_bridge::ToastKind::Info,
                        i18n::tr().update_modal_preview_toast.to_string(),
                        cx,
                    );
                });
            } else {
                se.read(cx)
                    .bridge
                    .open_store_url(store_url.as_deref(), fallback_url.as_deref());
                cx.quit();
            }
        }
        ModalAction::QuitApp => {
            cx.quit();
        }
        ModalAction::HoverBtn(id, is_hovered) => {
            se.update(cx, |s, cx| {
                if is_hovered {
                    if s.hovered_mod_btn_id.as_deref() != Some(id.as_str()) {
                        s.hovered_mod_btn_id = Some(id);
                        cx.notify();
                    }
                } else if s.hovered_mod_btn_id.as_deref() == Some(id.as_str()) {
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                }
            });
        }
    });

    Some(render_modals_view(&props, &mut slots, on_action, window, cx))
}

#[hot_ui::hot_ui]
pub fn render_modals_view(
    props: &ModalsProps,
    slots: &mut UiSlots,
    on_action: UiCallback<ModalAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    match &props.modal {
        ActiveModal::None => div().into_any_element(),

        ActiveModal::Initialization { message } => {
            let body = div()
                .py_4()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(div().text_sm().child(message.clone()))
                .into_any_element();
            hot_modal_shell(
                Some("icons/settings.svg"),
                "Initializing",
                None,
                380.0,
                body,
                None,
                None,
                props.close_on_backdrop_click,
                on_action,
            )
            .into_any_element()
        }

        ActiveModal::WineSelect { candidates } => {
            let mut list = div().w_full().flex().flex_col().gap_2();
            for (idx, cand) in candidates.iter().enumerate() {
                let is_active = cand.is_active;
                let chosen_path = cand.path.clone();
                let cb = on_action.clone();
                let path_label = match &cand.path {
                    Some(p) => p.clone(),
                    None => "System default".to_string(),
                };
                let mut header_row = div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                svg()
                                    .path("icons/terminal-2.svg")
                                    .size(px(16.0))
                                    .flex_shrink_0()
                                    .text_color(theme::nier_dark()),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::BOLD)
                                    .text_sm()
                                    .child(cand.label.clone()),
                            )
                            .child(ui::nier_chip(
                                cand.source_label.clone(),
                                theme::nier_dark(),
                                theme::nier_light(),
                            )),
                    );

                if is_active {
                    header_row = header_row.child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_dark())
                            .child(
                                svg()
                                    .path("icons/check.svg")
                                    .size(px(14.0))
                                    .flex_shrink_0()
                                    .text_color(theme::nier_dark()),
                            )
                            .child(i18n::tr().modal_active),
                    );
                }

                list = list.child(
                    div()
                        .id(SharedString::from(format!("wine-cand-{idx}")))
                        .w_full()
                        .min_w_0()
                        .p_3()
                        .rounded(px(10.0))
                        .border_1()
                        .border_color(if is_active {
                            theme::nier_dark()
                        } else {
                            rgba(0x4e4b4233).into()
                        })
                        .bg(if is_active {
                            rgba(0x4e4b4226)
                        } else {
                            rgba(0x4e4b420d)
                        })
                        .text_color(theme::nier_dark())
                        .cursor_pointer()
                        .hover(|s| s.bg(rgba(0x4e4b421a)))
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .on_click(move |_, window, cx| {
                            cb.emit(ModalAction::SelectWine(chosen_path.clone()), window, cx);
                        })
                        .child(header_row)
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .text_xs()
                                .text_color(rgba(0x4e4b42b3))
                                .child(path_label),
                        ),
                );
            }

            let footer = modal_button(
                "wine-modal-cancel",
                None,
                i18n::tr().modal_cancel,
                false,
                false,
                is_hovered(&props.hovered_btn, "wine-modal-cancel"),
                ModalAction::CloseWineModal,
                on_action.clone(),
            )
            .into_any_element();

            hot_modal_shell(
                Some("icons/terminal-2.svg"),
                i18n::tr().modal_select_wine_title,
                Some(i18n::tr().modal_select_wine_subtitle),
                560.0,
                list.into_any_element(),
                Some(footer),
                Some(ModalAction::CloseWineModal),
                props.close_on_backdrop_click,
                on_action,
            )
            .into_any_element()
        }

        ActiveModal::LegacyElectron {
            installations,
            is_uninstalling,
            error,
        } => {
            let t = i18n::tr();
            let mut body = div().w_full().flex().flex_col().gap_3();

            let mut list = div().w_full().flex().flex_col().gap_2();
            for (idx, inst) in installations.iter().enumerate() {
                let scope_label = if inst.is_per_machine {
                    t.modal_legacy_electron_scope_system
                } else {
                    t.modal_legacy_electron_scope_user
                };

                let mut header_row = div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path("icons/package.svg")
                            .size(px(16.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .text_sm()
                            .child(inst.display_name.clone()),
                    );

                if let Some(ver) = &inst.version {
                    header_row = header_row.child(ui::nier_chip(
                        format!("v{ver}"),
                        theme::nier_dark(),
                        theme::nier_light(),
                    ));
                }

                header_row = header_row.child(ui::nier_chip(
                    scope_label,
                    rgba(0x4e4b4226).into(),
                    theme::nier_dark(),
                ));

                let mut card = div()
                    .id(SharedString::from(format!("legacy-electron-{idx}")))
                    .w_full()
                    .min_w_0()
                    .p_3()
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(rgba(0x4e4b4233))
                    .bg(rgba(0x4e4b420d))
                    .text_color(theme::nier_dark())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(header_row);

                if let Some(loc) = &inst.install_location {
                    card = card.child(
                        div()
                            .w_full()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgba(0x4e4b42b3))
                            .child(loc.clone()),
                    );
                }

                list = list.child(card);
            }
            body = body.child(list);

            if *is_uninstalling {
                body = body.child(
                    div()
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(8.0))
                        .bg(rgba(0x4e4b421a))
                        .text_xs()
                        .text_color(theme::nier_dark())
                        .child(t.modal_legacy_electron_uninstalling_hint),
                );
            }

            if let Some(err) = error {
                body = body.child(
                    div()
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(rgba(0x991b1b66))
                        .bg(rgba(0x991b1b1a))
                        .text_xs()
                        .text_color(rgba(0x7f1d1dff))
                        .child(err.clone()),
                );
            }

            let uninstall_label = if *is_uninstalling {
                t.modal_legacy_electron_uninstalling
            } else {
                t.modal_legacy_electron_uninstall
            };

            let footer = div()
                .flex()
                .items_center()
                .gap_2()
                .child(modal_button(
                    "legacy-electron-uninstall",
                    Some("icons/trash-outline.svg"),
                    uninstall_label,
                    true,
                    *is_uninstalling,
                    is_hovered(&props.hovered_btn, "legacy-electron-uninstall"),
                    ModalAction::UninstallLegacyElectron,
                    on_action.clone(),
                ))
                .into_any_element();

            hot_modal_shell(
                Some("icons/alert-triangle.svg"),
                t.modal_legacy_electron_title,
                Some(t.modal_legacy_electron_subtitle),
                540.0,
                body.into_any_element(),
                Some(footer),
                None,
                props.close_on_backdrop_click,
                on_action,
            )
            .into_any_element()
        }

        ActiveModal::Profile(prof) => {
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
                .child(if let Some(local_path) = &prof.pending_avatar_path {
                    img(std::path::PathBuf::from(local_path))
                        .size_full()
                        .rounded_full()
                        .object_fit(ObjectFit::Cover)
                        .into_any_element()
                } else if let Some(url) = &prof.avatar_src {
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
                        .child(prof.initials.clone())
                        .into_any_element()
                });

            let mut avatar_wrapper = div()
                .relative()
                .size(px(52.0))
                .flex_shrink_0()
                .child(avatar_inner);

            if prof.has_patreon {
                avatar_wrapper = avatar_wrapper.child(profile_avatar_badge(
                    "icons/crown.svg",
                    theme::supporter_badge_bg(),
                    rgba(0xfefce8ff).into(),
                ));
            } else if prof.has_developer {
                avatar_wrapper = avatar_wrapper.child(profile_avatar_badge(
                    "icons/code.svg",
                    theme::nier_dark(),
                    theme::nier_light(),
                ));
            } else if prof.has_moderator {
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
                                .child(prof.display_name.clone()),
                        )
                        .when_some(prof.username.clone(), |el, uname| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(rgba(0x4e4b42a6))
                                    .child(format!("@{uname}")),
                            )
                        })
                        .child(div().mt_1().child(ui::role_badges(
                            prof.has_patreon,
                            prof.has_developer,
                            prof.has_moderator,
                            true,
                        ))),
                );

            if prof.has_discord {
                preview = preview.child(modal_button_sized(
                    "profile-use-discord",
                    Some("icons/brand-discord-filled.svg"),
                    i18n::tr().modal_use_discord,
                    false,
                    prof.is_saving,
                    is_hovered(&props.hovered_btn, "profile-use-discord"),
                    32.0,
                    10.0,
                    true,
                    ModalAction::UseDiscordProfile,
                    on_action.clone(),
                ));
            }

            let input_el = match slots.try_take("profile_name_input") {
                Some(el) => el,
                None => div().into_any_element(),
            };

            let has_avatar = prof.pending_avatar_path.is_some() || prof.avatar_src.is_some();
            let upload_label = if prof.pending_avatar_path.is_some() {
                i18n::tr().modal_change_image
            } else {
                i18n::tr().modal_upload_image
            };
            let upload_hovered =
                is_hovered(&props.hovered_btn, "profile-upload-avatar") && !prof.is_saving;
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
                .when(prof.is_saving, |el| el.opacity(0.5))
                .when(!prof.is_saving, |el| {
                    el.cursor_pointer()
                        .on_hover(move |is_hovered, window, cx| {
                            cb_upload_hover.emit(
                                ModalAction::HoverBtn(
                                    "profile-upload-avatar".to_string(),
                                    *is_hovered,
                                ),
                                window,
                                cx,
                            );
                        })
                        .on_click(move |_, window, cx| {
                            cb_upload_click.emit(ModalAction::PickProfileAvatar, window, cx);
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

            if has_avatar {
                avatar_actions = avatar_actions.child(modal_button_sized(
                    "profile-remove-avatar",
                    Some("icons/trash-outline.svg"),
                    i18n::tr().modal_remove,
                    false,
                    prof.is_saving,
                    is_hovered(&props.hovered_btn, "profile-remove-avatar"),
                    36.0,
                    12.0,
                    true,
                    ModalAction::RemoveProfileAvatar,
                    on_action.clone(),
                ));
            }

            let avatar_helper = match &prof.pending_avatar_name {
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
                .into_any_element();

            let save_disabled = prof.is_saving || !prof.has_changes;
            let save_label = if prof.is_saving {
                i18n::tr().modal_saving
            } else {
                i18n::tr().modal_save_changes
            };
            let footer = div()
                .flex()
                .items_center()
                .gap_2()
                .child(modal_button(
                    "profile-cancel",
                    None,
                    i18n::tr().modal_cancel,
                    false,
                    prof.is_saving,
                    is_hovered(&props.hovered_btn, "profile-cancel"),
                    ModalAction::CloseProfileModal,
                    on_action.clone(),
                ))
                .child(modal_button(
                    "profile-save",
                    Some("icons/check.svg"),
                    save_label,
                    true,
                    save_disabled,
                    is_hovered(&props.hovered_btn, "profile-save"),
                    ModalAction::SaveProfile,
                    on_action.clone(),
                ))
                .into_any_element();

            hot_modal_shell(
                Some("icons/user-filled.svg"),
                i18n::tr().modal_profile_title,
                Some(i18n::tr().modal_profile_subtitle),
                430.0,
                body,
                Some(footer),
                Some(ModalAction::CloseProfileModal),
                props.close_on_backdrop_click,
                on_action,
            )
            .into_any_element()
        }

        ActiveModal::Info {
            icon_path,
            title,
            markdown_body,
        } => {
            let body = div()
                .w_full()
                .text_sm()
                .text_color(theme::nier_dark())
                .child(ui::render_markdown(markdown_body.clone()))
                .into_any_element();
            let footer = modal_button(
                "info-modal-ok",
                None,
                i18n::tr().modal_close,
                true,
                false,
                is_hovered(&props.hovered_btn, "info-modal-ok"),
                ModalAction::CloseInfoModal,
                on_action.clone(),
            )
            .into_any_element();

            hot_modal_shell(
                Some(icon_path.as_str()),
                title,
                None,
                680.0,
                body,
                Some(footer),
                Some(ModalAction::CloseInfoModal),
                props.close_on_backdrop_click,
                on_action,
            )
            .into_any_element()
        }
        ActiveModal::Changelog {
            loading,
            markdown_body,
            error,
        } => {
            let t = i18n::tr();
            let body: AnyElement = if *loading {
                div()
                    .w_full()
                    .py_12()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .text_sm()
                    .text_color(rgba(0x4e4b42cc))
                    .child(
                        svg()
                            .path("icons/spinner.svg")
                            .size(px(18.0))
                            .text_color(theme::nier_dark()),
                    )
                    .child(t.changelog_loading)
                    .into_any_element()
            } else if let Some(err) = error {
                div()
                    .w_full()
                    .py_8()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgba(0xa63a3aff))
                            .child(err.clone()),
                    )
                    .child(modal_button(
                        "changelog-retry-btn",
                        Some("icons/refresh.svg"),
                        t.changelog_retry,
                        false,
                        false,
                        is_hovered(&props.hovered_btn, "changelog-retry-btn"),
                        ModalAction::RefreshChangelog,
                        on_action.clone(),
                    ))
                    .into_any_element()
            } else if let Some(md) = markdown_body.as_deref().filter(|s| !s.trim().is_empty()) {
                div()
                    .w_full()
                    .text_sm()
                    .text_color(theme::nier_dark())
                    .child(ui::render_markdown(md.to_string()))
                    .into_any_element()
            } else {
                div()
                    .w_full()
                    .py_8()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(rgba(0x4e4b42cc))
                    .child(t.changelog_empty)
                    .into_any_element()
            };

            let footer = div()
                .flex()
                .items_center()
                .gap_2()
                .child(modal_button(
                    "changelog-modal-close",
                    None,
                    t.modal_close,
                    true,
                    false,
                    is_hovered(&props.hovered_btn, "changelog-modal-close"),
                    ModalAction::CloseChangelogModal,
                    on_action.clone(),
                ))
                .into_any_element();

            hot_large_modal_shell(
                Some("icons/book.svg"),
                t.settings_changelog,
                None,
                body,
                Some(footer),
                Some(ModalAction::CloseChangelogModal),
                props.close_on_backdrop_click,
                on_action,
            )
            .into_any_element()
        }
        ActiveModal::Update {
            is_preview,
            loading,
            is_downloading,
            percent,
            current_ver,
            target_ver,
            is_auto,
            badge_label,
            notes_markdown,
            store_btn_text,
        } => {
            let t = i18n::tr();
            let title = t.update_modal_title;

            let header_badges = div()
                .flex()
                .items_center()
                .gap_1p5()
                .flex_shrink_0()
                .child(ui::nier_chip(
                    format!("v{current_ver}"),
                    rgba(0x4e4b4226).into(),
                    theme::nier_dark(),
                ))
                .child(
                    svg()
                        .path("icons/arrow-right.svg")
                        .size(px(13.0))
                        .flex_shrink_0()
                        .text_color(rgba(0x4e4b4299)),
                )
                .child(ui::nier_chip(
                    format!("v{target_ver}"),
                    theme::nier_dark(),
                    theme::nier_light(),
                ))
                .when_some(badge_label.clone(), |el, badge| {
                    el.child(
                        div().ml_1().child(ui::nier_chip(
                            badge,
                            rgba(0x4e4b4226).into(),
                            theme::nier_dark(),
                        )),
                    )
                })
                .into_any_element();

            let body: AnyElement = if *loading {
                div()
                    .w_full()
                    .py_12()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .text_sm()
                    .text_color(rgba(0x4e4b42cc))
                    .child(
                        svg()
                            .path("icons/spinner.svg")
                            .size(px(18.0))
                            .text_color(theme::nier_dark()),
                    )
                    .child(t.changelog_loading)
                    .into_any_element()
            } else if !notes_markdown.trim().is_empty() {
                div()
                    .w_full()
                    .text_sm()
                    .text_color(theme::nier_dark())
                    .child(ui::render_markdown(notes_markdown.clone()))
                    .into_any_element()
            } else {
                div()
                    .w_full()
                    .py_8()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(rgba(0x4e4b42cc))
                    .child(t.changelog_empty)
                    .into_any_element()
            };

            let can_dismiss = *is_preview;
            let mut footer_row = div().flex().items_center().gap_2();

            if can_dismiss {
                footer_row = footer_row.child(modal_button(
                    "update-modal-close",
                    None,
                    t.modal_close,
                    false,
                    false,
                    is_hovered(&props.hovered_btn, "update-modal-close"),
                    ModalAction::DismissUpdateModal,
                    on_action.clone(),
                ));
            } else if !*is_auto {
                footer_row = footer_row.child(modal_button(
                    "update-modal-exit",
                    None,
                    t.update_modal_exit,
                    false,
                    false,
                    is_hovered(&props.hovered_btn, "update-modal-exit"),
                    ModalAction::QuitApp,
                    on_action.clone(),
                ));
            }

            if *is_auto {
                let btn_label = if *is_downloading {
                    format!("{} {percent}%", t.update_modal_updating)
                } else {
                    t.update_modal_update_now.to_string()
                };
                if *is_downloading {
                    let mut dl_btn = div()
                        .id("update-modal-download-progress")
                        .h(px(34.0))
                        .px_4()
                        .rounded(px(8.0))
                        .bg(theme::nier_dark())
                        .text_color(theme::nier_light())
                        .border_1()
                        .border_color(theme::nier_dark())
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .opacity(0.75)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0));
                    if let Some(sp) = slots.try_take("update_btn_spinner") {
                        dl_btn = dl_btn.child(sp);
                    }
                    dl_btn = dl_btn.child(btn_label);
                    footer_row = footer_row.child(dl_btn);
                } else {
                    footer_row = footer_row.child(modal_button(
                        "update-modal-download",
                        Some("icons/circle-arrow-down.svg"),
                        &btn_label,
                        true,
                        false,
                        is_hovered(&props.hovered_btn, "update-modal-download"),
                        ModalAction::DownloadUpdate,
                        on_action.clone(),
                    ));
                }
            } else {
                footer_row = footer_row.child(modal_button(
                    "update-modal-store",
                    Some("icons/external-link.svg"),
                    store_btn_text,
                    true,
                    false,
                    is_hovered(&props.hovered_btn, "update-modal-store"),
                    ModalAction::OpenUpdateStore,
                    on_action.clone(),
                ));
            }

            let close_action = if can_dismiss {
                Some(ModalAction::DismissUpdateModal)
            } else {
                None
            };

            hot_large_modal_shell(
                Some("icons/circle-arrow-down.svg"),
                title,
                Some(header_badges),
                body,
                Some(footer_row.into_any_element()),
                close_action,
                props.close_on_backdrop_click,
                on_action,
            )
            .into_any_element()
        }
    }
}

fn animated_spinner(id: &'static str, size_px: f32, color: Hsla) -> AnyElement {
    let icon = svg()
        .path("icons/spinner.svg")
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color);

    if crate::animations::is_enabled() {
        icon.with_animation(
            id,
            Animation::new(Duration::from_millis(800)).repeat(),
            |el, delta| el.with_transformation(Transformation::rotate(percentage(delta))),
        )
        .into_any_element()
    } else {
        icon.into_any_element()
    }
}

/// Converts simple HTML release notes into plain text/Markdown if the input looks like HTML,
/// otherwise preserves Markdown release notes as-is.
fn normalize_update_notes(raw: &str) -> String {
    let trimmed = raw.trim();
    let looks_like_html = trimmed.contains("</")
        || trimmed.contains("<br")
        || trimmed.contains("<p>")
        || trimmed.contains("<li>");
    if !looks_like_html {
        return trimmed.to_string();
    }

    let mut out = String::with_capacity(trimmed.len());
    let mut chars = trimmed.chars().peekable();
    let mut tag_buf = String::new();

    while let Some(c) = chars.next() {
        if c == '<' {
            tag_buf.clear();
            for tc in chars.by_ref() {
                if tc == '>' {
                    break;
                }
                tag_buf.push(tc);
            }
            let tag = tag_buf.trim().to_ascii_lowercase();
            let tag_name = tag.split_whitespace().next().unwrap_or("");
            match tag_name {
                "br" | "br/" | "/p" | "/div" | "/li" | "/h1" | "/h2" | "/h3" | "/h4" | "/ul"
                | "/ol" => {
                    if !out.ends_with('\n') && !out.is_empty() {
                        out.push('\n');
                    }
                }
                "li" => {
                    if !out.ends_with('\n') && !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str("- ");
                }
                _ => {}
            }
        } else {
            out.push(c);
        }
    }

    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}

fn is_hovered(hovered: &Option<String>, id: &str) -> bool {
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

#[allow(clippy::too_many_arguments)]
fn hot_large_modal_shell(
    icon_path: Option<&str>,
    title: &str,
    header_extra: Option<AnyElement>,
    body: AnyElement,
    footer: Option<AnyElement>,
    close_action: Option<ModalAction>,
    close_on_backdrop_click: bool,
    on_action: UiCallback<ModalAction>,
) -> AnyElement {
    let title_upper = title.to_uppercase();

    let mut title_left = div().flex_1().min_w_0().flex().items_center().gap_2p5();
    if let Some(path) = icon_path {
        title_left = title_left.child(
            svg()
                .path(SharedString::from(path.to_string()))
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(theme::nier_dark()),
        );
    }
    title_left = title_left.child(
        div()
            .min_w_0()
            .truncate()
            .text_base()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::nier_dark())
            .child(title_upper),
    );
    if let Some(extra) = header_extra {
        title_left = title_left.child(extra);
    }

    let mut title_row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(title_left);

    if let Some(act_close) = close_action.clone() {
        let cb_close = on_action.clone();
        title_row = title_row.child(
            div()
                .id("large-modal-close-btn")
                .group("large-modal-close-btn")
                .w(px(32.0))
                .h(px(32.0))
                .flex_shrink_0()
                .rounded(px(8.0))
                .border_1()
                .border_color(theme::nier_modal_close_border())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark()))
                .on_click(move |_, window, cx| {
                    cb_close.emit(act_close.clone(), window, cx);
                })
                .child(
                    svg()
                        .path("icons/x.svg")
                        .size(px(16.0))
                        .text_color(theme::nier_dark())
                        .group_hover("large-modal-close-btn", |s| {
                            s.text_color(theme::nier_light())
                        }),
                ),
        );
    }

    let header = div()
        .w_full()
        .flex_shrink_0()
        .px_5()
        .py_4()
        .border_b_1()
        .border_color(rgba(0x4e4b4226))
        .flex()
        .flex_col()
        .gap_1()
        .child(title_row);

    let backdrop_close_action = if close_on_backdrop_click {
        close_action
    } else {
        None
    };

    let backdrop_id = SharedString::from(format!("large-modal-backdrop-{title}"));
    let card_id = SharedString::from(format!("large-modal-card-{title}"));
    let card = div()
        .w_full()
        .h_full()
        .max_w(px(1080.0))
        .max_h(px(760.0))
        .rounded(px(16.0))
        .overflow_hidden()
        .bg(theme::nier_light())
        .text_color(theme::nier_dark())
        .flex()
        .flex_col()
        .shadow_lg()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(header)
        .child(
            div()
                .relative()
                .flex_1()
                .w_full()
                .min_h_0()
                .child(
                    div()
                        .id("changelog-modal-body-scroll")
                        .size_full()
                        .p_5()
                        .pr(px(22.0))
                        .overflow_y_scroll()
                        .track_scroll_id("changelog-modal-body-scroll")
                        .child(body),
                )
                .child(ui::vertical_scrollbar_light("changelog-modal-body-scroll")),
        )
        .when_some(footer, |el, f| {
            el.child(
                div()
                    .flex_shrink_0()
                    .px_4()
                    .py_3()
                    .border_t_1()
                    .border_color(rgba(0x4e4b4226))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .child(f),
            )
        });

    let cb_backdrop = on_action.clone();
    let overlay = div()
        .absolute()
        .inset_0()
        .pt(px(44.0))
        .px_6()
        .pb_6()
        .bg(rgba(0x00000099))
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if let Some(act) = &backdrop_close_action {
                cb_backdrop.emit(act.clone(), window, cx);
            }
            cx.stop_propagation();
        })
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .justify_center()
        .child(ui::animated_modal_card(
            card_id,
            true,
            card.into_any_element(),
        ));

    ui::animated_modal_backdrop(backdrop_id, overlay.into_any_element())
}

#[allow(clippy::too_many_arguments)]
fn hot_modal_shell(
    icon_path: Option<&str>,
    title: &str,
    subtitle: Option<&str>,
    width: f32,
    body: AnyElement,
    footer: Option<AnyElement>,
    close_action: Option<ModalAction>,
    close_on_backdrop_click: bool,
    on_action: UiCallback<ModalAction>,
) -> AnyElement {
    let title_upper = title.to_uppercase();

    let mut title_left = div().flex_1().min_w_0().flex().items_center().gap_2();
    if let Some(path) = icon_path {
        title_left = title_left.child(
            svg()
                .path(SharedString::from(path.to_string()))
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(theme::nier_dark()),
        );
    }
    title_left = title_left.child(
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_base()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::nier_dark())
            .child(title_upper),
    );

    let mut title_row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(title_left);

    let backdrop_close_action = if close_on_backdrop_click {
        close_action.clone()
    } else {
        None
    };

    if let Some(act) = close_action {
        let cb_close = on_action.clone();
        title_row = title_row.child(
            div()
                .id("modal-close-btn")
                .group("modal-close-btn")
                .w(px(32.0))
                .h(px(32.0))
                .flex_shrink_0()
                .rounded(px(8.0))
                .border_1()
                .border_color(theme::nier_modal_close_border())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark()))
                .on_click(move |_, window, cx| {
                    cb_close.emit(act.clone(), window, cx);
                })
                .child(
                    svg()
                        .path("icons/x.svg")
                        .size(px(16.0))
                        .text_color(theme::nier_dark())
                        .group_hover("modal-close-btn", |s| s.text_color(theme::nier_light())),
                ),
        );
    }

    let mut header = div()
        .w_full()
        .flex_shrink_0()
        .px_5()
        .py_4()
        .border_b_1()
        .border_color(rgba(0x4e4b4226))
        .flex()
        .flex_col()
        .gap_1()
        .child(title_row);

    if let Some(sub) = subtitle {
        header = header.child(
            div()
                .w_full()
                .text_xs()
                .text_color(rgba(0x4e4b42b3))
                .child(sub.to_string()),
        );
    }

    let backdrop_id = SharedString::from(format!("modal-backdrop-{title}"));
    let card_id = SharedString::from(format!("modal-card-{title}"));
    let card = div()
        .w(px(width))
        .max_w(px(900.0))
        .max_h(px(500.0))
        .rounded(px(16.0))
        .overflow_hidden()
        .bg(theme::nier_light())
        .text_color(theme::nier_dark())
        .flex()
        .flex_col()
        .shadow_lg()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(header)
        .child(
            div()
                .relative()
                .w_full()
                .min_h_0()
                .child(
                    div()
                        .id("modal-body-scroll")
                        .w_full()
                        .max_h(px(340.0))
                        .p_5()
                        .overflow_y_scroll()
                        .track_scroll_id("modal-body-scroll")
                        .child(body),
                )
                .child(ui::vertical_scrollbar_light("modal-body-scroll")),
        )
        .when_some(footer, |el, f| {
            el.child(
                div()
                    .px_4()
                    .py_3()
                    .border_t_1()
                    .border_color(rgba(0x4e4b4226))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .child(f),
            )
        });

    let cb_backdrop = on_action.clone();
    let overlay = div()
        .absolute()
        .inset_0()
        .bg(rgba(0x00000099))
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if let Some(act) = &backdrop_close_action {
                cb_backdrop.emit(act.clone(), window, cx);
            }
            cx.stop_propagation();
        })
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
        .flex()
        .items_center()
        .justify_center()
        .child(ui::animated_modal_card(
            card_id,
            false,
            card.into_any_element(),
        ));

    ui::animated_modal_backdrop(backdrop_id, overlay.into_any_element())
}

#[allow(clippy::too_many_arguments)]
fn modal_button(
    id: &str,
    icon_path: Option<&str>,
    label: &str,
    dark: bool,
    disabled: bool,
    hovered: bool,
    action: ModalAction,
    on_action: UiCallback<ModalAction>,
) -> AnyElement {
    modal_button_sized(
        id, icon_path, label, dark, disabled, hovered, 34.0, 16.0, false, action, on_action,
    )
}

#[allow(clippy::too_many_arguments)]
fn modal_button_sized(
    id: &str,
    icon_path: Option<&str>,
    label: &str,
    dark: bool,
    disabled: bool,
    hovered: bool,
    height_px: f32,
    pad_x_px: f32,
    compact_text: bool,
    action: ModalAction,
    on_action: UiCallback<ModalAction>,
) -> AnyElement {
    let active_hover = hovered && !disabled;
    let (bg, fg, border): (Hsla, Hsla, Hsla) = match (dark, active_hover) {
        (true, false) => (theme::nier_dark(), theme::nier_light(), theme::nier_dark()),
        (true, true) => (
            theme::nier_dark_hover(),
            theme::nier_light(),
            theme::nier_dark(),
        ),
        (false, false) => (
            rgba(0x00000000).into(),
            theme::nier_dark(),
            rgba(0x4e4b424d).into(),
        ),
        (false, true) => (theme::nier_dark(), theme::nier_light(), theme::nier_dark()),
    };

    let id_hover = id.to_string();
    let cb_hover = on_action.clone();
    let mut btn = div()
        .id(SharedString::from(id.to_string()))
        .h(px(height_px))
        .px(px(pad_x_px))
        .rounded(px(8.0))
        .text_color(fg)
        .border_1()
        .border_color(border)
        .when(compact_text, |el| el.text_xs())
        .when(!compact_text, |el| el.text_sm())
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .when(disabled, |el| el.opacity(0.5))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .on_hover(move |is_hovered, window, cx| {
                    cb_hover.emit(ModalAction::HoverBtn(id_hover.clone(), *is_hovered), window, cx);
                })
                .on_click(move |_, window, cx| {
                    on_action.emit(action.clone(), window, cx);
                })
        });

    if let Some(path) = icon_path {
        btn = btn.child(
            svg()
                .path(SharedString::from(path.to_string()))
                .size(px(15.0))
                .flex_shrink_0()
                .text_color(fg),
        );
    }

    btn = btn.child(label.to_string());

    ui::animated_color_transition(
        SharedString::from(format!("modal-btn-bg-{id}")),
        bg,
        8.0,
        btn.into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_update_modal_is_suppressed_while_game_is_running() {
        assert!(should_show_live_update_modal(
            &UpdateStatus::Available,
            false,
            false
        ));
        assert!(!should_show_live_update_modal(
            &UpdateStatus::Available,
            true,
            false
        ));
        assert!(!should_show_live_update_modal(
            &UpdateStatus::Available,
            false,
            true
        ));
        assert!(!should_show_live_update_modal(
            &UpdateStatus::Available,
            true,
            true
        ));
    }

    #[test]
    fn live_update_modal_remains_visible_during_active_download() {
        assert!(should_show_live_update_modal(
            &UpdateStatus::Downloading,
            true,
            false
        ));
        assert!(should_show_live_update_modal(
            &UpdateStatus::Downloaded,
            true,
            false
        ));
        assert!(!should_show_live_update_modal(
            &UpdateStatus::NotAvailable,
            false,
            false
        ));
        assert!(!should_show_live_update_modal(
            &UpdateStatus::Checking,
            false,
            false
        ));
        assert!(!should_show_live_update_modal(
            &UpdateStatus::Error,
            false,
            false
        ));
    }
}

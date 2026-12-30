use super::base::{is_hovered, large_modal_base, modal_button, NoModalAction};
use crate::components as ui;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, percentage, prelude::*, px, rgba, svg, Animation, AnimationExt, AnyElement, App, Entity,
    FontWeight, Hsla, Transformation, Window,
};
use hot_ui::HotValue;
use std::time::Duration;
use yc_shared::{current_release_profile, LinuxPackageType, UpdateAction, UpdateStatus};

#[derive(Clone, Debug, HotValue)]
pub struct UpdateModalBodyProps {
    pub loading: bool,
    pub notes_markdown: String,
}

pub fn should_show_live_update_modal(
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

pub fn render(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (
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
        hovered_btn,
    ) = {
        let state = state_entity.read(cx);
        let hovered_btn = state.hovered_mod_btn_id.clone();
        let profile = current_release_profile();
        let current_ver = profile.effective_version();

        if state.show_update_preview_modal {
            let is_downloading = state.update_preview_downloading;
            let target_ver = state
                .update_preview_version
                .clone()
                .unwrap_or_else(|| current_ver.clone());
            let notes_markdown = state
                .update_preview_notes
                .as_deref()
                .map(normalize_update_notes)
                .unwrap_or_default();
            (
                true,
                state.update_preview_loading,
                is_downloading,
                state.update_preview_percent,
                current_ver,
                target_ver,
                true,
                Some(i18n::tr().update_modal_preview_badge.to_string()),
                notes_markdown,
                String::new(),
                hovered_btn,
            )
        } else {
            let info = state.updater_info.as_ref();
            let is_downloading = matches!(
                state.updater_status,
                UpdateStatus::Downloading | UpdateStatus::Downloaded
            );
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

            (
                false,
                false,
                is_downloading,
                state.updater_progress.percent.round() as i32,
                current_ver,
                info.map(|i| i.version.clone())
                    .unwrap_or_else(|| "new".to_string()),
                action == UpdateAction::Auto,
                badge_label,
                notes_markdown,
                store_btn_text,
                hovered_btn,
            )
        }
    };

    let t = i18n::tr();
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
        .when_some(badge_label, |el, badge| {
            el.child(div().ml_1().child(ui::nier_chip(
                badge,
                rgba(0x4e4b4226).into(),
                theme::nier_dark(),
            )))
        })
        .into_any_element();

    let body_props = UpdateModalBodyProps {
        loading,
        notes_markdown,
    };
    let mut slots = UiSlots::new();
    let on_action = UiCallback::new(|_: NoModalAction, _, _| {});
    let body = render_update_body_view(&body_props, &mut slots, on_action, window, cx);

    let can_dismiss = is_preview;
    let mut footer_row = div().flex().items_center().gap_2();

    if can_dismiss {
        let se_dismiss = state_entity.clone();
        footer_row = footer_row.child(modal_button(
            "update-modal-close",
            None,
            t.modal_close,
            false,
            false,
            is_hovered(&hovered_btn, "update-modal-close"),
            state_entity.clone(),
            move |_, cx| {
                se_dismiss.update(cx, |s, cx| {
                    if s.show_update_preview_modal {
                        s.close_update_preview_modal(cx);
                    }
                });
            },
        ));
    } else if !is_auto {
        footer_row = footer_row.child(modal_button(
            "update-modal-exit",
            None,
            t.update_modal_exit,
            false,
            false,
            is_hovered(&hovered_btn, "update-modal-exit"),
            state_entity.clone(),
            move |_, cx| {
                cx.quit();
            },
        ));
    }

    if is_auto {
        let btn_label = if is_downloading {
            format!("{} {percent}%", t.update_modal_updating)
        } else {
            t.update_modal_update_now.to_string()
        };
        if is_downloading {
            let dl_btn = div()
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
                .gap(px(6.0))
                .child(animated_spinner(
                    "update-modal-btn-spinner",
                    14.0,
                    theme::nier_light(),
                ))
                .child(btn_label);
            footer_row = footer_row.child(dl_btn);
        } else {
            let se_dl = state_entity.clone();
            footer_row = footer_row.child(modal_button(
                "update-modal-download",
                Some("icons/circle-arrow-down.svg"),
                &btn_label,
                true,
                false,
                is_hovered(&hovered_btn, "update-modal-download"),
                state_entity.clone(),
                move |_, cx| {
                    se_dl.update(cx, |s, cx| {
                        if s.show_update_preview_modal {
                            s.simulate_update_preview_download(cx);
                        } else {
                            s.trigger_update_download(cx);
                        }
                    });
                },
            ));
        }
    } else {
        let se_store = state_entity.clone();
        footer_row = footer_row.child(modal_button(
            "update-modal-store",
            Some("icons/external-link.svg"),
            &store_btn_text,
            true,
            false,
            is_hovered(&hovered_btn, "update-modal-store"),
            state_entity.clone(),
            move |_, cx| {
                let (is_preview, store_url, fallback_url) = {
                    let s = se_store.read(cx);
                    (
                        s.show_update_preview_modal,
                        s.updater_info.as_ref().and_then(|i| i.store_url.clone()),
                        s.updater_info
                            .as_ref()
                            .and_then(|i| i.store_fallback_url.clone()),
                    )
                };
                if is_preview {
                    se_store.update(cx, |s, cx| {
                        s.push_toast(
                            yc_bridge::ToastKind::Info,
                            i18n::tr().update_modal_preview_toast.to_string(),
                            cx,
                        );
                    });
                } else {
                    se_store
                        .read(cx)
                        .bridge
                        .open_store_url(store_url.as_deref(), fallback_url.as_deref());
                    cx.quit();
                }
            },
        ));
    }

    let on_close: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>> = if can_dismiss {
        let se_close = state_entity.clone();
        Some(Box::new(move |_, cx| {
            se_close.update(cx, |s, cx| {
                if s.show_update_preview_modal {
                    s.close_update_preview_modal(cx);
                }
            });
        }))
    } else {
        None
    };

    large_modal_base(
        Some("icons/circle-arrow-down.svg"),
        t.update_modal_title,
        Some(header_badges),
        body,
        Some(footer_row.into_any_element()),
        is_preview,
        on_close,
        window,
        cx,
    )
}

#[hot_ui::hot_ui]
pub fn render_update_body_view(
    props: &UpdateModalBodyProps,
    slots: &mut UiSlots,
    on_action: UiCallback<NoModalAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (slots, on_action, window, cx);
    let t = i18n::tr();

    if props.loading {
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
    } else if !props.notes_markdown.trim().is_empty() {
        div()
            .w_full()
            .text_sm()
            .text_color(theme::nier_dark())
            .child(ui::render_markdown(props.notes_markdown.clone()))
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

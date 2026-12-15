use crate::components::ui::{nier_button, nier_chip, ButtonVariant};
use crate::screens::main_screen::open_main_window;
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, svg, Context, Entity, Render, Window};
use std::time::Duration;
use yorha_shared::{current_release_profile, LinuxPackageType, UpdateAction, UpdateStatus};

const DISCORD_SUPPORT_URL: &str =
    "https://discord.com/channels/1082424815803179089/1269686336416387218";
const DISCORD_INVITE_URL: &str = "https://discord.com/invite/ybrNMCRT5G";

pub struct SplashScreen {
    state: Entity<AppState>,
    launched_main: bool,
    triggered_restart: bool,
    resized_for_update: bool,
}

impl SplashScreen {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |this, _, cx| {
            let status = this.state.read(cx).updater_status.clone();
            if status == UpdateStatus::Downloaded && !this.triggered_restart {
                this.triggered_restart = true;
                this.state.update(cx, |s, cx| s.trigger_update_install(cx));
            }
            cx.notify();
        })
        .detach();

        // Trigger initial update check shortly after splash appears
        let st = state.clone();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(600))
                .await;
            let _ = st.update(cx, |s, cx| s.trigger_update_check(false, cx));
        })
        .detach();

        Self {
            state,
            launched_main: false,
            triggered_restart: false,
            resized_for_update: false,
        }
    }
}

impl Render for SplashScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let status = state.updater_status.clone();
        let profile = current_release_profile();

        // Transition to main window when up-to-date
        if status == UpdateStatus::NotAvailable && !self.launched_main {
            self.launched_main = true;
            let st = self.state.clone();
            let win_handle = window.window_handle();
            cx.spawn(async move |_, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(450))
                    .await;
                let _ = cx.update(|cx| {
                    open_main_window(st.clone(), cx);
                    let _ = win_handle.update(cx, |_, win, _| {
                        win.remove_window();
                    });
                });
            })
            .detach();
        }

        // Resize splash window to 600x400 when an update is available
        if status == UpdateStatus::Available && !self.resized_for_update {
            self.resized_for_update = true;
            window.resize(gpui::size(px(600.0), px(400.0)));
        }

        let content = match status {
            UpdateStatus::Checking => div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    svg()
                        .path("app-icon.svg")
                        .w(px(56.0))
                        .h(px(65.0))
                        .text_color(theme::nier_light()),
                )
                .child(
                    div()
                        .font_family(theme::font_nier())
                        .text_size(px(28.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::nier_light())
                        .child(profile.app_name),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme::nier_light_muted())
                        .child("Checking updates..."),
                ),

            UpdateStatus::NotAvailable => div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    svg()
                        .path("app-icon.svg")
                        .w(px(56.0))
                        .h(px(65.0))
                        .text_color(theme::nier_light()),
                )
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::emerald_text())
                        .child("✓ Launching now..."),
                ),

            UpdateStatus::Available | UpdateStatus::Downloading | UpdateStatus::Downloaded => {
                let info = state.updater_info.clone();
                let is_downloading = status == UpdateStatus::Downloading;
                let pct = state.updater_progress.percent.round() as i32;
                let current_ver = profile.effective_version();
                let target_ver = info
                    .as_ref()
                    .map(|i| i.version.clone())
                    .unwrap_or_else(|| "new".to_string());
                let mandatory = info.as_ref().map(|i| i.mandatory).unwrap_or(false);
                let action = info
                    .as_ref()
                    .and_then(|i| i.update_action.clone())
                    .unwrap_or(UpdateAction::Auto);

                let badge_label = match (
                    &action,
                    info.as_ref().and_then(|i| i.package_type.clone()),
                ) {
                    (UpdateAction::Nexus, _) => Some("Nexus Mods"),
                    (_, Some(LinuxPackageType::Flatpak)) => Some("Flathub / Flatpak"),
                    (_, Some(LinuxPackageType::Snap)) => Some("Snap Store"),
                    (_, Some(LinuxPackageType::AppImage)) => Some("AppImage (Auto-update)"),
                    (_, Some(_)) => Some("Linux Package"),
                    _ => None,
                };

                let mut box_el = div()
                    .w_full()
                    .h_full()
                    .p_6()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .font_family(theme::font_nier())
                                            .text_size(px(26.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(theme::nier_light())
                                            .child(if mandatory {
                                                "Mandatory Update Required"
                                            } else {
                                                "Update Available"
                                            }),
                                    )
                                    .when_some(badge_label, |el, b| {
                                        el.child(nier_chip(
                                            b,
                                            theme::nier_light(),
                                            theme::nier_dark(),
                                        ))
                                    }),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme::amber_text())
                                    .child(format!("v{current_ver} → v{target_ver}")),
                            )
                            .when_some(info.as_ref().and_then(|i| i.notes.clone()), |el, notes| {
                                el.child(
                                    div()
                                        .p_3()
                                        .rounded(px(8.0))
                                        .bg(theme::pvp_panel_bg())
                                        .max_h(px(160.0))
                                        .overflow_hidden()
                                        .text_xs()
                                        .text_color(theme::nier_light_muted())
                                        .child(notes),
                                )
                            }),
                    );

                let actions_row = match action {
                    UpdateAction::Store | UpdateAction::Manual | UpdateAction::Nexus => {
                        let se_store = self.state.clone();
                        let store_url = info.as_ref().and_then(|i| i.store_url.clone());
                        let fallback_url =
                            info.as_ref().and_then(|i| i.store_fallback_url.clone());
                        let btn_text = match action {
                            UpdateAction::Nexus => "Open Nexus Mods".to_string(),
                            UpdateAction::Manual => "Download Update".to_string(),
                            _ => format!(
                                "Open {}",
                                info.as_ref()
                                    .and_then(|i| i.store_name.clone())
                                    .unwrap_or_else(|| "Store".to_string())
                            ),
                        };

                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                nier_button("splash-exit", "Exit", ButtonVariant::Subtle, false)
                                    .on_click(|_, _, cx| cx.quit()),
                            )
                            .child(
                                nier_button(
                                    "splash-open-store",
                                    btn_text,
                                    ButtonVariant::Light,
                                    false,
                                )
                                .on_click(move |_, _, cx| {
                                    se_store.read(cx).bridge.open_store_url(
                                        store_url.as_deref(),
                                        fallback_url.as_deref(),
                                    );
                                    cx.quit();
                                }),
                            )
                    }
                    UpdateAction::Auto => {
                        let se_dl = self.state.clone();
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                nier_button(
                                    "splash-update-now",
                                    if is_downloading {
                                        format!("Updating {pct}%...")
                                    } else {
                                        "Update Launcher".to_string()
                                    },
                                    ButtonVariant::Light,
                                    false,
                                )
                                .on_click(move |_, _, cx| {
                                    if !is_downloading {
                                        se_dl.update(cx, |s, cx| s.trigger_update_download(cx));
                                    }
                                }),
                            )
                    }
                };

                box_el = box_el.child(actions_row);
                box_el
            }

            UpdateStatus::Error | UpdateStatus::Exit => {
                let err_msg = state
                    .updater_error
                    .clone()
                    .unwrap_or_else(|| "An unexpected error occurred".to_string());
                let se_sup = self.state.clone();
                let se_inv = self.state.clone();
                let se_skip = self.state.clone();

                div()
                    .w_full()
                    .h_full()
                    .p_5()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(
                        div()
                            .text_base()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::rose_text())
                            .child("An error occurred"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::nier_light_muted())
                            .child(err_msg),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                nier_button(
                                    "splash-discord-support",
                                    "Discord Support",
                                    ButtonVariant::Subtle,
                                    false,
                                )
                                .py(px(4.0))
                                .px_3()
                                .text_xs()
                                .on_click(move |_, _, cx| {
                                    se_sup.read(cx).bridge.open_external(DISCORD_SUPPORT_URL);
                                }),
                            )
                            .child(
                                nier_button(
                                    "splash-discord-invite",
                                    "Join Discord",
                                    ButtonVariant::Subtle,
                                    false,
                                )
                                .py(px(4.0))
                                .px_3()
                                .text_xs()
                                .on_click(move |_, _, cx| {
                                    se_inv.read(cx).bridge.open_external(DISCORD_INVITE_URL);
                                }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                nier_button("splash-continue", "Continue", ButtonVariant::Light, false)
                                    .on_click(move |_, win, cx| {
                                        open_main_window(se_skip.clone(), cx);
                                        win.remove_window();
                                    }),
                            )
                            .child(
                                nier_button("splash-quit", "Exit Launcher", ButtonVariant::Danger, false)
                                    .on_click(|_, _, cx| cx.quit()),
                            ),
                    )
            }
        };

        div()
            .size_full()
            .bg(theme::nier_dark())
            .text_color(theme::nier_light())
            .flex()
            .items_center()
            .justify_center()
            .child(content)
    }
}

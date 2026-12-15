use crate::assets::{apply_window_icon, restore_and_focus_window};
use crate::screens::main_screen::open_main_window;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, percentage, prelude::*, px, rgba, size, svg, Animation, AnimationExt, Context, Entity,
    FontWeight, Hsla, Render, SharedString, TitlebarOptions, Transformation, Window, WindowBounds,
    WindowControlArea, WindowOptions,
};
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
    pub fn new(state: Entity<AppState>, trigger_check: bool, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |this, _, cx| {
            let status = this.state.read(cx).updater_status.clone();
            if status == UpdateStatus::Downloaded && !this.triggered_restart {
                this.triggered_restart = true;
                this.state.update(cx, |s, cx| s.trigger_update_install(cx));
            }
            cx.notify();
        })
        .detach();

        if trigger_check {
            let st = state.clone();
            cx.spawn(async move |_, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(600))
                    .await;
                let _ = st.update(cx, |s, cx| s.trigger_update_check(false, cx));
            })
            .detach();
        }

        let already_update_state = matches!(
            state.read(cx).updater_status,
            UpdateStatus::Available | UpdateStatus::Downloading | UpdateStatus::Downloaded
        );

        Self {
            state,
            launched_main: false,
            triggered_restart: false,
            resized_for_update: already_update_state,
        }
    }
}

pub fn open_splash_window(state: Entity<AppState>, trigger_check: bool, cx: &mut gpui::App) {
    let profile = current_release_profile();
    let (is_update_state, mandatory) = {
        let s = state.read(cx);
        let is_upd = matches!(
            s.updater_status,
            UpdateStatus::Available | UpdateStatus::Downloading | UpdateStatus::Downloaded
        );
        let mand = s.updater_info.as_ref().map(|i| i.mandatory).unwrap_or(false);
        (is_upd, mand)
    };

    let (win_size, title) = if is_update_state {
        let title = if mandatory {
            format!("Mandatory Update Required - {}", profile.app_name)
        } else {
            format!("Update Available - {}", profile.app_name)
        };
        (size(px(600.0), px(400.0)), title)
    } else {
        (size(px(400.0), px(300.0)), profile.app_name)
    };

    let bounds = WindowBounds::centered(win_size, cx);
    let _ = cx.open_window(
        WindowOptions {
            window_bounds: Some(bounds),
            is_resizable: false,
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..Default::default()
        },
        move |window, cx| {
            apply_window_icon(window);
            window.activate_window();
            restore_and_focus_window(window);
            cx.new(|cx| SplashScreen::new(state, trigger_check, cx))
        },
    );
}

/// Animated circular spinner matching HeroUI `<Spinner color="current" />`.
fn splash_spinner(id: &'static str, size_px: f32, color: Hsla) -> impl IntoElement {
    svg()
        .path("icons/spinner.svg")
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(800)).repeat(),
            |el, delta| el.with_transformation(Transformation::rotate(percentage(delta))),
        )
}

/// Compact `.tab-button` matching the React splash screen (`size="sm"`).
fn splash_tab_button(
    id: impl Into<SharedString>,
    pill: bool,
) -> gpui::Stateful<gpui::Div> {
    let radius = if pill { px(999.0) } else { px(8.0) };
    div()
        .id(id.into())
        .px_3()
        .py(px(6.0))
        .rounded(radius)
        .bg(theme::nier_light())
        .text_color(theme::nier_dark())
        .border_1()
        .border_color(theme::nier_light())
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .hover(|s| {
            s.bg(theme::nier_dark())
                .text_color(theme::nier_light())
                .border_color(theme::nier_light())
        })
}

/// Converts simple HTML release notes (used by `dangerouslySetInnerHTML` in React)
/// into clean plain text suitable for GPUI rendering.
fn format_release_notes(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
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
                    out.push_str("• ");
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
                    .timer(Duration::from_millis(500))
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

        let is_update_state = matches!(
            status,
            UpdateStatus::Available | UpdateStatus::Downloading | UpdateStatus::Downloaded
        );
        let is_error_state = matches!(status, UpdateStatus::Error | UpdateStatus::Exit);

        // Resize splash window to 600x400 and update title when an update is available
        if is_update_state && !self.resized_for_update {
            self.resized_for_update = true;
            let mandatory = state
                .updater_info
                .as_ref()
                .map(|i| i.mandatory)
                .unwrap_or(false);
            let title = if mandatory {
                format!("Mandatory Update Required - {}", profile.app_name)
            } else {
                format!("Update Available - {}", profile.app_name)
            };
            window.set_window_title(&title);
            window.resize(gpui::size(px(600.0), px(400.0)));
        }

        let mut root = div()
            .size_full()
            .relative()
            .bg(theme::nier_dark())
            .text_color(theme::nier_light())
            .font_family(theme::FONT_UI)
            .flex()
            .flex_col()
            .items_center();

        if is_update_state {
            root = root.justify_start().pt_4().gap_2();
        } else {
            root = root.justify_center().gap_8();
        }

        // Persistent YoRHa title (large centered during checking/up-to-date, compact top-center on update/error)
        let title_el = if is_update_state || is_error_state {
            div()
                .absolute()
                .top_4()
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .font_family(theme::font_nier())
                .text_size(px(18.0))
                .text_color(theme::nier_light())
                .window_control_area(WindowControlArea::Drag)
                .child(profile.app_name.clone())
        } else {
            div()
                .font_family(theme::font_nier())
                .text_size(px(36.0))
                .text_color(theme::nier_light())
                .window_control_area(WindowControlArea::Drag)
                .child(profile.app_name.clone())
        };

        root = root.child(title_el);

        match status {
            UpdateStatus::Checking => {
                root = root
                    .child(splash_spinner(
                        "splash-checking-spinner",
                        40.0,
                        theme::nier_light(),
                    ))
                    .child(
                        div()
                            .text_base()
                            .text_color(theme::nier_light())
                            .child("Checking updates"),
                    );
            }

            UpdateStatus::NotAvailable => {
                root = root
                    .child(
                        svg()
                            .path("icons/circle-check.svg")
                            .size(px(40.0))
                            .text_color(theme::nier_light()),
                    )
                    .child(
                        div()
                            .text_base()
                            .text_color(theme::nier_light())
                            .child("Launching now..."),
                    );
            }

            UpdateStatus::Available | UpdateStatus::Downloading | UpdateStatus::Downloaded => {
                let info = state.updater_info.clone();
                let is_downloading =
                    matches!(status, UpdateStatus::Downloading | UpdateStatus::Downloaded);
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
                let package_type = info.as_ref().and_then(|i| i.package_type.clone());

                let badge_label = match (&action, &package_type) {
                    (UpdateAction::Nexus, _) => Some("Nexus Mods"),
                    (_, Some(LinuxPackageType::Flatpak)) => Some("Flathub / Flatpak"),
                    (_, Some(LinuxPackageType::Snap)) => Some("Snap Store"),
                    (_, Some(LinuxPackageType::AppImage)) => Some("AppImage (Auto-update)"),
                    (_, Some(_)) => Some("Linux Package"),
                    _ => None,
                };

                let notes_text = info
                    .as_ref()
                    .and_then(|i| i.notes.as_deref())
                    .map(format_release_notes)
                    .unwrap_or_default();

                // Left column: icon, title, optional badge, version transition, mandatory note
                let left_col = div()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path("icons/circle-arrow-down.svg")
                            .size(px(72.0))
                            .text_color(theme::nier_light()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_light())
                            .child(div().text_base().text_center().child(if mandatory {
                                "Mandatory Update Required"
                            } else {
                                "Update Available"
                            }))
                            .when_some(badge_label, |el, badge| {
                                el.child(
                                    div()
                                        .bg(rgba(0x00000066))
                                        .px_2()
                                        .py(px(2.0))
                                        .border_1()
                                        .border_color(rgba(0xcdc8b033))
                                        .rounded(px(2.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(px(11.0))
                                        .text_color(theme::nier_light())
                                        .child(badge),
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .text_base()
                                    .child(current_ver)
                                    .child(
                                        svg()
                                            .path("icons/arrow-right.svg")
                                            .size(px(18.0))
                                            .text_color(theme::nier_light()),
                                    )
                                    .child(target_ver),
                            )
                            .when(mandatory, |el| {
                                el.child(
                                    div()
                                        .max_w(px(208.0))
                                        .font_weight(FontWeight::NORMAL)
                                        .text_color(rgba(0xcdc8b0d9))
                                        .text_xs()
                                        .text_center()
                                        .child(
                                            "You must update to the latest version to continue using this application.",
                                        ),
                                )
                            }),
                    );

                // Right column: light NieR notes card
                let notes_card = div()
                    .id("splash-notes-scroll")
                    .flex()
                    .flex_col()
                    .gap_1()
                    .bg(theme::nier_light())
                    .p_2()
                    .rounded(px(6.0))
                    .min_w(px(200.0))
                    .max_w(px(300.0))
                    .max_h(px(130.0))
                    .overflow_y_scroll()
                    .text_color(theme::nier_dark())
                    .text_sm()
                    .child(div().font_weight(FontWeight::BOLD).child(
                        if action == UpdateAction::Nexus {
                            "Changelog:"
                        } else {
                            "Notes:"
                        },
                    ))
                    .child(div().child(notes_text));

                // Bottom-right floating action bar
                let actions_bar = match action {
                    UpdateAction::Store | UpdateAction::Manual | UpdateAction::Nexus => {
                        let se_store = self.state.clone();
                        let store_url = info.as_ref().and_then(|i| i.store_url.clone());
                        let fallback_url =
                            info.as_ref().and_then(|i| i.store_fallback_url.clone());
                        let btn_text = if action == UpdateAction::Nexus {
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
                                info.as_ref()
                                    .and_then(|i| i.store_name.clone())
                                    .unwrap_or_else(|| "Store".to_string())
                            )
                        };

                        div()
                            .absolute()
                            .right_4()
                            .bottom_4()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                splash_tab_button("splash-exit", true)
                                    .child("Exit")
                                    .on_click(|_, _, cx| cx.quit()),
                            )
                            .child(
                                splash_tab_button("splash-open-store", true)
                                    .child(btn_text)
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
                        let btn_label = if is_downloading {
                            format!("Updating {pct}%")
                        } else {
                            "Update Launcher".to_string()
                        };

                        let mut btn = splash_tab_button("splash-update-now", true);
                        if is_downloading {
                            btn = btn.opacity(0.8).child(splash_spinner(
                                "splash-btn-spinner",
                                14.0,
                                theme::nier_dark(),
                            ));
                        }
                        btn = btn.child(btn_label).on_click(move |_, _, cx| {
                            if !is_downloading {
                                se_dl.update(cx, |s, cx| s.trigger_update_download(cx));
                            }
                        });

                        div()
                            .absolute()
                            .right_4()
                            .bottom_4()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(btn)
                    }
                };

                root = root
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_1()
                            .justify_around()
                            .items_center()
                            .gap_12()
                            .p_6()
                            .w_full()
                            .child(left_col)
                            .child(notes_card),
                    )
                    .child(actions_bar);
            }

            UpdateStatus::Error | UpdateStatus::Exit => {
                let se_sup = self.state.clone();
                let se_inv = self.state.clone();
                let se_retry = self.state.clone();

                let error_card = div()
                    .id("splash-error-scroll")
                    .flex()
                    .flex_col()
                    .gap_1()
                    .bg(theme::nier_light())
                    .p_2()
                    .rounded(px(6.0))
                    .max_w(px(300.0))
                    .max_h(px(130.0))
                    .overflow_y_scroll()
                    .text_color(theme::nier_dark())
                    .text_sm()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .child(
                                "Check your Internet connection, if the problem persists report it on the ",
                            )
                            .child(
                                div()
                                    .id("splash-discord-channel-link")
                                    .font_weight(FontWeight::BOLD)
                                    .cursor_pointer()
                                    .hover(|s| s.underline())
                                    .on_click(move |_, _, cx| {
                                        se_sup.read(cx).bridge.open_external(DISCORD_SUPPORT_URL);
                                    })
                                    .child("Discord channel"),
                            )
                            .child("."),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .child("If you do not have access to the channel, ")
                            .child(
                                div()
                                    .id("splash-discord-invite-link")
                                    .font_weight(FontWeight::BOLD)
                                    .cursor_pointer()
                                    .hover(|s| s.underline())
                                    .on_click(move |_, _, cx| {
                                        se_inv.read(cx).bridge.open_external(DISCORD_INVITE_URL);
                                    })
                                    .child("there is an invitation"),
                            )
                            .child(" to the server."),
                    );

                root = root.child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .justify_center()
                        .items_center()
                        .gap_2()
                        .w_full()
                        .pt_8()
                        .px_4()
                        .child(
                            svg()
                                .path("icons/x.svg")
                                .size(px(30.0))
                                .text_color(theme::nier_light()),
                        )
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_base()
                                .text_color(theme::nier_light())
                                .child("An error occurred"),
                        )
                        .child(error_card)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_2()
                                .mt_4()
                                .child(
                                    splash_tab_button("splash-restart", false)
                                        .child("Restart Launcher")
                                        .on_click(move |_, _, cx| {
                                            se_retry.update(cx, |s, cx| {
                                                s.updater_error = None;
                                                s.updater_status = UpdateStatus::Checking;
                                                s.trigger_update_check(false, cx);
                                            });
                                        }),
                                )
                                .child(
                                    splash_tab_button("splash-exit-error", false)
                                        .child("Exit Launcher")
                                        .on_click(|_, _, cx| cx.quit()),
                                ),
                        ),
                );
            }
        }

        root
    }
}

use crate::assets::{apply_window_icon, restore_and_focus_window};
use crate::components::{self as ui, ScrollTrackExt};
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::i18n;
use crate::screens::main_screen::{open_main_window, resolve_saved_display};
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, percentage, prelude::*, px, rgba, size, svg, Animation, AnimationExt, AnyElement, App,
    Context, Entity, FontWeight, Hsla, Render, SharedString, TitlebarOptions, Transformation,
    Window, WindowBounds, WindowControlArea, WindowOptions,
};
use hot_ui::{HotAction, HotValue};
use std::time::Duration;
use yc_shared::{current_release_profile, LinuxPackageType, UpdateAction, UpdateStatus};

const DISCORD_SUPPORT_URL: &str =
    "https://discord.com/channels/1082424815803179089/1269686336416387218";
const DISCORD_INVITE_URL: &str = "https://discord.com/invite/ybrNMCRT5G";

#[derive(Clone, Debug, HotValue)]
pub enum SplashMode {
    Checking,
    NotAvailable,
    Update {
        is_downloading: bool,
        percent: i32,
        current_ver: String,
        target_ver: String,
        mandatory: bool,
        is_nexus: bool,
        is_auto: bool,
        badge_label: Option<String>,
        notes_text: String,
        store_btn_text: String,
    },
    Error,
}

#[derive(Clone, Debug, HotValue)]
pub struct SplashProps {
    pub app_name: String,
    pub mode: SplashMode,
}

#[derive(Clone, Debug, HotAction)]
pub enum SplashAction {
    Quit,
    OpenStore,
    DownloadUpdate,
    OpenDiscordSupport,
    OpenDiscordInvite,
    RetryCheck,
}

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

    let (display_id, bounds) = if let Some(display) = resolve_saved_display(cx) {
        let center = display.bounds().center();
        let origin = gpui::point(
            center.x - win_size.width / 2.0,
            center.y - win_size.height / 2.0,
        );
        (
            Some(display.id()),
            WindowBounds::Windowed(gpui::Bounds::new(origin, win_size)),
        )
    } else {
        (None, WindowBounds::centered(win_size, cx))
    };
    let _ = cx.open_window(
        WindowOptions {
            window_bounds: Some(bounds),
            display_id,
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
fn splash_spinner(id: &'static str, size_px: f32, color: Hsla) -> AnyElement {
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
        .into_any_element()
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
        let profile = current_release_profile();
        let (status, info, localized_notes, pct) = {
            let state = self.state.read(cx);
            (
                state.updater_status.clone(),
                state.updater_info.clone(),
                state.localized_update_notes.clone(),
                state.updater_progress.percent.round() as i32,
            )
        };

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

        // Resize splash window to 600x400 and update title when an update is available
        if is_update_state && !self.resized_for_update {
            self.resized_for_update = true;
            let mandatory = info.as_ref().map(|i| i.mandatory).unwrap_or(false);
            let title = if mandatory {
                format!("Mandatory Update Required - {}", profile.app_name)
            } else {
                format!("Update Available - {}", profile.app_name)
            };
            window.set_window_title(&title);
            window.resize(gpui::size(px(600.0), px(400.0)));
        }

        let mut slots = UiSlots::new();
        let mode = match status {
            UpdateStatus::Checking => {
                slots = slots.with(
                    "checking_spinner",
                    splash_spinner("splash-checking-spinner", 40.0, theme::nier_light()),
                );
                SplashMode::Checking
            }
            UpdateStatus::NotAvailable => SplashMode::NotAvailable,
            UpdateStatus::Available | UpdateStatus::Downloading | UpdateStatus::Downloaded => {
                let is_downloading =
                    matches!(status, UpdateStatus::Downloading | UpdateStatus::Downloaded);
                if is_downloading {
                    slots = slots.with(
                        "btn_spinner",
                        splash_spinner("splash-btn-spinner", 14.0, theme::nier_dark()),
                    );
                }
                let action = info
                    .as_ref()
                    .and_then(|i| i.update_action.clone())
                    .unwrap_or(UpdateAction::Auto);
                let package_type = info.as_ref().and_then(|i| i.package_type.clone());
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
                        info.as_ref()
                            .and_then(|i| i.store_name.clone())
                            .unwrap_or_else(|| "Store".to_string())
                    )
                };

                SplashMode::Update {
                    is_downloading,
                    percent: pct,
                    current_ver: profile.effective_version(),
                    target_ver: info
                        .as_ref()
                        .map(|i| i.version.clone())
                        .unwrap_or_else(|| "new".to_string()),
                    mandatory: info.as_ref().map(|i| i.mandatory).unwrap_or(false),
                    is_nexus: action == UpdateAction::Nexus,
                    is_auto: action == UpdateAction::Auto,
                    badge_label,
                    notes_text: {
                        let active_locale = i18n::current_locale().code();
                        let localized_for_current = localized_notes
                            .as_ref()
                            .filter(|(ver, loc, _)| {
                                loc == active_locale
                                    && info.as_ref().is_some_and(|i| i.version == *ver)
                            })
                            .map(|(_, _, notes)| notes.as_str());
                        localized_for_current
                            .or_else(|| info.as_ref().and_then(|i| i.notes.as_deref()))
                            .map(format_release_notes)
                            .unwrap_or_default()
                    },
                    store_btn_text,
                }
            }
            UpdateStatus::Error | UpdateStatus::Exit => SplashMode::Error,
        };

        let props = SplashProps {
            app_name: profile.app_name,
            mode,
        };

        let se = self.state.clone();
        let store_url = info.as_ref().and_then(|i| i.store_url.clone());
        let fallback_url = info.as_ref().and_then(|i| i.store_fallback_url.clone());
        let on_action = UiCallback::new(move |action: SplashAction, _window, cx| match action {
            SplashAction::Quit => cx.quit(),
            SplashAction::OpenStore => {
                se.read(cx)
                    .bridge
                    .open_store_url(store_url.as_deref(), fallback_url.as_deref());
                cx.quit();
            }
            SplashAction::DownloadUpdate => {
                se.update(cx, |s, cx| s.trigger_update_download(cx));
            }
            SplashAction::OpenDiscordSupport => {
                se.read(cx).bridge.open_external(DISCORD_SUPPORT_URL);
            }
            SplashAction::OpenDiscordInvite => {
                se.read(cx).bridge.open_external(DISCORD_INVITE_URL);
            }
            SplashAction::RetryCheck => {
                se.update(cx, |s, cx| {
                    s.updater_error = None;
                    s.updater_status = UpdateStatus::Checking;
                    s.trigger_update_check(false, cx);
                });
            }
        });

        render_splash_view(&props, &mut slots, on_action, window, cx)
    }
}

#[hot_ui::hot_ui]
pub fn render_splash_view(
    props: &SplashProps,
    slots: &mut UiSlots,
    on_action: UiCallback<SplashAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let is_update_state = matches!(&props.mode, SplashMode::Update { .. });
    let is_error_state = matches!(&props.mode, SplashMode::Error);

    let mut root = div()
        .size_full()
        .relative()
        .bg(theme::nier_dark())
        .text_color(theme::nier_light())
        .font_family(theme::font_ui())
        .flex()
        .flex_col()
        .items_center();

    if is_update_state {
        root = root.justify_start().pt_4().gap_2();
    } else {
        root = root.justify_center().gap_8();
    }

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
            .child(props.app_name.clone())
    } else {
        div()
            .font_family(theme::font_nier())
            .text_size(px(36.0))
            .text_color(theme::nier_light())
            .window_control_area(WindowControlArea::Drag)
            .child(props.app_name.clone())
    };

    root = root.child(title_el);

    match &props.mode {
        SplashMode::Checking => {
            if let Some(spinner) = slots.try_take("checking_spinner") {
                root = root.child(spinner);
            }
            root = root.child(
                div()
                    .text_base()
                    .text_color(theme::nier_light())
                    .child(i18n::tr().splash_checking_updates),
            );
        }

        SplashMode::NotAvailable => {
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
                        .child(i18n::tr().splash_launching_now),
                );
        }

        SplashMode::Update {
            is_downloading,
            percent,
            current_ver,
            target_ver,
            mandatory,
            is_nexus,
            is_auto,
            badge_label,
            notes_text,
            store_btn_text,
        } => {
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
                        .child(div().text_base().text_center().child(if *mandatory {
                            "Mandatory Update Required"
                        } else {
                            "Update Available"
                        }))
                        .when_some(badge_label.clone(), |el, badge| {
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
                                .child(current_ver.clone())
                                .child(
                                    svg()
                                        .path("icons/arrow-right.svg")
                                        .size(px(18.0))
                                        .text_color(theme::nier_light()),
                                )
                                .child(target_ver.clone()),
                        )
                        .when(*mandatory, |el| {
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

            let notes_card = div()
                .relative()
                .bg(theme::nier_light())
                .rounded(px(6.0))
                .min_w(px(200.0))
                .max_w(px(300.0))
                .overflow_hidden()
                .child(
                    div()
                        .id("splash-notes-scroll")
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_2()
                        .pr(px(14.0))
                        .max_h(px(130.0))
                        .overflow_y_scroll()
                        .track_scroll_id("splash-notes-scroll")
                        .text_color(theme::nier_dark())
                        .text_sm()
                        .child(div().font_weight(FontWeight::BOLD).child(if *is_nexus {
                            "Changelog:"
                        } else {
                            "Notes:"
                        }))
                        .child(ui::render_markdown(notes_text.clone())),
                )
                .child(ui::vertical_scrollbar_light("splash-notes-scroll"));

            let actions_bar = if !*is_auto {
                let cb_quit = on_action.clone();
                let cb_store = on_action.clone();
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
                            .child(i18n::tr().splash_exit)
                            .on_click(move |_, window, cx| {
                                cb_quit.emit(SplashAction::Quit, window, cx);
                            }),
                    )
                    .child(
                        splash_tab_button("splash-open-store", true)
                            .child(store_btn_text.clone())
                            .on_click(move |_, window, cx| {
                                cb_store.emit(SplashAction::OpenStore, window, cx);
                            }),
                    )
            } else {
                let cb_dl = on_action.clone();
                let downloading = *is_downloading;
                let btn_label = if downloading {
                    format!("Updating {percent}%")
                } else {
                    "Update Launcher".to_string()
                };

                let mut btn = splash_tab_button("splash-update-now", true);
                if downloading {
                    btn = btn.opacity(0.8);
                    if let Some(sp) = slots.try_take("btn_spinner") {
                        btn = btn.child(sp);
                    }
                }
                btn = btn.child(btn_label).on_click(move |_, window, cx| {
                    if !downloading {
                        cb_dl.emit(SplashAction::DownloadUpdate, window, cx);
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

        SplashMode::Error => {
            let cb_sup = on_action.clone();
            let cb_inv = on_action.clone();
            let cb_retry = on_action.clone();
            let cb_exit = on_action.clone();

            let error_card = div()
                .relative()
                .bg(theme::nier_light())
                .rounded(px(6.0))
                .max_w(px(300.0))
                .overflow_hidden()
                .child(
                    div()
                        .id("splash-error-scroll")
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_2()
                        .pr(px(14.0))
                        .max_h(px(130.0))
                        .overflow_y_scroll()
                        .track_scroll_id("splash-error-scroll")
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
                                        .on_click(move |_, window, cx| {
                                            cb_sup.emit(SplashAction::OpenDiscordSupport, window, cx);
                                        })
                                        .child(i18n::tr().splash_discord_channel),
                                )
                                .child("."),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .child(i18n::tr().splash_no_access_prefix)
                                .child(
                                    div()
                                        .id("splash-discord-invite-link")
                                        .font_weight(FontWeight::BOLD)
                                        .cursor_pointer()
                                        .hover(|s| s.underline())
                                        .on_click(move |_, window, cx| {
                                            cb_inv.emit(SplashAction::OpenDiscordInvite, window, cx);
                                        })
                                        .child(i18n::tr().splash_invitation_link),
                                )
                                .child(i18n::tr().splash_no_access_suffix),
                        ),
                )
                .child(ui::vertical_scrollbar_light("splash-error-scroll"));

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
                            .child(i18n::tr().splash_error_occurred),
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
                                    .child(i18n::tr().splash_restart_launcher)
                                    .on_click(move |_, window, cx| {
                                        cb_retry.emit(SplashAction::RetryCheck, window, cx);
                                    }),
                            )
                            .child(
                                splash_tab_button("splash-exit-error", false)
                                    .child(i18n::tr().splash_exit_launcher)
                                    .on_click(move |_, window, cx| {
                                        cb_exit.emit(SplashAction::Quit, window, cx);
                                    }),
                            ),
                    ),
            );
        }
    }

    root.into_any_element()
}

/// Compact `.tab-button` matching the React splash screen (`size="sm"`).
fn splash_tab_button(id: &str, pill: bool) -> gpui::Stateful<gpui::Div> {
    let radius = if pill { px(999.0) } else { px(8.0) };
    div()
        .id(SharedString::from(id.to_string()))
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
            s.bg(rgba(0xded9c5ff))
                .border_color(theme::nier_light())
        })
}

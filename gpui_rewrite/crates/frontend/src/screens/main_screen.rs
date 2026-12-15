use crate::assets::{apply_window_icon, blurred_default_bg};
use crate::components::browse::render_browse;
use crate::components::library::render_library;
use crate::components::mod_view::render_mod_view;
use crate::components::modals::render_modals;
use crate::components::settings::render_settings;
use crate::components::top_navigation::render_top_navigation;
use crate::components::ui::background_image_skeleton;
use crate::screens::splash::open_splash_window;
use crate::state::{AppState, CachedImageState};
use crate::theme;
use gpui::{
    deferred, div, img, prelude::*, px, rgba, size, svg, Context, Entity, ImageSource, MouseButton,
    ObjectFit, Render, Resource, SharedString, TitlebarOptions, Window, WindowBounds,
    WindowOptions,
};
use std::time::{Duration, Instant};
use yorha_bridge::ToastKind;
use yorha_shared::{current_release_profile, UpdateStatus};

pub struct MainScreen {
    state: Entity<AppState>,
    last_version_click: Option<Instant>,
    opened_update_splash: bool,
}

impl MainScreen {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        Self {
            state,
            last_version_click: None,
            opened_update_splash: false,
        }
    }
}

pub fn close_main_window_when_saved(
    state: Entity<AppState>,
    window: &mut Window,
    quit_after: bool,
    cx: &mut gpui::App,
) {
    if !state.read(cx).has_pending_config_save() {
        window.remove_window();
        if quit_after {
            cx.quit();
        }
        return;
    }

    let win_handle = window.window_handle();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .spawn(async {
                    yorha_backend::config_store::wait_for_pending_config_saves();
                })
                .await;

            let still_pending = state
                .read_with(cx, |s, _| s.has_pending_config_save())
                .unwrap_or(false);
            if !still_pending {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
        }

        let _ = cx.update(|cx| {
            let _ = win_handle.update(cx, |_, win, _| {
                win.remove_window();
            });
            if quit_after {
                cx.quit();
            }
        });
    })
    .detach();
}

pub fn open_main_window(state: Entity<AppState>, cx: &mut gpui::App) {
    let bounds = WindowBounds::centered(size(px(1050.0), px(550.0)), cx);
    let _ = cx.open_window(
        WindowOptions {
            window_bounds: Some(bounds),
            is_resizable: false,
            titlebar: Some(TitlebarOptions {
                title: Some(current_release_profile().app_name.into()),
                appears_transparent: true,
                traffic_light_position: Some(gpui::point(px(16.0), px(16.0))),
            }),
            ..Default::default()
        },
        move |window, cx| {
            apply_window_icon(window);
            let st_close = state.clone();
            window.on_window_should_close(cx, move |win, cx| {
                if !st_close.read(cx).has_pending_config_save() {
                    return true;
                }
                close_main_window_when_saved(st_close.clone(), win, false, cx);
                false
            });
            cx.new(|cx| MainScreen::new(state, cx))
        },
    );
}

impl Render for MainScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // If a background or manual update check found an available update, wait for any
        // pending config save to complete, then open the update splash and close the main window.
        if self.state.read(cx).updater_status == UpdateStatus::Available
            && !self.opened_update_splash
        {
            self.opened_update_splash = true;
            let st = self.state.clone();
            let win_handle = window.window_handle();
            cx.spawn(async move |_, cx| {
                loop {
                    cx.background_executor()
                        .spawn(async {
                            yorha_backend::config_store::wait_for_pending_config_saves();
                        })
                        .await;

                    let still_pending = st
                        .read_with(cx, |s, _| s.has_pending_config_save())
                        .unwrap_or(false);
                    if !still_pending {
                        break;
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(50))
                        .await;
                }

                let _ = cx.update(|cx| {
                    open_splash_window(st, false, cx);
                    let _ = win_handle.update(cx, |_, win, _| {
                        win.remove_window();
                    });
                });
            })
            .detach();
        }

        let (mod_bg_url, needs_bg_fetch, missing_cover_urls) = {
            let state = self.state.read(cx);
            let is_mod_screen = state.config.current_tab.starts_with("mod-")
                && state.current_sub_tab != "settings";
            let url = if is_mod_screen {
                state
                    .current_manifest()
                    .and_then(|m| m.assets().background_image.clone())
                    .filter(|s| !s.trim().is_empty())
            } else {
                None
            };
            let needs_fetch = url
                .as_ref()
                .map(|u| !state.blurred_bg_cache.contains_key(u))
                .unwrap_or(false);

            let mut missing_covers = Vec::new();
            if state.config.current_tab == "browse" || state.config.current_tab == "library" {
                for m in &state.catalog.mods {
                    if let Some(bg) = m
                        .assets()
                        .background_image
                        .as_ref()
                        .filter(|s| !s.trim().is_empty())
                    {
                        if !state.cover_image_cache.contains_key(bg) {
                            missing_covers.push(bg.clone());
                        }
                    }
                }
            }

            (url, needs_fetch, missing_covers)
        };

        if needs_bg_fetch {
            if let Some(url) = mod_bg_url.clone() {
                self.state.update(cx, |s, cx| s.ensure_blurred_bg(url, cx));
            }
        }
        if !missing_cover_urls.is_empty() {
            self.state.update(cx, |s, cx| {
                for url in missing_cover_urls {
                    s.ensure_cover_image(url, cx);
                }
            });
        }

        let state = self.state.read(cx);
        let profile = current_release_profile();
        let current_tab = state.config.current_tab.clone();
        let current_sub = state.current_sub_tab.clone();

        let bg_state = mod_bg_url
            .as_ref()
            .map(|u| state.blurred_bg_cache.get(u).cloned().unwrap_or(CachedImageState::Loading));

        let is_mod_bg_loading = matches!(bg_state, Some(CachedImageState::Loading));

        let active_bg_image = match bg_state {
            Some(CachedImageState::Loaded(img)) => Some(img),
            Some(CachedImageState::Loading) => None,
            Some(CachedImageState::Failed) | None => blurred_default_bg(),
        };

        let is_fixed_pvp_view = current_tab == "mod-nao-pvp"
            && matches!(current_sub.as_str(), "leaderboard" | "matches" | "stats");

        let body_content = if current_tab == "settings" || current_sub == "settings" {
            render_settings(self.state.clone(), state)
        } else if current_tab == "browse" {
            render_browse(self.state.clone(), state)
        } else if current_tab == "library" {
            render_library(self.state.clone(), state)
        } else if let Some(manifest) = state.current_manifest() {
            render_mod_view(self.state.clone(), state, &manifest, window)
        } else {
            render_browse(self.state.clone(), state)
        };

        // Top-right YoRHa-styled toast stack
        let mut toast_layer = div()
            .absolute()
            .top(px(theme::TOP_NAV_HEIGHT + 12.0))
            .right(px(20.0))
            .flex()
            .flex_col()
            .items_end()
            .gap_2();

        for toast in &state.toasts {
            let (border_accent, icon_path) = match toast.kind {
                ToastKind::Success => (theme::success_bg(), "icons/check.svg"),
                ToastKind::Error => (theme::danger_bg(), "icons/alert-triangle.svg"),
                ToastKind::Info => (theme::nier_dark(), "icons/info-circle.svg"),
            };
            let toast_id = toast.id;
            let se_dismiss = self.state.clone();
            toast_layer = toast_layer.child(
                div()
                    .id(SharedString::from(format!("toast-{toast_id}")))
                    .min_w(px(240.0))
                    .max_w(px(380.0))
                    .px_3()
                    .py(px(10.0))
                    .rounded(px(10.0))
                    .bg(theme::nier_light_95())
                    .border_l(px(4.0))
                    .border_color(border_accent)
                    .shadow_lg()
                    .occlude()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .size(px(32.0))
                            .rounded_full()
                            .bg(theme::nier_dark())
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg()
                                    .path(icon_path)
                                    .size(px(20.0))
                                    .text_color(theme::nier_light()),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::nier_dark())
                            .child(toast.message.clone()),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("toast-dismiss-{toast_id}")))
                            .size(px(22.0))
                            .rounded(px(6.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgba(0x4e4b4226)))
                            .on_click(move |_, _, cx| {
                                se_dismiss.update(cx, |s, cx| s.dismiss_toast(toast_id, cx));
                            })
                            .child(
                                svg()
                                    .path("icons/x.svg")
                                    .size(px(13.0))
                                    .text_color(theme::nier_dark()),
                            ),
                    ),
            );
        }

        // Version badge (double-click activates Easter Egg)
        let version_text = format!("v{}", profile.effective_version());
        let version_badge = div()
            .id("version-easter-egg")
            .absolute()
            .right_0()
            .bottom_0()
            .px_2()
            .py(px(2.0))
            .text_xs()
            .text_color(theme::nier_light())
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                let now = Instant::now();
                let is_double = this
                    .last_version_click
                    .map(|prev| now.duration_since(prev) <= Duration::from_millis(450))
                    .unwrap_or(false);
                this.last_version_click = Some(now);
                if is_double {
                    this.state.update(cx, |s, cx| {
                        s.is_easter_egg_active = !s.is_easter_egg_active;
                        s.push_toast(
                            ToastKind::Info,
                            if s.is_easter_egg_active {
                                "Developer mode enabled".to_string()
                            } else {
                                "Developer mode disabled".to_string()
                            },
                            cx,
                        );
                    });
                }
            }))
            .child(version_text);

        let modal_overlay = render_modals(self.state.clone(), state, window);
        let se_dismiss_menu = self.state.clone();
        let se_root_blur = self.state.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme::nier_dark())
            .font_family(theme::FONT_UI)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let search_focused = se_root_blur.read(cx).pvp_search_focus.is_focused(window);
                if search_focused {
                    window.blur();
                    se_root_blur.update(cx, |s, cx| {
                        s.pvp.search_open = false;
                        cx.notify();
                    });
                }
            })
            .child(render_top_navigation(self.state.clone(), state))
            .child(
                // Main container with NieR bg.png + darken overlay
                div()
                    .flex_1()
                    .w_full()
                    .relative()
                    .overflow_hidden()
                    .child(if is_mod_bg_loading {
                        background_image_skeleton()
                    } else if let Some(render_img) = active_bg_image {
                        img(ImageSource::Render(render_img))
                            .object_fit(ObjectFit::Cover)
                            .absolute()
                            .inset_0()
                            .size_full()
                            .into_any_element()
                    } else {
                        img(ImageSource::Resource(Resource::Embedded("bg.png".into())))
                            .object_fit(ObjectFit::Cover)
                            .absolute()
                            .inset_0()
                            .size_full()
                            .into_any_element()
                    })
                    .child(div().absolute().inset_0().bg(theme::overlay_darken()))
                    .child(if is_fixed_pvp_view {
                        div()
                            .id("main-fixed-container")
                            .relative()
                            .size_full()
                            .px(px(30.0))
                            .py(px(16.0))
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(body_content)
                            .into_any_element()
                    } else {
                        div()
                            .id("main-scroll-container")
                            .relative()
                            .size_full()
                            .px(px(30.0))
                            .py(px(16.0))
                            .overflow_y_scroll()
                            .child(body_content)
                            .into_any_element()
                    }),
            )
            .child(version_badge)
            .when(
                state.show_account_menu
                    || state.show_mod_menu
                    || state.pvp.show_season_dropdown
                    || state.pvp.search_open,
                |el| {
                let se_dismiss_right = se_dismiss_menu.clone();
                el.child(
                    div()
                        .id("menu-dismiss-backdrop")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            if se_dismiss_menu.read(cx).pvp_search_focus.is_focused(window) {
                                window.blur();
                            }
                            se_dismiss_menu.update(cx, |s, cx| {
                                s.show_account_menu = false;
                                s.show_mod_menu = false;
                                s.pvp.show_season_dropdown = false;
                                s.pvp.search_open = false;
                                s.hovered_nav_id = None;
                                s.hovered_mod_btn_id = None;
                                cx.notify();
                            });
                            cx.stop_propagation();
                        })
                        .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                            if se_dismiss_right.read(cx).pvp_search_focus.is_focused(window) {
                                window.blur();
                            }
                            se_dismiss_right.update(cx, |s, cx| {
                                s.show_account_menu = false;
                                s.show_mod_menu = false;
                                s.pvp.show_season_dropdown = false;
                                s.pvp.search_open = false;
                                s.hovered_nav_id = None;
                                s.hovered_mod_btn_id = None;
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }),
                )
            },
            )
            .when(!state.toasts.is_empty(), |el| {
                el.child(deferred(toast_layer).with_priority(30))
            })
            .when_some(modal_overlay, |el, modal| {
                el.child(deferred(modal).with_priority(20))
            })
    }
}

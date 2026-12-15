use crate::assets::{apply_window_icon, blurred_default_bg};
use crate::components::browse::render_browse;
use crate::components::library::render_library;
use crate::components::mod_view::render_mod_view;
use crate::components::modals::render_modals;
use crate::components::settings::render_settings;
use crate::components::top_navigation::render_top_navigation;
use crate::components::ui::background_image_skeleton;
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::screens::splash::open_splash_window;
use crate::state::{AppState, CachedImageState};
use crate::theme;
use gpui::{
    deferred, div, img, prelude::*, px, rgba, size, svg, AnyElement, App, Context, Entity,
    FontWeight, ImageSource, MouseButton, ObjectFit, Render, Resource, SharedString,
    TitlebarOptions, Window, WindowBounds, WindowOptions,
};
use hot_ui::{HotAction, HotValue};
use std::time::{Duration, Instant};
use yorha_bridge::ToastKind;
use yorha_shared::{current_release_profile, UpdateStatus};

#[derive(Clone, Debug, HotValue)]
pub enum MainToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, Debug, HotValue)]
pub struct MainToastItem {
    pub id: u64,
    pub kind: MainToastKind,
    pub message: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct MainScreenProps {
    pub is_fixed_pvp_view: bool,
    pub version_text: String,
    pub toasts: Vec<MainToastItem>,
    pub has_open_overlay_menu: bool,
}

#[derive(Clone, Debug, HotAction)]
pub enum MainScreenAction {
    BlurRootSearch,
    DismissAllMenus,
    DismissToast(u64),
    VersionClick,
}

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

    fn handle_version_click(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let is_double = self
            .last_version_click
            .map(|prev| now.duration_since(prev) <= Duration::from_millis(450))
            .unwrap_or(false);
        self.last_version_click = Some(now);
        if is_double {
            self.state.update(cx, |s, cx| {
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

        let (current_tab, current_sub, bg_state, current_manifest, toasts, has_open_overlay_menu) = {
            let state = self.state.read(cx);
            let current_tab = state.config.current_tab.clone();
            let current_sub = state.current_sub_tab.clone();
            let bg_state = mod_bg_url
                .as_ref()
                .map(|u| state.blurred_bg_cache.get(u).cloned().unwrap_or(CachedImageState::Loading));
            let manifest = state.current_manifest();
            let toasts = state
                .toasts
                .iter()
                .map(|t| MainToastItem {
                    id: t.id,
                    kind: match t.kind {
                        ToastKind::Success => MainToastKind::Success,
                        ToastKind::Error => MainToastKind::Error,
                        ToastKind::Info => MainToastKind::Info,
                    },
                    message: t.message.clone(),
                })
                .collect();
            let has_open_overlay_menu = state.show_account_menu
                || state.show_mod_menu
                || state.pvp.show_season_dropdown
                || state.pvp.search_open;
            (
                current_tab,
                current_sub,
                bg_state,
                manifest,
                toasts,
                has_open_overlay_menu,
            )
        };

        let profile = current_release_profile();
        let is_mod_bg_loading = matches!(bg_state, Some(CachedImageState::Loading));
        let active_bg_image = match bg_state {
            Some(CachedImageState::Loaded(img)) => Some(img),
            Some(CachedImageState::Loading) => None,
            Some(CachedImageState::Failed) | None => blurred_default_bg(),
        };

        let is_fixed_pvp_view = current_tab == "mod-nao-pvp"
            && matches!(current_sub.as_str(), "leaderboard" | "matches" | "stats");

        let body_content = if current_tab == "settings" || current_sub == "settings" {
            render_settings(self.state.clone(), window, cx)
        } else if current_tab == "browse" {
            render_browse(self.state.clone(), window, cx)
        } else if current_tab == "library" {
            render_library(self.state.clone(), window, cx)
        } else if let Some(manifest) = current_manifest {
            render_mod_view(self.state.clone(), &manifest, window, cx)
        } else {
            render_browse(self.state.clone(), window, cx)
        };

        let top_nav = render_top_navigation(self.state.clone(), window, cx);
        let modal_overlay = render_modals(self.state.clone(), window, cx);

        let bg_layer = if is_mod_bg_loading {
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
        };

        let mut slots = UiSlots::new()
            .with("top_nav", top_nav)
            .with("bg_layer", bg_layer)
            .with("body_content", body_content);

        if let Some(modal) = modal_overlay {
            slots = slots.with("modal_overlay", modal);
        }
        if let Some(badge) = crate::hot_bridge::status_badge() {
            slots = slots.with("status_badge", badge);
        }

        let props = MainScreenProps {
            is_fixed_pvp_view,
            version_text: format!("v{}", profile.effective_version()),
            toasts,
            has_open_overlay_menu,
        };

        let se = self.state.clone();
        let view = cx.weak_entity();
        let on_action = UiCallback::new(move |action: MainScreenAction, window, cx| match action {
            MainScreenAction::BlurRootSearch => {
                let search_focused = se.read(cx).pvp_search_focus.is_focused(window);
                if search_focused {
                    window.blur();
                    se.update(cx, |s, cx| {
                        s.pvp.search_open = false;
                        cx.notify();
                    });
                }
            }
            MainScreenAction::DismissAllMenus => {
                if se.read(cx).pvp_search_focus.is_focused(window) {
                    window.blur();
                }
                se.update(cx, |s, cx| {
                    s.show_account_menu = false;
                    s.show_mod_menu = false;
                    s.pvp.show_season_dropdown = false;
                    s.pvp.search_open = false;
                    s.hovered_nav_id = None;
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                });
            }
            MainScreenAction::DismissToast(toast_id) => {
                se.update(cx, |s, cx| s.dismiss_toast(toast_id, cx));
            }
            MainScreenAction::VersionClick => {
                let _ = view.update(cx, |this, cx| this.handle_version_click(cx));
            }
        });

        render_main_screen_view(&props, &mut slots, on_action, window, cx)
    }
}

#[hot_ui::hot_ui]
pub fn render_main_screen_view(
    props: &MainScreenProps,
    slots: &mut UiSlots,
    on_action: UiCallback<MainScreenAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let mut toast_layer = div()
        .absolute()
        .top(px(theme::TOP_NAV_HEIGHT + 12.0))
        .right(px(20.0))
        .flex()
        .flex_col()
        .items_end()
        .gap_2();

    for toast in &props.toasts {
        let (border_accent, icon_path) = match toast.kind {
            MainToastKind::Success => (theme::success_bg(), "icons/check.svg"),
            MainToastKind::Error => (theme::danger_bg(), "icons/alert-triangle.svg"),
            MainToastKind::Info => (theme::nier_dark(), "icons/info-circle.svg"),
        };
        let toast_id = toast.id;
        let cb_dismiss = on_action.clone();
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
                        .font_weight(FontWeight::SEMIBOLD)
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
                        .on_click(move |_, window, cx| {
                            cb_dismiss.emit(MainScreenAction::DismissToast(toast_id), window, cx);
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

    let cb_ver = on_action.clone();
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
        .on_click(move |_, window, cx| {
            cb_ver.emit(MainScreenAction::VersionClick, window, cx);
        })
        .child(props.version_text.clone());

    let top_nav = match slots.try_take("top_nav") {
        Some(el) => el,
        None => div().into_any_element(),
    };
    let bg_layer = match slots.try_take("bg_layer") {
        Some(el) => el,
        None => div().into_any_element(),
    };
    let body_content = match slots.try_take("body_content") {
        Some(el) => el,
        None => div().into_any_element(),
    };
    let modal_overlay = slots.try_take("modal_overlay");
    let status_badge = slots.try_take("status_badge");

    let cb_blur = on_action.clone();
    let cb_dismiss_left = on_action.clone();
    let cb_dismiss_right = on_action.clone();

    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(theme::nier_dark())
        .font_family(theme::FONT_UI)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cb_blur.emit(MainScreenAction::BlurRootSearch, window, cx);
        })
        .child(top_nav)
        .child(
            div()
                .flex_1()
                .w_full()
                .relative()
                .overflow_hidden()
                .child(bg_layer)
                .child(div().absolute().inset_0().bg(theme::overlay_darken()))
                .child(if props.is_fixed_pvp_view {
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
        .when(props.has_open_overlay_menu, |el| {
            el.child(
                div()
                    .id("menu-dismiss-backdrop")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cb_dismiss_left.emit(MainScreenAction::DismissAllMenus, window, cx);
                        cx.stop_propagation();
                    })
                    .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                        cb_dismiss_right.emit(MainScreenAction::DismissAllMenus, window, cx);
                        cx.stop_propagation();
                    }),
            )
        })
        .when(!props.toasts.is_empty(), |el| {
            el.child(deferred(toast_layer).with_priority(30))
        })
        .when_some(modal_overlay, |el, modal| {
            el.child(deferred(modal).with_priority(20))
        })
        .when_some(status_badge, |el, badge| {
            el.child(deferred(badge).with_priority(40))
        })
        .into_any_element()
}

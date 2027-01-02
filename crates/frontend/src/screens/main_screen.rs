use crate::assets::{
    apply_window_icon, blurred_default_bg, ensure_linux_desktop_icon, linux_desktop_id,
    restore_and_focus_window,
};
use crate::components::browse::render_browse;
use crate::components::library::render_library;
use crate::components::mod_view::render_mod_view;
use crate::components::modals::render_modals;
use crate::components::settings::render_settings;
use crate::components::top_navigation::render_top_navigation;
use crate::components::troubleshooting::render_troubleshooting;
use crate::components::{self as ui, background_image_skeleton, ScrollTrackExt};
use crate::hot_bridge::{UiCallback, UiSlots};
use crate::state::{AppState, CachedImageState};
use crate::theme;
use gpui::{
    deferred, div, img, point, prelude::*, px, rgba, size, svg, AnyElement, App, Bounds, Context,
    DisplayId, Entity, FontWeight, ImageSource, MouseButton, ObjectFit, PlatformDisplay, Render,
    Resource, SharedString, Subscription, Task, TitlebarOptions, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowOptions,
};
use hot_ui::{HotAction, HotValue};
use std::rc::Rc;
use std::time::{Duration, Instant};
use yc_backend::config_store::{
    load_screen_state, save_screen_state, DisplayBounds, ScreenState,
};
use yc_bridge::ToastKind;
use yc_shared::current_release_profile;

const MAIN_WINDOW_WIDTH: f32 = 1050.0;
const MAIN_WINDOW_HEIGHT: f32 = 550.0;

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
    pub window_corners: theme::WindowCornerRadii,
}

#[derive(Clone, Debug, HotAction)]
pub enum MainScreenAction {
    BlurRootSearch,
    DismissAllMenus,
    DismissToast(u64),
    SetToastDragging(u64, bool),
    VersionClick,
}

pub struct MainScreen {
    state: Entity<AppState>,
    last_version_click: Option<Instant>,
    _bounds_subscription: Subscription,
    last_saved_screen_state: Option<ScreenState>,
    screen_state_save_task: Option<Task<()>>,
    #[cfg(target_os = "linux")]
    last_size_enforce: Option<Instant>,
    #[cfg(target_os = "linux")]
    last_corner_radii: Option<theme::WindowCornerRadii>,
}

impl MainScreen {
    pub fn new(state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        let initial_screen_state = capture_screen_state(window, cx);
        let bounds_sub = cx.observe_window_bounds(window, |this, window, cx| {
            #[cfg(target_os = "linux")]
            this.enforce_linux_fixed_window_size(window);
            this.schedule_screen_state_save(window, cx);
        });
        #[allow(unused_mut)]
        let mut screen = Self {
            state,
            last_version_click: None,
            _bounds_subscription: bounds_sub,
            last_saved_screen_state: initial_screen_state,
            screen_state_save_task: None,
            #[cfg(target_os = "linux")]
            last_size_enforce: None,
            #[cfg(target_os = "linux")]
            last_corner_radii: None,
        };
        #[cfg(target_os = "linux")]
        screen.sync_linux_window_corners(window);
        screen
    }

    #[cfg(target_os = "linux")]
    fn sync_linux_window_corners(&mut self, window: &mut Window) -> theme::WindowCornerRadii {
        let radii = theme::main_window_corner_radii(window);
        if self.last_corner_radii != Some(radii) {
            self.last_corner_radii = Some(radii);
            window.set_client_corner_radii(radii.to_gpui());
            let desired_bg = if radii.is_rounded() {
                WindowBackgroundAppearance::Transparent
            } else {
                WindowBackgroundAppearance::Opaque
            };
            window.set_background_appearance(desired_bg);
        }
        radii
    }

    #[cfg(target_os = "linux")]
    fn enforce_linux_fixed_window_size(&mut self, window: &mut Window) {
        let now = Instant::now();
        if self
            .last_size_enforce
            .is_some_and(|prev| now.duration_since(prev) < Duration::from_millis(120))
        {
            return;
        }

        let target = size(px(MAIN_WINDOW_WIDTH), px(MAIN_WINDOW_HEIGHT));
        let vp = window.viewport_size();
        let size_mismatch = (f32::from(vp.width) - MAIN_WINDOW_WIDTH).abs() > 1.0
            || (f32::from(vp.height) - MAIN_WINDOW_HEIGHT).abs() > 1.0;

        let mut enforced = false;
        if window.is_maximized() {
            window.zoom_window();
            enforced = true;
        }
        if window.is_fullscreen() {
            window.toggle_fullscreen();
            enforced = true;
        }
        if size_mismatch || enforced {
            window.resize(target);
            self.last_size_enforce = Some(now);
        }
    }

    fn schedule_screen_state_save(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(captured) = capture_screen_state(window, cx) else {
            return;
        };
        if self.last_saved_screen_state.as_ref() == Some(&captured) {
            return;
        }
        self.last_saved_screen_state = Some(captured.clone());
        self.screen_state_save_task = Some(cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            let _ = cx
                .background_executor()
                .spawn(async move {
                    let _ = save_screen_state(&captured);
                })
                .await;
        }));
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
                        crate::i18n::tr().settings_dev_mode_on.to_string()
                    } else {
                        crate::i18n::tr().settings_dev_mode_off.to_string()
                    },
                    cx,
                );
            });
        }
    }
}

pub fn capture_screen_state(window: &Window, cx: &App) -> Option<ScreenState> {
    let bounds = window.window_bounds().get_bounds();
    let x = f32::from(bounds.origin.x);
    let y = f32::from(bounds.origin.y);
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);

    // Skip invalid or Windows minimized sentinel coordinates (e.g. -32000)
    if !x.is_finite()
        || !y.is_finite()
        || width <= 0.0
        || height <= 0.0
        || x <= -30_000.0
        || y <= -30_000.0
    {
        return None;
    }

    let display = window.display(cx);
    let display_uuid = display
        .as_ref()
        .and_then(|d| d.uuid().ok())
        .map(|u| u.to_string());
    let display_id = display.as_ref().map(|d| u64::from(d.id()) as u32);
    let display_bounds = display.as_ref().map(|d| {
        let db = d.bounds();
        DisplayBounds {
            x: f32::from(db.origin.x),
            y: f32::from(db.origin.y),
            width: f32::from(db.size.width),
            height: f32::from(db.size.height),
        }
    });

    Some(ScreenState {
        x,
        y,
        width,
        height,
        display_uuid,
        display_id,
        display_bounds,
    })
}

pub fn save_screen_state_now(window: &Window, cx: &App) {
    if let Some(ss) = capture_screen_state(window, cx) {
        let _ = save_screen_state(&ss);
    }
}

fn find_matching_display(
    saved: &ScreenState,
    displays: &[Rc<dyn PlatformDisplay>],
) -> Option<Rc<dyn PlatformDisplay>> {
    if let Some(target_uuid) = saved.display_uuid.as_deref() {
        if let Some(d) = displays
            .iter()
            .find(|d| d.uuid().ok().map(|u| u.to_string()).as_deref() == Some(target_uuid))
        {
            return Some(d.clone());
        }
    }
    if let Some(target_id) = saved.display_id {
        if let Some(d) = displays.iter().find(|d| u64::from(d.id()) as u32 == target_id) {
            return Some(d.clone());
        }
    }
    if let Some(target_bounds) = &saved.display_bounds {
        if let Some(d) = displays.iter().find(|d| {
            let db = d.bounds();
            (f32::from(db.origin.x) - target_bounds.x).abs() <= 2.0
                && (f32::from(db.origin.y) - target_bounds.y).abs() <= 2.0
                && (f32::from(db.size.width) - target_bounds.width).abs() <= 2.0
                && (f32::from(db.size.height) - target_bounds.height).abs() <= 2.0
        }) {
            return Some(d.clone());
        }
    }
    None
}

fn restore_main_window_placement(cx: &App) -> (Option<DisplayId>, WindowBounds) {
    let win_size = size(px(MAIN_WINDOW_WIDTH), px(MAIN_WINDOW_HEIGHT));
    if let Some(saved) = load_screen_state() {
        let displays = cx.displays();
        if let Some(display) = find_matching_display(&saved, &displays) {
            let db = display.bounds();
            let dx = f32::from(db.origin.x);
            let dy = f32::from(db.origin.y);
            let dw = f32::from(db.size.width);
            let dh = f32::from(db.size.height);

            let max_x = (dx + dw - MAIN_WINDOW_WIDTH).max(dx);
            let max_y = (dy + dh - MAIN_WINDOW_HEIGHT).max(dy);
            let clamped_x = saved.x.clamp(dx, max_x);
            let clamped_y = saved.y.clamp(dy, max_y);

            let bounds = Bounds::new(point(px(clamped_x), px(clamped_y)), win_size);
            return (Some(display.id()), WindowBounds::Windowed(bounds));
        }
    }
    (None, WindowBounds::centered(None, win_size, cx))
}

pub fn close_main_window_when_saved(
    state: Entity<AppState>,
    window: &mut Window,
    quit_after: bool,
    cx: &mut gpui::App,
) {
    save_screen_state_now(window, cx);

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
                    yc_backend::config_store::wait_for_pending_config_saves();
                })
                .await;

            let still_pending = state.read_with(cx, |s, _| s.has_pending_config_save());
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
    ensure_linux_desktop_icon();
    let (display_id, bounds) = restore_main_window_placement(cx);
    let profile = current_release_profile();
    #[cfg(target_os = "linux")]
    let window_background = WindowBackgroundAppearance::Transparent;
    #[cfg(not(target_os = "linux"))]
    let window_background = WindowBackgroundAppearance::Opaque;

    let task = cx.open_window(
        WindowOptions {
            window_bounds: Some(bounds),
            window_min_size: Some(size(px(MAIN_WINDOW_WIDTH), px(MAIN_WINDOW_HEIGHT))),
            display_id,
            focus: true,
            show: true,
            is_resizable: false,
            app_id: Some(linux_desktop_id()),
            window_decorations: Some(WindowDecorations::Client),
            window_background,
            titlebar: Some(TitlebarOptions {
                title: Some(profile.app_name.into()),
                appears_transparent: true,
                traffic_light_position: Some(gpui::point(px(16.0), px(16.0))),
            }),
            ..Default::default()
        },
        move |window, cx| {
            apply_window_icon(window);
            window.activate_window();
            restore_and_focus_window(window);
            let win_handle = window.window_handle();
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                let _ = cx.update(|cx| {
                    cx.activate(true);
                    let _ = win_handle.update(cx, |_, win, _| {
                        win.activate_window();
                        restore_and_focus_window(win);
                    });
                });
            })
            .detach();
            let st_close = state.clone();
            window.on_window_should_close(cx, move |win, cx| {
                save_screen_state_now(win, cx);
                if !st_close.read(cx).has_pending_config_save() {
                    return true;
                }
                close_main_window_when_saved(st_close.clone(), win, true, cx);
                false
            });
            cx.new(|cx| MainScreen::new(state, window, cx))
        },
    );
    cx.spawn(async move |_| {
        if let Err(err) = task.await {
            eprintln!("[yc-app] Failed to open main window: {err:#}");
            yc_backend::logging::log_backend(
                "ERROR",
                "window",
                &format!("Failed to open main window: {err:#}"),
            );
        }
    })
    .detach();
}

impl Render for MainScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (mod_bg_url, needs_bg_fetch, missing_cover_urls) = {
            let state = self.state.read(cx);
            let is_mod_screen = state.config.current_tab.starts_with("mod-")
                && state.current_sub_tab != "settings"
                && state.current_sub_tab != "troubleshooting";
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

        let (
            current_tab,
            current_sub,
            bg_state,
            current_manifest,
            toasts,
            has_open_overlay_menu,
        ) = {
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
                || state.show_language_menu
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

        let (body_content, fill_height) =
            if current_tab == "settings" || current_sub == "settings" {
                (render_settings(self.state.clone(), window, cx), false)
            } else if current_tab == "troubleshooting" || current_sub == "troubleshooting" {
                (render_troubleshooting(self.state.clone(), window, cx), false)
            } else if current_tab == "browse" {
                (render_browse(self.state.clone(), window, cx), false)
            } else if current_tab == "library" {
                (render_library(self.state.clone(), window, cx), false)
            } else if let Some(manifest) = current_manifest {
                let fill = is_fixed_pvp_view || current_sub != "videos";
                (render_mod_view(self.state.clone(), &manifest, window, cx), fill)
            } else {
                (render_browse(self.state.clone(), window, cx), false)
            };
        let body_content = ui::animated_page(
            format!("page-{current_tab}-{current_sub}"),
            fill_height,
            body_content,
        );

        #[cfg(target_os = "linux")]
        let window_corners = self.sync_linux_window_corners(window);
        #[cfg(not(target_os = "linux"))]
        let window_corners = theme::main_window_corner_radii(window);

        let top_nav = render_top_navigation(self.state.clone(), window, cx);
        let modal_overlay = render_modals(self.state.clone(), window, cx);

        let bg_anim_key = mod_bg_url.as_deref().unwrap_or("default-bg");
        let bg_layer = if is_mod_bg_loading {
            background_image_skeleton(window_corners.bottom_left, window_corners.bottom_right)
        } else if let Some(render_img) = active_bg_image {
            ui::animated_fade_in(
                format!("bg-fade-{bg_anim_key}"),
                240,
                img(ImageSource::Render(render_img))
                    .object_fit(ObjectFit::Cover)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded_bl(px(window_corners.bottom_left))
                    .rounded_br(px(window_corners.bottom_right))
                    .into_any_element(),
            )
        } else {
            img(ImageSource::Resource(Resource::Embedded("bg.png".into())))
                .object_fit(ObjectFit::Cover)
                .absolute()
                .inset_0()
                .size_full()
                .rounded_bl(px(window_corners.bottom_left))
                .rounded_br(px(window_corners.bottom_right))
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
            window_corners,
        };

        let se = self.state.clone();
        let view = cx.weak_entity();
        let on_action = UiCallback::new(move |action: MainScreenAction, window, cx| match action {
            MainScreenAction::BlurRootSearch => {
                let search_focused = se.read(cx).pvp_search_focus.is_focused(window);
                if search_focused {
                    window.blur(cx);
                    se.update(cx, |s, cx| {
                        s.pvp.search_open = false;
                        cx.notify();
                    });
                }
            }
            MainScreenAction::DismissAllMenus => {
                if se.read(cx).pvp_search_focus.is_focused(window) {
                    window.blur(cx);
                }
                se.update(cx, |s, cx| {
                    s.show_account_menu = false;
                    s.show_language_menu = false;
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
            MainScreenAction::SetToastDragging(toast_id, dragging) => {
                se.update(cx, |s, _| s.set_toast_dragging(toast_id, dragging));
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
        let cb_swipe_dismiss = on_action.clone();
        let cb_swipe_drag = on_action.clone();
        let toast_card = div()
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
            )
            .into_any_element();

        toast_layer = toast_layer.child(ui::animated_toast_entrance(
            SharedString::from(format!("toast-enter-{toast_id}")),
            ui::swipeable_toast(
                SharedString::from(format!("toast-{toast_id}")),
                toast_card,
                move |window, cx| {
                    cb_swipe_dismiss.emit(MainScreenAction::DismissToast(toast_id), window, cx);
                },
                move |dragging, window, cx| {
                    cb_swipe_drag.emit(
                        MainScreenAction::SetToastDragging(toast_id, dragging),
                        window,
                        cx,
                    );
                },
            ),
        ));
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
        .rounded_tl(px(props.window_corners.top_left))
        .rounded_tr(px(props.window_corners.top_right))
        .rounded_bl(px(props.window_corners.bottom_left))
        .rounded_br(px(props.window_corners.bottom_right))
        .bg(theme::nier_dark())
        .font_family(theme::font_ui())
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
                .rounded_bl(px(props.window_corners.bottom_left))
                .rounded_br(px(props.window_corners.bottom_right))
                .child(div().absolute().inset_0().size_full().child(bg_layer))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_bl(px(props.window_corners.bottom_left))
                        .rounded_br(px(props.window_corners.bottom_right))
                        .bg(theme::overlay_darken()),
                )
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
                        .relative()
                        .size_full()
                        .child(
                            div()
                                .id("main-scroll-container")
                                .relative()
                                .size_full()
                                .px(px(30.0))
                                .py(px(16.0))
                                .overflow_y_scroll()
                                .track_scroll_id("main-scroll-container")
                                .child(body_content),
                        )
                        .child(ui::vertical_scrollbar("main-scroll-container"))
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
                    .on_scroll(|_, _, cx| cx.stop_propagation())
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

use crate::components::browse::render_browse;
use crate::components::library::render_library;
use crate::components::mod_view::render_mod_view;
use crate::components::modals::render_modals;
use crate::components::settings::render_settings;
use crate::components::top_navigation::render_top_navigation;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, img, prelude::*, px, size, Context, Entity, ObjectFit, Render, TitlebarOptions, Window,
    WindowBounds, WindowOptions,
};
use std::time::{Duration, Instant};
use yorha_bridge::ToastKind;
use yorha_shared::current_release_profile;

pub struct MainScreen {
    state: Entity<AppState>,
    last_version_click: Option<Instant>,
}

impl MainScreen {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        Self {
            state,
            last_version_click: None,
        }
    }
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
                traffic_light_position: Some(gpui::point(px(16.0), px(24.0))),
            }),
            ..Default::default()
        },
        move |_, cx| cx.new(|cx| MainScreen::new(state, cx)),
    );
}

impl Render for MainScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state.read(cx);
        let profile = current_release_profile();
        let current_tab = state.config.current_tab.clone();
        let current_sub = state.current_sub_tab.clone();

        let body_content = if current_tab == "settings" || current_sub == "settings" {
            render_settings(self.state.clone(), state)
        } else if current_tab == "browse" {
            render_browse(self.state.clone(), state)
        } else if current_tab == "library" {
            render_library(self.state.clone(), state)
        } else if let Some(manifest) = state.current_manifest() {
            render_mod_view(self.state.clone(), state, &manifest)
        } else {
            render_browse(self.state.clone(), state)
        };

        // Top-center toast overlay
        let mut toast_layer = div()
            .absolute()
            .top(px(74.0))
            .left_0()
            .right_0()
            .flex()
            .flex_col()
            .items_center()
            .gap_2();

        for toast in &state.toasts {
            let bg = match toast.kind {
                ToastKind::Success => theme::success_bg(),
                ToastKind::Error => theme::danger_bg(),
                ToastKind::Info => theme::nier_dark(),
            };
            toast_layer = toast_layer.child(
                div()
                    .px_4()
                    .py_2()
                    .rounded(px(10.0))
                    .bg(bg)
                    .text_color(theme::white())
                    .text_xs()
                    .font_weight(gpui::FontWeight::BOLD)
                    .shadow_lg()
                    .child(toast.message.clone()),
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

        let modal_overlay = render_modals(self.state.clone(), state);

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme::nier_dark())
            .font_family(theme::FONT_UI)
            .child(render_top_navigation(self.state.clone(), state))
            .child(
                // Main container with NieR bg.png + darken overlay
                div()
                    .flex_1()
                    .w_full()
                    .relative()
                    .overflow_hidden()
                    .child(
                        img("bg.png")
                            .object_fit(ObjectFit::Cover)
                            .absolute()
                            .inset_0()
                            .size_full(),
                    )
                    .child(div().absolute().inset_0().bg(theme::overlay_darken()))
                    .child(
                        div()
                            .id("main-scroll-container")
                            .relative()
                            .size_full()
                            .px(px(30.0))
                            .py(px(16.0))
                            .overflow_y_scroll()
                            .child(body_content),
                    ),
            )
            .child(version_badge)
            .when(!state.toasts.is_empty(), |el| el.child(toast_layer))
            .when_some(modal_overlay, |el, modal| el.child(modal))
    }
}

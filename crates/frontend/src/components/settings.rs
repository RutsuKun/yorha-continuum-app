use crate::components as ui;
use crate::hot_bridge::UiCallback;
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    deferred, div, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, MouseButton,
    SharedString, Window,
};
use hot_ui::{HotAction, HotValue};
use yc_bridge::ToastKind;
use yc_shared::{
    current_platform_slug, current_release_profile, is_nexus_mods_build, PlayableModManifest,
    WineRuntimeSource,
};

#[derive(Clone, Debug, HotValue)]
pub struct InstalledDisplayItem {
    pub name: String,
    pub version: String,
    pub variation_name: Option<String>,
}

#[derive(Clone, Debug, HotValue)]
pub struct EnvironmentProps {
    pub app_version: String,
    pub distribution: String,
    pub platform_label: String,
    pub os_label: String,
    pub cpu_label: String,
    pub mem_label: String,
    pub runtime_label: String,
    pub channel: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct SettingsProps {
    pub is_easter_egg_active: bool,
    pub can_preview_update: bool,
    pub is_nexus: bool,
    pub is_native_win: bool,
    pub env: EnvironmentProps,
    pub app_data_path: String,
    pub wine_app_data_label: String,
    pub wine_app_data_path: String,
    pub game_path: Option<String>,
    pub wine_runtime_label: String,
    pub wine_runtime_path: Option<String>,
    pub wine_source_label: String,
    pub run_all_mods: bool,
    pub game_instances_count: u8,
    pub installed_mods: Vec<InstalledDisplayItem>,
    pub installed_launchers: Vec<InstalledDisplayItem>,
    pub channel: String,
    pub platform_slug: String,
    pub platform_icon: String,
    pub app_version: String,
    pub config_dump: String,
    pub language: String,
    pub show_language_menu: bool,
    pub animations_enabled: bool,
    pub animations_following_system: bool,
}

#[derive(Clone, Debug, HotAction)]
pub enum SettingsAction {
    ToggleLanguageMenu,
    SelectLanguage(String),
    ToggleAnimations,
    OpenAppData,
    OpenWineAppData,
    DetectGame,
    PickGame,
    DetectWine,
    PickWine,
    ToggleRunAllMods,
    DecrementInstances,
    IncrementInstances,
    OpenChangelog,
    PreviewUpdate,
    CheckUpdates,
}

pub fn render_settings(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let props = {
        let state = state_entity.read(cx);
        let profile = current_release_profile();
        let is_nexus = is_nexus_mods_build();
        let is_native_win =
            cfg!(target_os = "windows") || state.wine_runtime.source == WineRuntimeSource::Native;

        let env_info = &state.environment_info;
        let t = i18n::tr();
        let mem_label = format!(
            "{} total / {} free",
            format_bytes(env_info.total_memory_bytes),
            format_bytes(env_info.free_memory_bytes)
        );
        let cpu_label = format!(
            "{} / {} logical cores",
            env_info.cpu_model.as_deref().unwrap_or("Unknown processor"),
            env_info.cpu_count
        );
        let os_label = if env_info.os_version.is_empty() {
            format!("{} {}", env_info.os_name, env_info.os_release)
        } else {
            format!("{} {}", env_info.os_name, env_info.os_version)
        };
        let platform_label = format!("{} {}", env_info.os_name, env_info.arch);

        let has_resolved_runtime = !state.wine_runtime.label.is_empty()
            && state.wine_runtime.source != WineRuntimeSource::Native
            && state.wine_runtime.source != WineRuntimeSource::Missing;

        let wine_app_data_label = if has_resolved_runtime {
            format!("{} App Data Path", state.wine_runtime.label)
        } else {
            t.settings_wine_app_data_path.to_string()
        };

        let wine_runtime_path = state
            .config
            .wine_path
            .clone()
            .filter(|s| !s.trim().is_empty());
        let wine_runtime_label = if wine_runtime_path.is_some() && has_resolved_runtime {
            format!("{} Path", state.wine_runtime.label)
        } else {
            t.settings_wine_path.to_string()
        };
        let wine_source_label = if wine_runtime_path.is_some() && has_resolved_runtime {
            state.wine_runtime.source.label().to_string()
        } else {
            String::new()
        };

        let installed_mods: Vec<InstalledDisplayItem> = state
            .config
            .installed
            .mods
            .iter()
            .map(|installed_mod| {
                let manifest = state
                    .catalog
                    .mods
                    .iter()
                    .find(|m| m.id() == installed_mod.id);
                let locale = crate::i18n::current_locale().code();
                let name = manifest
                    .map(|m| m.localized_name(locale).to_string())
                    .unwrap_or_else(|| installed_mod.id.clone());
                let variation_name = match manifest {
                    Some(PlayableModManifest::Classic(classic)) => installed_mod
                        .variation
                        .as_deref()
                        .and_then(|var_id| {
                            classic
                                .variations
                                .iter()
                                .find(|v| v.id == var_id)
                                .map(|v| v.localized_name(locale).to_string())
                        })
                        .or_else(|| installed_mod.variation.clone()),
                    _ => None,
                };
                InstalledDisplayItem {
                    name,
                    version: installed_mod.version.clone(),
                    variation_name,
                }
            })
            .collect();

        let installed_launchers: Vec<InstalledDisplayItem> = state
            .config
            .installed
            .launchers
            .iter()
            .map(|launcher| InstalledDisplayItem {
                name: launcher.id.clone(),
                version: launcher.version.clone(),
                variation_name: launcher.variation.clone(),
            })
            .collect();

        let platform_slug = current_platform_slug().to_string();
        let platform_icon = match platform_slug.as_str() {
            "win" => "icons/brand-windows.svg",
            "mac" => "icons/brand-apple.svg",
            _ => "icons/terminal-2.svg",
        }
        .to_string();

        let config_dump = if state.is_easter_egg_active {
            serde_json::to_string_pretty(&state.config).unwrap_or_default()
        } else {
            String::new()
        };

        SettingsProps {
            is_easter_egg_active: state.is_easter_egg_active,
            can_preview_update: !env_info.is_packaged || state.is_easter_egg_active,
            is_nexus,
            is_native_win,
            env: EnvironmentProps {
                app_version: env_info.app_version.clone(),
                distribution: if env_info.is_packaged {
                    t.settings_distribution_packaged.to_string()
                } else {
                    t.settings_distribution_dev.to_string()
                },
                platform_label,
                os_label,
                cpu_label,
                mem_label,
                runtime_label: if cfg!(feature = "self-updater") {
                    "Rust + GPUI 0.3.0 + gpui-updater 0.5".to_string()
                } else {
                    "Rust + GPUI 0.3.0".to_string()
                },
                channel: profile.channel.clone(),
            },
            app_data_path: state.app_data_path.clone(),
            wine_app_data_label,
            wine_app_data_path: state.wine_app_data_path.clone().unwrap_or_default(),
            game_path: state
                .config
                .game_path
                .clone()
                .filter(|s| !s.is_empty()),
            wine_runtime_label,
            wine_runtime_path,
            wine_source_label,
            run_all_mods: state.config.run_all_mods,
            game_instances_count: state.config.game_instances_count,
            installed_mods,
            installed_launchers,
            channel: profile.channel.clone(),
            platform_slug,
            platform_icon,
            app_version: profile.effective_version(),
            config_dump,
            language: state.config.language.clone(),
            show_language_menu: state.show_language_menu,
            animations_enabled: state.animations_enabled(),
            animations_following_system: state.config.animations_enabled.is_none(),
        }
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: SettingsAction, _window, cx| match action {
        SettingsAction::ToggleLanguageMenu => {
            se.update(cx, |s, cx| {
                s.show_language_menu = !s.show_language_menu;
                cx.notify();
            });
        }
        SettingsAction::SelectLanguage(code) => {
            se.update(cx, |s, cx| s.set_language(code, cx));
        }
        SettingsAction::ToggleAnimations => {
            se.update(cx, |s, cx| s.toggle_animations(cx));
        }
        SettingsAction::OpenAppData => {
            let s = se.read(cx);
            if !s.app_data_path.is_empty() {
                s.bridge.open_folder(&s.app_data_path);
            }
        }
        SettingsAction::OpenWineAppData => {
            let s = se.read(cx);
            if let Some(path) = s.wine_app_data_path.as_deref().filter(|p| !p.is_empty()) {
                s.bridge.open_folder(path);
            }
        }
        SettingsAction::DetectGame => {
            se.update(cx, |s, cx| {
                let t = i18n::tr();
                if let Some(path) = s.bridge.detect_steam_game_path() {
                    s.update_game_path(path, t.settings_game_detected_toast, cx);
                } else {
                    s.push_toast(
                        ToastKind::Error,
                        t.settings_game_detect_failed_toast.to_string(),
                        cx,
                    );
                    cx.notify();
                }
            });
        }
        SettingsAction::PickGame => {
            let bridge = se.read(cx).bridge.clone();
            let se_async = se.clone();
            cx.spawn(async move |cx| {
                if let Some(path) = bridge.pick_game_exe().await {
                    let _ = se_async.update(cx, |s, cx| {
                        let msg = i18n::tr().settings_game_path_updated_toast;
                        s.update_game_path(path, msg, cx);
                    });
                }
            })
            .detach();
        }
        SettingsAction::DetectWine => {
            se.update(cx, |s, cx| {
                s.detect_wine_runtime_interactive(cx);
            });
        }
        SettingsAction::PickWine => {
            let bridge = se.read(cx).bridge.clone();
            let se_async = se.clone();
            cx.spawn(async move |cx| {
                if let Some(path) = bridge.pick_wine_binary().await {
                    let _ = se_async.update(cx, |s, cx| {
                        s.select_wine_path(Some(path), true, cx);
                    });
                }
            })
            .detach();
        }
        SettingsAction::ToggleRunAllMods => {
            se.update(cx, |s, cx| {
                s.config.run_all_mods = !s.config.run_all_mods;
                s.save_config();
                if s.config.run_all_mods {
                    s.refresh_selected_mod_releases(cx);
                }
                cx.notify();
            });
        }
        SettingsAction::DecrementInstances => {
            se.update(cx, |s, cx| {
                s.config.game_instances_count =
                    s.config.game_instances_count.saturating_sub(1).max(1);
                s.save_config();
                cx.notify();
            });
        }
        SettingsAction::IncrementInstances => {
            se.update(cx, |s, cx| {
                s.config.game_instances_count = (s.config.game_instances_count + 1).min(5);
                s.save_config();
                cx.notify();
            });
        }
        SettingsAction::OpenChangelog => {
            se.update(cx, |s, cx| s.open_changelog_modal(false, cx));
        }
        SettingsAction::PreviewUpdate => {
            se.update(cx, |s, cx| s.open_update_preview_modal(cx));
        }
        SettingsAction::CheckUpdates => {
            se.update(cx, |s, cx| s.trigger_update_check(false, cx));
        }
    });

    render_settings_view(&props, on_action, window, cx)
}

#[hot_ui::hot_ui]
pub fn render_settings_view(
    props: &SettingsProps,
    on_action: UiCallback<SettingsAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);
    let t = i18n::tr();

    let mut sections = div().w_full().flex().flex_col().gap_4();

    // 1. Environment (Easter Egg only)
    if props.is_easter_egg_active {
        let env_grid = div()
            .w_full()
            .grid()
            .grid_cols(2)
            .gap_2()
            .child(env_tile("icons/package.svg", t.settings_application, &props.env.app_version))
            .child(env_tile("icons/code.svg", t.settings_distribution, &props.env.distribution))
            .child(env_tile("icons/terminal-2.svg", t.settings_platform, &props.env.platform_label))
            .child(env_tile("icons/terminal-2.svg", t.settings_os_version, &props.env.os_label))
            .child(env_tile("icons/code.svg", t.settings_processor, &props.env.cpu_label))
            .child(env_tile("icons/package.svg", t.settings_memory, &props.env.mem_label))
            .child(env_tile(
                "icons/terminal-2.svg",
                t.settings_runtime,
                &props.env.runtime_label,
            ))
            .child(env_tile("icons/git-branch.svg", t.settings_release_channel, &props.env.channel));

        sections = sections.child(ui::section_card(
            t.settings_environment,
            "icons/code.svg",
            t.settings_developer_mode,
            env_grid.into_any_element(),
        ));
    }

    // 2. Language
    let current_lang_label = i18n::label_for_preference(&props.language);
    let lang_selector_cb = on_action.clone();
    let mut lang_selector = div().relative().flex_shrink_0().child(ui::animated_hover_surface(
        "settings-language-trigger-bg",
        theme::nier_dark(),
        theme::nier_dark_hover(),
        999.0,
        div()
            .id("settings-language-trigger")
            .h(px(28.0))
            .px_3()
            .rounded_full()
            .text_color(theme::nier_light())
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(px(6.0))
            .on_click(move |_, window, cx| {
                lang_selector_cb.emit(SettingsAction::ToggleLanguageMenu, window, cx);
            })
            .child(current_lang_label.to_string())
            .child(
                svg()
                    .path("icons/chevron-down.svg")
                    .size(px(13.0))
                    .flex_shrink_0()
                    .text_color(theme::nier_light()),
            )
            .into_any_element(),
    ));

    if props.show_language_menu {
        let mut menu = div()
            .id("settings-language-dropdown")
            .w_full()
            .rounded(px(10.0))
            .bg(theme::nier_light())
            .border_1()
            .border_color(theme::nier_dark())
            .p_1p5()
            .flex()
            .flex_col()
            .gap_0p5()
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            });

        for choice in i18n::language_choices() {
            let selected = props.language == choice.code;
            let code_owned = choice.code.to_string();
            let cb_item = on_action.clone();
            let normal_bg: gpui::Hsla = if selected {
                rgba(0x4e4b4226).into()
            } else {
                rgba(0x00000000).into()
            };
            menu = menu.child(ui::animated_hover_surface(
                SharedString::from(format!("settings-lang-bg-{}", choice.code)),
                normal_bg,
                rgba(0x4e4b4226).into(),
                6.0,
                div()
                    .id(SharedString::from(format!("settings-lang-{}", choice.code)))
                    .w_full()
                    .px_2p5()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .text_color(theme::nier_dark())
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::BOLD
                    } else {
                        FontWeight::SEMIBOLD
                    })
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .on_click(move |_, window, cx| {
                        cb_item.emit(SettingsAction::SelectLanguage(code_owned.clone()), window, cx);
                    })
                    .child(choice.label.to_string())
                    .when(selected, |el| {
                        el.child(
                            svg()
                                .path("icons/check.svg")
                                .size(px(13.0))
                                .flex_shrink_0()
                                .text_color(theme::nier_dark()),
                        )
                    })
                    .into_any_element(),
            ));
        }

        lang_selector = lang_selector.child(deferred(
            div()
                .absolute()
                .top(px(34.0))
                .right_0()
                .w(px(190.0))
                .child(ui::animated_dropdown(
                    "settings-language-dropdown-anim",
                    menu.into_any_element(),
                )),
        ).with_priority(30));
    }

    // 2. Application (Language + Animations)
    let anim_toggle_icon = if props.animations_enabled {
        "icons/toggle-right-filled.svg"
    } else {
        "icons/toggle-left.svg"
    };
    let anim_status_text = if props.animations_enabled {
        t.settings_enabled
    } else {
        t.settings_disabled
    };
    let anim_value = if props.animations_following_system {
        div()
            .mt(px(2.0))
            .flex()
            .items_center()
            .gap_2()
            .min_w_0()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::nier_dark())
                    .child(anim_status_text),
            )
            .child(badge_pill(&t.settings_animations_system_default.to_uppercase()))
            .into_any_element()
    } else {
        text_value(anim_status_text)
    };

    let has_app_data = !props.app_data_path.is_empty();
    let mut app_settings_col = div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(info_row(
            "icons/book.svg",
            t.settings_language_label,
            text_value(current_lang_label),
            vec![lang_selector.into_any_element()],
        ))
        .child(info_row(
            "icons/eye-filled.svg",
            t.settings_animations,
            anim_value,
            vec![settings_action_button(
                "settings-animations-toggle",
                anim_toggle_icon,
                if props.animations_enabled {
                    t.settings_on
                } else {
                    t.settings_off
                },
                false,
                SettingsAction::ToggleAnimations,
                on_action.clone(),
            )],
        ))
        .child(info_row(
            "icons/folder-open.svg",
            t.settings_app_data_path,
            if has_app_data {
                text_value(&props.app_data_path)
            } else {
                empty_value(t.settings_not_available)
            },
            vec![settings_action_button(
                "settings-open-appdata",
                "icons/eye-filled.svg",
                t.settings_open,
                !has_app_data,
                SettingsAction::OpenAppData,
                on_action.clone(),
            )],
        ));

    if !props.is_native_win {
        let has_wine_app_data = !props.wine_app_data_path.is_empty();
        app_settings_col = app_settings_col.child(info_row(
            "icons/folder-open.svg",
            &props.wine_app_data_label,
            if has_wine_app_data {
                text_value(&props.wine_app_data_path)
            } else {
                empty_value(t.settings_not_available)
            },
            vec![settings_action_button(
                "settings-open-wine-appdata",
                "icons/eye-filled.svg",
                t.settings_open,
                !has_wine_app_data,
                SettingsAction::OpenWineAppData,
                on_action.clone(),
            )],
        ));
    }

    sections = sections.child(ui::section_card(
        t.settings_application_section,
        "icons/app-window.svg",
        "",
        app_settings_col.into_any_element(),
    ));

    // 4. Game
    let game_path_value = match &props.game_path {
        Some(path) => text_value(path),
        None => empty_value(t.settings_not_configured),
    };
    let mut game_col = div().w_full().flex().flex_col().gap_2().child(info_row(
        "icons/device-gamepad-2.svg",
        t.settings_game_exe,
        game_path_value,
        vec![
            settings_action_button(
                "settings-detect-game",
                "icons/search.svg",
                t.settings_detect,
                false,
                SettingsAction::DetectGame,
                on_action.clone(),
            ),
            settings_action_button(
                "settings-pick-game",
                "icons/pencil.svg",
                t.settings_browse,
                false,
                SettingsAction::PickGame,
                on_action.clone(),
            ),
        ],
    ));

    if !props.is_native_win {
        let wine_value = match &props.wine_runtime_path {
            Some(path) => div()
                .mt(px(2.0))
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::nier_dark())
                        .truncate()
                        .child(path.clone()),
                )
                .when(!props.wine_source_label.is_empty(), |el| {
                    el.child(badge_pill(&props.wine_source_label.to_uppercase()))
                })
                .into_any_element(),
            None => empty_value(t.settings_not_detected),
        };

        game_col = game_col.child(info_row(
            "icons/terminal-2.svg",
            &props.wine_runtime_label,
            wine_value,
            vec![
                settings_action_button(
                    "settings-detect-wine",
                    "icons/search.svg",
                    t.settings_detect,
                    false,
                    SettingsAction::DetectWine,
                    on_action.clone(),
                ),
                settings_action_button(
                    "settings-pick-wine",
                    "icons/pencil.svg",
                    t.settings_browse,
                    false,
                    SettingsAction::PickWine,
                    on_action.clone(),
                ),
            ],
        ));
    }

    if !props.is_nexus {
        let toggle_icon = if props.run_all_mods {
            "icons/toggle-right-filled.svg"
        } else {
            "icons/toggle-left.svg"
        };
        game_col = game_col.child(info_row(
            "icons/puzzle.svg",
            t.settings_run_all_mods,
            text_value(if props.run_all_mods {
                t.settings_enabled
            } else {
                t.settings_disabled
            }),
            vec![settings_action_button(
                "settings-run-all-mods",
                toggle_icon,
                if props.run_all_mods {
                    t.settings_on
                } else {
                    t.settings_off
                },
                false,
                SettingsAction::ToggleRunAllMods,
                on_action.clone(),
            )],
        ));
    }

    let instances = props.game_instances_count;
    game_col = game_col.child(info_row(
        "icons/copy.svg",
        t.settings_game_instances_count,
        text_value(&format!("{instances}")),
        vec![
            settings_compact_icon_btn(
                "settings-inst-dec",
                "icons/minus.svg",
                instances <= 1,
                SettingsAction::DecrementInstances,
                on_action.clone(),
            ),
            settings_compact_icon_btn(
                "settings-inst-inc",
                "icons/plus.svg",
                instances >= 5,
                SettingsAction::IncrementInstances,
                on_action.clone(),
            ),
        ],
    ));

    sections = sections.child(ui::section_card(
        t.settings_game,
        "icons/device-gamepad-2.svg",
        "",
        game_col.into_any_element(),
    ));

    // 5. Installed
    let installed_body = div()
        .w_full()
        .grid()
        .grid_cols(2)
        .gap_2()
        .child(installed_item_list(
            t.settings_no_installed_mods,
            "icons/puzzle.svg",
            &props.installed_mods,
        ))
        .child(installed_item_list(
            t.settings_no_installed_launchers,
            "icons/rocket.svg",
            &props.installed_launchers,
        ));

    sections = sections.child(ui::section_card(
        t.settings_installed,
        "icons/package.svg",
        "",
        installed_body.into_any_element(),
    ));

    // 6. App version
    let app_grid = div()
        .w_full()
        .grid()
        .grid_cols(3)
        .gap_2()
        .child(env_tile("icons/git-branch.svg", t.settings_channel, &props.channel))
        .child(env_tile(&props.platform_icon, t.settings_platform, &props.platform_slug))
        .child(env_tile("icons/git-merge.svg", t.settings_version, &props.app_version));

    let mut app_actions = div()
        .flex()
        .items_center()
        .gap_2()
        .child(settings_action_button(
            "settings-changelog",
            "icons/book.svg",
            t.settings_changelog,
            false,
            SettingsAction::OpenChangelog,
            on_action.clone(),
        ));

    if props.can_preview_update {
        app_actions = app_actions.child(settings_action_button(
            "settings-preview-update",
            "icons/circle-arrow-down.svg",
            t.settings_preview_update,
            false,
            SettingsAction::PreviewUpdate,
            on_action.clone(),
        ));
    }

    app_actions = app_actions.child(settings_action_button(
        "settings-check-updates",
        "icons/refresh.svg",
        t.settings_check_updates,
        false,
        SettingsAction::CheckUpdates,
        on_action.clone(),
    ));

    sections = sections.child(ui::section_card_with_action(
        t.settings_app_version,
        "icons/git-merge.svg",
        "",
        app_actions.into_any_element(),
        app_grid.into_any_element(),
    ));

    // 7. Configuration JSON dump (Easter Egg)
    if props.is_easter_egg_active {
        sections = sections.child(ui::section_card(
            t.settings_configuration,
            "icons/code.svg",
            t.settings_raw_config,
            ui::nested_scroll_box(
                "settings-config-dump",
                220.0,
                div()
                    .w_full()
                    .p_3()
                    .pr(px(18.0))
                    .text_xs()
                    .line_height(px(18.0))
                    .text_color(theme::nier_light())
                    .child(props.config_dump.clone())
                    .into_any_element(),
            ),
        ));
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_4()
        .pb_8()
        .child(
            div()
                .font_family(theme::font_nier())
                .text_size(px(46.0))
                .line_height(px(52.0))
                .text_color(theme::nier_light())
                .child(t.settings_title),
        )
        .child(sections)
        .into_any_element()
}

fn env_tile(icon_path: &str, label: &str, value: &str) -> gpui::Div {
    div()
        .w_full()
        .min_w_0()
        .bg(theme::nier_light())
        .border_1()
        .border_color(rgba(0x4e4b4238))
        .px_3()
        .py_2()
        .rounded(px(8.0))
        .flex()
        .items_center()
        .gap_2p5()
        .child(icon_circle(icon_path))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgba(0x4e4b4299))
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::nier_dark())
                        .truncate()
                        .child(value.to_string()),
                ),
        )
}

fn info_row(
    icon_path: &str,
    label: &str,
    value: AnyElement,
    actions: Vec<AnyElement>,
) -> AnyElement {
    let label_upper = label.to_uppercase();

    let mut row = div()
        .w_full()
        .min_w_0()
        .bg(theme::nier_light())
        .border_1()
        .border_color(rgba(0x4e4b4238))
        .px_3()
        .py_2p5()
        .rounded(px(8.0))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_2p5()
                .child(icon_circle(icon_path))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(10.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgba(0x4e4b4299))
                                .child(label_upper),
                        )
                        .child(value),
                ),
        );

    if !actions.is_empty() {
        let mut actions_wrap = div().flex().items_center().gap_2().flex_shrink_0();
        for action in actions {
            actions_wrap = actions_wrap.child(action);
        }
        row = row.child(actions_wrap);
    }

    row.into_any_element()
}

fn icon_circle(icon_path: &str) -> gpui::Div {
    div()
        .w(px(32.0))
        .h(px(32.0))
        .rounded_full()
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(16.0))
                .text_color(theme::nier_light()),
        )
}

fn text_value(value: &str) -> AnyElement {
    div()
        .mt(px(1.0))
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(theme::nier_dark())
        .truncate()
        .child(value.to_string())
        .into_any_element()
}

fn empty_value(text: &str) -> AnyElement {
    div()
        .mt(px(1.0))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .italic()
        .text_color(rgba(0x4e4b42a6))
        .child(text.to_string())
        .into_any_element()
}

fn badge_pill(text: &str) -> gpui::Div {
    div()
        .bg(rgba(0x4e4b421a))
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .text_size(px(10.0))
        .line_height(px(12.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::nier_dark())
        .flex_shrink_0()
        .child(text.to_string())
}

fn settings_action_button(
    id: &str,
    icon_path: &str,
    label: &str,
    disabled: bool,
    action: SettingsAction,
    on_action: UiCallback<SettingsAction>,
) -> AnyElement {
    let base = div()
        .id(SharedString::from(id.to_string()))
        .h(px(28.0))
        .px_3()
        .flex_shrink_0()
        .rounded_full()
        .text_color(theme::nier_light())
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(13.0))
                .flex_shrink_0()
                .text_color(theme::nier_light()),
        )
        .child(label.to_string());

    if disabled {
        base.bg(theme::nier_dark())
            .opacity(0.5)
            .cursor_default()
            .into_any_element()
    } else {
        let btn = base
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                on_action.emit(action.clone(), window, cx);
            })
            .into_any_element();
        ui::animated_hover_surface(
            SharedString::from(format!("settings-btn-hover-{id}")),
            theme::nier_dark(),
            theme::nier_dark_hover(),
            999.0,
            btn,
        )
    }
}

fn settings_compact_icon_btn(
    id: &str,
    icon_path: &str,
    disabled: bool,
    action: SettingsAction,
    on_action: UiCallback<SettingsAction>,
) -> AnyElement {
    let base = div()
        .id(SharedString::from(id.to_string()))
        .w(px(28.0))
        .h(px(28.0))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(14.0))
                .text_color(theme::nier_light()),
        );

    if disabled {
        base.bg(theme::nier_dark())
            .opacity(0.5)
            .cursor_default()
            .into_any_element()
    } else {
        let btn = base
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                on_action.emit(action.clone(), window, cx);
            })
            .into_any_element();
        ui::animated_hover_surface(
            SharedString::from(format!("settings-icon-hover-{id}")),
            theme::nier_dark(),
            theme::nier_dark_hover(),
            999.0,
            btn,
        )
    }
}

fn installed_item_list(
    empty_label: &str,
    icon_path: &str,
    items: &[InstalledDisplayItem],
) -> AnyElement {
    if items.is_empty() {
        return div()
            .w_full()
            .bg(theme::nier_light())
            .border_1()
            .border_color(rgba(0x4e4b4238))
            .px_3()
            .py_3()
            .rounded(px(8.0))
            .text_xs()
            .italic()
            .text_color(rgba(0x4e4b42a6))
            .child(empty_label.to_string())
            .into_any_element();
    }

    let mut list = div().w_full().flex().flex_col().gap_2();
    for item in items {
        let mut text_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .text_xs()
                            .text_color(theme::nier_dark())
                            .child(item.name.clone()),
                    )
                    .child(badge_pill(&format!("V{}", item.version.to_uppercase()))),
            );

        if let Some(variation) = &item.variation_name {
            text_col = text_col.child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgba(0x4e4b42a6))
                    .truncate()
                    .child(format!("Variation: {variation}")),
            );
        }

        list = list.child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_2p5()
                .bg(theme::nier_light())
                .border_1()
                .border_color(rgba(0x4e4b4238))
                .px_3()
                .py_2p5()
                .rounded(px(8.0))
                .min_w_0()
                .text_color(theme::nier_dark())
                .child(icon_circle(icon_path))
                .child(text_col),
        );
    }

    list.into_any_element()
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit_index = 0usize;

    while value >= 1024.0 && unit_index < UNITS.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    if value >= 10.0 || unit_index == 0 {
        format!("{value:.0} {}", UNITS[unit_index])
    } else {
        format!("{value:.1} {}", UNITS[unit_index])
    }
}

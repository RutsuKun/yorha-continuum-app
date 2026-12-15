use crate::hot_bridge::UiCallback;
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, rgba, svg, AnyElement, App, Entity, FontWeight, SharedString, Window};
use hot_ui::{HotAction, HotValue};
use yorha_bridge::ToastKind;
use yorha_shared::{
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
    pub channel: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct SettingsProps {
    pub is_easter_egg_active: bool,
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
}

#[derive(Clone, Debug, HotAction)]
pub enum SettingsAction {
    OpenAppData,
    OpenWineAppData,
    DetectGame,
    PickGame,
    DetectWine,
    PickWine,
    ToggleRunAllMods,
    DecrementInstances,
    IncrementInstances,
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
        let is_native_win = state.wine_runtime.source == WineRuntimeSource::Native;

        let env_info = &state.environment_info;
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

        let wine_app_data_label = if !state.wine_runtime.label.is_empty()
            && state.wine_runtime.label != "Windows"
        {
            format!("{} App Data Path", state.wine_runtime.label)
        } else {
            "Wine App Data Path".to_string()
        };

        let wine_runtime_path = state
            .config
            .wine_path
            .clone()
            .or_else(|| state.wine_runtime.path.clone())
            .filter(|s| !s.is_empty());
        let wine_runtime_label = if wine_runtime_path.is_some()
            && !state.wine_runtime.label.is_empty()
            && state.wine_runtime.label != "Windows"
        {
            format!("{} Path", state.wine_runtime.label)
        } else {
            "Wine Path".to_string()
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
                let name = manifest
                    .map(|m| m.name().to_string())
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
                                .map(|v| v.name.clone())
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
            is_nexus,
            is_native_win,
            env: EnvironmentProps {
                app_version: env_info.app_version.clone(),
                distribution: if env_info.is_packaged {
                    "Packaged".to_string()
                } else {
                    "Development".to_string()
                },
                platform_label,
                os_label,
                cpu_label,
                mem_label,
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
            wine_source_label: state.wine_runtime.source.label().to_string(),
            run_all_mods: state.config.run_all_mods,
            game_instances_count: state.config.game_instances_count,
            installed_mods,
            installed_launchers,
            channel: profile.channel.clone(),
            platform_slug,
            platform_icon,
            app_version: profile.effective_version(),
            config_dump,
        }
    };

    let se = state_entity.clone();
    let on_action = UiCallback::new(move |action: SettingsAction, _window, cx| match action {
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
                if let Some(path) = s.bridge.detect_steam_game_path() {
                    s.config.game_path = Some(path);
                    s.save_config();
                    s.refresh_wine_info();
                    s.push_toast(
                        ToastKind::Success,
                        "Game executable detected".to_string(),
                        cx,
                    );
                } else {
                    s.push_toast(
                        ToastKind::Error,
                        "Could not auto-detect game executable".to_string(),
                        cx,
                    );
                }
                cx.notify();
            });
        }
        SettingsAction::PickGame => {
            se.update(cx, |s, cx| {
                if let Some(path) = s.bridge.pick_game_exe() {
                    s.config.game_path = Some(path);
                    s.save_config();
                    s.refresh_wine_info();
                    s.push_toast(ToastKind::Success, "Game path updated".to_string(), cx);
                    cx.notify();
                }
            });
        }
        SettingsAction::DetectWine => {
            se.update(cx, |s, cx| {
                let cands = s
                    .bridge
                    .detect_wine_candidates(s.config.game_path.as_deref());
                if cands.len() > 1 {
                    s.wine_candidates = cands;
                    s.show_wine_modal = true;
                } else if let Some(first) = cands.into_iter().next() {
                    s.config.wine_path = first.path;
                    s.save_config();
                    s.refresh_wine_info();
                }
                cx.notify();
            });
        }
        SettingsAction::PickWine => {
            se.update(cx, |s, cx| {
                if let Some(path) = s.bridge.pick_wine_binary() {
                    s.config.wine_path = Some(path);
                    s.save_config();
                    s.refresh_wine_info();
                    cx.notify();
                }
            });
        }
        SettingsAction::ToggleRunAllMods => {
            se.update(cx, |s, cx| {
                s.config.run_all_mods = !s.config.run_all_mods;
                s.save_config();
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

    let mut sections = div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        .max_w(px(760.0));

    // 1. Environment (Easter Egg only)
    if props.is_easter_egg_active {
        sections = sections.child(settings_section(
            "Environment",
            "icons/code.svg",
            vec![
                info_row_text(
                    "icons/package.svg",
                    "Application",
                    &props.env.app_version,
                    vec![],
                ),
                info_row_text(
                    "icons/code.svg",
                    "Distribution",
                    &props.env.distribution,
                    vec![],
                ),
                info_row_text(
                    "icons/terminal-2.svg",
                    "Platform",
                    &props.env.platform_label,
                    vec![],
                ),
                info_row_text(
                    "icons/terminal-2.svg",
                    "OS version",
                    &props.env.os_label,
                    vec![],
                ),
                info_row_text("icons/code.svg", "Processor", &props.env.cpu_label, vec![]),
                info_row_text("icons/package.svg", "Memory", &props.env.mem_label, vec![]),
                info_row_text(
                    "icons/terminal-2.svg",
                    "Runtime",
                    "Rust + GPUI 0.2.2 + gpui-updater 0.4",
                    vec![],
                ),
                info_row_text(
                    "icons/terminal-2.svg",
                    "Release channel",
                    &props.env.channel,
                    vec![],
                ),
            ],
        ));
    }

    // 2. Storage
    let has_app_data = !props.app_data_path.is_empty();
    let mut storage_rows = vec![info_row(
        "icons/folder-open.svg",
        "App data path",
        if has_app_data {
            text_value(&props.app_data_path)
        } else {
            empty_value("Not available")
        },
        vec![settings_action_button(
            "settings-open-appdata",
            "icons/eye-filled.svg",
            24.0,
            !has_app_data,
            SettingsAction::OpenAppData,
            on_action.clone(),
        )],
    )];

    if !props.is_native_win {
        let has_wine_app_data = !props.wine_app_data_path.is_empty();
        storage_rows.push(info_row(
            "icons/folder-open.svg",
            &props.wine_app_data_label,
            if has_wine_app_data {
                text_value(&props.wine_app_data_path)
            } else {
                empty_value("Not available")
            },
            vec![settings_action_button(
                "settings-open-wine-appdata",
                "icons/eye-filled.svg",
                24.0,
                !has_wine_app_data,
                SettingsAction::OpenWineAppData,
                on_action.clone(),
            )],
        ));
    }
    sections = sections.child(settings_section(
        "Storage",
        "icons/folder-open.svg",
        storage_rows,
    ));

    // 3. Game
    let game_path_value = match &props.game_path {
        Some(path) => text_value(path),
        None => empty_value("Not configured"),
    };
    let mut game_rows = vec![info_row(
        "icons/device-gamepad-2.svg",
        "NieR:Automata executable",
        game_path_value,
        vec![
            settings_action_button(
                "settings-detect-game",
                "icons/search.svg",
                24.0,
                false,
                SettingsAction::DetectGame,
                on_action.clone(),
            ),
            settings_action_button(
                "settings-pick-game",
                "icons/pencil.svg",
                24.0,
                false,
                SettingsAction::PickGame,
                on_action.clone(),
            ),
        ],
    )];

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
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::nier_dark())
                        .truncate()
                        .child(path.clone()),
                )
                .when(!props.wine_source_label.is_empty(), |el| {
                    el.child(badge_pill(&props.wine_source_label.to_uppercase()))
                })
                .into_any_element(),
            None => empty_value("Not detected"),
        };

        game_rows.push(info_row(
            "icons/terminal-2.svg",
            &props.wine_runtime_label,
            wine_value,
            vec![
                settings_action_button(
                    "settings-detect-wine",
                    "icons/search.svg",
                    24.0,
                    false,
                    SettingsAction::DetectWine,
                    on_action.clone(),
                ),
                settings_action_button(
                    "settings-pick-wine",
                    "icons/pencil.svg",
                    24.0,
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
        game_rows.push(info_row_text(
            "icons/puzzle.svg",
            "Run all mods",
            if props.run_all_mods {
                "Enabled"
            } else {
                "Disabled"
            },
            vec![settings_action_button(
                "settings-run-all-mods",
                toggle_icon,
                24.0,
                false,
                SettingsAction::ToggleRunAllMods,
                on_action.clone(),
            )],
        ));
    }

    let instances = props.game_instances_count;
    game_rows.push(info_row_text(
        "icons/copy.svg",
        "Game instances count",
        &format!("{instances}"),
        vec![
            settings_action_button(
                "settings-inst-dec",
                "icons/minus.svg",
                20.0,
                instances <= 1,
                SettingsAction::DecrementInstances,
                on_action.clone(),
            ),
            settings_action_button(
                "settings-inst-inc",
                "icons/plus.svg",
                20.0,
                instances >= 5,
                SettingsAction::IncrementInstances,
                on_action.clone(),
            ),
        ],
    ));

    sections = sections.child(settings_section(
        "Game",
        "icons/device-gamepad-2.svg",
        game_rows,
    ));

    // 4. Installed
    sections = sections.child(settings_section(
        "Installed",
        "icons/package.svg",
        vec![
            installed_item_list("No installed mods", "icons/puzzle.svg", &props.installed_mods),
            installed_item_list(
                "No installed launchers",
                "icons/rocket.svg",
                &props.installed_launchers,
            ),
        ],
    ));

    // 5. App
    sections = sections.child(settings_section(
        "App",
        "icons/app-window.svg",
        vec![
            info_row_text("icons/git-branch.svg", "Channel", &props.channel, vec![]),
            info_row_text(
                &props.platform_icon,
                "Platform",
                &props.platform_slug,
                vec![],
            ),
            info_row_text(
                "icons/git-merge.svg",
                "Version",
                &props.app_version,
                vec![settings_action_button(
                    "settings-check-updates",
                    "icons/refresh.svg",
                    22.0,
                    false,
                    SettingsAction::CheckUpdates,
                    on_action.clone(),
                )],
            ),
        ],
    ));

    // 6. Configuration JSON dump (Easter Egg)
    if props.is_easter_egg_active {
        sections = sections.child(settings_section(
            "Configuration",
            "icons/code.svg",
            vec![div()
                .w_full()
                .bg(theme::nier_light())
                .border_2()
                .border_color(rgba(0x4e4b4280))
                .p_3()
                .rounded(px(6.0))
                .text_color(theme::nier_dark())
                .text_xs()
                .child(props.config_dump.clone())
                .into_any_element()],
        ));
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .pb_8()
        .child(
            div()
                .font_family(theme::font_nier())
                .text_size(px(50.0))
                .line_height(px(56.0))
                .text_color(theme::nier_light())
                .child("Settings"),
        )
        .child(sections)
        .into_any_element()
}

fn settings_section(title: &str, icon_path: &str, children: Vec<AnyElement>) -> gpui::Div {
    let header_color = rgba(0x4e4b42cc);
    let mut content = div().flex().flex_col().gap_2().px_2().pt_0().pb_2();
    for child in children {
        content = content.child(child);
    }

    div()
        .w_full()
        .max_w(px(760.0))
        .rounded(px(8.0))
        .bg(theme::nier_light_95())
        .text_color(header_color)
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .child(
                    svg()
                        .path(SharedString::from(icon_path.to_string()))
                        .size(px(18.0))
                        .flex_shrink_0()
                        .text_color(header_color),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(header_color)
                        .child(title.to_uppercase()),
                ),
        )
        .child(content)
}

fn info_row_text(
    icon_path: &str,
    label: &str,
    value: &str,
    actions: Vec<AnyElement>,
) -> AnyElement {
    info_row(icon_path, label, text_value(value), actions)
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
        .flex()
        .gap_2()
        .min_w_0()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .min_h(px(64.0))
                .flex()
                .items_center()
                .gap_3()
                .bg(theme::nier_light())
                .border_2()
                .border_color(rgba(0x4e4b4280))
                .px_3()
                .py_3()
                .rounded(px(6.0))
                .text_color(theme::nier_dark())
                .child(icon_circle(icon_path))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgba(0x4e4b42b3))
                                .child(label_upper),
                        )
                        .child(value),
                ),
        );

    if !actions.is_empty() {
        let mut actions_wrap = div().flex().gap_2().flex_shrink_0();
        for action in actions {
            actions_wrap = actions_wrap.child(action);
        }
        row = row.child(actions_wrap);
    }

    row.into_any_element()
}

fn icon_circle(icon_path: &str) -> gpui::Div {
    div()
        .w(px(36.0))
        .h(px(36.0))
        .rounded_full()
        .bg(rgba(0x4e4b421a))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(20.0))
                .text_color(theme::nier_dark()),
        )
}

fn text_value(value: &str) -> AnyElement {
    div()
        .mt(px(2.0))
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::nier_dark())
        .truncate()
        .child(value.to_string())
        .into_any_element()
}

fn empty_value(text: &str) -> AnyElement {
    div()
        .mt(px(2.0))
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .italic()
        .text_color(rgba(0x4e4b42e6))
        .child(text.to_string())
        .into_any_element()
}

fn badge_pill(text: &str) -> gpui::Div {
    div()
        .bg(rgba(0x4e4b421a))
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .text_size(px(11.0))
        .line_height(px(13.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::nier_dark())
        .flex_shrink_0()
        .child(text.to_string())
}

fn settings_action_button(
    id: &str,
    icon_path: &str,
    icon_size: f32,
    disabled: bool,
    action: SettingsAction,
    on_action: UiCallback<SettingsAction>,
) -> AnyElement {
    let base = div()
        .id(SharedString::from(id.to_string()))
        .w(px(64.0))
        .min_h(px(64.0))
        .h_full()
        .flex_shrink_0()
        .rounded(px(8.0))
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(icon_size))
                .text_color(theme::nier_light()),
        );

    if disabled {
        base.opacity(0.5).cursor_default().into_any_element()
    } else {
        base.cursor_pointer()
            .hover(|s| s.bg(rgba(0x3f3c35ff)))
            .on_click(move |_, window, cx| {
                on_action.emit(action.clone(), window, cx);
            })
            .into_any_element()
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
            .border_2()
            .border_color(rgba(0x4e4b4280))
            .px_3()
            .py_4()
            .rounded(px(6.0))
            .text_size(px(14.0))
            .text_color(theme::nier_dark())
            .child(
                div()
                    .italic()
                    .text_color(rgba(0x4e4b42e6))
                    .child(empty_label.to_string()),
            )
            .into_any_element();
    }

    let mut list = div().flex().flex_col().gap_2();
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
                            .whitespace_nowrap()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(14.0))
                            .text_color(theme::nier_dark())
                            .child(item.name.clone()),
                    )
                    .child(badge_pill(&format!("V{}", item.version.to_uppercase()))),
            );

        if let Some(variation) = &item.variation_name {
            text_col = text_col.child(
                div()
                    .text_xs()
                    .text_color(rgba(0x4e4b42cc))
                    .truncate()
                    .child(format!("Variation: {variation}")),
            );
        }

        list = list.child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_3()
                .bg(theme::nier_light())
                .border_2()
                .border_color(rgba(0x4e4b4280))
                .px_3()
                .py_3()
                .rounded(px(6.0))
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

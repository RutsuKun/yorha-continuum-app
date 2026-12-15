use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, svg, AnyElement, ClickEvent, Entity, SharedString, Window};
use yorha_bridge::ToastKind;
use yorha_shared::{
    current_platform_slug, current_release_profile, is_nexus_mods_build, PlayableModManifest,
    WineRuntimeSource,
};

struct InstalledDisplayItem {
    name: String,
    version: String,
    variation_name: Option<String>,
}

pub fn render_settings(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let profile = current_release_profile();
    let is_nexus = is_nexus_mods_build();
    let is_native_win = state.wine_runtime.source == WineRuntimeSource::Native;

    let mut sections = div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        .max_w(px(760.0));

    // 1. Environment (Easter Egg only)
    if state.is_easter_egg_active {
        let env = &state.environment_info;
        let mem_label = format!(
            "{} total / {} free",
            format_bytes(env.total_memory_bytes),
            format_bytes(env.free_memory_bytes)
        );
        let cpu_label = format!(
            "{} / {} logical cores",
            env.cpu_model.as_deref().unwrap_or("Unknown processor"),
            env.cpu_count
        );
        let os_label = if env.os_version.is_empty() {
            format!("{} {}", env.os_name, env.os_release)
        } else {
            format!("{} {}", env.os_name, env.os_version)
        };
        let platform_label = format!("{} {}", env.os_name, env.arch);

        sections = sections.child(settings_section(
            "Environment",
            "icons/code.svg",
            vec![
                info_row_text("icons/package.svg", "Application", env.app_version.clone(), None),
                info_row_text(
                    "icons/code.svg",
                    "Distribution",
                    if env.is_packaged { "Packaged" } else { "Development" },
                    None,
                ),
                info_row_text("icons/terminal-2.svg", "Platform", platform_label, None),
                info_row_text("icons/terminal-2.svg", "OS version", os_label, None),
                info_row_text("icons/code.svg", "Processor", cpu_label, None),
                info_row_text("icons/package.svg", "Memory", mem_label, None),
                info_row_text(
                    "icons/terminal-2.svg",
                    "Runtime",
                    "Rust + GPUI 0.2.2 + gpui-updater 0.4",
                    None,
                ),
                info_row_text(
                    "icons/terminal-2.svg",
                    "Release channel",
                    profile.channel.clone(),
                    None,
                ),
            ],
        ));
    }

    // 2. Storage
    let app_data_path = state.app_data_path.clone();
    let has_app_data = !app_data_path.is_empty();
    let se_open_app = state_entity.clone();
    let app_data_open = app_data_path.clone();
    let mut storage_rows = vec![info_row(
        "icons/folder-open.svg",
        "App data path",
        if has_app_data {
            text_value(app_data_path)
        } else {
            empty_value("Not available")
        },
        Some(vec![settings_icon_button(
            "settings-open-appdata",
            "icons/eye-filled.svg",
            24.0,
            !has_app_data,
            move |_, _, cx| {
                se_open_app.read(cx).bridge.open_folder(&app_data_open);
            },
        )]),
    )];

    if !is_native_win {
        let wine_app_data_label = if !state.wine_runtime.label.is_empty()
            && state.wine_runtime.label != "Windows"
        {
            format!("{} App Data Path", state.wine_runtime.label)
        } else {
            "Wine App Data Path".to_string()
        };
        let wine_app_data = state.wine_app_data_path.clone().unwrap_or_default();
        let has_wine_app_data = !wine_app_data.is_empty();
        let se_open_wine = state_entity.clone();
        let wad_open = wine_app_data.clone();
        storage_rows.push(info_row(
            "icons/folder-open.svg",
            wine_app_data_label,
            if has_wine_app_data {
                text_value(wine_app_data)
            } else {
                empty_value("Not available")
            },
            Some(vec![settings_icon_button(
                "settings-open-wine-appdata",
                "icons/eye-filled.svg",
                24.0,
                !has_wine_app_data,
                move |_, _, cx| {
                    se_open_wine.read(cx).bridge.open_folder(&wad_open);
                },
            )]),
        ));
    }
    sections = sections.child(settings_section("Storage", "icons/folder-open.svg", storage_rows));

    // 3. Game
    let se_detect_game = state_entity.clone();
    let se_pick_game = state_entity.clone();
    let game_path_value = match state.config.game_path.as_deref() {
        Some(path) if !path.is_empty() => text_value(path.to_string()),
        _ => empty_value("Not configured"),
    };
    let mut game_rows = vec![info_row(
        "icons/device-gamepad-2.svg",
        "NieR:Automata executable",
        game_path_value,
        Some(vec![
            settings_icon_button(
                "settings-detect-game",
                "icons/search.svg",
                24.0,
                false,
                move |_, _, cx| {
                    se_detect_game.update(cx, |s, cx| {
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
                },
            ),
            settings_icon_button(
                "settings-pick-game",
                "icons/pencil.svg",
                24.0,
                false,
                move |_, _, cx| {
                    se_pick_game.update(cx, |s, cx| {
                        if let Some(path) = s.bridge.pick_game_exe() {
                            s.config.game_path = Some(path);
                            s.save_config();
                            s.refresh_wine_info();
                            s.push_toast(
                                ToastKind::Success,
                                "Game path updated".to_string(),
                                cx,
                            );
                            cx.notify();
                        }
                    });
                },
            ),
        ]),
    )];

    if !is_native_win {
        let se_detect_wine = state_entity.clone();
        let se_pick_wine = state_entity.clone();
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
        let wine_source_label = state.wine_runtime.source.label();
        let wine_value = match wine_runtime_path {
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
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::nier_dark())
                        .truncate()
                        .child(path),
                )
                .when(!wine_source_label.is_empty(), |el| {
                    el.child(badge_pill(wine_source_label.to_uppercase()))
                })
                .into_any_element(),
            None => empty_value("Not detected"),
        };

        game_rows.push(info_row(
            "icons/terminal-2.svg",
            wine_runtime_label,
            wine_value,
            Some(vec![
                settings_icon_button(
                    "settings-detect-wine",
                    "icons/search.svg",
                    24.0,
                    false,
                    move |_, _, cx| {
                        se_detect_wine.update(cx, |s, cx| {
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
                    },
                ),
                settings_icon_button(
                    "settings-pick-wine",
                    "icons/pencil.svg",
                    24.0,
                    false,
                    move |_, _, cx| {
                        se_pick_wine.update(cx, |s, cx| {
                            if let Some(path) = s.bridge.pick_wine_binary() {
                                s.config.wine_path = Some(path);
                                s.save_config();
                                s.refresh_wine_info();
                                cx.notify();
                            }
                        });
                    },
                ),
            ]),
        ));
    }

    if !is_nexus {
        let se_toggle = state_entity.clone();
        let run_all = state.config.run_all_mods;
        let toggle_icon = if run_all {
            "icons/toggle-right-filled.svg"
        } else {
            "icons/toggle-left.svg"
        };
        game_rows.push(info_row_text(
            "icons/puzzle.svg",
            "Run all mods",
            if run_all { "Enabled" } else { "Disabled" },
            Some(vec![settings_icon_button(
                "settings-run-all-mods",
                toggle_icon,
                24.0,
                false,
                move |_, _, cx| {
                    se_toggle.update(cx, |s, cx| {
                        s.config.run_all_mods = !s.config.run_all_mods;
                        s.save_config();
                        cx.notify();
                    });
                },
            )]),
        ));
    }

    let instances = state.config.game_instances_count;
    let se_dec = state_entity.clone();
    let se_inc = state_entity.clone();
    game_rows.push(info_row_text(
        "icons/copy.svg",
        "Game instances count",
        format!("{instances}"),
        Some(vec![
            settings_icon_button(
                "settings-inst-dec",
                "icons/minus.svg",
                20.0,
                instances <= 1,
                move |_, _, cx| {
                    se_dec.update(cx, |s, cx| {
                        s.config.game_instances_count =
                            s.config.game_instances_count.saturating_sub(1).max(1);
                        s.save_config();
                        cx.notify();
                    });
                },
            ),
            settings_icon_button(
                "settings-inst-inc",
                "icons/plus.svg",
                20.0,
                instances >= 5,
                move |_, _, cx| {
                    se_inc.update(cx, |s, cx| {
                        s.config.game_instances_count = (s.config.game_instances_count + 1).min(5);
                        s.save_config();
                        cx.notify();
                    });
                },
            ),
        ]),
    ));

    sections = sections.child(settings_section(
        "Game",
        "icons/device-gamepad-2.svg",
        game_rows,
    ));

    // 4. Installed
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

    sections = sections.child(settings_section(
        "Installed",
        "icons/package.svg",
        vec![
            installed_item_list("No installed mods", "icons/puzzle.svg", &installed_mods),
            installed_item_list(
                "No installed launchers",
                "icons/rocket.svg",
                &installed_launchers,
            ),
        ],
    ));

    // 5. App
    let platform_slug = current_platform_slug();
    let platform_icon = match platform_slug {
        "win" => "icons/brand-windows.svg",
        "mac" => "icons/brand-apple.svg",
        _ => "icons/terminal-2.svg",
    };
    let se_check_upd = state_entity.clone();
    sections = sections.child(settings_section(
        "App",
        "icons/app-window.svg",
        vec![
            info_row_text("icons/git-branch.svg", "Channel", profile.channel.clone(), None),
            info_row_text(platform_icon, "Platform", platform_slug, None),
            info_row_text(
                "icons/git-merge.svg",
                "Version",
                profile.effective_version(),
                Some(vec![settings_icon_button(
                    "settings-check-updates",
                    "icons/refresh.svg",
                    22.0,
                    false,
                    move |_, _, cx| {
                        se_check_upd.update(cx, |s, cx| s.trigger_update_check(false, cx));
                    },
                )]),
            ),
        ],
    ));

    // 6. Configuration JSON dump (Easter Egg)
    if state.is_easter_egg_active {
        let dump = serde_json::to_string_pretty(&state.config).unwrap_or_default();
        sections = sections.child(settings_section(
            "Configuration",
            "icons/code.svg",
            vec![div()
                .w_full()
                .bg(theme::nier_light())
                .border_2()
                .border_color(gpui::rgba(0x4e4b4280))
                .p_3()
                .rounded(px(6.0))
                .text_color(theme::nier_dark())
                .text_xs()
                .child(dump)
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
}

fn settings_section(
    title: &str,
    icon_path: &'static str,
    children: Vec<AnyElement>,
) -> gpui::Div {
    let header_color = gpui::rgba(0x4e4b42cc);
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
                        .path(icon_path)
                        .size(px(18.0))
                        .flex_shrink_0()
                        .text_color(header_color),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(header_color)
                        .child(title.to_uppercase()),
                ),
        )
        .child(content)
}

fn info_row_text(
    icon_path: &'static str,
    label: impl Into<String>,
    value: impl Into<SharedString>,
    actions: Option<Vec<AnyElement>>,
) -> AnyElement {
    info_row(icon_path, label, text_value(value), actions)
}

fn info_row(
    icon_path: &'static str,
    label: impl Into<String>,
    value: AnyElement,
    actions: Option<Vec<AnyElement>>,
) -> AnyElement {
    let label_upper = label.into().to_uppercase();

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
                .border_color(gpui::rgba(0x4e4b4280))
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
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(gpui::rgba(0x4e4b42b3))
                                .child(label_upper),
                        )
                        .child(value),
                ),
        );

    if let Some(action_items) = actions {
        let mut actions_wrap = div().flex().gap_2().flex_shrink_0();
        for action in action_items {
            actions_wrap = actions_wrap.child(action);
        }
        row = row.child(actions_wrap);
    }

    row.into_any_element()
}

fn icon_circle(icon_path: &'static str) -> gpui::Div {
    div()
        .w(px(36.0))
        .h(px(36.0))
        .rounded_full()
        .bg(gpui::rgba(0x4e4b421a))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(
            svg()
                .path(icon_path)
                .size(px(20.0))
                .text_color(theme::nier_dark()),
        )
}

fn text_value(value: impl Into<SharedString>) -> AnyElement {
    div()
        .mt(px(2.0))
        .text_size(px(14.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::nier_dark())
        .truncate()
        .child(value.into())
        .into_any_element()
}

fn empty_value(text: &'static str) -> AnyElement {
    div()
        .mt(px(2.0))
        .text_size(px(14.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .italic()
        .text_color(gpui::rgba(0x4e4b42e6))
        .child(text)
        .into_any_element()
}

fn badge_pill(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .bg(gpui::rgba(0x4e4b421a))
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .text_size(px(11.0))
        .line_height(px(13.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(theme::nier_dark())
        .flex_shrink_0()
        .child(text.into())
}

fn settings_icon_button<F>(
    id: &'static str,
    icon_path: &'static str,
    icon_size: f32,
    disabled: bool,
    on_click: F,
) -> AnyElement
where
    F: Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
{
    let base = div()
        .id(id)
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
                .path(icon_path)
                .size(px(icon_size))
                .text_color(theme::nier_light()),
        );

    if disabled {
        base.opacity(0.5).cursor_default().into_any_element()
    } else {
        base.cursor_pointer()
            .hover(|s| s.bg(gpui::rgba(0x3f3c35ff)))
            .on_click(on_click)
            .into_any_element()
    }
}

fn installed_item_list(
    empty_label: &'static str,
    icon_path: &'static str,
    items: &[InstalledDisplayItem],
) -> AnyElement {
    if items.is_empty() {
        return div()
            .w_full()
            .bg(theme::nier_light())
            .border_2()
            .border_color(gpui::rgba(0x4e4b4280))
            .px_3()
            .py_4()
            .rounded(px(6.0))
            .text_size(px(14.0))
            .text_color(theme::nier_dark())
            .child(
                div()
                    .italic()
                    .text_color(gpui::rgba(0x4e4b42e6))
                    .child(empty_label),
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
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_size(px(14.0))
                            .text_color(theme::nier_dark())
                            .child(item.name.clone()),
                    )
                    .child(badge_pill(format!("V{}", item.version.to_uppercase()))),
            );

        if let Some(variation) = &item.variation_name {
            text_col = text_col.child(
                div()
                    .text_xs()
                    .text_color(gpui::rgba(0x4e4b42cc))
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
                .border_color(gpui::rgba(0x4e4b4280))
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

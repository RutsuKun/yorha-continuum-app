use crate::components::ui::{nier_button, nier_chip, ButtonVariant};
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, AnyElement, Entity, SharedString};
use yorha_bridge::ToastKind;
use yorha_shared::{current_platform_slug, current_release_profile, is_nexus_mods_build, WineRuntimeSource};

pub fn render_settings(state_entity: Entity<AppState>, state: &AppState) -> gpui::Div {
    let profile = current_release_profile();
    let is_nexus = is_nexus_mods_build();
    let is_native_win = state.wine_runtime.source == WineRuntimeSource::Native;

    let mut page = div()
        .w_full()
        .flex()
        .flex_col()
        .gap_5()
        .pb_8()
        .child(
            div()
                .font_family(theme::FONT_NIER)
                .text_size(px(46.0))
                .text_color(theme::nier_light())
                .child("Settings"),
        );

    // 1. Environment (Easter Egg only)
    if state.is_easter_egg_active {
        let env = &state.environment_info;
        let mem_gb = env.total_memory_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let free_gb = env.free_memory_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        page = page.child(settings_section(
            "Environment",
            vec![
                info_row("Application", format!("{} v{}", env.app_name, env.app_version), None),
                info_row("Platform", format!("{} ({})", env.os_name, env.arch), None),
                info_row("OS Version", format!("{} ({})", env.os_version, env.os_release), None),
                info_row(
                    "Processor",
                    format!(
                        "{} ({} cores)",
                        env.cpu_model.as_deref().unwrap_or("Unknown"),
                        env.cpu_count
                    ),
                    None,
                ),
                info_row("Memory", format!("{free_gb:.1} GB free / {mem_gb:.1} GB total"), None),
                info_row("Runtime", "Rust + GPUI 0.2.2 + gpui-updater 0.4", None),
                info_row(
                    "Build Mode",
                    if env.is_packaged { "Packaged" } else { "Development" },
                    None,
                ),
                info_row("Release Channel", profile.channel.clone(), None),
            ],
        ));
    }

    // 2. Storage
    let app_data_path = state.app_data_path.clone();
    let se_open_app = state_entity.clone();
    let app_data_open = app_data_path.clone();
    let mut storage_rows = vec![info_row(
        "App data path",
        app_data_path,
        Some(
            nier_button("settings-open-appdata", "Open", ButtonVariant::Dark, false)
                .py(px(5.0))
                .px_3()
                .on_click(move |_, _, cx| {
                    se_open_app.read(cx).bridge.open_folder(&app_data_open);
                })
                .into_any_element(),
        ),
    )];

    if !is_native_win {
        if let Some(wine_app_data) = state.wine_app_data_path.clone() {
            let se_open_wine = state_entity.clone();
            let wad_open = wine_app_data.clone();
            storage_rows.push(info_row(
                "Wine App Data Path",
                wine_app_data,
                Some(
                    nier_button("settings-open-wine-appdata", "Open", ButtonVariant::Dark, false)
                        .py(px(5.0))
                        .px_3()
                        .on_click(move |_, _, cx| {
                            se_open_wine.read(cx).bridge.open_folder(&wad_open);
                        })
                        .into_any_element(),
                ),
            ));
        }
    }
    page = page.child(settings_section("Storage", storage_rows));

    // 3. Game
    let se_detect_game = state_entity.clone();
    let se_pick_game = state_entity.clone();
    let mut game_rows = vec![info_row(
        "NieR:Automata executable",
        state
            .config
            .game_path
            .clone()
            .unwrap_or_else(|| "Not set".to_string()),
        Some(
            div()
                .flex()
                .gap_2()
                .child(
                    nier_button("settings-detect-game", "Detect", ButtonVariant::Dark, false)
                        .py(px(5.0))
                        .px_3()
                        .on_click(move |_, _, cx| {
                            se_detect_game.update(cx, |s, cx| {
                                if let Some(path) = s.bridge.detect_steam_game_path() {
                                    s.config.game_path = Some(path);
                                    s.save_config();
                                    s.refresh_wine_info();
                                    s.push_toast(
                                        ToastKind::Success,
                                        "Game path detected".to_string(),
                                        cx,
                                    );
                                } else {
                                    s.push_toast(
                                        ToastKind::Error,
                                        "Could not detect NieRAutomata.exe".to_string(),
                                        cx,
                                    );
                                }
                                cx.notify();
                            });
                        }),
                )
                .child(
                    nier_button("settings-pick-game", "Browse", ButtonVariant::Dark, false)
                        .py(px(5.0))
                        .px_3()
                        .on_click(move |_, _, cx| {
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
                        }),
                )
                .into_any_element(),
        ),
    )];

    if !is_native_win {
        let se_detect_wine = state_entity.clone();
        let se_pick_wine = state_entity.clone();
        game_rows.push(info_row(
            format!("Wine runtime ({})", state.wine_runtime.source.label()),
            state
                .config
                .wine_path
                .clone()
                .or_else(|| state.wine_runtime.path.clone())
                .unwrap_or_else(|| "Not detected".to_string()),
            Some(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        nier_button("settings-detect-wine", "Detect", ButtonVariant::Dark, false)
                            .py(px(5.0))
                            .px_3()
                            .on_click(move |_, _, cx| {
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
                            }),
                    )
                    .child(
                        nier_button("settings-pick-wine", "Browse", ButtonVariant::Dark, false)
                            .py(px(5.0))
                            .px_3()
                            .on_click(move |_, _, cx| {
                                se_pick_wine.update(cx, |s, cx| {
                                    if let Some(path) = s.bridge.pick_wine_binary() {
                                        s.config.wine_path = Some(path);
                                        s.save_config();
                                        s.refresh_wine_info();
                                        cx.notify();
                                    }
                                });
                            }),
                    )
                    .into_any_element(),
            ),
        ));
    }

    if !is_nexus {
        let se_toggle = state_entity.clone();
        let run_all = state.config.run_all_mods;
        game_rows.push(info_row(
            "Run all mods",
            if run_all { "Enabled" } else { "Disabled" },
            Some(
                nier_button(
                    "settings-run-all-mods",
                    if run_all { "ON" } else { "OFF" },
                    ButtonVariant::Dark,
                    run_all,
                )
                .py(px(5.0))
                .px_4()
                .on_click(move |_, _, cx| {
                    se_toggle.update(cx, |s, cx| {
                        s.config.run_all_mods = !s.config.run_all_mods;
                        s.save_config();
                        cx.notify();
                    });
                })
                .into_any_element(),
            ),
        ));
    }

    let instances = state.config.game_instances_count;
    let se_dec = state_entity.clone();
    let se_inc = state_entity.clone();
    game_rows.push(info_row(
        "Game instances count",
        format!("{instances}"),
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    nier_button("settings-inst-dec", "−", ButtonVariant::Dark, false)
                        .w(px(32.0))
                        .h(px(32.0))
                        .p_0()
                        .on_click(move |_, _, cx| {
                            se_dec.update(cx, |s, cx| {
                                s.config.game_instances_count =
                                    s.config.game_instances_count.saturating_sub(1).max(1);
                                s.save_config();
                                cx.notify();
                            });
                        }),
                )
                .child(
                    div()
                        .w(px(24.0))
                        .text_center()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(format!("{instances}")),
                )
                .child(
                    nier_button("settings-inst-inc", "+", ButtonVariant::Dark, false)
                        .w(px(32.0))
                        .h(px(32.0))
                        .p_0()
                        .on_click(move |_, _, cx| {
                            se_inc.update(cx, |s, cx| {
                                s.config.game_instances_count =
                                    (s.config.game_instances_count + 1).min(5);
                                s.save_config();
                                cx.notify();
                            });
                        }),
                )
                .into_any_element(),
        ),
    ));

    page = page.child(settings_section("Game", game_rows));

    // 4. Installed
    let mut installed_rows = Vec::new();
    for m in &state.config.installed.mods {
        let name = state
            .catalog
            .mods
            .iter()
            .find(|x| x.id() == m.id)
            .map(|x| x.name().to_string())
            .unwrap_or_else(|| m.id.clone());
        let sub = match &m.variation {
            Some(v) => format!("v{} • Variation: {v}", m.version),
            None => format!("v{}", m.version),
        };
        installed_rows.push(info_row(format!("Mod: {name}"), sub, None));
    }
    for l in &state.config.installed.launchers {
        installed_rows.push(info_row(
            format!("Launcher: {}", l.id),
            format!("v{}", l.version),
            None,
        ));
    }
    if installed_rows.is_empty() {
        installed_rows.push(info_row("Installed items", "None", None));
    }
    page = page.child(settings_section("Installed", installed_rows));

    // 5. App
    let se_check_upd = state_entity.clone();
    page = page.child(settings_section(
        "App",
        vec![
            info_row("Channel", profile.channel.clone(), None),
            info_row("Platform", current_platform_slug(), None),
            info_row(
                "Version",
                profile.effective_version(),
                Some(
                    nier_button("settings-check-updates", "Check updates", ButtonVariant::Dark, false)
                        .py(px(5.0))
                        .px_3()
                        .on_click(move |_, _, cx| {
                            se_check_upd.update(cx, |s, cx| s.trigger_update_check(false, cx));
                        })
                        .into_any_element(),
                ),
            ),
        ],
    ));

    // 6. Configuration JSON dump (Easter Egg)
    if state.is_easter_egg_active {
        let dump = serde_json::to_string_pretty(&state.config).unwrap_or_default();
        page = page.child(settings_section(
            "Configuration",
            vec![div()
                .p_3()
                .rounded(px(8.0))
                .bg(theme::nier_dark())
                .text_color(theme::nier_light())
                .text_xs()
                .child(dump)
                .into_any_element()],
        ));
    }

    page
}

fn settings_section(title: &str, children: Vec<AnyElement>) -> gpui::Div {
    let mut card = div()
        .w_full()
        .max_w(px(760.0))
        .rounded(px(10.0))
        .bg(theme::nier_light_95())
        .text_color(theme::nier_dark())
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(title.to_string()),
                )
                .child(nier_chip(title.to_string(), theme::nier_dark(), theme::nier_light())),
        );

    for child in children {
        card = card.child(child);
    }
    card
}

fn info_row(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    trailing: Option<AnyElement>,
) -> AnyElement {
    div()
        .w_full()
        .px_3()
        .py_3()
        .rounded(px(8.0))
        .bg(theme::nier_light())
        .border_2()
        .border_color(gpui::rgba(0x4e4b4280))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::nier_card_desc())
                        .child(label.into()),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(theme::nier_dark())
                        .child(value.into()),
                ),
        )
        .when_some(trailing, |el, t| el.child(t))
        .into_any_element()
}

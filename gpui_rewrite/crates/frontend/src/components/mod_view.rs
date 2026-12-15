use crate::components::pvp::{render_pvp_leaderboard, render_pvp_matches, render_pvp_stats};
use crate::components::ui::{nier_button, nier_chip, ButtonVariant};
use crate::state::AppState;
use crate::theme;
use gpui::{div, prelude::*, px, Entity, SharedString};
use yorha_shared::{ModManifestLink, PlayableModManifest};

pub fn render_mod_view(
    state_entity: Entity<AppState>,
    state: &AppState,
    manifest: &PlayableModManifest,
) -> gpui::Div {
    let sub = state.current_sub_tab.as_str();
    let is_nao_pvp = manifest.id() == "nao-pvp";

    if is_nao_pvp && sub == "leaderboard" {
        return render_pvp_leaderboard(state_entity, state);
    }
    if is_nao_pvp && sub == "matches" {
        return render_pvp_matches(state_entity, state);
    }
    if is_nao_pvp && sub == "stats" {
        return render_pvp_stats(state_entity, state);
    }
    if sub == "videos" {
        return render_videos_tab(state_entity, manifest);
    }

    // Default: "mod" sub-tab
    let installed_mod = state
        .config
        .installed
        .mods
        .iter()
        .find(|m| m.id == manifest.id());

    let selected_variation_id = installed_mod
        .and_then(|i| i.variation.clone())
        .or_else(|| manifest.default_variation().map(|v| v.id.clone()));

    let launcher_id = manifest
        .launcher_id(selected_variation_id.as_deref())
        .map(|s| s.to_string());

    let installed_launcher = launcher_id.as_deref().and_then(|lid| {
        state
            .config
            .installed
            .launchers
            .iter()
            .find(|l| l.id == lid)
    });

    let latest_mod_release = state.release_cache.get(manifest.id());
    let latest_launcher_release = launcher_id
        .as_deref()
        .and_then(|lid| state.release_cache.get(lid));

    let mod_needs_update = match (installed_mod, latest_mod_release) {
        (Some(inst), Some(rel)) => inst.version != rel.version,
        _ => false,
    };
    let launcher_needs_update = match (installed_launcher, latest_launcher_release) {
        (Some(inst), Some(rel)) => inst.version != rel.version,
        (None, Some(_)) if installed_mod.is_some() => true,
        _ => false,
    };
    let needs_update = mod_needs_update || launcher_needs_update;

    // Manifest links row
    let mut links_row = div().flex().items_center().gap_2().flex_wrap().mt_2();
    for (idx, link) in manifest.links().iter().enumerate() {
        match link {
            ModManifestLink::Link { name, link: url, .. } => {
                let se = state_entity.clone();
                let target_url = url.clone();
                links_row = links_row.child(
                    nier_button(
                        SharedString::from(format!("mod-link-{idx}")),
                        name.clone(),
                        ButtonVariant::Light,
                        false,
                    )
                    .rounded(px(999.0))
                    .py(px(5.0))
                    .px_3()
                    .text_xs()
                    .on_click(move |_, _, cx| {
                        se.read(cx).bridge.open_external(&target_url);
                    }),
                );
            }
            ModManifestLink::Modal { name, modal, .. } => {
                let se = state_entity.clone();
                let title = name.clone();
                let html = modal.clone();
                links_row = links_row.child(
                    nier_button(
                        SharedString::from(format!("mod-modal-{idx}")),
                        name.clone(),
                        ButtonVariant::Light,
                        false,
                    )
                    .rounded(px(999.0))
                    .py(px(5.0))
                    .px_3()
                    .text_xs()
                    .on_click(move |_, _, cx| {
                        se.update(cx, |s, cx| {
                            s.active_info_modal = Some((title.clone(), html.clone()));
                            cx.notify();
                        });
                    }),
                );
            }
        }
    }

    // Top section
    let mut top_area = div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .font_family(theme::FONT_NIER)
                .text_size(px(50.0))
                .line_height(px(58.0))
                .text_color(theme::nier_light())
                .child(manifest.name().to_string()),
        )
        .child(
            div()
                .max_w(px(760.0))
                .text_base()
                .text_color(theme::nier_light())
                .child(manifest.description().to_string()),
        )
        .child(links_row);

    // Easter egg debug strip
    if state.is_easter_egg_active {
        top_area = top_area.child(
            div()
                .mt_3()
                .p_2()
                .rounded(px(8.0))
                .bg(theme::pvp_panel_bg())
                .text_xs()
                .text_color(theme::nier_light_muted())
                .child(format!(
                    "DEBUG • mod={} • var={:?} • launcher={:?} • installed={} • update={}",
                    manifest.id(),
                    selected_variation_id,
                    launcher_id,
                    installed_mod.is_some(),
                    needs_update
                )),
        );
    }

    // Bottom manage bar
    let manage_bar = render_manage_bar(
        state_entity,
        state,
        manifest,
        installed_mod.map(|m| m.version.as_str()),
        installed_launcher.map(|l| l.version.as_str()),
        latest_mod_release.map(|r| r.version.as_str()),
        latest_launcher_release.map(|r| r.version.as_str()),
        selected_variation_id.as_deref(),
        needs_update,
    );

    div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .justify_between()
        .gap_4()
        .child(top_area)
        .child(manage_bar)
}

#[allow(clippy::too_many_arguments)]
fn render_manage_bar(
    state_entity: Entity<AppState>,
    state: &AppState,
    manifest: &PlayableModManifest,
    installed_mod_ver: Option<&str>,
    installed_launcher_ver: Option<&str>,
    latest_mod_ver: Option<&str>,
    latest_launcher_ver: Option<&str>,
    selected_var_id: Option<&str>,
    needs_update: bool,
) -> gpui::Div {
    let launcher_ver_str = installed_launcher_ver
        .or(latest_launcher_ver)
        .unwrap_or("—");
    let mod_ver_str = installed_mod_ver.or(latest_mod_ver).unwrap_or("—");

    let var_label = match manifest {
        PlayableModManifest::Classic(c) => {
            let vname = selected_var_id
                .and_then(|id| c.variations.iter().find(|v| v.id == id))
                .map(|v| v.name.as_str())
                .unwrap_or("Default");
            format!("Variation: {vname} {mod_ver_str}")
        }
        PlayableModManifest::Nams(_) => format!("Mod: {mod_ver_str}"),
    };

    // Left info card + missing game path warning
    let mut left_col = div().flex().flex_col().gap_2();
    if state.config.game_path.is_none() {
        let se_set = state_entity.clone();
        left_col = left_col.child(
            div()
                .id("missing-game-path-warning")
                .px_3()
                .py(px(6.0))
                .rounded(px(8.0))
                .bg(theme::warning_bg())
                .text_color(theme::white())
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .cursor_pointer()
                .on_click(move |_, _, cx| {
                    se_set.update(cx, |s, cx| s.set_current_sub_tab("settings", cx));
                })
                .child("⚠ Set game path in Settings"),
        );
    }

    left_col = left_col.child(
        div()
            .px_3()
            .py_2()
            .rounded(px(8.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .flex()
            .items_center()
            .gap_3()
            .child(format!("Launcher: {launcher_ver_str}"))
            .child("|")
            .child(var_label),
    );

    // Right side: required mods, error card, split action button + dropdown
    let mut right_col = div().flex().flex_col().items_end().gap_2();

    // Required mods card for NAMS mods
    if let PlayableModManifest::Nams(nams) = manifest {
        if !nams.required_mods.is_empty() {
            let mut req_card = div()
                .p_3()
                .rounded(px(8.0))
                .bg(theme::nier_light_95())
                .text_color(theme::nier_dark())
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child("Required mods"),
                );
            for req_id in &nams.required_mods {
                let installed = state.config.installed.mods.iter().any(|m| m.id == *req_id);
                req_card = req_card.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .text_xs()
                        .child(req_id.clone())
                        .child(if installed {
                            nier_chip("Installed", theme::success_bg(), theme::white())
                        } else {
                            nier_chip("Will install", theme::warning_bg(), theme::white())
                        }),
                );
            }
            right_col = right_col.child(req_card);
        }
    }

    // Error card
    if let Some((title, msg)) = &state.mod_error {
        let se_dismiss = state_entity.clone();
        let se_retry = state_entity.clone();
        right_col = right_col.child(
            div()
                .max_w(px(400.0))
                .p_3()
                .rounded(px(8.0))
                .bg(theme::danger_soft_bg())
                .text_color(theme::white())
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(title.clone()),
                )
                .child(div().text_xs().child(msg.clone()))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .justify_end()
                        .child(
                            nier_button("mod-err-retry", "Retry", ButtonVariant::Danger, false)
                                .py(px(4.0))
                                .px_3()
                                .text_xs()
                                .on_click(move |_, _, cx| {
                                    se_retry.update(cx, |s, cx| {
                                        s.install_or_update_current_mod(None, needs_update, cx);
                                    });
                                }),
                        )
                        .child(
                            nier_button("mod-err-dismiss", "Dismiss", ButtonVariant::Light, false)
                                .py(px(4.0))
                                .px_3()
                                .text_xs()
                                .on_click(move |_, _, cx| {
                                    se_dismiss.update(cx, |s, cx| {
                                        s.mod_error = None;
                                        cx.notify();
                                    });
                                }),
                        ),
                ),
        );
    }

    // Primary button label & behavior
    let coming_soon = manifest.is_coming_soon(selected_var_id);
    let primary_text = if coming_soon {
        "Coming soon".to_string()
    } else if let Some(busy) = &state.mod_busy_label {
        if let Some(p) = &state.download_progress {
            let pct = p.percent.map(|v| format!(" {:.0}%", v)).unwrap_or_default();
            format!("{busy}{pct} ({} / {})", p.loaded_formatted, p.total_formatted)
        } else {
            format!("{busy}...")
        }
    } else if installed_mod_ver.is_none() {
        "Install".to_string()
    } else if needs_update {
        "Update".to_string()
    } else if state.is_game_opened || state.is_game_initializing {
        "Game Started".to_string()
    } else {
        "Play Game".to_string()
    };

    let se_primary = state_entity.clone();
    let is_installed = installed_mod_ver.is_some();
    let is_busy = state.mod_busy_label.is_some();
    let is_running = state.is_game_opened || state.is_game_initializing;

    let primary_btn = nier_button("mod-primary-action", primary_text, ButtonVariant::Light, false)
        .w(px(250.0))
        .h(px(54.0))
        .rounded_l(px(8.0))
        .rounded_r(px(0.0))
        .on_click(move |_, _, cx| {
            if coming_soon || is_busy || is_running {
                return;
            }
            se_primary.update(cx, |s, cx| {
                if !is_installed {
                    s.install_or_update_current_mod(None, false, cx);
                } else if needs_update {
                    s.install_or_update_current_mod(None, true, cx);
                } else {
                    s.launch_current_mod(false, cx);
                }
            });
        });

    let se_menu_toggle = state_entity.clone();
    let menu_btn = nier_button("mod-menu-toggle", "☰", ButtonVariant::Light, true)
        .w(px(54.0))
        .h(px(54.0))
        .rounded_l(px(0.0))
        .rounded_r(px(8.0))
        .on_click(move |_, _, cx| {
            se_menu_toggle.update(cx, |s, cx| {
                s.show_mod_menu = !s.show_mod_menu;
                cx.notify();
            });
        });

    let mut action_group = div()
        .relative()
        .flex()
        .items_center()
        .child(primary_btn)
        .child(menu_btn);

    // Secondary dropdown menu
    if state.show_mod_menu {
        let mut menu = div()
            .absolute()
            .bottom(px(62.0))
            .right_0()
            .w(px(220.0))
            .rounded(px(12.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .border_1()
            .border_color(theme::nier_dark())
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .shadow_lg();

        // Variations switcher for classic mods with > 1 variation
        if let PlayableModManifest::Classic(classic) = manifest {
            if classic.variations.len() > 1 {
                let mut var_box = div()
                    .p_2()
                    .rounded(px(8.0))
                    .bg(theme::nier_dark())
                    .text_color(theme::nier_light())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("Switch to"),
                    );
                for var in &classic.variations {
                    if Some(var.id.as_str()) == selected_var_id {
                        continue;
                    }
                    let se_var = state_entity.clone();
                    let vid = var.id.clone();
                    var_box = var_box.child(
                        div()
                            .id(SharedString::from(format!("switch-var-{}", var.id)))
                            .px_2()
                            .py_1()
                            .rounded(px(6.0))
                            .text_xs()
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::nier_light()).text_color(theme::nier_dark()))
                            .on_click(move |_, _, cx| {
                                se_var.update(cx, |s, cx| {
                                    s.show_mod_menu = false;
                                    s.install_or_update_current_mod(Some(vid.clone()), is_installed, cx);
                                });
                            })
                            .child(var.name.clone()),
                    );
                }
                menu = menu.child(var_box);
            }
        }

        if is_installed && state.config.game_instances_count > 1 {
            let se_multi = state_entity.clone();
            menu = menu.child(menu_item("mod-menu-multi", "Run multiple instances", false, move |cx| {
                se_multi.update(cx, |s, cx| {
                    s.show_mod_menu = false;
                    s.launch_current_mod(true, cx);
                });
            }));
        }

        if is_installed {
            let se_shortcut = state_entity.clone();
            let mid = manifest.id().to_string();
            let mname = manifest.name().to_string();
            menu = menu.child(menu_item("mod-menu-shortcut", "Create Shortcut", false, move |cx| {
                se_shortcut.update(cx, |s, cx| {
                    s.show_mod_menu = false;
                    let _ = s.bridge.create_desktop_shortcut(&mid, &mname);
                    cx.notify();
                });
            }));

            let se_uninst = state_entity.clone();
            let mid_u = manifest.id().to_string();
            menu = menu.child(menu_item("mod-menu-uninstall", "Uninstall", true, move |cx| {
                se_uninst.update(cx, |s, cx| {
                    s.show_mod_menu = false;
                    s.uninstall_mod_by_id(&mid_u, cx);
                });
            }));
        }

        let se_set = state_entity.clone();
        menu = menu.child(menu_item("mod-menu-settings", "Settings", false, move |cx| {
            se_set.update(cx, |s, cx| {
                s.show_mod_menu = false;
                s.set_current_sub_tab("settings", cx);
            });
        }));

        action_group = action_group.child(menu);
    }

    right_col = right_col.child(action_group);

    div()
        .w_full()
        .flex()
        .items_end()
        .justify_between()
        .gap_3()
        .child(left_col)
        .child(right_col)
}

fn menu_item(
    id: &'static str,
    label: &'static str,
    danger: bool,
    on_press: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .px_2()
        .py(px(6.0))
        .rounded(px(6.0))
        .text_sm()
        .cursor_pointer()
        .hover(move |s| {
            if danger {
                s.bg(theme::danger_bg()).text_color(theme::white())
            } else {
                s.bg(theme::nier_dark()).text_color(theme::nier_light())
            }
        })
        .on_click(move |_, _, cx| on_press(cx))
        .child(label)
}

fn render_videos_tab(
    state_entity: Entity<AppState>,
    manifest: &PlayableModManifest,
) -> gpui::Div {
    let mut col = div().w_full().flex().flex_col().gap_4();
    for (idx, vid) in manifest.assets().videos.iter().enumerate() {
        let se = state_entity.clone();
        let url = vid.url.clone();
        col = col.child(
            div()
                .p_4()
                .rounded(px(12.0))
                .bg(theme::pvp_panel_bg())
                .border_1()
                .border_color(gpui::rgba(0xcdc8b033))
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .font_family(theme::FONT_NIER)
                                .text_size(px(28.0))
                                .text_color(theme::nier_light())
                                .child(vid.name.clone()),
                        )
                        .when_some(vid.description.clone(), |el, d| {
                            el.child(div().text_sm().text_color(theme::nier_light_muted()).child(d))
                        }),
                )
                .child(
                    nier_button(
                        SharedString::from(format!("watch-video-{idx}")),
                        "Watch on YouTube ↗",
                        ButtonVariant::Light,
                        false,
                    )
                    .on_click(move |_, _, cx| {
                        se.read(cx).bridge.open_external(&url);
                    }),
                ),
        );
    }
    col
}

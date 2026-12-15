use crate::components::pvp::{render_pvp_leaderboard, render_pvp_matches, render_pvp_stats};
use crate::components::ui::{nier_button, nier_chip, ButtonVariant};
use crate::state::{
    launcher_release_cache_key, mod_release_cache_key, AppState, ModActionKind,
};
use crate::theme;
use gpui::{deferred, div, prelude::*, px, svg, Entity, MouseButton, SharedString, Window};
use yorha_shared::{InstalledMod, ModManifestLink, ModManifestVariation, PlayableModManifest};

pub fn render_mod_view(
    state_entity: Entity<AppState>,
    state: &AppState,
    manifest: &PlayableModManifest,
    window: &Window,
) -> gpui::Div {
    let sub = state.current_sub_tab.as_str();
    let is_nao_pvp = manifest.id() == "nao-pvp";

    if is_nao_pvp && sub == "leaderboard" {
        return render_pvp_leaderboard(state_entity, state, window);
    }
    if is_nao_pvp && sub == "matches" {
        return render_pvp_matches(state_entity, state, window);
    }
    if is_nao_pvp && sub == "stats" {
        return render_pvp_stats(state_entity, state, window);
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

    let installed_variation = match (installed_mod, manifest) {
        (Some(inst), PlayableModManifest::Classic(classic)) => inst
            .variation
            .as_deref()
            .and_then(|vid| classic.variations.iter().find(|v| v.id == vid)),
        _ => None,
    };

    let selected_variation_id = installed_variation
        .map(|v| v.id.clone())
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

    let mod_cache_key = mod_release_cache_key(
        manifest.id(),
        match manifest {
            PlayableModManifest::Classic(_) => selected_variation_id.as_deref(),
            PlayableModManifest::Nams(_) => None,
        },
    );
    let latest_mod_release = state.release_cache.get(&mod_cache_key);
    let latest_launcher_release = launcher_id
        .as_deref()
        .and_then(|lid| state.release_cache.get(&launcher_release_cache_key(lid)));

    let mod_needs_update = match (installed_mod, latest_mod_release) {
        (Some(inst), Some(rel)) => inst.version != rel.version,
        _ => false,
    };
    let launcher_needs_update = match (installed_launcher, latest_launcher_release) {
        (Some(inst), Some(rel)) => inst.version != rel.version,
        _ => false,
    };
    let needs_update = mod_needs_update || launcher_needs_update;

    // Manifest links row
    let hovered_btn = state.hovered_mod_btn_id.as_deref();
    let mut links_row = div()
        .flex()
        .items_center()
        .gap_2()
        .flex_wrap()
        .mt_4()
        .pl_1();
    for (idx, link) in manifest.links().iter().enumerate() {
        match link {
            ModManifestLink::Link {
                icon,
                name,
                link: url,
            } => {
                let se = state_entity.clone();
                let target_url = url.clone();
                let icon_path = manifest_link_icon_path(icon);
                let btn_id = format!("mod-link-{idx}");
                let is_hovered = hovered_btn == Some(btn_id.as_str());
                links_row = links_row.child(manifest_link_pill(
                    state_entity.clone(),
                    btn_id,
                    icon_path,
                    name.clone(),
                    is_hovered,
                    move |cx| {
                        se.read(cx).bridge.open_external(&target_url);
                    },
                ));
            }
            ModManifestLink::Modal { icon, name, modal } => {
                let se = state_entity.clone();
                let title = name.clone();
                let html = modal.clone();
                let icon_path = manifest_link_icon_path(icon);
                let btn_id = format!("mod-modal-{idx}");
                let is_hovered = hovered_btn == Some(btn_id.as_str());
                links_row = links_row.child(manifest_link_pill(
                    state_entity.clone(),
                    btn_id,
                    icon_path,
                    name.clone(),
                    is_hovered,
                    move |cx| {
                        se.update(cx, |s, cx| {
                            s.hovered_mod_btn_id = None;
                            s.hovered_nav_id = None;
                            s.active_info_modal = Some((icon_path, title.clone(), html.clone()));
                            cx.notify();
                        });
                    },
                ));
            }
        }
    }

    // Top section
    let mut top_area = div()
        .flex()
        .flex_col()
        .child(
            div()
                .font_family(theme::font_nier())
                .text_size(px(50.0))
                .line_height(px(60.0))
                .text_color(theme::nier_light())
                .child(manifest.name().to_string()),
        )
        .child(
            div()
                .font_family(theme::font_nier())
                .mt(px(-4.0))
                .max_w(px(800.0))
                .text_base()
                .text_color(theme::nier_light())
                .child(manifest.description().to_string()),
        );

    if !manifest.links().is_empty() {
        top_area = top_area.child(links_row);
    }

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
                    "DEBUG • mod={} • var={:?} • launcher={:?} • installed={} • launcher_inst={} • update={}",
                    manifest.id(),
                    selected_variation_id,
                    launcher_id,
                    installed_mod.is_some(),
                    installed_launcher.is_some(),
                    needs_update
                )),
        );
    }

    // Bottom manage bar
    let manage_bar = render_manage_bar(
        state_entity,
        state,
        manifest,
        installed_mod,
        installed_launcher,
        installed_variation,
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

fn manifest_link_icon_path(icon: &str) -> Option<&'static str> {
    match icon {
        "discord" => Some("icons/brand-discord.svg"),
        "youtube" => Some("icons/brand-youtube.svg"),
        "cash" => Some("icons/cash.svg"),
        "paypal" => Some("icons/brand-paypal.svg"),
        "patreon" => Some("icons/brand-patreon.svg"),
        "book" => Some("icons/book.svg"),
        "info-square-rounded" => Some("icons/info-circle.svg"),
        _ => None,
    }
}

fn manifest_link_pill(
    state_entity: Entity<AppState>,
    id: String,
    icon_path: Option<&'static str>,
    label: String,
    hovered: bool,
    on_press: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let is_icon_only = label.is_empty();
    let bg = if hovered {
        theme::nier_dark()
    } else {
        theme::nier_light()
    };
    let fg = if hovered {
        theme::nier_light()
    } else {
        theme::nier_dark()
    };

    let se_hover = state_entity.clone();
    let hover_id = id.clone();
    let mut btn = div()
        .id(SharedString::from(id))
        .h(px(32.0))
        .px(if is_icon_only { px(8.0) } else { px(12.0) })
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(gpui::FontWeight::BOLD)
        .shadow_md()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .on_hover(move |is_hovered, _, cx| {
            se_hover.update(cx, |s, cx| {
                if *is_hovered {
                    if s.hovered_mod_btn_id.as_deref() != Some(hover_id.as_str()) {
                        s.hovered_mod_btn_id = Some(hover_id.clone());
                        cx.notify();
                    }
                } else if s.hovered_mod_btn_id.as_deref() == Some(hover_id.as_str()) {
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                }
            });
        })
        .on_click(move |_, _, cx| on_press(cx));

    if let Some(path) = icon_path {
        btn = btn.child(
            svg()
                .path(path)
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(fg),
        );
    }

    if !label.is_empty() {
        btn = btn.child(label);
    }

    btn
}

#[allow(clippy::too_many_arguments)]
fn render_manage_bar(
    state_entity: Entity<AppState>,
    state: &AppState,
    manifest: &PlayableModManifest,
    installed_mod: Option<&InstalledMod>,
    installed_launcher: Option<&InstalledMod>,
    installed_variation: Option<&ModManifestVariation>,
    selected_var_id: Option<&str>,
    needs_update: bool,
) -> gpui::Div {
    let has_game_path = state.config.game_path.is_some();
    let is_fully_installed = installed_mod.is_some() && installed_launcher.is_some();
    let is_busy = state.mod_busy_label.is_some();
    let coming_soon = manifest.is_coming_soon(selected_var_id);

    let required_mods: Vec<(String, String, bool)> = match manifest {
        PlayableModManifest::Nams(nams) => nams
            .required_mods
            .iter()
            .map(|req_id| {
                let req_name = state
                    .catalog
                    .mods
                    .iter()
                    .find(|m| m.id() == req_id)
                    .map(|m| m.name().to_string())
                    .unwrap_or_else(|| req_id.clone());
                let installed = state.config.installed.mods.iter().any(|m| m.id == *req_id);
                (req_id.clone(), req_name, installed)
            })
            .collect(),
        PlayableModManifest::Classic(_) => Vec::new(),
    };
    let has_missing_required_mods = required_mods.iter().any(|(_, _, installed)| !*installed);

    // Bottom-left: Version info card + missing game path prompt
    let mut left_group = div().flex().flex_wrap().items_end().gap_2();

    let mod_row_text: Option<String> = match manifest {
        PlayableModManifest::Classic(_) => match (installed_variation, installed_mod) {
            (Some(var), Some(inst_m)) => Some(format!("Variation: {} {}", var.name, inst_m.version)),
            (Some(var), None) => Some(format!("Variation: {}", var.name)),
            _ => None,
        },
        PlayableModManifest::Nams(_) => installed_mod.map(|m| format!("Mod: {}", m.version)),
    };

    if installed_launcher.is_some() || mod_row_text.is_some() {
        let mut info_card = div()
            .flex()
            .flex_col()
            .justify_end()
            .items_start()
            .gap_1()
            .bg(theme::nier_light())
            .px_2()
            .py_1()
            .rounded(px(8.0))
            .text_color(theme::nier_dark());

        if let Some(inst_l) = installed_launcher {
            info_card = info_card.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme::nier_dark())
                    .child(
                        svg()
                            .path("icons/cpu.svg")
                            .size(px(20.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(format!("Launcher: {}", inst_l.version)),
            );
        }

        if let Some(mod_label) = mod_row_text {
            if installed_launcher.is_some() {
                info_card = info_card.child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .bg(gpui::rgba(0x4e4b424d)),
                );
            }
            info_card = info_card.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme::nier_dark())
                    .child(
                        svg()
                            .path("icons/git-branch.svg")
                            .size(px(20.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(mod_label),
            );
        }

        left_group = left_group.child(info_card);
    }

    if !has_game_path {
        let se_set = state_entity.clone();
        left_group = left_group.child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .bg(theme::nier_light())
                .px_2()
                .py_1()
                .rounded(px(8.0))
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme::nier_dark())
                .child(
                    svg()
                        .path("icons/info-circle-filled.svg")
                        .size(px(20.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_dark()),
                )
                .child("Set game path in")
                .child(
                    div()
                        .id("missing-game-path-settings-btn")
                        .ml_1()
                        .px_3()
                        .py(px(2.0))
                        .rounded_full()
                        .bg(theme::nier_dark())
                        .text_color(theme::nier_light())
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::nier_dark_hover()))
                        .on_click(move |_, _, cx| {
                            se_set.update(cx, |s, cx| s.set_current_sub_tab("settings", cx));
                        })
                        .child("Settings"),
                ),
        );
    }

    // Bottom-right: required mods, error card, split action button + dropdown
    let mut right_col = div().flex().flex_col().items_end().gap_2();

    // Required mods card for NAMS mods
    if !required_mods.is_empty() {
        let mut req_card = div()
            .px_2()
            .py_1()
            .rounded(px(8.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(
                        svg()
                            .path("icons/alert-square-rounded.svg")
                            .size(px(18.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child("Required mods"),
            );
        for (_, req_name, installed) in &required_mods {
            req_card = req_card.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .text_xs()
                    .child(req_name.clone())
                    .child(if *installed {
                        nier_chip("Installed", theme::success_bg(), theme::white())
                    } else {
                        nier_chip("Will install", theme::warning_bg(), theme::white())
                    }),
            );
        }
        right_col = right_col.child(req_card);
    }

    // Error card
    if let Some(err) = state.mod_error.as_ref().filter(|_| !is_busy) {
        let se_dismiss = state_entity.clone();
        let se_retry = state_entity.clone();
        let err_action = err.action;
        let err_var = err.variation_override.clone();
        let mod_id_retry = manifest.id().to_string();

        right_col = right_col.child(
            div()
                .max_w(px(400.0))
                .p_4()
                .rounded(px(8.0))
                .bg(theme::danger_soft_bg())
                .text_color(theme::white())
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(
                            svg()
                                .path("icons/alert-square-rounded.svg")
                                .size(px(18.0))
                                .flex_shrink_0()
                                .text_color(theme::white()),
                        )
                        .child(err.title()),
                )
                .child(div().text_xs().child(err.message.clone()))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .mt_1()
                        .child(
                            nier_button("mod-err-retry", "Retry", ButtonVariant::Danger, false)
                                .py(px(4.0))
                                .px_3()
                                .text_xs()
                                .on_click(move |_, _, cx| {
                                    se_retry.update(cx, |s, cx| match err_action {
                                        ModActionKind::Install => {
                                            s.install_or_update_current_mod(
                                                err_var.clone(),
                                                false,
                                                cx,
                                            );
                                        }
                                        ModActionKind::Update => {
                                            s.install_or_update_current_mod(
                                                err_var.clone(),
                                                true,
                                                cx,
                                            );
                                        }
                                        ModActionKind::Uninstall => {
                                            s.uninstall_mod_by_id(&mod_id_retry, cx);
                                        }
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

    // Primary button label, icon, and disabled state
    let game_blocks_launch =
        (state.is_game_opened && !state.is_easter_egg_active) || state.is_game_initializing;
    let primary_disabled = coming_soon || is_busy || !has_game_path || game_blocks_launch;

    let primary_text: String = if coming_soon {
        "Coming soon".to_string()
    } else if let Some(busy) = &state.mod_busy_label {
        busy.clone()
    } else if is_fully_installed {
        if has_missing_required_mods {
            "Install required mods".to_string()
        } else if needs_update {
            "Update".to_string()
        } else if game_blocks_launch {
            "Game Started".to_string()
        } else {
            "Play Game".to_string()
        }
    } else {
        "Install".to_string()
    };

    let progress_subtext = if is_busy {
        state.download_progress.as_ref().map(|p| {
            format!("{} / {}", p.loaded_formatted, p.total_formatted)
        })
    } else {
        None
    };

    // Circular icon box on the left side of the primary button
    let hovered_btn = state.hovered_mod_btn_id.as_deref();
    let primary_hovered = !primary_disabled && hovered_btn == Some("mod-primary-action");
    let primary_bg = if primary_hovered {
        theme::nier_dark()
    } else {
        theme::nier_light()
    };
    let primary_fg = if primary_hovered {
        theme::nier_light()
    } else {
        theme::nier_dark()
    };
    let icon_box_bg = if primary_hovered {
        theme::nier_light()
    } else {
        theme::nier_dark()
    };
    let icon_box_fg = if primary_hovered {
        theme::nier_dark()
    } else {
        theme::nier_light()
    };

    let icon_box_inner = if is_busy {
        let badge_text = state
            .download_progress
            .as_ref()
            .and_then(|p| p.percent)
            .map(|pct| format!("{:.0}", pct))
            .unwrap_or_else(|| "...".to_string());
        div()
            .text_xs()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(icon_box_fg)
            .child(badge_text)
            .into_any_element()
    } else {
        let icon_path = if coming_soon {
            "icons/info-circle.svg"
        } else if !is_fully_installed || needs_update || has_missing_required_mods {
            "icons/arrow-down.svg"
        } else {
            "icons/player-play-filled.svg"
        };
        let icon_size = if icon_path == "icons/player-play-filled.svg" {
            px(20.0)
        } else {
            px(22.0)
        };
        svg()
            .path(icon_path)
            .size(icon_size)
            .flex_shrink_0()
            .text_color(icon_box_fg)
            .into_any_element()
    };

    let icon_box = div()
        .w(px(36.0))
        .h(px(36.0))
        .rounded_full()
        .bg(icon_box_bg)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon_box_inner);

    let se_primary = state_entity.clone();
    let se_primary_hover = state_entity.clone();
    let primary_btn = div()
        .id("mod-primary-action")
        .w(px(250.0))
        .h(px(56.0))
        .px(px(10.0))
        .rounded_l(px(8.0))
        .rounded_r(px(0.0))
        .bg(primary_bg)
        .text_color(primary_fg)
        .flex()
        .items_center()
        .gap_2()
        .when(primary_disabled, |el| el.opacity(0.55))
        .when(!primary_disabled, |el| {
            el.cursor_pointer()
                .on_hover(move |is_hovered, _, cx| {
                    se_primary_hover.update(cx, |s, cx| {
                        if *is_hovered {
                            if s.hovered_mod_btn_id.as_deref() != Some("mod-primary-action") {
                                s.hovered_mod_btn_id = Some("mod-primary-action".to_string());
                                cx.notify();
                            }
                        } else if s.hovered_mod_btn_id.as_deref() == Some("mod-primary-action") {
                            s.hovered_mod_btn_id = None;
                            cx.notify();
                        }
                    });
                })
                .on_click(move |_, _, cx| {
                    se_primary.update(cx, |s, cx| {
                        if is_fully_installed {
                            if has_missing_required_mods {
                                s.install_or_update_current_mod(None, false, cx);
                            } else if needs_update {
                                s.install_or_update_current_mod(None, true, cx);
                            } else {
                                s.launch_current_mod(false, cx);
                            }
                        } else {
                            s.install_or_update_current_mod(None, false, cx);
                        }
                    });
                })
        })
        .child(icon_box)
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(primary_fg)
                        .child(primary_text),
                )
                .when_some(progress_subtext, |el, sub| {
                    el.child(div().text_xs().text_color(primary_fg).child(sub))
                }),
        );

    let menu_disabled = state.is_game_opened || state.is_game_initializing || is_busy;
    let se_menu_toggle = state_entity.clone();
    let menu_btn = div()
        .id("mod-menu-toggle")
        .w(px(56.0))
        .h(px(56.0))
        .rounded_l(px(0.0))
        .rounded_r(px(8.0))
        .bg(theme::nier_dark())
        .flex()
        .items_center()
        .justify_center()
        .when(menu_disabled, |el| el.opacity(0.55))
        .when(!menu_disabled, |el| {
            el.cursor_pointer()
                .hover(|s| s.bg(theme::nier_dark_hover()))
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(move |_, _, cx| {
                    se_menu_toggle.update(cx, |s, cx| {
                        s.show_mod_menu = !s.show_mod_menu;
                        s.hovered_mod_btn_id = None;
                        s.hovered_nav_id = None;
                        cx.notify();
                    });
                })
        })
        .child(
            svg()
                .path("icons/menu-2.svg")
                .size(px(26.0))
                .text_color(theme::nier_light()),
        );

    let mut action_group = div()
        .relative()
        .flex()
        .items_center()
        .child(primary_btn)
        .child(menu_btn);

    // Secondary dropdown menu (deferred so it floats above backdrop and is never clipped)
    if state.show_mod_menu && !menu_disabled {
        let mut menu = div()
            .id("mod-manage-dropdown")
            .absolute()
            .bottom(px(64.0))
            .right_0()
            .w(px(210.0))
            .rounded(px(12.0))
            .bg(theme::nier_light())
            .text_color(theme::nier_dark())
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            });

        // Variations switcher for installed classic mods with > 1 variation
        if let (PlayableModManifest::Classic(classic), Some(current_var)) =
            (manifest, installed_variation)
        {
            if classic.variations.len() > 1 {
                let mut var_box = div()
                    .p_1()
                    .rounded(px(8.0))
                    .bg(theme::nier_dark())
                    .text_color(theme::nier_light())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .py_1()
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_center()
                            .child("Switch to"),
                    );
                for var in &classic.variations {
                    if var.id == current_var.id {
                        continue;
                    }
                    let se_var = state_entity.clone();
                    let se_var_hover = state_entity.clone();
                    let vid = var.id.clone();
                    let var_btn_id = format!("switch-var-{}", var.id);
                    let var_hovered = hovered_btn == Some(var_btn_id.as_str());
                    let var_bg = if var_hovered {
                        theme::nier_light()
                    } else {
                        theme::nier_dark()
                    };
                    let var_fg = if var_hovered {
                        theme::nier_dark()
                    } else {
                        theme::nier_light()
                    };
                    let var_hover_id = var_btn_id.clone();
                    var_box = var_box.child(
                        div()
                            .id(SharedString::from(var_btn_id))
                            .px_2()
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(var_bg)
                            .border_2()
                            .border_color(theme::nier_light())
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(var_fg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_hover(move |is_hovered, _, cx| {
                                se_var_hover.update(cx, |s, cx| {
                                    if *is_hovered {
                                        if s.hovered_mod_btn_id.as_deref()
                                            != Some(var_hover_id.as_str())
                                        {
                                            s.hovered_mod_btn_id = Some(var_hover_id.clone());
                                            cx.notify();
                                        }
                                    } else if s.hovered_mod_btn_id.as_deref()
                                        == Some(var_hover_id.as_str())
                                    {
                                        s.hovered_mod_btn_id = None;
                                        cx.notify();
                                    }
                                });
                            })
                            .on_click(move |_, _, cx| {
                                se_var.update(cx, |s, cx| {
                                    s.show_mod_menu = false;
                                    s.hovered_mod_btn_id = None;
                                    s.install_or_update_current_mod(Some(vid.clone()), false, cx);
                                });
                            })
                            .child(var.name.clone()),
                    );
                }
                menu = menu.child(var_box);
            }
        }

        if is_fully_installed && state.config.game_instances_count > 1 {
            let multi_disabled =
                !has_game_path || has_missing_required_mods || needs_update || is_busy;
            let se_multi = state_entity.clone();
            menu = menu.child(mod_menu_item(
                state_entity.clone(),
                "mod-menu-multi",
                "icons/player-play-filled.svg",
                "Run multiple instances",
                hovered_btn == Some("mod-menu-multi"),
                multi_disabled,
                move |cx| {
                    se_multi.update(cx, |s, cx| {
                        s.show_mod_menu = false;
                        s.hovered_mod_btn_id = None;
                        s.launch_current_mod(true, cx);
                    });
                },
            ));
        }

        if installed_mod.is_some() {
            let se_uninst = state_entity.clone();
            let mid_u = manifest.id().to_string();
            menu = menu.child(mod_menu_item(
                state_entity.clone(),
                "mod-menu-uninstall",
                "icons/trash.svg",
                "Uninstall",
                hovered_btn == Some("mod-menu-uninstall"),
                is_busy,
                move |cx| {
                    se_uninst.update(cx, |s, cx| {
                        s.show_mod_menu = false;
                        s.hovered_mod_btn_id = None;
                        s.uninstall_mod_by_id(&mid_u, cx);
                    });
                },
            ));
        }

        if is_fully_installed {
            let shortcut_disabled = state.is_creating_shortcut || is_busy || !has_game_path;
            let shortcut_label = if state.is_creating_shortcut {
                "Creating shortcut"
            } else {
                "Shortcut"
            };
            let se_shortcut = state_entity.clone();
            menu = menu.child(mod_menu_item(
                state_entity.clone(),
                "mod-menu-shortcut",
                "icons/device-desktop-plus.svg",
                shortcut_label,
                hovered_btn == Some("mod-menu-shortcut"),
                shortcut_disabled,
                move |cx| {
                    se_shortcut.update(cx, |s, cx| {
                        s.hovered_mod_btn_id = None;
                        s.create_desktop_shortcut_for_current_mod(cx);
                    });
                },
            ));
        }

        let se_set = state_entity.clone();
        menu = menu.child(mod_menu_item(
            state_entity.clone(),
            "mod-menu-settings",
            "icons/settings.svg",
            "Settings",
            hovered_btn == Some("mod-menu-settings"),
            false,
            move |cx| {
                se_set.update(cx, |s, cx| {
                    s.show_mod_menu = false;
                    s.hovered_mod_btn_id = None;
                    s.set_current_sub_tab("settings", cx);
                });
            },
        ));

        action_group = action_group.child(deferred(menu).with_priority(10));
    }

    right_col = right_col.child(action_group);

    div()
        .w_full()
        .flex()
        .items_end()
        .justify_between()
        .gap_3()
        .child(left_group)
        .child(right_col)
}

#[allow(clippy::too_many_arguments)]
fn mod_menu_item(
    state_entity: Entity<AppState>,
    id: &'static str,
    icon_path: &'static str,
    label: &'static str,
    hovered: bool,
    disabled: bool,
    on_press: impl Fn(&mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let active_hover = hovered && !disabled;
    let bg: gpui::Hsla = if active_hover {
        theme::nier_dark()
    } else {
        gpui::rgba(0x00000000).into()
    };
    let fg = if active_hover {
        theme::nier_light()
    } else {
        theme::nier_dark()
    };

    let se_hover = state_entity.clone();
    div()
        .id(SharedString::from(id))
        .px_3()
        .py(px(8.0))
        .rounded(px(6.0))
        .bg(bg)
        .text_sm()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(fg)
        .flex()
        .items_center()
        .gap(px(8.0))
        .when(disabled, |el| el.opacity(0.5))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .on_hover(move |is_hovered, _, cx| {
                    se_hover.update(cx, |s, cx| {
                        if *is_hovered {
                            if s.hovered_mod_btn_id.as_deref() != Some(id) {
                                s.hovered_mod_btn_id = Some(id.to_string());
                                cx.notify();
                            }
                        } else if s.hovered_mod_btn_id.as_deref() == Some(id) {
                            s.hovered_mod_btn_id = None;
                            cx.notify();
                        }
                    });
                })
                .on_click(move |_, _, cx| on_press(cx))
        })
        .child(
            svg()
                .path(icon_path)
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(fg),
        )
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
                                .font_family(theme::font_nier())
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

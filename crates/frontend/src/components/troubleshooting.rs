use crate::components as ui;
use crate::hot_bridge::UiCallback;
use crate::i18n;
use crate::state::AppState;
use crate::theme;
use gpui::{
    div, prelude::*, px, rgba, svg, AnyElement, App, ClipboardItem, Entity, FontWeight, Hsla,
    SharedString, Window,
};
use hot_ui::{HotAction, HotValue};
use yc_bridge::{DiagnosticLevel, ToastKind};

#[derive(Clone, Debug, HotValue)]
pub enum FindingSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Clone, Debug, HotValue)]
pub struct TroubleshootingFindingItem {
    pub severity: FindingSeverity,
    pub category: String,
    pub message: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct ManualModOption {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct TroubleshootingProps {
    pub loading: bool,
    pub has_report: bool,
    pub generated_at: String,
    pub game_build_label: String,
    pub game_build_ok: bool,
    pub steam_files_ok: bool,
    pub steam_running: bool,
    pub has_dlc: bool,
    pub permissions_ok: bool,
    pub reshade_status: String,
    pub migoto_status: String,
    pub nams_mods_count: usize,
    pub findings: Vec<TroubleshootingFindingItem>,
    pub summary_text: String,
    pub installed_mod_options: Vec<ManualModOption>,
    pub selected_manual_mod_id: Option<String>,
    pub manual_command: Option<String>,
    pub manual_command_error: Option<String>,
    pub has_game_path: bool,
    pub cache_size_label: String,
}

#[derive(Clone, Debug, HotAction)]
pub enum TroubleshootingAction {
    RefreshDiagnostics,
    CopySummary,
    SaveSummaryTxt,
    SelectManualMod(Option<String>),
    CopyManualCommand,
    ClearCache,
    OpenGameFolder,
    OpenNamsConfigFolder,
    OpenLogsFolder,
    OpenLauncherFolder,
}

pub fn render_troubleshooting(
    state_entity: Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let needs_initial_load = {
        let s = state_entity.read(cx);
        s.troubleshooting_report.is_none() && !s.troubleshooting_loading
    };
    if needs_initial_load {
        state_entity.update(cx, |s, cx| s.refresh_troubleshooting(cx));
    }

    let props = {
        let state = state_entity.read(cx);
        let installed_mod_options: Vec<ManualModOption> = state
            .config
            .installed
            .mods
            .iter()
            .map(|inst| {
                let locale = crate::i18n::current_locale().code();
                let name = state
                    .catalog
                    .mods
                    .iter()
                    .find(|m| m.id() == inst.id)
                    .map(|m| m.localized_name(locale).to_string())
                    .unwrap_or_else(|| inst.id.clone());
                ManualModOption {
                    id: inst.id.clone(),
                    name,
                }
            })
            .collect();

        let (manual_command, manual_command_error) = match state.compute_manual_launch_command() {
            Ok(cmd) => (Some(cmd), None),
            Err(err) => (None, Some(err)),
        };

        let has_game_path = state
            .config
            .game_path
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());

        if let Some(report) = &state.troubleshooting_report {
            let findings = report
                .findings
                .iter()
                .map(|f| TroubleshootingFindingItem {
                    severity: match f.level {
                        DiagnosticLevel::Error => FindingSeverity::Error,
                        DiagnosticLevel::Warning => FindingSeverity::Warning,
                        DiagnosticLevel::Info => FindingSeverity::Info,
                    },
                    category: f.category.clone(),
                    message: f.message.clone(),
                })
                .collect();

            TroubleshootingProps {
                loading: state.troubleshooting_loading,
                has_report: true,
                generated_at: report.generated_at.clone(),
                game_build_label: report.game_build_label.clone(),
                game_build_ok: report.game_build_ok,
                steam_files_ok: report.steam_files_ok,
                steam_running: report.steam_running,
                has_dlc: report.has_dlc,
                permissions_ok: report.permissions_ok,
                reshade_status: report.reshade_status.clone(),
                migoto_status: report.migoto_status.clone(),
                nams_mods_count: report.nams_mods_count,
                findings,
                summary_text: report.summary_text.clone(),
                installed_mod_options,
                selected_manual_mod_id: state.troubleshooting_manual_mod_id.clone(),
                manual_command,
                manual_command_error,
                has_game_path,
                cache_size_label: format_bytes(report.cache_bytes),
            }
        } else {
            let cache_bytes = state.bridge.current_cache_size_bytes();
            TroubleshootingProps {
                loading: state.troubleshooting_loading,
                has_report: false,
                generated_at: String::new(),
                game_build_label: i18n::tr().troubleshooting_checking.to_string(),
                game_build_ok: false,
                steam_files_ok: false,
                steam_running: false,
                has_dlc: false,
                permissions_ok: false,
                reshade_status: "—".to_string(),
                migoto_status: "—".to_string(),
                nams_mods_count: 0,
                findings: Vec::new(),
                summary_text: String::new(),
                installed_mod_options,
                selected_manual_mod_id: state.troubleshooting_manual_mod_id.clone(),
                manual_command,
                manual_command_error,
                has_game_path,
                cache_size_label: format_bytes(cache_bytes),
            }
        }
    };

    let se = state_entity.clone();
    let on_action =
        UiCallback::new(
            move |action: TroubleshootingAction, _window, cx| match action {
                TroubleshootingAction::RefreshDiagnostics => {
                    se.update(cx, |s, cx| s.refresh_troubleshooting(cx));
                }
                TroubleshootingAction::CopySummary => {
                    let text = se
                        .read(cx)
                        .troubleshooting_report
                        .as_ref()
                        .map(|r| r.summary_text.clone());
                    if let Some(summary) = text {
                        cx.write_to_clipboard(ClipboardItem::new_string(summary));
                        se.update(cx, |s, cx| {
                            s.push_toast(
                                ToastKind::Success,
                                i18n::tr().troubleshooting_summary_copied.to_string(),
                                cx,
                            );
                        });
                    }
                }
                TroubleshootingAction::SaveSummaryTxt => {
                    let report = se.read(cx).troubleshooting_report.clone();
                    if let Some(report) = report {
                        let save_res = se.read(cx).bridge.save_diagnostics_report(&report);
                        match save_res {
                            Ok(path) => {
                                se.read(cx).bridge.open_logs_folder();
                                let fname = path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "diagnostics.txt".to_string());
                                se.update(cx, |s, cx| {
                                    s.push_toast(
                                        ToastKind::Success,
                                        format!(
                                            "{}{fname}{}",
                                            i18n::tr().toast_diag_saved_prefix,
                                            i18n::tr().toast_diag_saved_suffix
                                        ),
                                        cx,
                                    );
                                });
                            }
                            Err(err) => {
                                se.update(cx, |s, cx| {
                                    s.push_toast(
                                        ToastKind::Error,
                                        format!("{}: {err}", i18n::tr().toast_diag_save_failed),
                                        cx,
                                    );
                                });
                            }
                        }
                    }
                }
                TroubleshootingAction::SelectManualMod(mod_id) => {
                    se.update(cx, |s, cx| {
                        s.troubleshooting_manual_mod_id = mod_id;
                        cx.notify();
                    });
                }
                TroubleshootingAction::CopyManualCommand => {
                    let cmd = se.read(cx).compute_manual_launch_command().ok();
                    if let Some(cmd_str) = cmd {
                        cx.write_to_clipboard(ClipboardItem::new_string(cmd_str));
                        se.update(cx, |s, cx| {
                            s.push_toast(
                                ToastKind::Success,
                                i18n::tr().troubleshooting_cmd_copied.to_string(),
                                cx,
                            );
                        });
                    }
                }
                TroubleshootingAction::ClearCache => {
                    se.update(cx, |s, cx| s.clear_all_caches(cx));
                }
                TroubleshootingAction::OpenGameFolder => {
                    let ok = {
                        let s = se.read(cx);
                        s.bridge.open_game_folder(s.config.game_path.as_deref())
                    };
                    if !ok {
                        se.update(cx, |s, cx| {
                            s.push_toast(
                                ToastKind::Error,
                                i18n::tr().troubleshooting_game_folder_missing.to_string(),
                                cx,
                            );
                        });
                    }
                }
                TroubleshootingAction::OpenNamsConfigFolder => {
                    let ok = {
                        let s = se.read(cx);
                        s.bridge
                            .open_nams_config_folder(s.config.game_path.as_deref())
                    };
                    if !ok {
                        se.update(cx, |s, cx| {
                            s.push_toast(
                                ToastKind::Error,
                                i18n::tr().troubleshooting_game_folder_missing.to_string(),
                                cx,
                            );
                        });
                    }
                }
                TroubleshootingAction::OpenLogsFolder => {
                    se.read(cx).bridge.open_logs_folder();
                }
                TroubleshootingAction::OpenLauncherFolder => {
                    se.read(cx).bridge.open_launcher_folder();
                }
            },
        );

    render_troubleshooting_view(&props, on_action, window, cx)
}

#[hot_ui::hot_ui]
pub fn render_troubleshooting_view(
    props: &TroubleshootingProps,
    on_action: UiCallback<TroubleshootingAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);
    let t = i18n::tr();

    // 1. Game Install Diagnostics (status tiles + findings)
    let status_tiles = div()
        .w_full()
        .grid()
        .grid_cols(3)
        .gap_2()
        .child(status_tile(
            t.troubleshooting_game_build,
            &props.game_build_label,
            props.has_report && props.game_build_ok,
            props.has_report && !props.game_build_ok,
        ))
        .child(status_tile(
            t.troubleshooting_steam_files,
            if !props.has_report {
                t.troubleshooting_checking
            } else if props.steam_files_ok {
                t.troubleshooting_all_present
            } else {
                t.troubleshooting_missing_files
            },
            props.has_report && props.steam_files_ok,
            props.has_report && !props.steam_files_ok,
        ))
        .child(status_tile(
            t.troubleshooting_permissions,
            if !props.has_report {
                t.troubleshooting_checking
            } else if props.permissions_ok {
                t.troubleshooting_writable
            } else {
                t.troubleshooting_access_denied
            },
            props.has_report && props.permissions_ok,
            props.has_report && !props.permissions_ok,
        ))
        .child(status_tile(
            t.troubleshooting_steam_client,
            if !props.has_report {
                t.troubleshooting_checking
            } else if props.steam_running {
                t.troubleshooting_running
            } else {
                t.troubleshooting_not_running
            },
            props.has_report && props.steam_running,
            false,
        ))
        .child(status_tile(
            "RESHADE",
            &props.reshade_status,
            false,
            false,
        ))
        .child(status_tile(
            "3DMIGOTO",
            &props.migoto_status,
            false,
            false,
        ));

    let mut diag_body = div().w_full().flex().flex_col().gap_3().child(status_tiles);

    if props.has_report {
        if props.findings.is_empty() {
            diag_body = diag_body.child(
                div()
                    .w_full()
                    .bg(rgba(0x0596691f))
                    .border_1()
                    .border_color(rgba(0x05966966))
                    .px_3()
                    .py_2()
                    .rounded(px(8.0))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::nier_dark())
                    .child(
                        svg()
                            .path("icons/circle-check.svg")
                            .size(px(16.0))
                            .flex_shrink_0()
                            .text_color(theme::success_bg()),
                    )
                    .child(i18n::tr().troubleshooting_all_passed),
            );
        } else {
            let mut findings_list = div().w_full().flex().flex_col().gap_2();
            for finding in &props.findings {
                findings_list = findings_list.child(finding_row(finding));
            }
            diag_body = diag_body.child(findings_list);
        }
    }

    let diag_subtitle = if props.has_report {
        format!("{} {}", t.troubleshooting_checked, props.generated_at)
    } else {
        t.troubleshooting_scanning.to_string()
    };
    let diag_section = ui::section_card_with_action(
        t.troubleshooting_game_install_diag,
        "icons/shield.svg",
        diag_subtitle,
        action_pill_btn(
            "ts-refresh-diag",
            "icons/refresh.svg",
            if props.loading {
                t.troubleshooting_scanning
            } else {
                t.troubleshooting_rerun
            },
            props.loading,
            TroubleshootingAction::RefreshDiagnostics,
            on_action.clone(),
        )
        .into_any_element(),
        diag_body.into_any_element(),
    );

    // 2. Quick Folders (4-column horizontal row)
    let folders_grid = div()
        .w_full()
        .grid()
        .grid_cols(4)
        .gap_2()
        .child(folder_card_btn(
            "ts-open-game",
            "icons/device-gamepad-2.svg",
            t.troubleshooting_game_folder,
            t.troubleshooting_game_folder_sub,
            !props.has_game_path,
            TroubleshootingAction::OpenGameFolder,
            on_action.clone(),
        ))
        .child(folder_card_btn(
            "ts-open-nams",
            "icons/settings.svg",
            t.troubleshooting_nams_config,
            t.troubleshooting_nams_config_sub,
            !props.has_game_path,
            TroubleshootingAction::OpenNamsConfigFolder,
            on_action.clone(),
        ))
        .child(folder_card_btn(
            "ts-open-logs",
            "icons/terminal-2.svg",
            t.troubleshooting_logs,
            t.troubleshooting_logs_sub,
            false,
            TroubleshootingAction::OpenLogsFolder,
            on_action.clone(),
        ))
        .child(folder_card_btn(
            "ts-open-launcher",
            "icons/folder-open.svg",
            t.troubleshooting_launcher_folder,
            t.troubleshooting_launcher_folder_sub,
            false,
            TroubleshootingAction::OpenLauncherFolder,
            on_action.clone(),
        ));

    let folders_section = ui::section_card(
        t.troubleshooting_quick_folders,
        "icons/folder-open.svg",
        "",
        folders_grid.into_any_element(),
    );

    // 3. Manual Launch Command (Select Mod or Run All)
    let mut mod_pills = div().w_full().flex().flex_wrap().items_center().gap_2();
    mod_pills = mod_pills.child(select_pill_btn(
        "ts-manual-run-all",
        t.settings_run_all_mods,
        props.selected_manual_mod_id.is_none(),
        TroubleshootingAction::SelectManualMod(None),
        on_action.clone(),
    ));
    for opt in &props.installed_mod_options {
        let is_selected = is_selected_mod(&props.selected_manual_mod_id, &opt.id);
        mod_pills = mod_pills.child(select_pill_btn(
            &format!("ts-manual-mod-{}", opt.id),
            &opt.name,
            is_selected,
            TroubleshootingAction::SelectManualMod(Some(opt.id.clone())),
            on_action.clone(),
        ));
    }

    let cmd_preview = match &props.manual_command {
        Some(cmd) => div()
            .w_full()
            .p_3()
            .rounded(px(8.0))
            .bg(theme::pvp_header_bg())
            .border_1()
            .border_color(rgba(0x4e4b4266))
            .text_xs()
            .line_height(px(18.0))
            .text_color(theme::nier_light())
            .child(cmd.clone())
            .into_any_element(),
        None => div()
            .w_full()
            .p_3()
            .rounded(px(8.0))
            .bg(rgba(0x4e4b4214))
            .text_xs()
            .italic()
            .text_color(rgba(0x4e4b42cc))
            .child(match &props.manual_command_error {
                Some(err) => err.clone(),
                None => t.troubleshooting_no_cmd.to_string(),
            })
            .into_any_element(),
    };

    let manual_section = ui::section_card_with_action(
        t.troubleshooting_manual_cmd,
        "icons/terminal-2.svg",
        t.troubleshooting_manual_cmd_sub,
        action_pill_btn(
            "ts-copy-manual-cmd",
            "icons/copy.svg",
            t.troubleshooting_copy_cmd,
            props.manual_command.is_none(),
            TroubleshootingAction::CopyManualCommand,
            on_action.clone(),
        )
        .into_any_element(),
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(mod_pills)
            .child(cmd_preview)
            .into_any_element(),
    );

    // 4. Diagnostics Summary (shareable when asking for help — report content itself stays untranslated)
    let summary_display = if props.summary_text.is_empty() {
        t.troubleshooting_collecting_summary.to_string()
    } else {
        props.summary_text.clone()
    };

    let summary_section = ui::section_card_with_action(
        t.troubleshooting_summary_title,
        "icons/code.svg",
        t.troubleshooting_summary_sub,
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(action_pill_btn(
                "ts-save-summary-txt",
                "icons/arrow-down.svg",
                t.troubleshooting_save_txt,
                !props.has_report,
                TroubleshootingAction::SaveSummaryTxt,
                on_action.clone(),
            ))
            .child(action_pill_btn(
                "ts-copy-summary",
                "icons/copy.svg",
                t.troubleshooting_copy_summary,
                !props.has_report,
                TroubleshootingAction::CopySummary,
                on_action.clone(),
            ))
            .into_any_element(),
        ui::nested_scroll_box(
            "ts-summary-box",
            260.0,
            div()
                .w_full()
                .p_3()
                .pr(px(18.0))
                .text_xs()
                .line_height(px(18.0))
                .text_color(theme::nier_light())
                .child(summary_display)
                .into_any_element(),
        ),
    );

    // 5. Cache
    let cache_section = ui::section_card_with_action(
        t.troubleshooting_cache,
        "icons/trash.svg",
        "",
        action_pill_btn(
            "ts-clear-cache",
            "icons/trash.svg",
            t.troubleshooting_clear_cache,
            false,
            TroubleshootingAction::ClearCache,
            on_action,
        )
        .into_any_element(),
        div()
            .w_full()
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
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::nier_dark())
                            .child(format!(
                                "{}: {}",
                                t.troubleshooting_cached_label, props.cache_size_label
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgba(0x4e4b42cc))
                            .child(i18n::tr().troubleshooting_clear_cache_desc),
                    ),
            )
            .into_any_element(),
    );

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
                .child(i18n::tr().troubleshooting_title),
        )
        .child(diag_section)
        .child(folders_section)
        .child(manual_section)
        .child(summary_section)
        .child(cache_section)
        .into_any_element()
}

fn is_selected_mod(selected: &Option<String>, id: &str) -> bool {
    match selected {
        Some(s) => s == id,
        None => false,
    }
}

fn status_tile(label: &str, value: &str, ok: bool, is_error: bool) -> gpui::Div {
    let (dot_color, icon_path) = if is_error {
        (theme::danger_bg(), "icons/alert-square-rounded.svg")
    } else if ok {
        (theme::success_bg(), "icons/circle-check.svg")
    } else {
        (rgba(0x4e4b4299).into(), "icons/info-circle.svg")
    };

    div()
        .w_full()
        .min_w_0()
        .bg(theme::nier_light())
        .border_1()
        .border_color(if is_error {
            rgba(0xdc262666)
        } else {
            rgba(0x4e4b4238)
        })
        .px_3()
        .py_2()
        .rounded(px(8.0))
        .flex()
        .items_center()
        .gap_2()
        .child(
            svg()
                .path(icon_path)
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(dot_color),
        )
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

fn finding_row(finding: &TroubleshootingFindingItem) -> gpui::Div {
    let (accent, bg, border, icon_path, tag) = match finding.severity {
        FindingSeverity::Error => (
            theme::danger_bg(),
            rgba(0xdc262618),
            rgba(0xdc262655),
            "icons/alert-square-rounded.svg",
            "ERROR",
        ),
        FindingSeverity::Warning => (
            theme::warning_bg(),
            rgba(0xd9770618),
            rgba(0xd9770655),
            "icons/alert-triangle.svg",
            "WARN",
        ),
        FindingSeverity::Info => (
            theme::nier_dark(),
            rgba(0x4e4b4214),
            rgba(0x4e4b4244),
            "icons/info-circle.svg",
            "INFO",
        ),
    };

    div()
        .w_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .border_l(px(4.0))
        .px_3()
        .py_2()
        .rounded(px(8.0))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(
                    svg()
                        .path(icon_path)
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(accent),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(accent)
                        .child(format!("{tag} • {}", finding.category)),
                ),
        )
        .child(
            div()
                .w_full()
                .text_xs()
                .line_height(px(17.0))
                .text_color(theme::nier_dark())
                .child(finding.message.clone()),
        )
}

fn action_pill_btn(
    id: &str,
    icon_path: &str,
    label: &str,
    disabled: bool,
    action: TroubleshootingAction,
    on_action: UiCallback<TroubleshootingAction>,
) -> AnyElement {
    let base = div()
        .id(SharedString::from(id.to_string()))
        .h(px(28.0))
        .px_3()
        .rounded_full()
        .text_color(theme::nier_light())
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .flex_shrink_0()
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
        ui::animated_hover_surface(
            SharedString::from(format!("ts-btn-bg-{id}")),
            theme::nier_dark(),
            theme::nier_dark_hover(),
            999.0,
            base.cursor_pointer()
                .on_click(move |_, window, cx| {
                    on_action.emit(action.clone(), window, cx);
                })
                .into_any_element(),
        )
    }
}

fn select_pill_btn(
    id: &str,
    label: &str,
    selected: bool,
    action: TroubleshootingAction,
    on_action: UiCallback<TroubleshootingAction>,
) -> AnyElement {
    let (bg, fg, hover_bg): (Hsla, Hsla, Hsla) = if selected {
        (
            theme::nier_dark(),
            theme::nier_light(),
            theme::nier_dark_hover(),
        )
    } else {
        (
            rgba(0x4e4b421a).into(),
            theme::nier_dark(),
            rgba(0x4e4b4233).into(),
        )
    };

    ui::animated_hover_surface(
        SharedString::from(format!("ts-pill-bg-{id}")),
        bg,
        hover_bg,
        999.0,
        div()
            .id(SharedString::from(id.to_string()))
            .h(px(28.0))
            .px_3()
            .rounded_full()
            .text_color(fg)
            .border_1()
            .border_color(if selected {
                theme::nier_dark()
            } else {
                rgba(0x4e4b424d).into()
            })
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |_, window, cx| {
                on_action.emit(action.clone(), window, cx);
            })
            .child(label.to_string())
            .into_any_element(),
    )
}

#[allow(clippy::too_many_arguments)]
fn folder_card_btn(
    id: &str,
    icon_path: &str,
    title: &str,
    subtitle: &str,
    disabled: bool,
    action: TroubleshootingAction,
    on_action: UiCallback<TroubleshootingAction>,
) -> AnyElement {
    let base = div()
        .id(SharedString::from(id.to_string()))
        .w_full()
        .min_w_0()
        .border_1()
        .border_color(rgba(0x4e4b4244))
        .px_3()
        .py_2p5()
        .rounded(px(8.0))
        .flex()
        .items_center()
        .gap_2p5()
        .child(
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
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::nier_dark())
                        .truncate()
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgba(0x4e4b42a6))
                        .truncate()
                        .child(subtitle.to_string()),
                ),
        );

    if disabled {
        base.bg(theme::nier_light())
            .opacity(0.5)
            .cursor_default()
            .into_any_element()
    } else {
        ui::animated_hover_surface(
            SharedString::from(format!("ts-folder-bg-{id}")),
            theme::nier_light(),
            rgba(0xded9c5ff).into(),
            8.0,
            base.cursor_pointer()
                .on_click(move |_, window, cx| {
                    on_action.emit(action.clone(), window, cx);
                })
                .into_any_element(),
        )
    }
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

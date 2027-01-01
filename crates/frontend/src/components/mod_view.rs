use crate::components::pvp::{render_pvp_leaderboard, render_pvp_matches, render_pvp_stats};
use crate::components::{self as ui, ButtonVariant};
use crate::hot_bridge::UiCallback;
use crate::i18n;
use crate::state::{
    launcher_release_cache_key, mod_release_cache_key, AppState, ModActionKind,
};
use crate::theme;
use gpui::{
    canvas, deferred, div, img, percentage, point, prelude::*, px, rgba, svg, Animation,
    AnimationExt, AnyElement, App, Entity, FontWeight, Hsla, MouseButton, ObjectFit, PathBuilder,
    SharedString, SharedUri, Transformation, Window,
};
use hot_ui::{HotAction, HotValue};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;
use yc_shared::{ModManifestLink, PlayableModManifest};

#[derive(Clone, Debug, HotValue)]
pub struct ModLinkItem {
    pub id: String,
    pub icon_path: Option<String>,
    pub name: String,
    pub is_modal: bool,
    pub url_or_html: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct RequiredModItem {
    pub name: String,
    pub installed: bool,
}

#[derive(Clone, Debug, HotValue)]
pub struct VariationSwitchItem {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct VideoItem {
    pub kind: String,
    pub name: String,
    pub description: Option<String>,
    pub watch_url: String,
    pub thumbnail_url: Option<String>,
}

#[derive(Clone, Debug, HotValue)]
pub struct ModErrorProps {
    pub title: String,
    pub message: String,
}

#[derive(Clone, Debug, HotValue)]
pub struct ModViewProps {
    pub mod_id: String,
    pub name: String,
    pub description: String,
    pub links: Vec<ModLinkItem>,
    pub is_easter_egg_active: bool,
    pub debug_summary: String,
    pub hovered_btn: Option<String>,
    pub has_game_path: bool,
    pub is_fully_installed: bool,
    pub is_mod_installed: bool,
    pub is_busy: bool,
    pub coming_soon: bool,
    pub launcher_version: Option<String>,
    pub mod_row_text: Option<String>,
    pub required_mods: Vec<RequiredModItem>,
    pub has_missing_required_mods: bool,
    pub needs_update: bool,
    pub mod_error: Option<ModErrorProps>,
    pub primary_disabled: bool,
    pub primary_text: String,
    pub progress_subtext: Option<String>,
    pub download_percent: Option<f64>,
    pub busy_badge_text: String,
    pub menu_disabled: bool,
    pub show_mod_menu: bool,
    pub switch_variations: Vec<VariationSwitchItem>,
    pub show_multi_instances: bool,
    pub multi_disabled: bool,
    pub is_creating_shortcut: bool,
    pub shortcut_disabled: bool,
}

#[derive(Clone, Debug, HotValue)]
pub struct VideosTabProps {
    pub videos: Vec<VideoItem>,
}

#[derive(Clone, Debug, HotAction)]
pub enum ModViewAction {
    OpenExternal(String),
    OpenInfoModal {
        icon_path: Option<String>,
        title: String,
        html: String,
    },
    HoverBtn(String, bool),
    OpenSettings,
    RetryError,
    DismissError,
    PrimaryAction,
    ToggleMenu,
    SwitchVariation(String),
    RunMultipleInstances,
    UninstallMod,
    CreateShortcut,
}

fn static_icon_path(s: &str) -> Option<&'static str> {
    match s {
        "icons/brand-discord.svg" => Some("icons/brand-discord.svg"),
        "icons/brand-youtube.svg" => Some("icons/brand-youtube.svg"),
        "icons/cash.svg" => Some("icons/cash.svg"),
        "icons/brand-paypal.svg" => Some("icons/brand-paypal.svg"),
        "icons/brand-patreon.svg" => Some("icons/brand-patreon.svg"),
        "icons/book.svg" => Some("icons/book.svg"),
        "icons/info-circle.svg" => Some("icons/info-circle.svg"),
        _ => None,
    }
}

pub fn render_mod_view(
    state_entity: Entity<AppState>,
    manifest: &PlayableModManifest,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let sub = state_entity.read(cx).current_sub_tab.clone();
    let is_nao_pvp = manifest.id() == "nao-pvp";

    if is_nao_pvp && sub == "leaderboard" {
        return render_pvp_leaderboard(state_entity, window, cx);
    }
    if is_nao_pvp && sub == "matches" {
        return render_pvp_matches(state_entity, window, cx);
    }
    if is_nao_pvp && sub == "stats" {
        return render_pvp_stats(state_entity, window, cx);
    }
    if sub == "videos" {
        let locale = i18n::current_locale().code();
        let videos: Vec<VideoItem> = manifest
            .assets()
            .videos
            .iter()
            .map(|v| VideoItem {
                kind: v.kind.clone(),
                name: v.localized_name(locale).to_string(),
                description: v.localized_description(locale).map(|s| s.to_string()),
                watch_url: youtube_watch_url(&v.url),
                thumbnail_url: youtube_thumbnail_url(&v.url),
            })
            .collect();

        let videos_props = VideosTabProps { videos };
        let se = state_entity.clone();
        let on_action = UiCallback::new(move |action: ModViewAction, _window, cx| {
            if let ModViewAction::OpenExternal(url) = action {
                se.read(cx).bridge.open_external(&url);
            }
        });
        return render_videos_tab_view(&videos_props, on_action, window, cx);
    }

    let (props, retry_action, retry_var, is_fully_installed, has_missing_required_mods, needs_update) = {
        let state = state_entity.read(cx);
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
        let current_needs_update = mod_needs_update || launcher_needs_update;
        let needs_update = if state.config.run_all_mods {
            current_needs_update || !state.outdated_installed_mods().is_empty()
        } else {
            current_needs_update
        };

        let locale = i18n::current_locale().code();
        let links: Vec<ModLinkItem> = manifest
            .links()
            .iter()
            .enumerate()
            .map(|(idx, link)| match link {
                ModManifestLink::Link { icon, link: url, .. } => ModLinkItem {
                    id: format!("mod-link-{idx}"),
                    icon_path: manifest_link_icon_path(icon).map(|s| s.to_string()),
                    name: link.localized_name(locale).to_string(),
                    is_modal: false,
                    url_or_html: url.clone(),
                },
                ModManifestLink::Modal { icon, .. } => ModLinkItem {
                    id: format!("mod-modal-{idx}"),
                    icon_path: manifest_link_icon_path(icon).map(|s| s.to_string()),
                    name: link.localized_name(locale).to_string(),
                    is_modal: true,
                    url_or_html: link.localized_modal(locale).unwrap_or_default().to_string(),
                },
            })
            .collect();

        let debug_summary = format!(
            "DEBUG • mod={} • var={:?} • launcher={:?} • installed={} • launcher_inst={} • update={}",
            manifest.id(),
            selected_variation_id,
            launcher_id,
            installed_mod.is_some(),
            installed_launcher.is_some(),
            needs_update
        );

        let has_game_path = state.config.game_path.is_some();
        let is_fully_installed = installed_mod.is_some() && installed_launcher.is_some();
        let is_busy = state.mod_busy_label.is_some();
        let coming_soon = manifest.is_coming_soon(selected_variation_id.as_deref());

        let required_mods: Vec<RequiredModItem> = match manifest {
            PlayableModManifest::Nams(nams) => nams
                .required_mods
                .iter()
                .map(|req_id| {
                    let req_name = state
                        .catalog
                        .mods
                        .iter()
                        .find(|m| m.id() == req_id)
                        .map(|m| m.localized_name(locale).to_string())
                        .unwrap_or_else(|| req_id.clone());
                    let installed = state.config.installed.mods.iter().any(|m| m.id == *req_id);
                    RequiredModItem {
                        name: req_name,
                        installed,
                    }
                })
                .collect(),
            PlayableModManifest::Classic(_) => Vec::new(),
        };
        let has_missing_required_mods = required_mods.iter().any(|r| !r.installed);

        let t = i18n::tr();
        let mod_row_text: Option<String> = match manifest {
            PlayableModManifest::Classic(_) => match (installed_variation, installed_mod) {
                (Some(var), Some(inst_m)) => Some(format!(
                    "{}: {} {}",
                    t.mod_variation_label,
                    var.localized_name(locale),
                    inst_m.version
                )),
                (Some(var), None) => Some(format!(
                    "{}: {}",
                    t.mod_variation_label,
                    var.localized_name(locale)
                )),
                _ => None,
            },
            PlayableModManifest::Nams(_) => installed_mod.map(|m| format!("{}: {}", t.nav_mod, m.version)),
        };

        let game_blocks_launch =
            (state.is_game_opened && !state.is_easter_egg_active) || state.is_game_initializing;
        let primary_disabled = coming_soon || is_busy || !has_game_path || game_blocks_launch;

        let primary_text: String = if coming_soon {
            t.mod_coming_soon.to_string()
        } else if let Some(busy) = &state.mod_busy_label {
            busy.clone()
        } else if is_fully_installed {
            if has_missing_required_mods {
                t.mod_install_required.to_string()
            } else if needs_update {
                t.mod_update.to_string()
            } else if game_blocks_launch {
                t.mod_game_started.to_string()
            } else {
                t.mod_play_game.to_string()
            }
        } else {
            t.mod_install.to_string()
        };

        let progress_subtext = if is_busy {
            state
                .download_progress
                .as_ref()
                .map(|p| format!("{} / {}", p.loaded_formatted, p.total_formatted))
        } else {
            None
        };

        let download_percent = if is_busy {
            state.download_progress.as_ref().and_then(|p| p.percent)
        } else {
            None
        };

        let busy_badge_text = download_percent
            .map(|pct| format!("{:.0}", pct.round()))
            .unwrap_or_else(|| "...".to_string());

        let menu_disabled = state.is_game_opened || state.is_game_initializing || is_busy;

        let switch_variations: Vec<VariationSwitchItem> =
            if let (PlayableModManifest::Classic(classic), Some(current_var)) =
                (manifest, installed_variation)
            {
                if classic.variations.len() > 1 {
                    classic
                        .variations
                        .iter()
                        .filter(|v| v.id != current_var.id)
                        .map(|v| VariationSwitchItem {
                            id: v.id.clone(),
                            name: v.localized_name(locale).to_string(),
                        })
                        .collect()
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };

        let (mod_error, retry_action, retry_var) =
            if let Some(err) = state.mod_error.as_ref().filter(|_| !is_busy) {
                (
                    Some(ModErrorProps {
                        title: err.title().to_string(),
                        message: err.message.clone(),
                    }),
                    Some(err.action),
                    err.variation_override.clone(),
                )
            } else {
                (None, None, None)
            };

        let props = ModViewProps {
            mod_id: manifest.id().to_string(),
            name: manifest.localized_name(locale).to_string(),
            description: manifest.localized_description(locale).to_string(),
            links,
            is_easter_egg_active: state.is_easter_egg_active,
            debug_summary,
            hovered_btn: state.hovered_mod_btn_id.clone(),
            has_game_path,
            is_fully_installed,
            is_mod_installed: installed_mod.is_some(),
            is_busy,
            coming_soon,
            launcher_version: installed_launcher.map(|l| l.version.clone()),
            mod_row_text,
            required_mods,
            has_missing_required_mods,
            needs_update,
            mod_error,
            primary_disabled,
            primary_text,
            progress_subtext,
            download_percent,
            busy_badge_text,
            menu_disabled,
            show_mod_menu: state.show_mod_menu,
            switch_variations,
            show_multi_instances: is_fully_installed && state.config.game_instances_count > 1,
            multi_disabled: !has_game_path || has_missing_required_mods || needs_update || is_busy,
            is_creating_shortcut: state.is_creating_shortcut,
            shortcut_disabled: state.is_creating_shortcut || is_busy || !has_game_path,
        };

        (
            props,
            retry_action,
            retry_var,
            is_fully_installed,
            has_missing_required_mods,
            needs_update,
        )
    };

    let se = state_entity.clone();
    let mod_id = manifest.id().to_string();
    let on_action = UiCallback::new(move |action: ModViewAction, _window, cx| match action {
        ModViewAction::OpenExternal(url) => {
            se.read(cx).bridge.open_external(&url);
        }
        ModViewAction::OpenInfoModal {
            icon_path,
            title,
            html,
        } => {
            let static_icon = icon_path.as_deref().and_then(static_icon_path);
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.hovered_nav_id = None;
                s.active_info_modal = Some((static_icon, title, html));
                cx.notify();
            });
        }
        ModViewAction::HoverBtn(id, is_hovered) => {
            se.update(cx, |s, cx| {
                if is_hovered {
                    if s.hovered_mod_btn_id.as_deref() != Some(id.as_str()) {
                        s.hovered_mod_btn_id = Some(id);
                        cx.notify();
                    }
                } else if s.hovered_mod_btn_id.as_deref() == Some(id.as_str()) {
                    s.hovered_mod_btn_id = None;
                    cx.notify();
                }
            });
        }
        ModViewAction::OpenSettings => {
            se.update(cx, |s, cx| {
                s.show_mod_menu = false;
                s.hovered_mod_btn_id = None;
                s.set_current_sub_tab("settings", cx);
            });
        }
        ModViewAction::RetryError => {
            if let Some(err_action) = retry_action {
                se.update(cx, |s, cx| match err_action {
                    ModActionKind::Install => {
                        s.install_or_update_current_mod(retry_var.clone(), false, cx);
                    }
                    ModActionKind::Update => {
                        s.install_or_update_current_mod(retry_var.clone(), true, cx);
                    }
                    ModActionKind::Uninstall => {
                        s.uninstall_mod_by_id(&mod_id, cx);
                    }
                });
            }
        }
        ModViewAction::DismissError => {
            se.update(cx, |s, cx| {
                s.mod_error = None;
                cx.notify();
            });
        }
        ModViewAction::PrimaryAction => {
            se.update(cx, |s, cx| {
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
        }
        ModViewAction::ToggleMenu => {
            se.update(cx, |s, cx| {
                s.show_mod_menu = !s.show_mod_menu;
                s.hovered_mod_btn_id = None;
                s.hovered_nav_id = None;
                cx.notify();
            });
        }
        ModViewAction::SwitchVariation(vid) => {
            se.update(cx, |s, cx| {
                s.show_mod_menu = false;
                s.hovered_mod_btn_id = None;
                s.install_or_update_current_mod(Some(vid), false, cx);
            });
        }
        ModViewAction::RunMultipleInstances => {
            se.update(cx, |s, cx| {
                s.show_mod_menu = false;
                s.hovered_mod_btn_id = None;
                s.launch_current_mod(true, cx);
            });
        }
        ModViewAction::UninstallMod => {
            se.update(cx, |s, cx| {
                s.show_mod_menu = false;
                s.hovered_mod_btn_id = None;
                s.uninstall_mod_by_id(&mod_id, cx);
            });
        }
        ModViewAction::CreateShortcut => {
            se.update(cx, |s, cx| {
                s.hovered_mod_btn_id = None;
                s.create_desktop_shortcut_for_current_mod(cx);
            });
        }
    });

    render_mod_view_inner(&props, on_action, window, cx)
}

#[hot_ui::hot_ui]
pub fn render_mod_view_inner(
    props: &ModViewProps,
    on_action: UiCallback<ModViewAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let mut links_row = div()
        .flex()
        .items_center()
        .gap_2()
        .flex_wrap()
        .mt_4()
        .pl_1();

    for link in &props.links {
        let is_hovered = is_hovered(&props.hovered_btn, &link.id);
        let action = if link.is_modal {
            ModViewAction::OpenInfoModal {
                icon_path: link.icon_path.clone(),
                title: link.name.clone(),
                html: link.url_or_html.clone(),
            }
        } else {
            ModViewAction::OpenExternal(link.url_or_html.clone())
        };
        links_row = links_row.child(manifest_link_pill(
            &link.id,
            &link.icon_path,
            &link.name,
            is_hovered,
            action,
            on_action.clone(),
        ));
    }

    let mut top_area = div()
        .flex()
        .flex_col()
        .child(
            div()
                .font_family(theme::font_nier())
                .text_size(px(50.0))
                .line_height(px(60.0))
                .text_color(theme::nier_light())
                .child(props.name.clone()),
        )
        .child(
            div()
                .font_family(theme::font_nier())
                .mt(px(-4.0))
                .max_w(px(800.0))
                .text_base()
                .text_color(theme::nier_light())
                .child(props.description.clone()),
        );

    if !props.links.is_empty() {
        top_area = top_area.child(links_row);
    }

    if props.is_easter_egg_active {
        top_area = top_area.child(
            div()
                .mt_3()
                .p_2()
                .rounded(px(8.0))
                .bg(theme::pvp_panel_bg())
                .text_xs()
                .text_color(theme::nier_light_muted())
                .child(props.debug_summary.clone()),
        );
    }

    let manage_bar = render_manage_bar(props, on_action);

    div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .justify_between()
        .gap_4()
        .child(top_area)
        .child(manage_bar)
        .into_any_element()
}

#[hot_ui::hot_ui]
pub fn render_videos_tab_view(
    props: &VideosTabProps,
    on_action: UiCallback<ModViewAction>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let _ = (window, cx);

    let mut col = div().w_full().pb_8().flex().flex_col().gap_6();
    for (idx, vid) in props.videos.iter().enumerate() {
        let mut block = div()
            .w_full()
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .child(
                div()
                    .font_family(theme::font_nier())
                    .text_size(px(30.0))
                    .text_color(theme::nier_light())
                    .child(vid.name.clone()),
            );

        if let Some(desc) = &vid.description {
            if !desc.trim().is_empty() {
                block = block.child(
                    div()
                        .w_full()
                        .max_w(px(800.0))
                        .text_base()
                        .text_color(theme::nier_light())
                        .child(desc.clone()),
                );
            }
        }

        if vid.kind == "youtube" {
            let watch_url = vid.watch_url.clone();
            let cb_open = on_action.clone();
            let card_id = SharedString::from(format!("video-embed-card-{idx}"));

            let mut preview = div()
                .id(card_id.clone())
                .group(card_id.clone())
                .mt_2()
                .relative()
                .w(px(560.0))
                .h(px(315.0))
                .rounded(px(12.0))
                .overflow_hidden()
                .bg(theme::pvp_header_bg())
                .border_1()
                .border_color(rgba(0xcdc8b033))
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    cb_open.emit(
                        ModViewAction::OpenExternal(watch_url.clone()),
                        window,
                        cx,
                    );
                });

            if let Some(thumb) = &vid.thumbnail_url {
                preview = preview.child(
                    img(SharedUri::from(thumb.clone()))
                        .size_full()
                        .rounded(px(12.0))
                        .object_fit(ObjectFit::Cover),
                );
            }

            preview = preview
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(12.0))
                        .bg(rgba(0x00000040))
                        .group_hover(card_id.clone(), |s| s.bg(rgba(0x0000001a))),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(68.0))
                                .h(px(48.0))
                                .rounded(px(12.0))
                                .bg(rgba(0xff0000e0))
                                .group_hover(card_id, |s| s.bg(rgba(0xff0000ff)))
                                .shadow_lg()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path("icons/player-play-filled.svg")
                                        .size(px(24.0))
                                        .text_color(theme::white()),
                                ),
                        ),
                );

            block = block.child(preview);
        }

        col = col.child(block);
    }
    col.into_any_element()
}

fn extract_youtube_id(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);

    let (host, path_and_query) = without_scheme.split_once('/')?;
    let host_lower = host.to_ascii_lowercase();

    let raw_id = if host_lower == "youtu.be" || host_lower.ends_with(".youtu.be") {
        path_and_query.split(['?', '&', '#', '/']).next()?
    } else if host_lower.contains("youtube.com") || host_lower.contains("youtube-nocookie.com") {
        if let Some(rest) = path_and_query.strip_prefix("embed/") {
            rest.split(['?', '&', '#', '/']).next()?
        } else if let Some(rest) = path_and_query.strip_prefix("shorts/") {
            rest.split(['?', '&', '#', '/']).next()?
        } else if let Some((_, query)) = path_and_query.split_once('?') {
            query
                .split('&')
                .find_map(|pair| pair.strip_prefix("v="))
                .map(|v| v.split('#').next().unwrap_or(v))?
        } else {
            return None;
        }
    } else {
        return None;
    };

    if raw_id.is_empty() {
        None
    } else {
        Some(raw_id.to_string())
    }
}

fn youtube_thumbnail_url(url: &str) -> Option<String> {
    extract_youtube_id(url).map(|id| format!("https://i.ytimg.com/vi/{id}/maxresdefault.jpg"))
}

fn youtube_watch_url(url: &str) -> String {
    if let Some(id) = extract_youtube_id(url) {
        format!("https://www.youtube.com/watch?v={id}")
    } else {
        url.to_string()
    }
}

fn is_hovered(hovered: &Option<String>, id: &str) -> bool {
    match hovered {
        Some(h) => h == id,
        None => false,
    }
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
    id: &str,
    icon_path: &Option<String>,
    label: &str,
    hovered: bool,
    action: ModViewAction,
    on_action: UiCallback<ModViewAction>,
) -> AnyElement {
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

    let hover_id = id.to_string();
    let cb_hover = on_action.clone();
    let mut btn = div()
        .id(SharedString::from(id.to_string()))
        .h(px(32.0))
        .px(if is_icon_only { px(8.0) } else { px(12.0) })
        .rounded_full()
        .text_color(fg)
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .on_hover(move |is_hovered, window, cx| {
            cb_hover.emit(ModViewAction::HoverBtn(hover_id.clone(), *is_hovered), window, cx);
        })
        .on_click(move |_, window, cx| {
            on_action.emit(action.clone(), window, cx);
        });

    if let Some(path) = icon_path {
        btn = btn.child(
            svg()
                .path(SharedString::from(path.clone()))
                .size(px(18.0))
                .flex_shrink_0()
                .text_color(fg),
        );
    }

    if !label.is_empty() {
        btn = btn.child(label.to_string());
    }

    div()
        .rounded_full()
        .shadow_md()
        .child(ui::animated_color_transition(
            SharedString::from(format!("link-pill-bg-{id}")),
            bg,
            999.0,
            btn.into_any_element(),
        ))
        .into_any_element()
}

fn render_manage_bar(props: &ModViewProps, on_action: UiCallback<ModViewAction>) -> gpui::Div {
    let mut left_group = div().flex().flex_wrap().items_end().gap_2();

    if props.launcher_version.is_some() || props.mod_row_text.is_some() {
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

        if let Some(lver) = &props.launcher_version {
            info_card = info_card.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::nier_dark())
                    .child(
                        svg()
                            .path("icons/cpu.svg")
                            .size(px(20.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(format!("{}: {lver}", i18n::tr().mod_launcher_label)),
            );
        }

        if let Some(mod_label) = &props.mod_row_text {
            if props.launcher_version.is_some() {
                info_card = info_card.child(div().w_full().h(px(1.0)).bg(rgba(0x4e4b424d)));
            }
            info_card = info_card.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::nier_dark())
                    .child(
                        svg()
                            .path("icons/git-branch.svg")
                            .size(px(20.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(mod_label.clone()),
            );
        }

        left_group = left_group.child(info_card);
    }

    if !props.has_game_path {
        let cb_set = on_action.clone();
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
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::nier_dark())
                .child(
                    svg()
                        .path("icons/info-circle-filled.svg")
                        .size(px(20.0))
                        .flex_shrink_0()
                        .text_color(theme::nier_dark()),
                )
                .child(i18n::tr().mod_set_game_path_in)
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
                        .font_weight(FontWeight::BOLD)
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::nier_dark_hover()))
                        .on_click(move |_, window, cx| {
                            cb_set.emit(ModViewAction::OpenSettings, window, cx);
                        })
                        .child(i18n::tr().nav_settings),
                ),
        );
    }

    let mut right_col = div().flex().flex_col().items_end().gap_2();

    if !props.required_mods.is_empty() {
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
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        svg()
                            .path("icons/alert-square-rounded.svg")
                            .size(px(18.0))
                            .flex_shrink_0()
                            .text_color(theme::nier_dark()),
                    )
                    .child(i18n::tr().mod_required_mods),
            );
        for req in &props.required_mods {
            req_card = req_card.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .text_xs()
                    .child(req.name.clone())
                    .child(if req.installed {
                        ui::nier_chip(i18n::tr().mod_installed, theme::success_bg(), theme::white())
                    } else {
                        ui::nier_chip(i18n::tr().mod_will_install, theme::warning_bg(), theme::white())
                    }),
            );
        }
        right_col = right_col.child(req_card);
    }

    if let Some(err) = &props.mod_error {
        let cb_retry = on_action.clone();
        let cb_dismiss = on_action.clone();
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(
                            svg()
                                .path("icons/alert-square-rounded.svg")
                                .size(px(18.0))
                                .flex_shrink_0()
                                .text_color(theme::white()),
                        )
                        .child(err.title.clone()),
                )
                .child(div().text_xs().child(err.message.clone()))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .mt_1()
                        .child(
                            ui::nier_button("mod-err-retry", i18n::tr().mod_retry, ButtonVariant::Danger, false)
                                .py(px(4.0))
                                .px_3()
                                .text_xs()
                                .on_click(move |_, window, cx| {
                                    cb_retry.emit(ModViewAction::RetryError, window, cx);
                                }),
                        )
                        .child(
                            ui::nier_button("mod-err-dismiss", i18n::tr().mod_dismiss, ButtonVariant::Light, false)
                                .py(px(4.0))
                                .px_3()
                                .text_xs()
                                .on_click(move |_, window, cx| {
                                    cb_dismiss.emit(ModViewAction::DismissError, window, cx);
                                }),
                        ),
                ),
        );
    }

    let primary_hovered = !props.primary_disabled && is_hovered(&props.hovered_btn, "mod-primary-action");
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

    let icon_box_inner = if props.is_busy {
        render_download_progress_indicator(
            props.download_percent,
            &props.busy_badge_text,
            icon_box_fg,
        )
    } else {
        let icon_path = if props.coming_soon {
            "icons/info-circle.svg"
        } else if !props.is_fully_installed || props.needs_update || props.has_missing_required_mods
        {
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

    let cb_primary = on_action.clone();
    let cb_primary_hover = on_action.clone();
    let primary_btn = div()
        .id("mod-primary-action")
        .w(px(250.0))
        .h(px(56.0))
        .px(px(10.0))
        .text_color(primary_fg)
        .flex()
        .items_center()
        .gap_2()
        .when(props.primary_disabled && !props.is_busy, |el| {
            el.opacity(0.55)
        })
        .when(!props.primary_disabled, |el| {
            el.cursor_pointer()
                .on_hover(move |is_hovered, window, cx| {
                    cb_primary_hover.emit(
                        ModViewAction::HoverBtn("mod-primary-action".to_string(), *is_hovered),
                        window,
                        cx,
                    );
                })
                .on_click(move |_, window, cx| {
                    cb_primary.emit(ModViewAction::PrimaryAction, window, cx);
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
                        .font_weight(FontWeight::BOLD)
                        .text_color(primary_fg)
                        .child(props.primary_text.clone()),
                )
                .when_some(props.progress_subtext.clone(), |el, sub| {
                    el.child(div().text_xs().text_color(primary_fg).child(sub))
                }),
        );

    let primary_btn_animated = ui::animated_color_transition_lr(
        "mod-primary-action-bg",
        primary_bg,
        8.0,
        0.0,
        primary_btn.into_any_element(),
    );

    let cb_menu_toggle = on_action.clone();
    let menu_btn = div()
        .id("mod-menu-toggle")
        .w(px(56.0))
        .h(px(56.0))
        .flex()
        .items_center()
        .justify_center()
        .when(props.menu_disabled, |el| el.opacity(0.55))
        .when(!props.menu_disabled, |el| {
            el.cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    cb_menu_toggle.emit(ModViewAction::ToggleMenu, window, cx);
                })
        })
        .child(
            svg()
                .path("icons/menu-2.svg")
                .size(px(26.0))
                .text_color(theme::nier_light()),
        );

    let menu_btn_animated = if props.menu_disabled {
        div()
            .rounded_l(px(0.0))
            .rounded_r(px(8.0))
            .bg(theme::nier_dark())
            .child(menu_btn)
            .into_any_element()
    } else {
        ui::animated_hover_surface_lr(
            "mod-menu-toggle-bg",
            theme::nier_dark(),
            theme::nier_dark_hover(),
            0.0,
            8.0,
            menu_btn.into_any_element(),
        )
    };

    let mut action_group = div()
        .relative()
        .flex()
        .items_center()
        .child(primary_btn_animated)
        .child(menu_btn_animated);

    if props.show_mod_menu && !props.menu_disabled {
        let mut menu = div()
            .id("mod-manage-dropdown")
            .w_full()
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

        if !props.switch_variations.is_empty() {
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
                        .font_weight(FontWeight::BOLD)
                        .text_center()
                        .child(i18n::tr().mod_switch_to),
                );

            for var in &props.switch_variations {
                let vid = var.id.clone();
                let var_btn_id = format!("switch-var-{}", var.id);
                let var_hovered = is_hovered(&props.hovered_btn, &var_btn_id);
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
                let cb_var = on_action.clone();
                let cb_var_hover = on_action.clone();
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
                        .font_weight(FontWeight::BOLD)
                        .text_color(var_fg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_hover(move |is_hovered, window, cx| {
                            cb_var_hover.emit(
                                ModViewAction::HoverBtn(var_hover_id.clone(), *is_hovered),
                                window,
                                cx,
                            );
                        })
                        .on_click(move |_, window, cx| {
                            cb_var.emit(ModViewAction::SwitchVariation(vid.clone()), window, cx);
                        })
                        .child(var.name.clone()),
                );
            }
            menu = menu.child(var_box);
        }

        if props.show_multi_instances {
            menu = menu.child(mod_menu_item(
                "mod-menu-multi",
                "icons/player-play-filled.svg",
                i18n::tr().mod_run_multiple_instances,
                is_hovered(&props.hovered_btn, "mod-menu-multi"),
                props.multi_disabled,
                ModViewAction::RunMultipleInstances,
                on_action.clone(),
            ));
        }

        if props.is_mod_installed {
            menu = menu.child(mod_menu_item(
                "mod-menu-uninstall",
                "icons/trash.svg",
                i18n::tr().library_uninstall,
                is_hovered(&props.hovered_btn, "mod-menu-uninstall"),
                props.is_busy,
                ModViewAction::UninstallMod,
                on_action.clone(),
            ));
        }

        if props.is_fully_installed {
            let shortcut_label = if props.is_creating_shortcut {
                i18n::tr().mod_creating_shortcut
            } else {
                i18n::tr().mod_shortcut
            };
            menu = menu.child(mod_menu_item(
                "mod-menu-shortcut",
                "icons/device-desktop-plus.svg",
                shortcut_label,
                is_hovered(&props.hovered_btn, "mod-menu-shortcut"),
                props.shortcut_disabled,
                ModViewAction::CreateShortcut,
                on_action.clone(),
            ));
        }

        menu = menu.child(mod_menu_item(
            "mod-menu-settings",
            "icons/settings.svg",
            i18n::tr().nav_settings,
            is_hovered(&props.hovered_btn, "mod-menu-settings"),
            false,
            ModViewAction::OpenSettings,
            on_action.clone(),
        ));

        action_group = action_group.child(
            deferred(
                div()
                    .absolute()
                    .bottom(px(64.0))
                    .right_0()
                    .w(px(210.0))
                    .child(ui::animated_dropdown(
                        "mod-manage-dropdown-anim",
                        menu.into_any_element(),
                    )),
            )
            .with_priority(10),
        );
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
    id: &str,
    icon_path: &str,
    label: &str,
    hovered: bool,
    disabled: bool,
    action: ModViewAction,
    on_action: UiCallback<ModViewAction>,
) -> AnyElement {
    let active_hover = hovered && !disabled;
    let bg: Hsla = if active_hover {
        theme::nier_dark()
    } else {
        rgba(0x00000000).into()
    };
    let fg = if active_hover {
        theme::nier_light()
    } else {
        theme::nier_dark()
    };

    let hover_id = id.to_string();
    let cb_hover = on_action.clone();
    let item = div()
        .id(SharedString::from(id.to_string()))
        .px_3()
        .py(px(8.0))
        .rounded(px(6.0))
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .text_color(fg)
        .flex()
        .items_center()
        .gap(px(8.0))
        .when(disabled, |el| el.opacity(0.5))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .on_hover(move |is_hovered, window, cx| {
                    cb_hover.emit(
                        ModViewAction::HoverBtn(hover_id.clone(), *is_hovered),
                        window,
                        cx,
                    );
                })
                .on_click(move |_, window, cx| {
                    on_action.emit(action.clone(), window, cx);
                })
        })
        .child(
            svg()
                .path(SharedString::from(icon_path.to_string()))
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(fg),
        )
        .child(label.to_string());

    ui::animated_color_transition(
        SharedString::from(format!("mod-menu-bg-{id}")),
        bg,
        6.0,
        item.into_any_element(),
    )
}

/// Circular download progress indicator matching the React `<DownloadProgressIndicator />`
/// (spinner while progress is indeterminate, 32×32 track + fill arc + integer percentage otherwise).
fn render_download_progress_indicator(
    percent: Option<f64>,
    value_text: &str,
    color: Hsla,
) -> AnyElement {
    let Some(pct) = percent else {
        let spinner = svg()
            .path("icons/spinner.svg")
            .size(px(18.0))
            .flex_shrink_0()
            .text_color(color);
        return if crate::animations::is_enabled() {
            spinner
                .with_animation(
                    "mod-download-spinner",
                    Animation::new(Duration::from_millis(800)).repeat(),
                    |el, delta| el.with_transformation(Transformation::rotate(percentage(delta))),
                )
                .into_any_element()
        } else {
            spinner.into_any_element()
        };
    };

    let fraction = (pct.clamp(0.0, 100.0) / 100.0) as f32;
    let track_color = color.opacity(0.20);
    let fill_color = color;

    let ring = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let size = bounds.size.width.min(bounds.size.height);
            let stroke_width = px(2.0);
            let radius = (size - stroke_width) / 2.0;
            if radius <= px(0.0) {
                return;
            }
            let center = bounds.center();
            let segments = 64usize;

            // Background track circle
            let mut track = PathBuilder::stroke(stroke_width);
            for i in 0..=segments {
                let angle = -FRAC_PI_2 + (i as f32 / segments as f32) * TAU;
                let p = point(
                    center.x + radius * angle.cos(),
                    center.y + radius * angle.sin(),
                );
                if i == 0 {
                    track.move_to(p);
                } else {
                    track.line_to(p);
                }
            }
            if let Ok(path) = track.build() {
                window.paint_path(path, track_color);
            }

            // Progress fill arc
            if fraction > 0.001 {
                let arc_steps = ((segments as f32 * fraction).ceil() as usize).max(2);
                let mut fill = PathBuilder::stroke(stroke_width);
                for i in 0..=arc_steps {
                    let t = (i as f32 / arc_steps as f32) * fraction;
                    let angle = -FRAC_PI_2 + t * TAU;
                    let p = point(
                        center.x + radius * angle.cos(),
                        center.y + radius * angle.sin(),
                    );
                    if i == 0 {
                        fill.move_to(p);
                    } else {
                        fill.line_to(p);
                    }
                }
                if let Ok(path) = fill.build() {
                    window.paint_path(path, fill_color);
                }
            }
        },
    )
    .size_full();

    div()
        .relative()
        .w(px(32.0))
        .h(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .child(ring)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(color)
                .child(value_text.to_string()),
        )
        .into_any_element()
}

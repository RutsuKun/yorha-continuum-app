use super::{
    launcher_release_cache_key, mod_release_cache_key, AppState, ModActionError, ModActionKind,
};
use gpui::Context;
use std::collections::HashSet;
use std::time::Duration;
use yc_bridge::ToastKind;
use yc_shared::{
    build_mod_launcher_args, AppConfig, ModLauncherArgsOptions, PlayableModManifest,
};

impl AppState {
    pub(super) fn launch_shortcut_mod(&mut self, mod_id: &str, cx: &mut Context<Self>) {
        self.push_toast(
            ToastKind::Info,
            format!(
                "{}: {mod_id}",
                crate::i18n::tr().toast_launching_shortcut_mod
            ),
            cx,
        );
        self.set_current_tab(format!("mod-{mod_id}"), cx);
        self.launch_current_mod(false, cx);
    }

    pub fn current_manifest(&self) -> Option<PlayableModManifest> {
        let mod_id = self.config.current_tab.strip_prefix("mod-")?;
        self.catalog
            .mods
            .iter()
            .find(|m| m.id() == mod_id)
            .cloned()
    }

    fn resolve_mod_release_target(
        &self,
        manifest: &PlayableModManifest,
    ) -> Option<(String, String, String, String)> {
        let installed = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id());

        match manifest {
            PlayableModManifest::Classic(c) => {
                let var = installed
                    .and_then(|e| e.variation.as_deref())
                    .and_then(|vid| c.variations.iter().find(|v| v.id == vid))
                    .or_else(|| manifest.default_variation());
                let v = var?;
                let rel = v.release.clone()?;
                Some((
                    c.id.clone(),
                    mod_release_cache_key(&c.id, Some(&v.id)),
                    rel,
                    v.launcher.clone(),
                ))
            }
            PlayableModManifest::Nams(n) => {
                let rel = n.release.clone()?;
                Some((
                    n.id.clone(),
                    mod_release_cache_key(&n.id, None),
                    rel,
                    n.launcher.clone(),
                ))
            }
        }
    }

    pub fn mod_needs_update(
        &self,
        manifest: &PlayableModManifest,
        variation_id: Option<&str>,
    ) -> bool {
        let Some(installed_mod) = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id())
        else {
            return false;
        };

        let effective_variation_id = match manifest {
            PlayableModManifest::Classic(classic) => variation_id
                .or(installed_mod.variation.as_deref())
                .and_then(|vid| classic.variations.iter().find(|v| v.id == vid))
                .map(|v| v.id.as_str())
                .or_else(|| manifest.default_variation().map(|v| v.id.as_str())),
            PlayableModManifest::Nams(_) => None,
        };

        let mod_cache_key = mod_release_cache_key(manifest.id(), effective_variation_id);
        let mod_needs_update = self
            .release_cache
            .get(&mod_cache_key)
            .map(|rel| installed_mod.version != rel.version)
            .unwrap_or(false);

        let launcher_needs_update = manifest
            .launcher_id(effective_variation_id)
            .and_then(|lid| {
                let inst = self
                    .config
                    .installed
                    .launchers
                    .iter()
                    .find(|l| l.id == lid)?;
                let rel = self.release_cache.get(&launcher_release_cache_key(lid))?;
                Some(inst.version != rel.version)
            })
            .unwrap_or(false);

        mod_needs_update || launcher_needs_update
    }

    pub fn outdated_installed_mods(&self) -> Vec<(PlayableModManifest, Option<String>)> {
        self.config
            .installed
            .mods
            .iter()
            .filter_map(|installed| {
                let manifest = self
                    .catalog
                    .mods
                    .iter()
                    .find(|m| m.id() == installed.id)?;
                if self.mod_needs_update(manifest, installed.variation.as_deref()) {
                    Some((manifest.clone(), installed.variation.clone()))
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn refresh_selected_mod_releases(&mut self, cx: &mut Context<Self>) {
        let mut manifests_to_check: Vec<PlayableModManifest> = Vec::new();
        if let Some(manifest) = self.current_manifest() {
            manifests_to_check.push(manifest);
        }
        if self.config.run_all_mods {
            for installed in &self.config.installed.mods {
                if !manifests_to_check.iter().any(|m| m.id() == installed.id) {
                    if let Some(manifest) =
                        self.catalog.mods.iter().find(|m| m.id() == installed.id)
                    {
                        manifests_to_check.push(manifest.clone());
                    }
                }
            }
        }

        let mut mod_targets: Vec<(String, String, String)> = Vec::new();
        let mut launcher_targets: Vec<(String, String)> = Vec::new();
        let mut seen_launchers: HashSet<String> = HashSet::new();

        for manifest in &manifests_to_check {
            let Some((mod_id, mod_cache_key, mod_release_url, launcher_id)) =
                self.resolve_mod_release_target(manifest)
            else {
                continue;
            };
            if !self.checking_release_keys.insert(mod_cache_key.clone()) {
                continue;
            }
            mod_targets.push((mod_id, mod_cache_key, mod_release_url));
            if seen_launchers.insert(launcher_id.clone()) {
                if let Some(launcher) = self.catalog.launchers.iter().find(|l| l.id == launcher_id)
                {
                    launcher_targets.push((launcher.id.clone(), launcher.release.clone()));
                }
            }
        }

        if mod_targets.is_empty() {
            return;
        }

        let keys_to_clear: Vec<String> = mod_targets.iter().map(|(_, k, _)| k.clone()).collect();
        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let (mod_results, launcher_results) = cx
                .background_executor()
                .spawn(async move {
                    bridge.runtime_handle().block_on(async {
                        let mod_futs = mod_targets.into_iter().map(|(mid, key, url)| {
                            let b = bridge.clone();
                            async move { (key, b.fetch_release(&mid, &url).await.ok()) }
                        });
                        let launcher_futs = launcher_targets.into_iter().map(|(lid, url)| {
                            let b = bridge.clone();
                            async move { (lid.clone(), b.fetch_release(&lid, &url).await.ok()) }
                        });
                        futures::future::join(
                            futures::future::join_all(mod_futs),
                            futures::future::join_all(launcher_futs),
                        )
                        .await
                    })
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                for key in keys_to_clear {
                    state.checking_release_keys.remove(&key);
                }
                let mut changed = false;
                for (key, rel) in mod_results {
                    if let Some(r) = rel {
                        if state.release_cache.get(&key) != Some(&r) {
                            state.release_cache.insert(key, r);
                            changed = true;
                        }
                    }
                }
                for (lid, rel) in launcher_results {
                    if let Some(r) = rel {
                        let key = launcher_release_cache_key(&lid);
                        if state.release_cache.get(&key) != Some(&r) {
                            state.release_cache.insert(key, r);
                            changed = true;
                        }
                    }
                }
                if changed {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn install_or_update_current_mod(
        &mut self,
        variation_override: Option<String>,
        is_update: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        if self.mod_busy_label.is_some() {
            return;
        }
        self.show_mod_menu = false;
        self.mod_error = None;
        self.download_progress = None;
        let t = crate::i18n::tr();
        self.mod_busy_label = Some(if is_update {
            t.mod_updating.to_string()
        } else {
            t.mod_installing.to_string()
        });
        cx.notify();

        let bridge = self.bridge.clone();
        let catalog = self.catalog.clone();
        let config = self.config.clone();
        let variation_override_for_err = variation_override.clone();
        let var_id = variation_override.or_else(|| {
            config
                .installed
                .mods
                .iter()
                .find(|m| m.id == manifest.id())
                .and_then(|m| m.variation.clone())
        });

        let batch_updates =
            if is_update && config.run_all_mods && variation_override_for_err.is_none() {
                self.outdated_installed_mods()
            } else {
                Vec::new()
            };

        cx.spawn(async move |this, cx| {
            let res: (Option<AppConfig>, anyhow::Result<AppConfig>) = cx
                .background_executor()
                .spawn(async move {
                    bridge.runtime_handle().block_on(async {
                        if !batch_updates.is_empty() {
                            let mut cfg = config;
                            for (m, v) in batch_updates {
                                match bridge
                                    .update_mod(&catalog, &m, v.as_deref(), cfg.clone())
                                    .await
                                {
                                    Ok(next_cfg) => cfg = next_cfg,
                                    Err(err) => return (Some(cfg), Err(err)),
                                }
                            }
                            (None, Ok(cfg))
                        } else if is_update {
                            (
                                None,
                                bridge
                                    .update_mod(&catalog, &manifest, var_id.as_deref(), config)
                                    .await,
                            )
                        } else {
                            (
                                None,
                                bridge
                                    .install_mod(&catalog, &manifest, var_id.as_deref(), config)
                                    .await,
                            )
                        }
                    })
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.mod_busy_label = None;
                state.download_progress = None;
                match res {
                    (_, Ok(new_cfg)) => {
                        state.config = new_cfg;
                        state.refresh_selected_mod_releases(cx);
                    }
                    (partial_cfg, Err(err)) => {
                        if let Some(cfg) = partial_cfg {
                            state.config = cfg;
                        }
                        state.mod_error = Some(ModActionError {
                            action: if is_update {
                                ModActionKind::Update
                            } else {
                                ModActionKind::Install
                            },
                            variation_override: variation_override_for_err,
                            message: err.to_string(),
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn uninstall_mod_by_id(&mut self, mod_id: &str, cx: &mut Context<Self>) {
        if self.mod_busy_label.is_some() {
            return;
        }
        self.show_mod_menu = false;
        self.mod_error = None;
        self.download_progress = None;
        self.mod_busy_label = Some(crate::i18n::tr().mod_uninstalling.to_string());
        cx.notify();

        let bridge = self.bridge.clone();
        let catalog = self.catalog.clone();
        let config = self.config.clone();
        let manifest = self.catalog.mods.iter().find(|m| m.id() == mod_id).cloned();
        let shortcut_name = manifest
            .as_ref()
            .map(|m| m.name().to_string())
            .unwrap_or_else(|| mod_id.to_string());
        let mod_id_owned = mod_id.to_string();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge.uninstall_mod(
                        &catalog,
                        manifest.as_ref(),
                        &mod_id_owned,
                        &shortcut_name,
                        config,
                    )
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.mod_busy_label = None;
                state.download_progress = None;
                match res {
                    Ok(new_cfg) => {
                        state.config = new_cfg;
                        state.mod_error = None;
                        state.refresh_selected_mod_releases(cx);
                    }
                    Err(err) => {
                        state.mod_error = Some(ModActionError {
                            action: ModActionKind::Uninstall,
                            variation_override: None,
                            message: err.to_string(),
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn create_desktop_shortcut_for_current_mod(&mut self, cx: &mut Context<Self>) {
        if self.is_creating_shortcut || self.mod_busy_label.is_some() {
            return;
        }
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        if self.config.game_path.is_none() {
            self.push_toast(
                ToastKind::Error,
                crate::i18n::tr().toast_install_mod_and_game_path.to_string(),
                cx,
            );
            return;
        }
        self.show_mod_menu = false;
        self.is_creating_shortcut = true;
        cx.notify();

        let bridge = self.bridge.clone();
        let mod_id = manifest.id().to_string();
        let mod_name = manifest.name().to_string();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { bridge.create_desktop_shortcut(&mod_id, &mod_name) })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.is_creating_shortcut = false;
                if let Err(err) = res {
                    state.push_toast(
                        ToastKind::Error,
                        format!("{}: {err}", crate::i18n::tr().toast_shortcut_failed),
                        cx,
                    );
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn launch_current_mod(&mut self, multiple_instances: bool, cx: &mut Context<Self>) {
        if self.config.run_all_mods && !self.outdated_installed_mods().is_empty() {
            self.install_or_update_current_mod(None, true, cx);
            return;
        }
        let Some(manifest) = self.current_manifest() else {
            return;
        };
        let Some(game_path) = self.config.game_path.clone() else {
            self.push_toast(
                ToastKind::Error,
                crate::i18n::tr().toast_set_game_path_first.to_string(),
                cx,
            );
            return;
        };

        let installed_entry = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == manifest.id());
        let var_id = installed_entry.and_then(|e| e.variation.as_deref());
        let Some(launcher_id) = manifest.launcher_id(var_id) else {
            return;
        };
        let Some(launcher) = self.catalog.launchers.iter().find(|l| l.id == launcher_id) else {
            return;
        };

        let base_player_info = self.build_player_info(None);
        let instances = if multiple_instances {
            self.config.game_instances_count.max(1)
        } else {
            1
        };

        let was_already_opened = self.is_game_opened;
        let easter_egg = self.is_easter_egg_active;
        self.is_game_initializing = true;
        self.is_game_opened = true;
        cx.notify();

        let bridge = self.bridge.clone();
        let launcher_file = launcher.file.clone();
        let wine_path = self.config.wine_path.clone();
        let catalog_mods = self.catalog.mods.clone();
        let run_all_mods = self.config.run_all_mods;
        let access_token = self.access_token.clone();

        cx.spawn(async move |this, cx| {
            for idx in 0..instances {
                let mut info = base_player_info.clone();
                if instances > 1 {
                    if let Some(name) = info.name.as_mut() {
                        *name = format!("{name} {}", idx + 1);
                    }
                }
                let args = build_mod_launcher_args(
                    &manifest,
                    &catalog_mods,
                    ModLauncherArgsOptions {
                        include_selected_classic_mod: !run_all_mods,
                        count: if instances > 1 { Some(instances) } else { None },
                        player_info: Some(&info),
                        player_access_token: access_token.as_deref(),
                        multinier: instances > 1 || (was_already_opened && easter_egg),
                    },
                );

                let b = bridge.clone();
                let lf = launcher_file.clone();
                let gp = game_path.clone();
                let wp = wine_path.clone();
                let res = cx
                    .background_executor()
                    .spawn(async move { b.run_game(&lf, &gp, wp.as_deref(), &args) })
                    .await;

                if let Err(err) = res {
                    let _ = this.update(cx, |state, cx| {
                        state.is_game_initializing = false;
                        state.is_game_opened = false;
                        state.push_toast(
                            ToastKind::Error,
                            format!("{}: {err}", crate::i18n::tr().toast_failed_launch_game),
                            cx,
                        );
                    });
                    return;
                }

                if idx + 1 < instances {
                    cx.background_executor()
                        .timer(Duration::from_secs(5))
                        .await;
                }
            }

            cx.background_executor()
                .timer(Duration::from_secs(6))
                .await;
            let _ = this.update(cx, |state, cx| {
                state.is_game_initializing = false;
                cx.notify();
            });
        })
        .detach();
    }
}

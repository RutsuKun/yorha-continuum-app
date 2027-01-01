use super::AppState;
use gpui::Context;
use yc_bridge::ToastKind;
use yc_shared::{build_mod_launcher_args, ModLauncherArgsOptions};

impl AppState {
    pub fn refresh_troubleshooting(&mut self, cx: &mut Context<Self>) {
        self.troubleshooting_loading = true;
        cx.notify();

        let bridge = self.bridge.clone();
        let config = self.config.clone();
        let catalog = self.catalog.clone();
        let wine_runtime = self.wine_runtime.clone();

        cx.spawn(async move |this, cx| {
            let report = cx
                .background_executor()
                .spawn(async move { bridge.collect_diagnostics(&config, &catalog, &wine_runtime) })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.troubleshooting_report = Some(report);
                state.troubleshooting_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn clear_all_caches(&mut self, cx: &mut Context<Self>) {
        self.blurred_bg_cache.clear();
        self.cover_image_cache.clear();
        self.release_cache.clear();

        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { bridge.clear_cache() })
                .await;

            let _ = this.update(cx, |state, cx| {
                let freed_mb = res.freed_bytes as f64 / (1024.0 * 1024.0);
                let t = crate::i18n::tr();
                let msg = if res.removed_files > 0 {
                    format!(
                        "{} ({} {}, {:.1} {})",
                        t.toast_cache_cleared_prefix,
                        res.removed_files,
                        t.toast_cache_cleared_items,
                        freed_mb,
                        t.toast_cache_cleared_freed
                    )
                } else {
                    t.toast_cache_cleared.to_string()
                };
                state.push_toast(ToastKind::Success, msg, cx);
                state.refresh_troubleshooting(cx);
            });
        })
        .detach();
    }

    /// Computes the manual launch command for the selected installed mod or "Run all mods" (`None`).
    pub fn compute_manual_launch_command(&self) -> Result<String, String> {
        let Some(game_path) = self
            .config
            .game_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        else {
            return Err("Configure your NieR:Automata executable in Settings first.".to_string());
        };

        let run_all = self.troubleshooting_manual_mod_id.is_none();
        let target_mod_id = self
            .troubleshooting_manual_mod_id
            .as_deref()
            .or_else(|| self.config.installed.mods.first().map(|m| m.id.as_str()));

        let Some(mod_id) = target_mod_id else {
            return Err("Install at least one mod to generate a manual launch command.".to_string());
        };

        let Some(manifest) = self.catalog.mods.iter().find(|m| m.id() == mod_id) else {
            return Err(format!(
                "Manifest for installed mod '{mod_id}' is not loaded."
            ));
        };

        let installed_entry = self
            .config
            .installed
            .mods
            .iter()
            .find(|m| m.id == mod_id);
        let var_id = installed_entry.and_then(|e| e.variation.as_deref());
        let Some(launcher_id) = manifest.launcher_id(var_id) else {
            return Err(format!("No launcher configured for '{mod_id}'."));
        };
        let Some(launcher) = self.catalog.launchers.iter().find(|l| l.id == launcher_id) else {
            return Err(format!("Launcher manifest '{launcher_id}' not found."));
        };

        let args = build_mod_launcher_args(
            manifest,
            &self.catalog.mods,
            ModLauncherArgsOptions {
                include_selected_classic_mod: !run_all,
                count: None,
                player_info: None,
                player_access_token: None,
                multinier: false,
            },
        );

        Ok(self.bridge.build_manual_launch_command(
            &launcher.file,
            game_path,
            self.config.wine_path.as_deref(),
            &args,
        ))
    }
}

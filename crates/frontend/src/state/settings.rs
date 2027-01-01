use super::AppState;
use gpui::Context;
use yc_bridge::ToastKind;
use yc_shared::WineRuntimeInfo;

impl AppState {
    pub fn has_pending_config_save(&self) -> bool {
        !self.config_init_finished || yc_backend::config_store::has_pending_config_save()
    }

    pub fn save_config(&self) {
        if !self.config_loaded {
            return;
        }
        let _ = self.bridge.save_config(&self.config);
    }

    pub fn animations_enabled(&self) -> bool {
        self.config
            .effective_animations_enabled(crate::animations::system_enabled())
    }

    pub fn toggle_animations(&mut self, cx: &mut Context<Self>) {
        let next = !self.animations_enabled();
        self.config.animations_enabled = Some(next);
        crate::animations::set_preference(Some(next));
        self.save_config();
        cx.notify();
    }

    pub fn uninstall_legacy_electron_versions(&mut self, cx: &mut Context<Self>) {
        if self.is_uninstalling_legacy_electron || self.legacy_electron_installs.is_empty() {
            return;
        }

        let installs = self.legacy_electron_installs.clone();
        let bridge = self.bridge.clone();
        self.is_uninstalling_legacy_electron = true;
        self.legacy_electron_error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { bridge.uninstall_legacy_electron_installations(&installs) })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.is_uninstalling_legacy_electron = false;
                state.legacy_electron_installs = res.remaining;
                if state.legacy_electron_installs.is_empty() {
                    state.show_legacy_electron_modal = false;
                    state.legacy_electron_error = None;
                    state.push_toast(
                        ToastKind::Success,
                        crate::i18n::tr().modal_legacy_electron_success.to_string(),
                        cx,
                    );
                } else {
                    let err_msg = if res.errors.is_empty() {
                        crate::i18n::tr().modal_legacy_electron_failed.to_string()
                    } else {
                        format!(
                            "{}\n{}",
                            crate::i18n::tr().modal_legacy_electron_failed,
                            res.errors.join("\n")
                        )
                    };
                    state.legacy_electron_error = Some(err_msg);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_language(&mut self, language_code: String, cx: &mut Context<Self>) {
        let normalized = match language_code.trim() {
            "system" | "en" | "de" | "th" | "zh-CN" | "ja" | "pl" => {
                language_code.trim().to_string()
            }
            _ => yc_shared::DEFAULT_LANGUAGE.to_string(),
        };
        self.config.language = normalized;
        crate::i18n::set_preference(&self.config.language);
        self.changelog_markdown = None;
        self.changelog_error = None;
        self.refresh_localized_update_notes(cx);
        self.show_language_menu = false;
        self.save_config();
        let toast = crate::i18n::tr().settings_language_updated.to_string();
        self.push_toast(ToastKind::Success, toast, cx);
        cx.notify();
    }

    pub fn refresh_wine_info(&mut self) {
        if cfg!(target_os = "windows") {
            self.wine_runtime = WineRuntimeInfo::default();
            self.wine_app_data_path = None;
            return;
        }

        let configured_wine = self
            .config
            .wine_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let configured_game = self
            .config
            .game_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        self.wine_runtime = match configured_wine {
            Some(wp) => self.bridge.detect_wine_runtime(configured_game, Some(wp)),
            None => WineRuntimeInfo::default(),
        };
        self.wine_app_data_path = if configured_wine.is_none() && configured_game.is_none() {
            None
        } else {
            self.bridge
                .detect_wine_app_data_path(configured_game, configured_wine)
        };
    }

    pub fn select_wine_path(
        &mut self,
        chosen_path: Option<String>,
        show_toast: bool,
        cx: &mut Context<Self>,
    ) {
        let normalized = chosen_path.and_then(|p| {
            let trimmed = p.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        });

        if !cfg!(target_os = "windows") {
            if let Some(wp) = normalized.as_deref() {
                let mut next_game_path: Option<String> = None;
                if let Some(current_game) = self
                    .config
                    .game_path
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    if self
                        .bridge
                        .verify_game_in_wine_runtime(Some(current_game), Some(wp))
                        .valid
                    {
                        next_game_path = Some(current_game.to_string());
                    }
                }
                if next_game_path.is_none() {
                    next_game_path = self.bridge.detect_game_path_for_wine_runtime(Some(wp));
                }
                self.config.game_path = next_game_path;
            }
        }

        self.config.wine_path = normalized;
        self.save_config();
        self.refresh_wine_info();
        self.show_wine_modal = false;
        self.hovered_mod_btn_id = None;
        if show_toast {
            self.push_toast(
                ToastKind::Success,
                crate::i18n::tr().settings_wine_updated_toast.to_string(),
                cx,
            );
        }
        cx.notify();
    }

    pub fn detect_wine_runtime_interactive(&mut self, cx: &mut Context<Self>) {
        if cfg!(target_os = "windows") {
            return;
        }

        let cands = self.bridge.detect_wine_candidates(None);
        if cands.len() > 1 {
            self.wine_candidates = cands;
            self.show_wine_modal = true;
            self.hovered_mod_btn_id = None;
            cx.notify();
        } else if let Some(first) = cands.into_iter().next() {
            let label = first.label.clone();
            self.select_wine_path(first.path, false, cx);
            self.push_toast(
                ToastKind::Success,
                format!("{}: {label}", crate::i18n::tr().toast_wine_detected),
                cx,
            );
        } else {
            self.push_toast(
                ToastKind::Info,
                crate::i18n::tr()
                    .settings_wine_none_detected_toast
                    .to_string(),
                cx,
            );
            cx.notify();
        }
    }

    pub fn update_game_path(
        &mut self,
        path: String,
        toast_message: &str,
        cx: &mut Context<Self>,
    ) {
        self.config.game_path = Some(path.clone());

        if !cfg!(target_os = "windows") {
            let cands = self.bridge.detect_wine_candidates(Some(&path));
            if cands.len() > 1 {
                let current_matches = self
                    .config
                    .wine_path
                    .as_deref()
                    .is_some_and(|wp| cands.iter().any(|c| c.path.as_deref() == Some(wp)));
                if !current_matches {
                    self.config.wine_path = cands[0].path.clone();
                }
                self.wine_candidates = cands;
                self.show_wine_modal = true;
                self.hovered_mod_btn_id = None;
            } else if let Some(first) = cands.into_iter().next() {
                self.config.wine_path = first.path;
            } else {
                let current_valid = self.config.wine_path.as_deref().is_some_and(|wp| {
                    self.bridge
                        .verify_game_in_wine_runtime(Some(&path), Some(wp))
                        .valid
                });
                if !current_valid {
                    let fallback = self.bridge.detect_wine_runtime(Some(&path), None);
                    self.config.wine_path = fallback.path;
                }
            }
        }

        self.save_config();
        self.refresh_wine_info();
        self.push_toast(ToastKind::Success, toast_message.to_string(), cx);
        cx.notify();
    }
}

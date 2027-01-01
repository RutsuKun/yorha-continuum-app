use super::AppState;
use gpui::Context;
use yc_shared::is_nexus_mods_build;

impl AppState {
    pub fn set_current_tab(&mut self, tab: String, cx: &mut Context<Self>) {
        let next_tab = if is_nexus_mods_build()
            && tab != "mod-nao-pvp"
            && tab != "settings"
            && tab != "troubleshooting"
        {
            "mod-nao-pvp".to_string()
        } else {
            tab
        };

        if next_tab.starts_with("mod-") && !self.config.current_tab.starts_with("mod-") {
            self.previous_non_mod_tab = Some(self.config.current_tab.clone());
        } else if !next_tab.starts_with("mod-") {
            self.previous_non_mod_tab = None;
        }

        self.config.current_tab = next_tab;
        self.current_sub_tab = "mod".to_string();
        self.show_account_menu = false;
        self.show_language_menu = false;
        self.show_mod_menu = false;
        self.hovered_mod_btn_id = None;
        self.mod_error = None;
        self.save_config();
        self.refresh_selected_mod_releases(cx);
        if self.config.current_tab == "troubleshooting" {
            self.refresh_troubleshooting(cx);
        }
        cx.notify();
    }

    pub fn navigate_back_from_mod(&mut self, cx: &mut Context<Self>) {
        let target = resolve_back_from_mod_target(
            self.previous_non_mod_tab.as_deref(),
            !self.config.installed.mods.is_empty(),
        );
        self.set_current_tab(target, cx);
    }

    pub fn set_current_sub_tab(&mut self, sub_tab: &str, cx: &mut Context<Self>) {
        self.current_sub_tab = sub_tab.to_string();
        self.show_account_menu = false;
        self.show_mod_menu = false;
        self.hovered_mod_btn_id = None;
        match sub_tab {
            "troubleshooting" => self.refresh_troubleshooting(cx),
            "leaderboard" => self.load_leaderboard(cx),
            "matches" => {
                if self.pvp.selected_player.is_none()
                    && self.auth_user.is_some()
                    && self.synced_user_id.is_none()
                {
                    let bridge = self.bridge.clone();
                    self.bridge.spawn(async move {
                        bridge.sync_current_user().await;
                    });
                } else {
                    self.load_matches(cx);
                }
            }
            "stats" => {
                if self.pvp.selected_player.is_none()
                    && self.auth_user.is_some()
                    && self.synced_user_id.is_none()
                {
                    let bridge = self.bridge.clone();
                    self.bridge.spawn(async move {
                        bridge.sync_current_user().await;
                    });
                } else {
                    self.load_stats(cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }
}

fn resolve_back_from_mod_target(
    previous_non_mod_tab: Option<&str>,
    has_installed_mods: bool,
) -> String {
    previous_non_mod_tab
        .filter(|tab| !tab.is_empty() && !tab.starts_with("mod-"))
        .map(str::to_string)
        .unwrap_or_else(|| {
            if has_installed_mods {
                "library".to_string()
            } else {
                "browse".to_string()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_from_mod_returns_to_previous_view() {
        assert_eq!(
            resolve_back_from_mod_target(Some("library"), false),
            "library"
        );
        assert_eq!(
            resolve_back_from_mod_target(Some("browse"), true),
            "browse"
        );
        assert_eq!(
            resolve_back_from_mod_target(Some("settings"), true),
            "settings"
        );
    }

    #[test]
    fn back_from_mod_falls_back_when_no_previous_view() {
        assert_eq!(resolve_back_from_mod_target(None, true), "library");
        assert_eq!(resolve_back_from_mod_target(None, false), "browse");
        assert_eq!(
            resolve_back_from_mod_target(Some("mod-other"), true),
            "library"
        );
    }
}

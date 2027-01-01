use super::AppState;
use gpui::Context;
use yc_bridge::ToastKind;
use yc_shared::{AuthFlow, PlayerInfo, ProfileUpdatePayload};

impl AppState {
    pub(super) fn build_player_info(&self, _suffix: Option<&str>) -> PlayerInfo {
        let mut role_suffix = String::new();
        if let Some(d) = &self.discord_user {
            if d.has_patreon_role {
                role_suffix.push_str(" (VIP)");
            }
            if d.has_developer_role {
                role_suffix.push_str(" (DEV)");
            }
            if d.has_moderator_role {
                role_suffix.push_str(" (MOD)");
            }
        }

        if let Some(user) = &self.auth_user {
            let base_name = user
                .name
                .clone()
                .or_else(|| user.username.clone())
                .unwrap_or_else(|| "Player".to_string());
            PlayerInfo {
                id: self.synced_user_id.clone(),
                name: Some(format!("{base_name}{role_suffix}")),
                avatar: user.picture.clone(),
                country: user.country.clone(),
            }
        } else if let Some(d) = &self.discord_user {
            let base_name = d
                .user
                .name
                .clone()
                .unwrap_or_else(|| d.user.username.clone());
            PlayerInfo {
                id: None,
                name: Some(format!("{base_name}{role_suffix}")),
                avatar: d.user.avatar.clone(),
                country: None,
            }
        } else {
            PlayerInfo::default()
        }
    }

    pub fn start_auth(&mut self, flow: AuthFlow) {
        let bridge = self.bridge.clone();
        self.bridge.spawn(async move {
            bridge.start_auth_flow(flow).await;
        });
    }

    pub fn pick_profile_avatar(&mut self, cx: &mut Context<Self>) {
        if self.is_saving_profile {
            return;
        }
        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let picked = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.pick_avatar_image())
                })
                .await;

            let Some(path) = picked else {
                return;
            };

            let ext = std::path::Path::new(&path)
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            let valid_ext = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif");
            let file_size = std::fs::metadata(&path).map(|m| m.len()).ok();

            let _ = this.update(cx, |state, cx| {
                const MAX_AVATAR_FILE_BYTES: u64 = 8 * 1024 * 1024;
                if !valid_ext {
                    state.push_toast(
                        ToastKind::Error,
                        crate::i18n::tr().toast_avatar_invalid_format.to_string(),
                        cx,
                    );
                    cx.notify();
                    return;
                }
                match file_size {
                    Some(size) if size > MAX_AVATAR_FILE_BYTES => {
                        state.push_toast(
                            ToastKind::Error,
                            crate::i18n::tr().toast_avatar_too_large.to_string(),
                            cx,
                        );
                    }
                    Some(_) => {
                        state.profile_pending_avatar_path = Some(path);
                    }
                    None => {
                        state.push_toast(
                            ToastKind::Error,
                            crate::i18n::tr().toast_avatar_read_failed.to_string(),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_profile_changes(&mut self, cx: &mut Context<Self>) {
        if self.is_saving_profile {
            return;
        }
        let trimmed_name = self.profile_name_draft.trim().to_string();
        let payload = ProfileUpdatePayload {
            name: Some(trimmed_name),
            avatar: self.profile_avatar_draft.clone(),
        };
        let pending_avatar_path = self.profile_pending_avatar_path.clone();
        self.is_saving_profile = true;
        cx.notify();

        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.update_profile(payload, pending_avatar_path))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.is_saving_profile = false;
                match res {
                    Ok(r) if r.success => {
                        state.profile_pending_avatar_path = None;
                        state.show_profile_modal = false;
                    }
                    Ok(r) if r.step_up_required => {
                        state.profile_pending_avatar_path = None;
                        state.show_profile_modal = false;
                        state.push_toast(
                            ToastKind::Info,
                            crate::i18n::tr().toast_reauth_required.to_string(),
                            cx,
                        );
                        state.start_auth(AuthFlow::ReAuth);
                    }
                    Ok(r) => {
                        state.push_toast(
                            ToastKind::Error,
                            r.error.unwrap_or_else(|| {
                                crate::i18n::tr().toast_profile_update_failed.to_string()
                            }),
                            cx,
                        );
                    }
                    Err(err) => {
                        state.push_toast(ToastKind::Error, err.to_string(), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

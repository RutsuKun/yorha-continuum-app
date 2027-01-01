use super::AppState;
use gpui::Context;
use std::time::Duration;
use yc_bridge::ToastKind;
use yc_shared::{current_release_profile, is_nexus_mods_build, UpdateStatus};

impl AppState {
    pub(super) fn push_up_to_date_toast(&mut self, cx: &mut Context<Self>) {
        let version = current_release_profile().effective_version();
        self.push_toast(
            ToastKind::Success,
            format!(
                "{}{version}{}",
                crate::i18n::tr().toast_version_up_to_date_prefix,
                crate::i18n::tr().toast_version_up_to_date_suffix
            ),
            cx,
        );
    }

    pub(super) fn push_update_check_failed_toast(&mut self, cx: &mut Context<Self>) {
        let message = crate::i18n::tr().toast_update_check_failed;
        self.push_toast(ToastKind::Error, message.to_string(), cx);
    }

    pub fn refresh_localized_update_notes(&mut self, cx: &mut Context<Self>) {
        if self.updater_status != UpdateStatus::Available || is_nexus_mods_build() {
            return;
        }
        let Some(info) = self.updater_info.as_ref() else {
            return;
        };
        let version = info.version.trim().to_string();
        if version.is_empty() {
            return;
        }
        let locale = crate::i18n::current_locale().code().to_string();
        if locale == "en"
            && info
                .notes
                .as_deref()
                .is_some_and(|n| !n.trim().is_empty())
        {
            self.localized_update_notes = None;
            return;
        }
        if let Some((cached_ver, cached_locale, _)) = &self.localized_update_notes {
            if cached_ver == &version && cached_locale == &locale {
                return;
            }
        }

        let bridge = self.bridge.clone();
        let req_ver = version.clone();
        let req_locale = locale.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        self.bridge.spawn(async move {
            let notes = bridge
                .fetch_version_release_notes(&req_ver, &req_locale)
                .await;
            let _ = tx.send(notes);
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Some(notes)) = rx.await {
                let _ = this.update(cx, |s, cx| {
                    s.localized_update_notes = Some((version, locale, notes));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn open_changelog_modal(&mut self, force_refresh: bool, cx: &mut Context<Self>) {
        self.show_changelog_modal = true;
        if !force_refresh && self.changelog_markdown.is_some() {
            cx.notify();
            return;
        }
        if self.changelog_loading {
            cx.notify();
            return;
        }
        self.changelog_loading = true;
        self.changelog_error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let locale = crate::i18n::current_locale().code().to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        self.bridge.spawn(async move {
            let res = bridge.fetch_changelog(&locale).await;
            let _ = tx.send(res);
        });

        cx.spawn(async move |this, cx| {
            if let Ok(res) = rx.await {
                let _ = this.update(cx, |s, cx| {
                    s.changelog_loading = false;
                    match res {
                        Ok(md) => {
                            s.changelog_markdown = Some(md);
                            s.changelog_error = None;
                        }
                        Err(err) => {
                            s.changelog_error = Some(err);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn open_update_preview_modal(&mut self, cx: &mut Context<Self>) {
        self.show_update_preview_modal = true;
        self.update_preview_downloading = false;
        self.update_preview_percent = 0;
        self.update_preview_loading = true;
        self.update_preview_notes = None;
        self.update_preview_version = None;
        self.hovered_mod_btn_id = None;
        cx.notify();

        let locale = crate::i18n::current_locale().code().to_string();
        let is_packaged = self.environment_info.is_packaged;
        let bridge = self.bridge.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        self.bridge.spawn(async move {
            let raw_md = if !is_packaged {
                read_local_changelog_for_preview(&locale)
            } else {
                None
            };
            let full_md = match raw_md {
                Some(md) => Some(md),
                None => bridge.fetch_changelog(&locale).await.ok(),
            };
            let parsed = full_md.and_then(|md| extract_latest_changelog_entry(&md));
            let _ = tx.send(parsed);
        });

        cx.spawn(async move |this, cx| {
            if let Ok(parsed) = rx.await {
                let _ = this.update(cx, |s, cx| {
                    s.update_preview_loading = false;
                    if let Some((ver, body)) = parsed {
                        s.update_preview_version = Some(ver);
                        s.update_preview_notes = Some(body);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn close_update_preview_modal(&mut self, cx: &mut Context<Self>) {
        self.show_update_preview_modal = false;
        self.update_preview_downloading = false;
        self.update_preview_percent = 0;
        self.hovered_mod_btn_id = None;
        cx.notify();
    }

    pub fn simulate_update_preview_download(&mut self, cx: &mut Context<Self>) {
        if self.update_preview_downloading {
            return;
        }
        self.update_preview_downloading = true;
        self.update_preview_percent = 0;
        cx.notify();

        cx.spawn(async move |this, cx| {
            for pct in [15, 35, 60, 85, 100] {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let keep_going = this
                    .update(cx, |s, cx| {
                        if !s.show_update_preview_modal || !s.update_preview_downloading {
                            return false;
                        }
                        s.update_preview_percent = pct;
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    return;
                }
            }
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = this.update(cx, |s, cx| {
                if s.show_update_preview_modal {
                    s.update_preview_downloading = false;
                    s.update_preview_percent = 0;
                    s.push_toast(
                        ToastKind::Info,
                        crate::i18n::tr().update_modal_preview_toast.to_string(),
                        cx,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn trigger_update_check(&mut self, background: bool, cx: &mut Context<Self>) {
        let _ = cx;
        if !background {
            self.manual_update_check = true;
        }
        #[cfg(feature = "self-updater")]
        {
            let profile = current_release_profile();
            if !profile.is_nexus_build() {
                if let Some(updater) = self.gpui_updater.clone() {
                    updater.update(cx, |u, cx| {
                        #[cfg(target_os = "macos")]
                        if background {
                            if let Some(sparkle) =
                                u.driver_mut::<crate::updater::macos_sparkle::HeadlessSparkleDriver>()
                            {
                                sparkle.check_in_background();
                                return;
                            }
                        }
                        u.check(cx);
                    });
                    return;
                }
            }
        }

        let bridge = self.bridge.clone();
        self.bridge.spawn(async move {
            bridge.check_updates_backend(background).await;
        });
    }

    pub fn trigger_update_download(&mut self, cx: &mut Context<Self>) {
        #[cfg(feature = "self-updater")]
        {
            if is_nexus_mods_build() {
                return;
            }
            if let Some(updater) = self.gpui_updater.clone() {
                updater.update(cx, |u, cx| {
                    u.download_and_install(cx);
                });
            }
        }
        #[cfg(not(feature = "self-updater"))]
        {
            let _ = cx;
        }
    }

    pub fn trigger_update_install(&mut self, cx: &mut Context<Self>) {
        #[cfg(feature = "self-updater")]
        {
            if is_nexus_mods_build() {
                return;
            }
            #[cfg(target_os = "windows")]
            {
                // GPUI's built-in Windows `restart()` spawns `powershell.exe` without
                // `CREATE_NO_WINDOW`, briefly flashing a console window. Relaunch silently
                // using `CREATE_NO_WINDOW` instead.
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                if let Ok(exe_path) = std::env::current_exe() {
                    let pid = std::process::id();
                    let exe_escaped = exe_path.to_string_lossy().replace('\'', "''");
                    let script = format!(
                        "$p={pid}; while (Get-Process -Id $p -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 100 }}; Start-Process -FilePath '{exe_escaped}'"
                    );
                    if std::process::Command::new("powershell.exe")
                        .args([
                            "-NoLogo",
                            "-NoProfile",
                            "-NonInteractive",
                            "-WindowStyle",
                            "Hidden",
                            "-Command",
                            &script,
                        ])
                        .creation_flags(CREATE_NO_WINDOW)
                        .spawn()
                        .is_ok()
                    {
                        // Grant foreground activation permission to the relaunched process
                        // before this window exits so it doesn't open behind other windows.
                        unsafe {
                            let _ = windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(
                                windows_sys::Win32::UI::WindowsAndMessaging::ASFW_ANY,
                            );
                        }
                        cx.quit();
                        return;
                    }
                }
            }

            if let Some(updater) = self.gpui_updater.clone() {
                updater.update(cx, |u, cx| {
                    u.restart(cx);
                });
            }
        }
        #[cfg(not(feature = "self-updater"))]
        {
            let _ = cx;
        }
    }
}

fn read_local_changelog_for_preview(locale: &str) -> Option<String> {
    let mut candidates = Vec::new();
    let dir = std::path::PathBuf::from("changelogs");
    candidates.push(dir.join(format!("{locale}.md")));
    if locale != "en" {
        candidates.push(dir.join("en.md"));
    }
    for path in candidates {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if !content.trim().is_empty() {
                return Some(content);
            }
        }
    }
    None
}

fn extract_latest_changelog_entry(markdown: &str) -> Option<(String, String)> {
    let normalized = markdown.replace("\r\n", "\n");
    let mut version: Option<String> = None;
    let mut body_lines: Vec<&str> = Vec::new();

    for line in normalized.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("## ") {
            if version.is_some() {
                break;
            }
            let ver_token = rest
                .trim()
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(|c| c == '[' || c == ']')
                .trim_start_matches('v')
                .to_string();
            if !ver_token.is_empty() {
                version = Some(ver_token);
            }
        } else if version.is_some() {
            body_lines.push(line);
        }
    }

    let ver = version?;
    let body = body_lines.join("\n").trim().to_string();
    Some((ver, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_latest_changelog_entry_reads_first_section() {
        let md = "## 3.1.1 (28.12.2026)\n\n### Features\n\n- Added preview\n\n## 3.0.0 (26.12.2026)\n\n- Older\n";
        let (ver, body) = extract_latest_changelog_entry(md).expect("entry");
        assert_eq!(ver, "3.1.1");
        assert!(body.contains("Added preview"));
        assert!(!body.contains("Older"));
    }
}

use gpui::{rgba, Hsla};
use hot_ui::HotValue;
use yc_shared::current_release_profile;

/// Exact NieR:Automata YoRHa palette matching `src/renderer/styles/variables.css`
pub fn nier_dark() -> Hsla {
    rgba(0x4e4b42ff).into()
}

pub fn nier_dark_hover() -> Hsla {
    rgba(0x656156ff).into()
}

pub fn nier_light() -> Hsla {
    rgba(0xcdc8b0ff).into()
}

pub fn nier_light_95() -> Hsla {
    rgba(0xcdc8b0f2).into()
}

pub fn nier_light_muted() -> Hsla {
    rgba(0xcdc8b0cc).into()
}

pub fn nier_card_desc() -> Hsla {
    rgba(0x1e1c18d1).into()
}

pub fn nier_empty_image_bg() -> Hsla {
    rgba(0x1414122e).into()
}

pub fn nier_modal_close_border() -> Hsla {
    rgba(0x7f7d71ff).into()
}

pub fn pvp_panel_bg() -> Hsla {
    rgba(0x00000073).into()
}

pub fn pvp_subcard_bg() -> Hsla {
    rgba(0x00000059).into()
}

pub fn pvp_header_bg() -> Hsla {
    rgba(0x1f1e1aff).into()
}

pub fn overlay_darken() -> Hsla {
    rgba(0x0000004d).into()
}

pub fn active_nav_tint() -> Hsla {
    rgba(0xffffff1a).into()
}

pub fn danger_bg() -> Hsla {
    rgba(0xdc2626ff).into()
}

pub fn danger_soft_bg() -> Hsla {
    rgba(0x7f1d1de6).into()
}

pub fn success_bg() -> Hsla {
    rgba(0x059669ff).into()
}

pub fn warning_bg() -> Hsla {
    rgba(0xd97706ff).into()
}

pub fn supporter_badge_bg() -> Hsla {
    rgba(0xca8a04ff).into()
}

pub fn moderator_badge_bg() -> Hsla {
    rgba(0x059669ff).into()
}

pub fn white() -> Hsla {
    rgba(0xffffffff).into()
}

pub fn emerald_text() -> Hsla {
    rgba(0x6ee7b7ff).into()
}

pub fn rose_text() -> Hsla {
    rgba(0xfda4afff).into()
}

pub fn amber_text() -> Hsla {
    rgba(0xfde68aff).into()
}

/// Top navigation bar background color per release channel:
/// - stable / nexus: `#4e4b42`
/// - beta: `#f36812`
/// - dev: `#878787`
pub fn top_nav_bg() -> Hsla {
    match current_release_profile().channel.as_str() {
        "beta" => rgba(0xf36812ff).into(),
        "dev" => rgba(0x878787ff).into(),
        _ => nier_dark(),
    }
}

/// Top navigation foreground color (beta/dev force pure white, matching CSS)
pub fn top_nav_fg() -> Hsla {
    match current_release_profile().channel.as_str() {
        "beta" | "dev" => white(),
        _ => nier_light(),
    }
}

pub const TOP_NAV_HEIGHT: f32 = 46.0;
pub const MACOS_TRAFFIC_LIGHT_SAFE_AREA: f32 = 84.0;

/// Matches Windows 11 DWM `DWMWCP_ROUND` top-level window corner radius (8 DIPs).
pub const LINUX_WINDOW_CORNER_RADIUS: f32 = 8.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, HotValue)]
pub struct WindowCornerRadii {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl WindowCornerRadii {
    pub const ZERO: Self = Self {
        top_left: 0.0,
        top_right: 0.0,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };

    #[cfg(any(target_os = "linux", test))]
    pub fn is_rounded(self) -> bool {
        self.top_left > 0.0
            || self.top_right > 0.0
            || self.bottom_right > 0.0
            || self.bottom_left > 0.0
    }

    #[cfg(any(target_os = "linux", test))]
    pub fn to_gpui(self) -> gpui::Corners<gpui::Pixels> {
        gpui::Corners {
            top_left: gpui::px(self.top_left),
            top_right: gpui::px(self.top_right),
            bottom_right: gpui::px(self.bottom_right),
            bottom_left: gpui::px(self.bottom_left),
        }
    }
}

#[cfg(any(target_os = "linux", test))]
fn compute_linux_corner_radii(
    decorations: gpui::Decorations,
    is_maximized: bool,
    is_fullscreen: bool,
) -> WindowCornerRadii {
    if is_maximized || is_fullscreen {
        return WindowCornerRadii::ZERO;
    }

    match decorations {
        gpui::Decorations::Client { tiling } => {
            let r = LINUX_WINDOW_CORNER_RADIUS;
            WindowCornerRadii {
                top_left: if tiling.top || tiling.left { 0.0 } else { r },
                top_right: if tiling.top || tiling.right { 0.0 } else { r },
                bottom_right: if tiling.bottom || tiling.right { 0.0 } else { r },
                bottom_left: if tiling.bottom || tiling.left { 0.0 } else { r },
            }
        }
        gpui::Decorations::Server => WindowCornerRadii::ZERO,
    }
}

/// Computes client-side window corner radii for the main window.
///
/// - On Windows and macOS, the OS compositor handles window corner rounding natively,
///   so this always returns [`WindowCornerRadii::ZERO`].
/// - On Linux, returns Windows 11-equivalent 8px rounded corners when client-side
///   decorations are active (which in GPUI implies a composited Wayland or X11 session),
///   flattening any tiled/maximized/fullscreen corners to 0px.
/// - If client-side decorations cannot be set (e.g. server-side decorations or X11
///   without a compositor), defaults to [`WindowCornerRadii::ZERO`] (no rounding).
pub fn main_window_corner_radii(window: &gpui::Window) -> WindowCornerRadii {
    #[cfg(target_os = "linux")]
    {
        compute_linux_corner_radii(
            window.window_decorations(),
            window.is_maximized(),
            window.is_fullscreen(),
        )
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = window;
        WindowCornerRadii::ZERO
    }
}

pub fn use_native_windows_controls() -> bool {
    cfg!(target_os = "windows")
}

pub fn font_ui() -> &'static str {
    crate::assets::ui_font_family()
}

pub fn font_nier() -> &'static str {
    crate::assets::nier_font_family()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Decorations, Tiling};

    #[test]
    fn linux_csd_floating_uses_windows11_8px_radius() {
        let radii = compute_linux_corner_radii(
            Decorations::Client {
                tiling: Tiling::default(),
            },
            false,
            false,
        );
        assert_eq!(
            radii,
            WindowCornerRadii {
                top_left: 8.0,
                top_right: 8.0,
                bottom_right: 8.0,
                bottom_left: 8.0,
            }
        );
        assert!(radii.is_rounded());
        assert_eq!(radii.to_gpui(), gpui::Corners::all(gpui::px(8.0)));
    }

    #[test]
    fn linux_ssd_defaults_to_no_rounding() {
        let radii = compute_linux_corner_radii(Decorations::Server, false, false);
        assert_eq!(radii, WindowCornerRadii::ZERO);
        assert!(!radii.is_rounded());
    }

    #[test]
    fn linux_maximized_or_fullscreen_defaults_to_no_rounding() {
        let csd = Decorations::Client {
            tiling: Tiling::default(),
        };
        assert_eq!(
            compute_linux_corner_radii(csd, true, false),
            WindowCornerRadii::ZERO
        );
        assert_eq!(
            compute_linux_corner_radii(csd, false, true),
            WindowCornerRadii::ZERO
        );
    }

    #[test]
    fn linux_tiled_edges_flatten_adjacent_corners() {
        let radii = compute_linux_corner_radii(
            Decorations::Client {
                tiling: Tiling {
                    top: true,
                    left: false,
                    right: true,
                    bottom: false,
                },
            },
            false,
            false,
        );
        assert_eq!(
            radii,
            WindowCornerRadii {
                top_left: 0.0,
                top_right: 0.0,
                bottom_right: 0.0,
                bottom_left: 8.0,
            }
        );
        assert!(radii.is_rounded());
        assert_eq!(
            radii.to_gpui(),
            gpui::Corners {
                top_left: gpui::px(0.0),
                top_right: gpui::px(0.0),
                bottom_right: gpui::px(0.0),
                bottom_left: gpui::px(8.0),
            }
        );
    }
}

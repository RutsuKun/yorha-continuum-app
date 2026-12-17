use gpui::{rgba, Hsla};
use yorha_shared::current_release_profile;

/// Exact NieR:Automata YoRHa palette matching `src/renderer/styles/variables.css`
pub fn nier_dark() -> Hsla {
    rgba(0x4e4b42ff).into()
}

pub fn nier_dark_hover() -> Hsla {
    rgba(0x4e4b42e6).into()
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

pub fn use_native_windows_controls() -> bool {
    cfg!(target_os = "windows")
}

pub fn font_ui() -> &'static str {
    crate::assets::ui_font_family()
}

pub fn font_nier() -> &'static str {
    crate::assets::nier_font_family()
}

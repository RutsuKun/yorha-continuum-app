use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub const FONT_BENGUIAT_BOOK: &[u8] =
    include_bytes!("../../../../src/renderer/public/ITCBenguiatStdBookCn.otf");
pub const FONT_BENGUIAT_BOLD: &[u8] =
    include_bytes!("../../../../src/renderer/public/ITCBenguiatStdBoldCn.otf");
pub const ASSET_BG_PNG: &[u8] = include_bytes!("../../../../src/renderer/assets/bg.png");
pub const ASSET_APP_ICON_SVG: &[u8] =
    include_bytes!("../../../../src/renderer/assets/app-icon.svg");

pub struct EmbeddedAssets;

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let data = match path {
            "bg.png" => Some(Cow::Borrowed(ASSET_BG_PNG)),
            "app-icon.svg" => Some(Cow::Borrowed(ASSET_APP_ICON_SVG)),
            _ => None,
        };
        Ok(data)
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec!["bg.png".into(), "app-icon.svg".into()])
    }
}

pub fn register_embedded_fonts(cx: &gpui::App) {
    let _ = cx.text_system().add_fonts(vec![
        Cow::Borrowed(FONT_BENGUIAT_BOOK),
        Cow::Borrowed(FONT_BENGUIAT_BOLD),
    ]);
}

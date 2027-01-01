use anyhow::Result;
use gpui::{AssetSource, RenderImage, SharedString};
use std::borrow::Cow;
use std::sync::{Arc, LazyLock, OnceLock};

static NIER_FONT_FAMILY: OnceLock<String> = OnceLock::new();
static UI_FONT_FAMILY: OnceLock<String> = OnceLock::new();
pub const ASSET_BG_PNG: &[u8] = include_bytes!("../assets/bg.png");
static BLURRED_DEFAULT_BG: LazyLock<Option<Arc<RenderImage>>> =
    LazyLock::new(|| build_blurred_render_image(ASSET_BG_PNG));

pub const FONT_BENGUIAT_BOOK: &[u8] =
    include_bytes!("../assets/fonts/ITCBenguiatStdBookCn.otf");
pub const FONT_BENGUIAT_BOLD: &[u8] =
    include_bytes!("../assets/fonts/ITCBenguiatStdBoldCn.otf");
pub const FONT_SELAWIK_LIGHT: &[u8] = include_bytes!("../assets/fonts/selawkl.ttf");
pub const FONT_SELAWIK_SEMILIGHT: &[u8] = include_bytes!("../assets/fonts/selawksl.ttf");
pub const FONT_SELAWIK_REGULAR: &[u8] = include_bytes!("../assets/fonts/selawk.ttf");
pub const FONT_SELAWIK_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/selawksb.ttf");
pub const FONT_SELAWIK_BOLD: &[u8] = include_bytes!("../assets/fonts/selawkb.ttf");
pub const ASSET_APP_ICON_SVG: &[u8] = include_bytes!("../assets/app-icon.svg");

// Tabler icons matching the original React app (filled & outline, 24x24 viewBox)
const ICON_LAYOUT_GRID_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M9 3a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-4a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2z"/><path d="M19 3a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-4a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2z"/><path d="M9 13a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-4a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2z"/><path d="M19 13a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-4a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2z"/></svg>"##;

const ICON_BOOKS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 5a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v14a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -14"/><path d="M9 5a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v14a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -14"/><path d="M5 8h4"/><path d="M9 16h4"/><path d="M13.803 4.56l2.184 -.53c.562 -.135 1.133 .19 1.282 .732l3.695 13.418a1.02 1.02 0 0 1 -.634 1.219l-.133 .041l-2.184 .53c-.562 .135 -1.133 -.19 -1.282 -.732l-3.695 -13.418a1.02 1.02 0 0 1 .634 -1.219l.133 -.041"/><path d="M14 9l4 -1"/><path d="M16 16l3.923 -.98"/></svg>"##;

const ICON_SETTINGS_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M14.647 4.081a.724 .724 0 0 0 1.08 .448c2.439 -1.485 5.23 1.305 3.745 3.744a.724 .724 0 0 0 .447 1.08c2.775 .673 2.775 4.62 0 5.294a.724 .724 0 0 0 -.448 1.08c1.485 2.439 -1.305 5.23 -3.744 3.745a.724 .724 0 0 0 -1.08 .447c-.673 2.775 -4.62 2.775 -5.294 0a.724 .724 0 0 0 -1.08 -.448c-2.439 1.485 -5.23 -1.305 -3.745 -3.744a.724 .724 0 0 0 -.447 -1.08c-2.775 -.673 -2.775 -4.62 0 -5.294a.724 .724 0 0 0 .448 -1.08c-1.485 -2.439 1.305 -5.23 3.744 -3.745a.722 .722 0 0 0 1.08 -.447c.673 -2.775 4.62 -2.775 5.294 0zm-2.647 4.919a3 3 0 1 0 0 6a3 3 0 0 0 0 -6"/></svg>"##;

const ICON_CHEVRON_LEFT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6l-6 6l6 6"/></svg>"##;

const ICON_HOME: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l-2 0l9 -9l9 9l-2 0"/><path d="M5 12v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2 -2v-7"/><path d="M9 21v-6a2 2 0 0 1 2 -2h2a2 2 0 0 1 2 2v6"/></svg>"##;

const ICON_TROPHY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 21l8 0"/><path d="M12 17l0 4"/><path d="M7 4l10 0"/><path d="M17 4v8a5 5 0 0 1 -10 0v-8"/><path d="M3 9a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M17 9a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/></svg>"##;

const ICON_SWORDS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 3v5l-11 9l-4 4l-3 -3l4 -4l9 -11l5 0"/><path d="M5 13l6 6"/><path d="M14.32 17.32l3.68 3.68l3 -3l-3.365 -3.365"/><path d="M10 5.5l-2 -2.5h-5v5l3 2.5"/></svg>"##;

const ICON_CHART_BAR: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 13a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -6"/><path d="M15 9a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v10a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -10"/><path d="M9 5a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v14a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -14"/><path d="M4 20h14"/></svg>"##;

const ICON_VIDEO: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 10l4.553 -2.276a1 1 0 0 1 1.447 .894v6.764a1 1 0 0 1 -1.447 .894l-4.553 -2.276v-4"/><path d="M3 8a2 2 0 0 1 2 -2h8a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2l0 -8"/></svg>"##;

const ICON_KEY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16.555 3.843l3.602 3.602a2.877 2.877 0 0 1 0 4.069l-2.643 2.643a2.877 2.877 0 0 1 -4.069 0l-.301 -.301l-6.558 6.558a2 2 0 0 1 -1.239 .578l-.175 .008h-1.172a1 1 0 0 1 -.993 -.883l-.007 -.117v-1.172a2 2 0 0 1 .467 -1.284l.119 -.13l.414 -.414h2v-2h2v-2l2.144 -2.144l-.301 -.301a2.877 2.877 0 0 1 0 -4.069l2.643 -2.643a2.877 2.877 0 0 1 4.069 0"/><path d="M15 9h.01"/></svg>"##;

const ICON_MINIMIZE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 12H6"/></svg>"##;

const ICON_X: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6l-12 12"/><path d="M6 6l12 12"/></svg>"##;

const ICON_WIN_MINIMIZE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="#ffffff" stroke-width="1"><path d="M0 5h10"/></svg>"##;

const ICON_WIN_CLOSE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="#ffffff" stroke-width="1"><path d="M0.5 0.5l9 9M9.5 0.5l-9 9"/></svg>"##;

const ICON_CODE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 8l-4 4l4 4"/><path d="M17 8l4 4l-4 4"/><path d="M14 4l-4 16"/></svg>"##;

const ICON_CROWN_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M19 19h-14c-.5 0 -.9 -.3 -1 -.8l-2 -10c0 -.4 .1 -.8 .5 -1.1c.4 -.2 .8 -.2 1.1 0l4.1 3.3l3.4 -5.1c.4 -.6 1.3 -.6 1.7 0l3.4 5.1l4.1 -3.3c.3 -.3 .8 -.3 1.1 0c.4 .2 .5 .6 .5 1.1l-2 10c0 .5 -.5 .8 -1 .8z"/></svg>"##;

const ICON_SHIELD_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M11.884 2.007l.114 -.007l.118 .007l.059 .008l.061 .013l.111 .034a.993 .993 0 0 1 .217 .112l.104 .082l.255 .218a11 11 0 0 0 7.189 2.537l.342 -.01a1 1 0 0 1 1.005 .717a13 13 0 0 1 -9.208 16.25a1 1 0 0 1 -.502 0a13 13 0 0 1 -9.209 -16.25a1 1 0 0 1 1.005 -.717a11 11 0 0 0 7.531 -2.527l.263 -.225l.096 -.075a.993 .993 0 0 1 .217 -.112l.112 -.034a.97 .97 0 0 1 .119 -.021z"/></svg>"##;

const ICON_USER: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 7a4 4 0 1 0 8 0a4 4 0 0 0 -8 0"/><path d="M6 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2"/></svg>"##;

const ICON_LOGOUT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 8v-2a2 2 0 0 0 -2 -2h-7a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h7a2 2 0 0 0 2 -2v-2"/><path d="M9 12h12l-3 -3"/><path d="M18 15l3 -3"/></svg>"##;

const ICON_BRAND_DISCORD: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 12a1 1 0 1 0 2 0a1 1 0 0 0 -2 0"/><path d="M14 12a1 1 0 1 0 2 0a1 1 0 0 0 -2 0"/><path d="M15.5 17c0 1 1.5 3 2 3c1.5 0 2.833 -1.667 3.5 -3c.667 -1.667 .5 -5.833 -1.5 -11.5c-1.457 -1.015 -3 -1.34 -4.5 -1.5l-.972 1.923a11.913 11.913 0 0 0 -4.053 0l-.975 -1.923c-1.5 .16 -3.043 .485 -4.5 1.5c-2 5.667 -2.167 9.833 -1.5 11.5c.667 1.333 2 3 3.5 3c.5 0 2 -2 2 -3"/><path d="M7 16.5c3.5 1 6.5 1 10 0"/></svg>"##;

const ICON_ARROW_RIGHT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l14 0"/><path d="M13 18l6 -6"/><path d="M13 6l6 6"/></svg>"##;

const ICON_CHECK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l5 5l10 -10"/></svg>"##;

const ICON_PACKAGE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l8 4.5l0 9l-8 4.5l-8 -4.5l0 -9l8 -4.5"/><path d="M12 12l8 -4.5"/><path d="M12 12l0 9"/><path d="M12 12l-8 -4.5"/><path d="M16 5.25l-8 4.5"/></svg>"##;

const ICON_GIT_BRANCH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 18a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M5 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M15 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M7 8l0 8"/><path d="M9 18h6a2 2 0 0 0 2 -2v-5"/><path d="M14 14l3 -3l3 3"/></svg>"##;

const ICON_TRASH_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M20 6a1 1 0 0 1 .117 1.993l-.117 .007h-.081l-.919 11a3 3 0 0 1 -2.824 2.995l-.176 .005h-8c-1.598 0 -2.904 -1.249 -2.992 -2.75l-.005 -.167l-.923 -11.083h-.08a1 1 0 0 1 -.117 -1.993l.117 -.007zm-10 4a1 1 0 0 0 -1 1v6a1 1 0 0 0 2 0v-6a1 1 0 0 0 -1 -1m4 0a1 1 0 0 0 -1 1v6a1 1 0 0 0 2 0v-6a1 1 0 0 0 -1 -1"/><path d="M14 2a2 2 0 0 1 2 2a1 1 0 0 1 -1.993 .117l-.007 -.117h-4l-.007 .117a1 1 0 0 1 -1.993 -.117a2 2 0 0 1 1.85 -1.995l.15 -.005z"/></svg>"##;

const ICON_ALERT_TRIANGLE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 9v4"/><path d="M10.363 3.591l-8.106 13.534a1.914 1.914 0 0 0 1.636 2.871h16.214a1.914 1.914 0 0 0 1.636 -2.87l-8.106 -13.536a1.914 1.914 0 0 0 -3.274 0"/><path d="M12 16h.01"/></svg>"##;

const ICON_BRAND_YOUTUBE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 8a4 4 0 0 1 4 -4h12a4 4 0 0 1 4 4v8a4 4 0 0 1 -4 4h-12a4 4 0 0 1 -4 -4v-8"/><path d="M10 9l5 3l-5 3z"/></svg>"##;

const ICON_BRAND_PATREON: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 8.408c-.003 -2.299 -1.746 -4.182 -3.79 -4.862c-2.54 -.844 -5.888 -.722 -8.312 .453c-2.939 1.425 -3.862 4.545 -3.896 7.656c-.028 2.559 .22 9.297 3.92 9.345c2.75 .036 3.159 -3.603 4.43 -5.356c.906 -1.247 2.071 -1.599 3.506 -1.963c2.465 -.627 4.146 -2.626 4.142 -5.273"/></svg>"##;

const ICON_BRAND_PAYPAL: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13l2.5 0c2.5 0 5 -2.5 5 -5c0 -3 -1.9 -5 -5 -5h-5.5c-.5 0 -1 .5 -1 1l-2 14c0 .5 .5 1 1 1h2.8l1.2 -5c.1 -.6 .4 -1 1 -1m7.5 -5.8c1.7 1 2.5 2.8 2.5 4.8c0 2.5 -2.5 4.5 -5 4.5h-2.6l-.6 3.6a1 1 0 0 1 -1 .8l-2.7 0a.5 .5 0 0 1 -.5 -.6l.2 -1.4"/></svg>"##;

const ICON_CASH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 9m0 2a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2z"/><path d="M14 14m-2 0a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M17 9v-2a2 2 0 0 0 -2 -2h-10a2 2 0 0 0 -2 2v6a2 2 0 0 0 2 2h2"/></svg>"##;

const ICON_BOOK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 19a9 9 0 0 1 9 0a9 9 0 0 1 9 0"/><path d="M3 6a9 9 0 0 1 9 0a9 9 0 0 1 9 0"/><path d="M3 6l0 13"/><path d="M12 6l0 13"/><path d="M21 6l0 13"/></svg>"##;

const ICON_INFO_CIRCLE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0"/><path d="M12 9h.01"/><path d="M11 12h1v4h1"/></svg>"##;

const ICON_INFO_CIRCLE_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M12 2c5.523 0 10 4.477 10 10a10 10 0 0 1 -19.995 .324l-.005 -.324l.004 -.28c.148 -5.393 4.566 -9.72 9.996 -9.72zm0 9h-1l-.117 .007a1 1 0 0 0 0 1.986l.117 .007v3l.007 .117a1 1 0 0 0 .876 .876l.117 .007h1l.117 -.007a1 1 0 0 0 .876 -.876l.007 -.117l-.007 -.117a1 1 0 0 0 -.764 -.857l-.112 -.02l-.117 -.006v-3l-.007 -.117a1 1 0 0 0 -.876 -.876l-.117 -.007zm.01 -3l-.127 .007a1 1 0 0 0 0 1.986l.117 .007l.127 -.007a1 1 0 0 0 0 -1.986l-.117 -.007z"/></svg>"##;

const ICON_CPU: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 5m0 1a1 1 0 0 1 1 -1h12a1 1 0 0 1 1 1v12a1 1 0 0 1 -1 1h-12a1 1 0 0 1 -1 -1z"/><path d="M9 9h6v6h-6z"/><path d="M3 10h2"/><path d="M3 14h2"/><path d="M10 3v2"/><path d="M14 3v2"/><path d="M21 10h-2"/><path d="M21 14h-2"/><path d="M14 21v-2"/><path d="M10 21v-2"/></svg>"##;

const ICON_PLAYER_PLAY_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M6 4v16a1 1 0 0 0 1.524 .852l13 -8a1 1 0 0 0 0 -1.704l-13 -8a1 1 0 0 0 -1.524 .852z"/></svg>"##;

const ICON_ARROW_DOWN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5l0 14"/><path d="M18 13l-6 6"/><path d="M6 13l6 6"/></svg>"##;

const ICON_MENU_2: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6l16 0"/><path d="M4 12l16 0"/><path d="M4 18l16 0"/></svg>"##;

const ICON_DEVICE_DESKTOP_PLUS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12.5 16h-8.5a1 1 0 0 1 -1 -1v-10a1 1 0 0 1 1 -1h16a1 1 0 0 1 1 1v7.5"/><path d="M16 19h6"/><path d="M19 16v6"/><path d="M7 20h5.5"/><path d="M9 16v4"/></svg>"##;

const ICON_ALERT_SQUARE_ROUNDED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3c7.2 0 9 1.8 9 9s-1.8 9 -9 9s-9 -1.8 -9 -9s1.8 -9 9 -9z"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"##;

const ICON_TERMINAL_2: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 9l3 3l-3 3"/><path d="M13 15l3 0"/><path d="M3 4m0 2a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2z"/></svg>"##;

const ICON_USER_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M12 2a5 5 0 1 1 -5 5l.005 -.217a5 5 0 0 1 4.995 -4.783z"/><path d="M14 14a5 5 0 0 1 5 5v1a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-1a5 5 0 0 1 5 -5h4z"/></svg>"##;

const ICON_BRAND_DISCORD_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M14.983 3l.123 .006c2.014 .214 3.527 .672 4.966 1.673a1 1 0 0 1 .371 .488c1.876 5.315 2.373 9.987 1.451 12.28c-1.003 2.005 -2.606 3.553 -4.394 3.553c-.732 0 -1.693 -.968 -2.328 -2.045a21.512 21.512 0 0 0 2.103 -.493a1 1 0 1 0 -.55 -1.924c-3.32 .95 -6.13 .95 -9.45 0a1 1 0 0 0 -.55 1.924c.717 .204 1.416 .37 2.103 .494c-.635 1.075 -1.596 2.044 -2.328 2.044c-1.788 0 -3.391 -1.548 -4.428 -3.629c-.888 -2.217 -.39 -6.89 1.485 -12.204a1 1 0 0 1 .371 -.488c1.439 -1.001 2.952 -1.459 4.966 -1.673a1 1 0 0 1 .935 .435l.063 .107l.651 1.285l.137 -.016a12.97 12.97 0 0 1 2.643 0l.134 .016l.65 -1.284a1 1 0 0 1 .754 -.54l.122 -.009zm-5.983 7a2 2 0 0 0 -1.977 1.697l-.018 .154l-.005 .149l.005 .15a2 2 0 1 0 1.995 -2.15zm6 0a2 2 0 0 0 -1.977 1.697l-.018 .154l-.005 .149l.005 .15a2 2 0 1 0 1.995 -2.15z"/></svg>"##;

const ICON_USERS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 7m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0"/><path d="M3 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/><path d="M21 21v-2a4 4 0 0 0 -3 -3.85"/></svg>"##;

const ICON_CALENDAR_EVENT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5m0 2a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2z"/><path d="M16 3l0 4"/><path d="M8 3l0 4"/><path d="M4 11l16 0"/><path d="M8 15h2v2h-2z"/></svg>"##;

const ICON_CHEVRON_DOWN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6l6 -6"/></svg>"##;

const ICON_CHEVRON_RIGHT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6l-6 6"/></svg>"##;

const ICON_REFRESH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 11a8.1 8.1 0 0 0 -15.5 -2m-.5 -4v4h4"/><path d="M4 13a8.1 8.1 0 0 0 15.5 2m.5 4v-4h-4"/></svg>"##;

const ICON_SEARCH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 10m-7 0a7 7 0 1 0 14 0a7 7 0 1 0 -14 0"/><path d="M21 21l-6 -6"/></svg>"##;

const ICON_ARROW_LEFT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l14 0"/><path d="M5 12l6 6"/><path d="M5 12l6 -6"/></svg>"##;

const ICON_FLAME: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 10.941c2.333 -3.308 .167 -7.823 -1 -8.941c0 3.395 -2.235 5.299 -3.667 6.706c-1.43 1.408 -2.333 3.621 -2.333 5.588c0 3.704 3.134 6.706 7 6.706s7 -3.002 7 -6.706c0 -1.712 -1.232 -4.403 -2.333 -5.588c-2.084 3.353 -3.257 3.353 -4.667 2.235"/></svg>"##;

const ICON_APP_WINDOW: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-10"/><path d="M6 8h.01"/><path d="M9 8h.01"/></svg>"##;

const ICON_BRAND_APPLE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8.286 7.008c-3.216 0 -4.286 3.23 -4.286 5.92c0 3.229 2.143 8.072 4.286 8.072c1.165 -.05 1.799 -.538 3.214 -.538c1.406 0 1.607 .538 3.214 .538s4.286 -3.229 4.286 -5.381c-.03 -.011 -2.649 -.434 -2.679 -3.23c-.02 -2.335 2.589 -3.179 2.679 -3.228c-1.096 -1.606 -3.162 -2.113 -3.75 -2.153c-1.535 -.12 -3.032 1.077 -3.75 1.077c-.729 0 -2.036 -1.077 -3.214 -1.077"/><path d="M12 4a2 2 0 0 0 2 -2a2 2 0 0 0 -2 2"/></svg>"##;

const ICON_BRAND_WINDOWS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.8 20l-12 -1.5c-1 -.1 -1.8 -.9 -1.8 -1.9v-9.2c0 -1 .8 -1.8 1.8 -1.9l12 -1.5c1.2 -.1 2.2 .8 2.2 1.9v12.1c0 1.2 -1.1 2.1 -2.2 1.9l0 .1"/><path d="M12 5l0 14"/><path d="M4 12l16 0"/></svg>"##;

const ICON_COPY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 9.667a2.667 2.667 0 0 1 2.667 -2.667h8.666a2.667 2.667 0 0 1 2.667 2.667v8.666a2.667 2.667 0 0 1 -2.667 2.667h-8.666a2.667 2.667 0 0 1 -2.667 -2.667l0 -8.666"/><path d="M4.012 16.737a2.005 2.005 0 0 1 -1.012 -1.737v-10c0 -1.1 .9 -2 2 -2h10c.75 0 1.158 .385 1.5 1"/></svg>"##;

const ICON_DEVICE_GAMEPAD_2: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5h3.5a5 5 0 0 1 0 10h-5.5l-4.015 4.227a2.3 2.3 0 0 1 -3.923 -2.035l1.634 -8.173a5 5 0 0 1 4.904 -4.019h3.4"/><path d="M14 15l4.07 4.284a2.3 2.3 0 0 0 3.925 -2.023l-1.6 -8.232"/><path d="M8 9v2"/><path d="M7 10h2"/><path d="M14 10h2"/></svg>"##;

const ICON_EYE_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M12 4c4.29 0 7.863 2.429 10.665 7.154l.22 .379l.045 .1l.03 .083l.014 .055l.014 .082l.011 .1v.11l-.014 .111a.992 .992 0 0 1 -.026 .11l-.039 .108l-.036 .075l-.016 .03c-2.764 4.836 -6.3 7.38 -10.555 7.499l-.313 .004c-4.396 0 -8.037 -2.549 -10.868 -7.504a1 1 0 0 1 0 -.992c2.831 -4.955 6.472 -7.504 10.868 -7.504zm0 5a3 3 0 1 0 0 6a3 3 0 0 0 0 -6"/></svg>"##;

const ICON_FOLDER_OPEN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 19l2.757 -7.351a1 1 0 0 1 .936 -.649h12.307a1 1 0 0 1 .986 1.164l-.996 5.211a2 2 0 0 1 -1.964 1.625h-14.026a2 2 0 0 1 -2 -2v-11a2 2 0 0 1 2 -2h4l3 3h7a2 2 0 0 1 2 2v2"/></svg>"##;

const ICON_GIT_MERGE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 18a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M5 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M15 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M7 8l0 8"/><path d="M7 8a4 4 0 0 0 4 4h4"/></svg>"##;

const ICON_LINK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 15l6 -6"/><path d="M11 6l.463 -.536a5 5 0 0 1 7.071 7.072l-.534 .464"/><path d="M13 18l-.397 .534a5.068 5.068 0 0 1 -7.127 0a4.972 4.972 0 0 1 0 -7.071l.524 -.463"/></svg>"##;

const ICON_MINUS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l14 0"/></svg>"##;

const ICON_PENCIL: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h4l10.5 -10.5a2.828 2.828 0 1 0 -4 -4l-10.5 10.5v4"/><path d="M13.5 6.5l4 4"/></svg>"##;

const ICON_PLUS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5l0 14"/><path d="M5 12l14 0"/></svg>"##;

const ICON_PUZZLE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h3a1 1 0 0 0 1 -1v-1a2 2 0 0 1 4 0v1a1 1 0 0 0 1 1h3a1 1 0 0 1 1 1v3a1 1 0 0 0 1 1h1a2 2 0 0 1 0 4h-1a1 1 0 0 0 -1 1v3a1 1 0 0 1 -1 1h-3a1 1 0 0 1 -1 -1v-1a2 2 0 0 0 -4 0v1a1 1 0 0 1 -1 1h-3a1 1 0 0 1 -1 -1v-3a1 1 0 0 1 1 -1h1a2 2 0 0 0 0 -4h-1a1 1 0 0 1 -1 -1v-3a1 1 0 0 1 1 -1"/></svg>"##;

const ICON_ROCKET: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 13a8 8 0 0 1 7 7a6 6 0 0 0 3 -5a9 9 0 0 0 6 -8a3 3 0 0 0 -3 -3a9 9 0 0 0 -8 6a6 6 0 0 0 -5 3"/><path d="M7 14a6 6 0 0 0 -3 6a6 6 0 0 0 6 -3"/><path d="M14 9a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/></svg>"##;

const ICON_TOGGLE_LEFT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M2 12a6 6 0 0 1 6 -6h8a6 6 0 0 1 6 6a6 6 0 0 1 -6 6h-8a6 6 0 0 1 -6 -6"/></svg>"##;

const ICON_TOGGLE_RIGHT_FILLED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff"><path d="M16 9a3 3 0 1 1 -3 3l.005 -.176a3 3 0 0 1 2.995 -2.824"/><path d="M16 5a7 7 0 0 1 0 14h-8a7 7 0 0 1 0 -14zm0 2h-8a5 5 0 1 0 0 10h8a5 5 0 0 0 0 -10"/></svg>"##;

const ICON_CIRCLE_CHECK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/><path d="M9 12l2 2l4 -4"/></svg>"##;

const ICON_CIRCLE_ARROW_DOWN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0"/><path d="M8 12l4 4"/><path d="M12 8v8"/><path d="M16 12l-4 4"/></svg>"##;

const ICON_SPINNER: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="9.5" stroke="#ffffff" stroke-opacity="0.22" stroke-width="2.5"/><path d="M21.5 12a9.5 9.5 0 0 0-9.5-9.5" stroke="#ffffff" stroke-width="2.5" stroke-linecap="round"/></svg>"##;

const ICON_UPLOAD: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-2"/><path d="M7 9l5 -5l5 5"/><path d="M12 4l0 12"/></svg>"##;

const ICON_TRASH_OUTLINE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7l16 0"/><path d="M10 11l0 6"/><path d="M14 11l0 6"/><path d="M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12"/><path d="M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3"/></svg>"##;

pub struct EmbeddedAssets;

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let data = match path {
            "bg.png" => Some(Cow::Borrowed(ASSET_BG_PNG)),
            "app-icon.svg" => Some(Cow::Borrowed(ASSET_APP_ICON_SVG)),
            "icons/layout-grid.svg" => Some(Cow::Borrowed(ICON_LAYOUT_GRID_FILLED)),
            "icons/books.svg" => Some(Cow::Borrowed(ICON_BOOKS)),
            "icons/settings.svg" => Some(Cow::Borrowed(ICON_SETTINGS_FILLED)),
            "icons/chevron-left.svg" => Some(Cow::Borrowed(ICON_CHEVRON_LEFT)),
            "icons/home.svg" => Some(Cow::Borrowed(ICON_HOME)),
            "icons/trophy.svg" => Some(Cow::Borrowed(ICON_TROPHY)),
            "icons/swords.svg" => Some(Cow::Borrowed(ICON_SWORDS)),
            "icons/chart-bar.svg" => Some(Cow::Borrowed(ICON_CHART_BAR)),
            "icons/video.svg" => Some(Cow::Borrowed(ICON_VIDEO)),
            "icons/key.svg" => Some(Cow::Borrowed(ICON_KEY)),
            "icons/minimize.svg" => Some(Cow::Borrowed(ICON_MINIMIZE)),
            "icons/x.svg" => Some(Cow::Borrowed(ICON_X)),
            "icons/win-minimize.svg" => Some(Cow::Borrowed(ICON_WIN_MINIMIZE)),
            "icons/win-close.svg" => Some(Cow::Borrowed(ICON_WIN_CLOSE)),
            "icons/code.svg" => Some(Cow::Borrowed(ICON_CODE)),
            "icons/crown.svg" => Some(Cow::Borrowed(ICON_CROWN_FILLED)),
            "icons/shield.svg" => Some(Cow::Borrowed(ICON_SHIELD_FILLED)),
            "icons/user.svg" => Some(Cow::Borrowed(ICON_USER)),
            "icons/logout.svg" => Some(Cow::Borrowed(ICON_LOGOUT)),
            "icons/brand-discord.svg" => Some(Cow::Borrowed(ICON_BRAND_DISCORD)),
            "icons/arrow-right.svg" => Some(Cow::Borrowed(ICON_ARROW_RIGHT)),
            "icons/check.svg" => Some(Cow::Borrowed(ICON_CHECK)),
            "icons/package.svg" => Some(Cow::Borrowed(ICON_PACKAGE)),
            "icons/git-branch.svg" => Some(Cow::Borrowed(ICON_GIT_BRANCH)),
            "icons/trash.svg" => Some(Cow::Borrowed(ICON_TRASH_FILLED)),
            "icons/alert-triangle.svg" => Some(Cow::Borrowed(ICON_ALERT_TRIANGLE)),
            "icons/brand-youtube.svg" => Some(Cow::Borrowed(ICON_BRAND_YOUTUBE)),
            "icons/brand-patreon.svg" => Some(Cow::Borrowed(ICON_BRAND_PATREON)),
            "icons/brand-paypal.svg" => Some(Cow::Borrowed(ICON_BRAND_PAYPAL)),
            "icons/cash.svg" => Some(Cow::Borrowed(ICON_CASH)),
            "icons/book.svg" => Some(Cow::Borrowed(ICON_BOOK)),
            "icons/info-circle.svg" => Some(Cow::Borrowed(ICON_INFO_CIRCLE)),
            "icons/info-circle-filled.svg" => Some(Cow::Borrowed(ICON_INFO_CIRCLE_FILLED)),
            "icons/cpu.svg" => Some(Cow::Borrowed(ICON_CPU)),
            "icons/player-play-filled.svg" => Some(Cow::Borrowed(ICON_PLAYER_PLAY_FILLED)),
            "icons/arrow-down.svg" => Some(Cow::Borrowed(ICON_ARROW_DOWN)),
            "icons/menu-2.svg" => Some(Cow::Borrowed(ICON_MENU_2)),
            "icons/device-desktop-plus.svg" => Some(Cow::Borrowed(ICON_DEVICE_DESKTOP_PLUS)),
            "icons/alert-square-rounded.svg" => Some(Cow::Borrowed(ICON_ALERT_SQUARE_ROUNDED)),
            "icons/terminal-2.svg" => Some(Cow::Borrowed(ICON_TERMINAL_2)),
            "icons/user-filled.svg" => Some(Cow::Borrowed(ICON_USER_FILLED)),
            "icons/brand-discord-filled.svg" => Some(Cow::Borrowed(ICON_BRAND_DISCORD_FILLED)),
            "icons/users.svg" => Some(Cow::Borrowed(ICON_USERS)),
            "icons/calendar-event.svg" => Some(Cow::Borrowed(ICON_CALENDAR_EVENT)),
            "icons/chevron-down.svg" => Some(Cow::Borrowed(ICON_CHEVRON_DOWN)),
            "icons/chevron-right.svg" => Some(Cow::Borrowed(ICON_CHEVRON_RIGHT)),
            "icons/refresh.svg" => Some(Cow::Borrowed(ICON_REFRESH)),
            "icons/search.svg" => Some(Cow::Borrowed(ICON_SEARCH)),
            "icons/arrow-left.svg" => Some(Cow::Borrowed(ICON_ARROW_LEFT)),
            "icons/flame.svg" => Some(Cow::Borrowed(ICON_FLAME)),
            "icons/app-window.svg" => Some(Cow::Borrowed(ICON_APP_WINDOW)),
            "icons/brand-apple.svg" => Some(Cow::Borrowed(ICON_BRAND_APPLE)),
            "icons/brand-windows.svg" => Some(Cow::Borrowed(ICON_BRAND_WINDOWS)),
            "icons/copy.svg" => Some(Cow::Borrowed(ICON_COPY)),
            "icons/device-gamepad-2.svg" => Some(Cow::Borrowed(ICON_DEVICE_GAMEPAD_2)),
            "icons/eye-filled.svg" => Some(Cow::Borrowed(ICON_EYE_FILLED)),
            "icons/folder-open.svg" => Some(Cow::Borrowed(ICON_FOLDER_OPEN)),
            "icons/git-merge.svg" => Some(Cow::Borrowed(ICON_GIT_MERGE)),
            "icons/link.svg" => Some(Cow::Borrowed(ICON_LINK)),
            "icons/minus.svg" => Some(Cow::Borrowed(ICON_MINUS)),
            "icons/pencil.svg" => Some(Cow::Borrowed(ICON_PENCIL)),
            "icons/plus.svg" => Some(Cow::Borrowed(ICON_PLUS)),
            "icons/puzzle.svg" => Some(Cow::Borrowed(ICON_PUZZLE)),
            "icons/rocket.svg" => Some(Cow::Borrowed(ICON_ROCKET)),
            "icons/toggle-left.svg" => Some(Cow::Borrowed(ICON_TOGGLE_LEFT)),
            "icons/toggle-right-filled.svg" => Some(Cow::Borrowed(ICON_TOGGLE_RIGHT_FILLED)),
            "icons/circle-check.svg" => Some(Cow::Borrowed(ICON_CIRCLE_CHECK)),
            "icons/circle-arrow-down.svg" => Some(Cow::Borrowed(ICON_CIRCLE_ARROW_DOWN)),
            "icons/spinner.svg" => Some(Cow::Borrowed(ICON_SPINNER)),
            "icons/upload.svg" => Some(Cow::Borrowed(ICON_UPLOAD)),
            "icons/trash-outline.svg" => Some(Cow::Borrowed(ICON_TRASH_OUTLINE)),
            _ => None,
        };
        Ok(data)
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec![
            "bg.png".into(),
            "app-icon.svg".into(),
            "icons/layout-grid.svg".into(),
            "icons/books.svg".into(),
            "icons/settings.svg".into(),
            "icons/chevron-left.svg".into(),
            "icons/home.svg".into(),
            "icons/trophy.svg".into(),
            "icons/swords.svg".into(),
            "icons/chart-bar.svg".into(),
            "icons/video.svg".into(),
            "icons/key.svg".into(),
            "icons/minimize.svg".into(),
            "icons/x.svg".into(),
            "icons/win-minimize.svg".into(),
            "icons/win-close.svg".into(),
            "icons/code.svg".into(),
            "icons/crown.svg".into(),
            "icons/shield.svg".into(),
            "icons/user.svg".into(),
            "icons/logout.svg".into(),
            "icons/brand-discord.svg".into(),
            "icons/arrow-right.svg".into(),
            "icons/check.svg".into(),
            "icons/package.svg".into(),
            "icons/git-branch.svg".into(),
            "icons/trash.svg".into(),
            "icons/alert-triangle.svg".into(),
            "icons/brand-youtube.svg".into(),
            "icons/brand-patreon.svg".into(),
            "icons/brand-paypal.svg".into(),
            "icons/cash.svg".into(),
            "icons/book.svg".into(),
            "icons/info-circle.svg".into(),
            "icons/info-circle-filled.svg".into(),
            "icons/cpu.svg".into(),
            "icons/player-play-filled.svg".into(),
            "icons/arrow-down.svg".into(),
            "icons/menu-2.svg".into(),
            "icons/device-desktop-plus.svg".into(),
            "icons/alert-square-rounded.svg".into(),
            "icons/terminal-2.svg".into(),
            "icons/user-filled.svg".into(),
            "icons/brand-discord-filled.svg".into(),
            "icons/users.svg".into(),
            "icons/calendar-event.svg".into(),
            "icons/chevron-down.svg".into(),
            "icons/chevron-right.svg".into(),
            "icons/refresh.svg".into(),
            "icons/search.svg".into(),
            "icons/arrow-left.svg".into(),
            "icons/flame.svg".into(),
            "icons/app-window.svg".into(),
            "icons/brand-apple.svg".into(),
            "icons/brand-windows.svg".into(),
            "icons/copy.svg".into(),
            "icons/device-gamepad-2.svg".into(),
            "icons/eye-filled.svg".into(),
            "icons/folder-open.svg".into(),
            "icons/git-merge.svg".into(),
            "icons/link.svg".into(),
            "icons/minus.svg".into(),
            "icons/pencil.svg".into(),
            "icons/plus.svg".into(),
            "icons/puzzle.svg".into(),
            "icons/rocket.svg".into(),
            "icons/toggle-left.svg".into(),
            "icons/toggle-right-filled.svg".into(),
            "icons/circle-check.svg".into(),
            "icons/circle-arrow-down.svg".into(),
            "icons/spinner.svg".into(),
            "icons/upload.svg".into(),
            "icons/trash-outline.svg".into(),
        ])
    }
}

pub fn register_embedded_fonts(cx: &gpui::App) {
    let _ = cx.text_system().add_fonts(vec![
        Cow::Borrowed(FONT_BENGUIAT_BOOK),
        Cow::Borrowed(FONT_BENGUIAT_BOLD),
        Cow::Borrowed(FONT_SELAWIK_LIGHT),
        Cow::Borrowed(FONT_SELAWIK_SEMILIGHT),
        Cow::Borrowed(FONT_SELAWIK_REGULAR),
        Cow::Borrowed(FONT_SELAWIK_SEMIBOLD),
        Cow::Borrowed(FONT_SELAWIK_BOLD),
    ]);

    let all_fonts = cx.text_system().all_font_names();

    // DirectWrite on Windows registers OTF fonts by Win32 family name
    // ("ITC Benguiat Std Book Cn"), while CoreText/fontconfig may use
    // "ITC Benguiat Std". Query the loaded font list so we always match.
    let resolved_nier = all_fonts
        .iter()
        .find(|name| name.to_ascii_lowercase().contains("benguiat"))
        .cloned()
        .unwrap_or_else(|| {
            if cfg!(target_os = "windows") {
                "ITC Benguiat Std Book Cn".to_string()
            } else {
                "ITC Benguiat Std".to_string()
            }
        });
    let _ = NIER_FONT_FAMILY.set(resolved_nier);

    // Prefer exact "Selawik" family name so all weights (Light, Regular, Semibold, Bold)
    // resolve consistently across CoreText (macOS), DirectWrite (Windows), and fontconfig (Linux).
    let resolved_ui = all_fonts
        .iter()
        .find(|name| name.eq_ignore_ascii_case("selawik"))
        .or_else(|| {
            all_fonts
                .iter()
                .find(|name| name.to_ascii_lowercase().contains("selawik"))
        })
        .cloned()
        .unwrap_or_else(|| "Selawik".to_string());
    let _ = UI_FONT_FAMILY.set(resolved_ui);
}

pub fn nier_font_family() -> &'static str {
    NIER_FONT_FAMILY.get().map(|s| s.as_str()).unwrap_or(if cfg!(target_os = "windows") {
        "ITC Benguiat Std Book Cn"
    } else {
        "ITC Benguiat Std"
    })
}

pub fn ui_font_family() -> &'static str {
    UI_FONT_FAMILY
        .get()
        .map(|s| s.as_str())
        .unwrap_or("Selawik")
}

/// Wraps a pre-processed BGRA buffer directly into a `gpui::RenderImage` with zero decoding.
pub fn render_image_from_bgra(width: u32, height: u32, bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let img = image::RgbaImage::from_raw(width, height, bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(img)])))
}

/// Decodes image bytes, downscales for fast smooth Gaussian-like blur, applies
/// brightness(0.6) to match CSS `filter: brightness(0.6) blur(5px)`, and converts
/// RGBA -> BGRA for `gpui::RenderImage`.
pub fn build_blurred_bgra(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let max_width = 640u32;
    let resized = if decoded.width() > max_width {
        let new_h = (decoded.height() as u64 * max_width as u64 / decoded.width().max(1) as u64)
            .max(1) as u32;
        decoded.resize_exact(max_width, new_h, image::imageops::FilterType::Triangle)
    } else {
        decoded
    };
    let rgba = resized.to_rgba8();
    let mut blurred = image::imageops::fast_blur(&rgba, 2.0);
    let (w, h) = blurred.dimensions();

    // Apply brightness(0.6) and convert RGBA -> BGRA as expected by GPUI RenderImage
    for px in blurred.chunks_exact_mut(4) {
        let r = (px[0] as f32 * 0.6) as u8;
        let g = (px[1] as f32 * 0.6) as u8;
        let b = (px[2] as f32 * 0.6) as u8;
        px[0] = b;
        px[1] = g;
        px[2] = r;
    }

    Some((w, h, blurred.into_raw()))
}

pub fn build_blurred_render_image(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let (w, h, bgra) = build_blurred_bgra(bytes)?;
    render_image_from_bgra(w, h, bgra)
}

/// Center-crops (`ObjectFit::Cover` equivalent) and resizes image bytes to exact
/// target aspect ratio (`width x height`) so GPUI's `rounded_l(...)` shader applies
/// directly to the visible corners without being shifted off-bounds by `Cover`.
pub fn build_cover_bgra(bytes: &[u8], width: u32, height: u32) -> Option<(u32, u32, Vec<u8>)> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let mut rgba = decoded
        .resize_to_fill(width, height, image::imageops::FilterType::Triangle)
        .to_rgba8();

    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }

    let (w, h) = rgba.dimensions();
    Some((w, h, rgba.into_raw()))
}

pub fn blurred_default_bg() -> Option<Arc<RenderImage>> {
    BLURRED_DEFAULT_BG.clone()
}

/// Returns the Linux Wayland/desktop application ID for the current runtime.
/// Inside Flatpak (`FLATPAK_ID` set), uses the reverse-DNS `flatpak_id` required
/// by Flathub; everywhere else uses the dot-free `artifact_prefix` so freedesktop
/// desktops and WSLg's Weston match `<id>.desktop` 1:1.
pub fn linux_desktop_id() -> String {
    let profile = yc_shared::current_release_profile();
    if let Ok(flatpak_id) = std::env::var("FLATPAK_ID") {
        if !flatpak_id.trim().is_empty() {
            return profile
                .flatpak_id
                .clone()
                .unwrap_or_else(|| flatpak_id.trim().to_string());
        }
    }
    profile.artifact_prefix.clone()
}

/// Ensures a per-user `.desktop` entry and PNG icon exist on Linux when no
/// system-wide `.desktop` file is installed (e.g. `cargo run`, `.tar.gz`,
/// `.AppImage`), so Wayland/WSLg/GNOME/KDE compositors can resolve the window
/// icon via `WindowOptions::app_id`.
pub fn ensure_linux_desktop_icon() {
    #[cfg(target_os = "linux")]
    {
        use std::path::PathBuf;

        const LINUX_APP_ICON_PNG: &[u8] =
            include_bytes!(concat!(env!("OUT_DIR"), "/linux_app_icon.png"));

        // Inside Flatpak, the host desktop file is managed by Flatpak itself.
        if std::env::var_os("FLATPAK_ID").is_some() {
            return;
        }

        let profile = yc_shared::current_release_profile();
        let desktop_id = linux_desktop_id();
        let desktop_file_name = format!("{desktop_id}.desktop");

        let data_home = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|h| PathBuf::from(h).join(".local").join("share"))
            });
        let Some(data_home) = data_home else {
            return;
        };

        let user_desktop_path = data_home.join("applications").join(&desktop_file_name);

        // If a system package (.deb/.rpm) already provides the .desktop entry,
        // remove any stale per-user override (e.g. from an earlier AppImage run)
        // so it cannot shadow `/usr/share/applications/<id>.desktop` in GNOME/KDE.
        if PathBuf::from("/usr/share/applications")
            .join(&desktop_file_name)
            .exists()
        {
            if user_desktop_path.exists() {
                let _ = std::fs::remove_file(&user_desktop_path);
            }
            return;
        }

        let icon_dir = data_home
            .join("icons")
            .join("hicolor")
            .join("256x256")
            .join("apps");
        let icon_path = icon_dir.join(format!("{desktop_id}.png"));
        if std::fs::create_dir_all(&icon_dir).is_ok() {
            let needs_write = std::fs::read(&icon_path)
                .map(|existing| existing != LINUX_APP_ICON_PNG)
                .unwrap_or(true);
            if needs_write {
                let _ = std::fs::write(&icon_path, LINUX_APP_ICON_PNG);
            }
        }

        let apps_dir = data_home.join("applications");
        if std::fs::create_dir_all(&apps_dir).is_ok() {
            // Inside an AppImage, `current_exe()` points to the ephemeral FUSE
            // mount `/tmp/.mount_.../usr/bin/...` which vanishes on exit. Use
            // `APPIMAGE` (the actual `.AppImage` file path) instead.
            let exe = std::env::var_os("APPIMAGE")
                .filter(|v| !v.is_empty())
                .map(|v| PathBuf::from(v).to_string_lossy().into_owned())
                .or_else(|| {
                    std::env::current_exe()
                        .ok()
                        .map(|p| p.to_string_lossy().into_owned())
                })
                .unwrap_or_else(|| desktop_id.clone());
            let escaped_exe = exe.replace('\\', "\\\\").replace('"', "\\\"");
            let no_display = if cfg!(debug_assertions) {
                "NoDisplay=true\n"
            } else {
                ""
            };
            let desktop_contents = format!(
                "[Desktop Entry]\n\
                 Type=Application\n\
                 Name={product_name}\n\
                 Comment={app_name}\n\
                 Exec=\"{exe}\" %U\n\
                 Icon={icon}\n\
                 Categories=Game;\n\
                 Terminal=false\n\
                 StartupWMClass={desktop_id}\n\
                 {no_display}",
                product_name = profile.product_name,
                app_name = profile.app_name,
                exe = escaped_exe,
                icon = icon_path.display(),
                desktop_id = desktop_id,
                no_display = no_display,
            );
            let _ = std::fs::write(&user_desktop_path, desktop_contents);
        }
    }
}

/// Applies crisp, DPI-aware `ICON_BIG` and `ICON_SMALL` icons to a GPUI window on Windows.
/// Applies DPI-aware big & small window icons loaded directly from the embedded
/// uncompressed BMP `RT_ICON` resource (ID 1).
pub fn apply_window_icon(window: &gpui::Window) {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_SHARED, SM_CXICON,
            SM_CXSMICON, SM_CYICON, SM_CYSMICON, WM_SETICON,
        };

        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as *mut core::ffi::c_void;

        unsafe {
            let dpi = match GetDpiForWindow(hwnd) {
                0 => 96,
                d => d,
            };
            let big_w = GetSystemMetricsForDpi(SM_CXICON, dpi).max(32);
            let big_h = GetSystemMetricsForDpi(SM_CYICON, dpi).max(32);
            let small_w = GetSystemMetricsForDpi(SM_CXSMICON, dpi).max(16);
            let small_h = GetSystemMetricsForDpi(SM_CYSMICON, dpi).max(16);

            let hinstance = GetModuleHandleW(core::ptr::null());
            let big_icon = LoadImageW(
                hinstance,
                1usize as *const u16,
                IMAGE_ICON,
                big_w,
                big_h,
                LR_SHARED,
            );
            if !big_icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big_icon as isize);
            }

            let small_icon = LoadImageW(
                hinstance,
                1usize as *const u16,
                IMAGE_ICON,
                small_w,
                small_h,
                LR_SHARED,
            );
            if !small_icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small_icon as isize);
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

/// Restores a minimized window and brings it to the foreground on Windows.
/// Paired with `gpui::Window::activate_window()` for cross-platform focus.
pub fn restore_and_focus_window(window: &gpui::Window) {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            BringWindowToTop, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };

        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as *mut core::ffi::c_void;

        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_background_is_always_available_and_decodable() {
        assert!(!ASSET_BG_PNG.is_empty());
        assert!(blurred_default_bg().is_some());
    }
}

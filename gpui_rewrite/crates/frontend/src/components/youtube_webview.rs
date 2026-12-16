use crate::theme;
use gpui::{
    px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, SharedString, Style, Window,
};
use std::cell::RefCell;

/// Extracts a YouTube video ID from common YouTube URL formats:
/// - `https://www.youtube.com/embed/{id}`
/// - `https://www.youtube-nocookie.com/embed/{id}`
/// - `https://www.youtube.com/watch?v={id}`
/// - `https://youtu.be/{id}`
/// - `https://www.youtube.com/shorts/{id}`
pub fn extract_youtube_id(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);

    let (host, path_and_query) = without_scheme.split_once('/')?;
    let host_lower = host.to_ascii_lowercase();

    let raw_id = if host_lower == "youtu.be" || host_lower.ends_with(".youtu.be") {
        path_and_query.split(['?', '&', '#', '/']).next()?
    } else if host_lower.contains("youtube.com") || host_lower.contains("youtube-nocookie.com") {
        if let Some(rest) = path_and_query.strip_prefix("embed/") {
            rest.split(['?', '&', '#', '/']).next()?
        } else if let Some(rest) = path_and_query.strip_prefix("shorts/") {
            rest.split(['?', '&', '#', '/']).next()?
        } else if let Some((_, query)) = path_and_query.split_once('?') {
            query
                .split('&')
                .find_map(|pair| pair.strip_prefix("v="))
                .map(|v| v.split('#').next().unwrap_or(v))?
        } else {
            return None;
        }
    } else {
        return None;
    };

    if raw_id.is_empty() {
        None
    } else {
        Some(raw_id.to_string())
    }
}

/// Returns a pure 16:9 YouTube thumbnail URL (no 4:3 letterbox bars).
pub fn youtube_thumbnail_url(url: &str) -> Option<String> {
    extract_youtube_id(url).map(|id| format!("https://i.ytimg.com/vi/{id}/maxresdefault.jpg"))
}

pub fn youtube_embed_url(url: &str) -> String {
    if let Some(id) = extract_youtube_id(url) {
        format!("https://www.youtube.com/embed/{id}?autoplay=1&rel=0")
    } else {
        url.to_string()
    }
}

pub fn youtube_watch_url(url: &str) -> String {
    if let Some(id) = extract_youtube_id(url) {
        format!("https://www.youtube.com/watch?v={id}")
    } else {
        url.to_string()
    }
}

fn embed_wrapper_html(embed_url: &str) -> String {
    let escaped = embed_url
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8" />
<meta name="referrer" content="strict-origin-when-cross-origin" />
<style>
html, body {{ margin: 0; padding: 0; width: 100%; height: 100%; overflow: hidden; background: #1f1e1a; }}
iframe {{ width: 100%; height: 100%; border: 0; display: block; }}
</style>
</head>
<body>
<iframe
  src="{escaped}"
  title="YouTube video player"
  allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share; fullscreen"
  referrerpolicy="strict-origin-when-cross-origin"
  allowfullscreen
></iframe>
<script>
document.addEventListener("fullscreenchange", function() {{
  if (window.ipc && window.ipc.postMessage) {{
    window.ipc.postMessage(document.fullscreenElement ? "fullscreen:1" : "fullscreen:0");
  }}
}});
</script>
</body>
</html>"#
    )
}

#[cfg(target_os = "windows")]
mod native_webview {
    use super::*;
    use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
    use std::borrow::Cow;
    use std::num::NonZeroIsize;
    use windows_sys::Win32::Foundation::{HWND, POINT};
    use windows_sys::Win32::Graphics::Gdi::{
        ClientToScreen, CreateRoundRectRgn, GetMonitorInfoW, MonitorFromWindow, SetWindowRgn,
        MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SetForegroundWindow, SetWindowPos, ShowWindow,
        HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE,
        SW_SHOWNOACTIVATE, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_EX_TOOLWINDOW, WS_POPUP,
    };
    use wry::dpi::{LogicalPosition, LogicalSize};
    use wry::http::Response;
    use wry::{Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

    struct RawHwndHandle(isize);

    impl HasWindowHandle for RawHwndHandle {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let nz = NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
            let handle = Win32WindowHandle::new(nz);
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
        }
    }

    struct ActiveYoutubeWebview {
        video_url: String,
        host_hwnd: HWND,
        webview: WebView,
        _web_context: WebContext,
        scale: f32,
        is_fullscreen: bool,
        last_screen_rect: Option<(i32, i32, i32, i32, bool, bool)>,
        last_child_rect: Option<(f64, f64, f64, f64)>,
        visible: bool,
    }

    impl Drop for ActiveYoutubeWebview {
        fn drop(&mut self) {
            let _ = self.webview.set_visible(false);
            unsafe {
                ShowWindow(self.host_hwnd, SW_HIDE);
            }
        }
    }

    thread_local! {
        static ACTIVE_WEBVIEW: RefCell<Option<ActiveYoutubeWebview>> = const { RefCell::new(None) };
    }

    pub fn destroy() {
        ACTIVE_WEBVIEW.with(|slot| {
            if let Some(active) = slot.borrow_mut().take() {
                let host_hwnd = active.host_hwnd;
                drop(active);
                unsafe {
                    DestroyWindow(host_hwnd);
                }
            }
        });
    }

    fn apply_rounded_region(
        hwnd: HWND,
        w: i32,
        h: i32,
        scale: f32,
        clip_top: bool,
        clip_bottom: bool,
    ) {
        let radius = (24.0 * scale).round() as i32;
        let top = if clip_top { -radius } else { 0 };
        let bottom = if clip_bottom { h + 1 + radius } else { h + 1 };
        unsafe {
            let rgn = CreateRoundRectRgn(0, top, w + 1, bottom, radius, radius);
            if !rgn.is_null() {
                SetWindowRgn(hwnd, rgn, 1);
            }
        }
    }

    fn set_fullscreen_state(enter: bool) {
        ACTIVE_WEBVIEW.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(active) = guard.as_mut() else {
                return;
            };
            if active.is_fullscreen == enter {
                return;
            }
            active.is_fullscreen = enter;

            if enter {
                let monitor = unsafe { MonitorFromWindow(active.host_hwnd, MONITOR_DEFAULTTONEAREST) };
                let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
                    let rc = info.rcMonitor;
                    let mon_w = (rc.right - rc.left).max(1);
                    let mon_h = (rc.bottom - rc.top).max(1);
                    unsafe {
                        // Clear rounded region for edge-to-edge fullscreen.
                        SetWindowRgn(active.host_hwnd, std::ptr::null_mut(), 1);
                        SetWindowPos(
                            active.host_hwnd,
                            HWND_TOPMOST,
                            rc.left,
                            rc.top,
                            mon_w,
                            mon_h,
                            SWP_SHOWWINDOW,
                        );
                        SetForegroundWindow(active.host_hwnd);
                    }
                    let scale = active.scale.max(1.0) as f64;
                    let fs_rect = Rect {
                        position: LogicalPosition::new(0.0, 0.0).into(),
                        size: LogicalSize::new(mon_w as f64 / scale, mon_h as f64 / scale).into(),
                    };
                    let _ = active.webview.set_bounds(fs_rect);
                    active.visible = true;
                }
            } else {
                // Restore embedded bounds & rounded corners.
                if let Some((px_x, px_y, phys_w, phys_h, clip_top, clip_bottom)) =
                    active.last_screen_rect
                {
                    unsafe {
                        SetWindowPos(
                            active.host_hwnd,
                            HWND_NOTOPMOST,
                            px_x,
                            px_y,
                            phys_w,
                            phys_h,
                            SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                    }
                    apply_rounded_region(
                        active.host_hwnd,
                        phys_w,
                        phys_h,
                        active.scale,
                        clip_top,
                        clip_bottom,
                    );
                }
                if let Some((cx, cy, cw, ch)) = active.last_child_rect {
                    let restore_rect = Rect {
                        position: LogicalPosition::new(cx, cy).into(),
                        size: LogicalSize::new(cw, ch).into(),
                    };
                    let _ = active.webview.set_bounds(restore_rect);
                }
            }
        });
    }

    pub fn sync_or_create(
        video_url: &str,
        bounds: Bounds<Pixels>,
        should_hide: bool,
        window: &Window,
        on_open_external: impl Fn(&str) + Send + Sync + 'static,
    ) {
        let Ok(parent_handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(win32) = parent_handle.as_raw() else {
            return;
        };
        let parent_hwnd = win32.hwnd.get() as HWND;

        let scale = window.scale_factor();
        let x = f32::from(bounds.origin.x);
        let y = f32::from(bounds.origin.y);
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);

        let vp = window.viewport_size();
        let vp_h = f32::from(vp.height);

        // Intersect with the visible content area [TOP_NAV_HEIGHT, vp_h] so partial scrolling
        // clips the WebView cleanly instead of hiding the entire player.
        let vis_top = y.max(theme::TOP_NAV_HEIGHT);
        let vis_bottom = (y + h).min(vp_h);
        let vis_h = (vis_bottom - vis_top).max(0.0);
        let clip_top = vis_top > y + 0.5;
        let clip_bottom = vis_bottom < (y + h) - 0.5;
        let visible_now = !should_hide && vis_h >= 2.0 && w >= 10.0;

        let mut pt = POINT {
            x: (x * scale).round() as i32,
            y: (vis_top * scale).round() as i32,
        };
        unsafe {
            ClientToScreen(parent_hwnd, &mut pt);
        }
        let phys_w = (w * scale).round().max(1.0) as i32;
        let phys_h = (vis_h * scale).round().max(1.0) as i32;

        let child_offset_y = (y - vis_top) as f64;
        let child_rect = Rect {
            position: LogicalPosition::new(0.0, child_offset_y).into(),
            size: LogicalSize::new(w as f64, h as f64).into(),
        };
        let child_tuple = (0.0, child_offset_y, w as f64, h as f64);

        ACTIVE_WEBVIEW.with(|slot| {
            let mut guard = slot.borrow_mut();

            if let Some(existing) = guard.as_ref() {
                if existing.video_url != video_url {
                    if let Some(old) = guard.take() {
                        let old_hwnd = old.host_hwnd;
                        drop(old);
                        unsafe {
                            DestroyWindow(old_hwnd);
                        }
                    }
                }
            }

            if guard.is_none() {
                let class_name: Vec<u16> = "STATIC\0".encode_utf16().collect();
                let host_hwnd = unsafe {
                    CreateWindowExW(
                        WS_EX_TOOLWINDOW,
                        class_name.as_ptr(),
                        std::ptr::null(),
                        WS_POPUP | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
                        pt.x,
                        pt.y,
                        phys_w,
                        phys_h,
                        parent_hwnd,
                        std::ptr::null_mut(),
                        GetModuleHandleW(std::ptr::null()),
                        std::ptr::null(),
                    )
                };
                if host_hwnd.is_null() {
                    yorha_backend::logging::log_backend(
                        "WARN",
                        "youtube_webview",
                        "Failed to create Win32 popup host window for YouTube embed",
                    );
                    return;
                }

                apply_rounded_region(host_hwnd, phys_w, phys_h, scale, clip_top, clip_bottom);

                let data_dir = yorha_backend::platform::app_data_dir().join("webview2");
                let _ = std::fs::create_dir_all(&data_dir);
                let mut web_context = WebContext::new(Some(data_dir));

                let embed_url = youtube_embed_url(video_url);
                let html = embed_wrapper_html(&embed_url);

                let raw_host = RawHwndHandle(host_hwnd as isize);
                let builder = WebViewBuilder::with_web_context(&mut web_context)
                    .with_bounds(child_rect)
                    .with_visible(true)
                    .with_https_scheme(true)
                    .with_custom_protocol("yorhaembed".into(), move |_webview_id, _req| {
                        Response::builder()
                            .header("Content-Type", "text/html; charset=utf-8")
                            .body(Cow::Owned(html.as_bytes().to_vec()))
                            .unwrap()
                    })
                    .with_url("yorhaembed://localhost/")
                    .with_background_color((31, 30, 26, 255))
                    .with_ipc_handler(|msg| match msg.body().as_str() {
                        "fullscreen:1" => set_fullscreen_state(true),
                        "fullscreen:0" => set_fullscreen_state(false),
                        _ => {}
                    })
                    .with_new_window_req_handler(move |req_url: String| {
                        on_open_external(&req_url);
                        false
                    });

                match builder.build_as_child(&raw_host) {
                    Ok(webview) => {
                        if visible_now {
                            unsafe {
                                ShowWindow(host_hwnd, SW_SHOWNOACTIVATE);
                            }
                        }
                        *guard = Some(ActiveYoutubeWebview {
                            video_url: video_url.to_string(),
                            host_hwnd,
                            webview,
                            _web_context: web_context,
                            scale,
                            is_fullscreen: false,
                            last_screen_rect: Some((
                                pt.x,
                                pt.y,
                                phys_w,
                                phys_h,
                                clip_top,
                                clip_bottom,
                            )),
                            last_child_rect: Some(child_tuple),
                            visible: visible_now,
                        });
                    }
                    Err(err) => {
                        unsafe {
                            DestroyWindow(host_hwnd);
                        }
                        yorha_backend::logging::log_backend(
                            "WARN",
                            "youtube_webview",
                            &format!("Failed to create embedded YouTube webview: {err}"),
                        );
                    }
                }
                return;
            }

            if let Some(active) = guard.as_mut() {
                active.scale = scale;
                let screen_tuple = (pt.x, pt.y, phys_w, phys_h, clip_top, clip_bottom);
                if active.is_fullscreen {
                    // Remember latest embedded geometry so exiting fullscreen restores cleanly,
                    // without overriding the active fullscreen monitor bounds.
                    active.last_screen_rect = Some(screen_tuple);
                    active.last_child_rect = Some(child_tuple);
                    return;
                }
                if active.last_screen_rect != Some(screen_tuple) {
                    let region_changed = active
                        .last_screen_rect
                        .map(|(_, _, ow, oh, oct, ocb)| {
                            ow != phys_w || oh != phys_h || oct != clip_top || ocb != clip_bottom
                        })
                        .unwrap_or(true);
                    unsafe {
                        SetWindowPos(
                            active.host_hwnd,
                            std::ptr::null_mut(),
                            pt.x,
                            pt.y,
                            phys_w,
                            phys_h,
                            SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                    if region_changed {
                        apply_rounded_region(
                            active.host_hwnd,
                            phys_w,
                            phys_h,
                            scale,
                            clip_top,
                            clip_bottom,
                        );
                    }
                    active.last_screen_rect = Some(screen_tuple);
                }

                if active.last_child_rect != Some(child_tuple) {
                    let _ = active.webview.set_bounds(child_rect);
                    active.last_child_rect = Some(child_tuple);
                }

                if active.visible != visible_now {
                    unsafe {
                        ShowWindow(
                            active.host_hwnd,
                            if visible_now {
                                SW_SHOWNOACTIVATE
                            } else {
                                SW_HIDE
                            },
                        );
                    }
                    active.visible = visible_now;
                }
            }
        });
    }
}

#[cfg(target_os = "macos")]
mod native_webview {
    use super::*;
    use std::borrow::Cow;
    use wry::dpi::{LogicalPosition, LogicalSize};
    use wry::http::Response;
    use wry::{Rect, WebView, WebViewBuilder};

    struct ActiveYoutubeWebview {
        video_url: String,
        webview: WebView,
        last_rect: Option<(f64, f64, f64, f64)>,
        visible: bool,
    }

    thread_local! {
        static ACTIVE_WEBVIEW: RefCell<Option<ActiveYoutubeWebview>> = const { RefCell::new(None) };
    }

    pub fn destroy() {
        ACTIVE_WEBVIEW.with(|slot| {
            if let Some(active) = slot.borrow_mut().take() {
                let _ = active.webview.set_visible(false);
                drop(active.webview);
            }
        });
    }

    pub fn sync_or_create(
        video_url: &str,
        bounds: Bounds<Pixels>,
        should_hide: bool,
        window: &Window,
        on_open_external: impl Fn(&str) + Send + Sync + 'static,
    ) {
        let x = f32::from(bounds.origin.x) as f64;
        let y = f32::from(bounds.origin.y) as f64;
        let w = f32::from(bounds.size.width) as f64;
        let h = f32::from(bounds.size.height) as f64;

        let vp = window.viewport_size();
        let vp_h = f32::from(vp.height) as f64;
        let clipped_by_nav = y < (theme::TOP_NAV_HEIGHT as f64) - 1.0;
        let offscreen =
            y + h <= (theme::TOP_NAV_HEIGHT as f64) || y >= vp_h || w < 10.0 || h < 10.0;
        let visible_now = !should_hide && !clipped_by_nav && !offscreen;

        let rect = Rect {
            position: LogicalPosition::new(x, y).into(),
            size: LogicalSize::new(w, h).into(),
        };

        ACTIVE_WEBVIEW.with(|slot| {
            let mut guard = slot.borrow_mut();

            if let Some(existing) = guard.as_ref() {
                if existing.video_url != video_url {
                    if let Some(old) = guard.take() {
                        let _ = old.webview.set_visible(false);
                        drop(old.webview);
                    }
                }
            }

            if guard.is_none() {
                let embed_url = youtube_embed_url(video_url);
                let html = embed_wrapper_html(&embed_url);

                let builder = WebViewBuilder::new()
                    .with_bounds(rect)
                    .with_visible(visible_now)
                    .with_custom_protocol("yorhaembed".into(), move |_webview_id, _req| {
                        Response::builder()
                            .header("Content-Type", "text/html; charset=utf-8")
                            .body(Cow::Owned(html.as_bytes().to_vec()))
                            .unwrap()
                    })
                    .with_url("yorhaembed://localhost/")
                    .with_background_color((31, 30, 26, 255))
                    .with_new_window_req_handler(move |req_url: String| {
                        on_open_external(&req_url);
                        false
                    });

                match builder.build_as_child(window) {
                    Ok(webview) => {
                        *guard = Some(ActiveYoutubeWebview {
                            video_url: video_url.to_string(),
                            webview,
                            last_rect: Some((x, y, w, h)),
                            visible: visible_now,
                        });
                    }
                    Err(err) => {
                        yorha_backend::logging::log_backend(
                            "WARN",
                            "youtube_webview",
                            &format!("Failed to create embedded YouTube webview: {err}"),
                        );
                    }
                }
                return;
            }

            if let Some(active) = guard.as_mut() {
                let tuple = (x, y, w, h);
                if active.last_rect != Some(tuple) {
                    let _ = active.webview.set_bounds(rect);
                    active.last_rect = Some(tuple);
                }
                if active.visible != visible_now {
                    let _ = active.webview.set_visible(visible_now);
                    active.visible = visible_now;
                }
            }
        });
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod native_webview {
    use super::*;

    pub fn destroy() {}
    pub fn sync_or_create(
        _video_url: &str,
        _bounds: Bounds<Pixels>,
        _should_hide: bool,
        _window: &Window,
        _on_open_external: impl Fn(&str) + Send + Sync + 'static,
    ) {
    }
}

/// Returns true if inline native WebView embeds are supported on this platform.
pub fn supports_inline_webview() -> bool {
    cfg!(any(target_os = "windows", target_os = "macos"))
}

/// Destroys the active inline YouTube WebView (call when leaving the Videos tab or closing player).
pub fn destroy_active_youtube_webview() {
    native_webview::destroy();
}

/// GPUI element that reserves a `560×315` (16:9) area and hosts the native inline YouTube WebView.
pub struct YoutubeWebviewSlot {
    video_url: String,
    occluded: bool,
    on_open_external: Option<Box<dyn Fn(&str) + Send + Sync + 'static>>,
}

impl YoutubeWebviewSlot {
    pub fn new(
        video_url: String,
        occluded: bool,
        on_open_external: impl Fn(&str) + Send + Sync + 'static,
    ) -> AnyElement {
        Self {
            video_url,
            occluded,
            on_open_external: Some(Box::new(on_open_external)),
        }
        .into_any_element()
    }
}

impl IntoElement for YoutubeWebviewSlot {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for YoutubeWebviewSlot {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(SharedString::from("youtube-webview-slot")))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = px(560.0).into();
        style.size.height = px(315.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let cb = self
            .on_open_external
            .take()
            .unwrap_or_else(|| Box::new(|_| {}));
        native_webview::sync_or_create(&self.video_url, bounds, self.occluded, window, move |u| {
            cb(u)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_youtube_ids() {
        assert_eq!(
            extract_youtube_id("https://www.youtube.com/embed/dQw4w9WgXcQ?si=abc"),
            Some("dQw4w9WgXcQ".to_string())
        );
        assert_eq!(
            extract_youtube_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42s"),
            Some("dQw4w9WgXcQ".to_string())
        );
        assert_eq!(
            extract_youtube_id("https://youtu.be/dQw4w9WgXcQ?t=10"),
            Some("dQw4w9WgXcQ".to_string())
        );
        assert_eq!(
            extract_youtube_id("https://www.youtube.com/shorts/dQw4w9WgXcQ"),
            Some("dQw4w9WgXcQ".to_string())
        );
        assert_eq!(
            extract_youtube_id("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ"),
            Some("dQw4w9WgXcQ".to_string())
        );
    }
}

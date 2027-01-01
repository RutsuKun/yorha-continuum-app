use super::{AppState, CachedImageState};
use gpui::Context;

impl AppState {
    pub fn ensure_blurred_bg(&mut self, url: String, cx: &mut Context<Self>) {
        if self.blurred_bg_cache.contains_key(&url) {
            return;
        }
        self.blurred_bg_cache
            .insert(url.clone(), CachedImageState::Loading);
        let bridge = self.bridge.clone();
        let url_for_fetch = url.clone();

        cx.spawn(async move |this, cx| {
            let blurred = cx
                .background_executor()
                .spawn(async move {
                    if let Some((w, h, bgra)) =
                        crate::image_cache::read_cached_bgra(&url_for_fetch, "bg")
                    {
                        if let Some(img) = crate::assets::render_image_from_bgra(w, h, bgra) {
                            return Some(img);
                        }
                    }

                    if let Some(cached) = crate::image_cache::read_cached(&url_for_fetch) {
                        if let Some((w, h, bgra)) = crate::assets::build_blurred_bgra(&cached) {
                            crate::image_cache::write_cached_bgra(&url_for_fetch, "bg", w, h, &bgra);
                            return crate::assets::render_image_from_bgra(w, h, bgra);
                        }
                        crate::image_cache::remove_cached(&url_for_fetch);
                    }

                    let fetch_url = upgrade_remote_http_to_https(&url_for_fetch);
                    let fetched = bridge.runtime_handle().block_on(async {
                        let resp = reqwest::get(&fetch_url).await.ok()?;
                        if !resp.status().is_success() {
                            return None;
                        }
                        resp.bytes().await.ok()
                    })?;

                    let (w, h, bgra) = crate::assets::build_blurred_bgra(&fetched)?;
                    crate::image_cache::write_cached(&url_for_fetch, &fetched);
                    crate::image_cache::write_cached_bgra(&url_for_fetch, "bg", w, h, &bgra);
                    crate::assets::render_image_from_bgra(w, h, bgra)
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                match blurred {
                    Some(img) => {
                        state
                            .blurred_bg_cache
                            .insert(url, CachedImageState::Loaded(img));
                    }
                    None => {
                        state
                            .blurred_bg_cache
                            .insert(url, CachedImageState::Failed);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn ensure_cover_image(&mut self, url: String, cx: &mut Context<Self>) {
        if self.cover_image_cache.contains_key(&url) {
            return;
        }
        self.cover_image_cache
            .insert(url.clone(), CachedImageState::Loading);
        let bridge = self.bridge.clone();
        let url_for_fetch = url.clone();

        cx.spawn(async move |this, cx| {
            let cover = cx
                .background_executor()
                .spawn(async move {
                    if let Some((w, h, bgra)) =
                        crate::image_cache::read_cached_bgra(&url_for_fetch, "cover")
                    {
                        if let Some(img) = crate::assets::render_image_from_bgra(w, h, bgra) {
                            return Some(img);
                        }
                    }

                    if let Some(cached) = crate::image_cache::read_cached(&url_for_fetch) {
                        if let Some((w, h, bgra)) =
                            crate::assets::build_cover_bgra(&cached, 320, 352)
                        {
                            crate::image_cache::write_cached_bgra(
                                &url_for_fetch,
                                "cover",
                                w,
                                h,
                                &bgra,
                            );
                            return crate::assets::render_image_from_bgra(w, h, bgra);
                        }
                        crate::image_cache::remove_cached(&url_for_fetch);
                    }

                    let fetch_url = upgrade_remote_http_to_https(&url_for_fetch);
                    let fetched = bridge.runtime_handle().block_on(async {
                        let resp = reqwest::get(&fetch_url).await.ok()?;
                        if !resp.status().is_success() {
                            return None;
                        }
                        resp.bytes().await.ok()
                    })?;

                    let (w, h, bgra) = crate::assets::build_cover_bgra(&fetched, 320, 352)?;
                    crate::image_cache::write_cached(&url_for_fetch, &fetched);
                    crate::image_cache::write_cached_bgra(&url_for_fetch, "cover", w, h, &bgra);
                    crate::assets::render_image_from_bgra(w, h, bgra)
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                match cover {
                    Some(img) => {
                        state
                            .cover_image_cache
                            .insert(url, CachedImageState::Loaded(img));
                    }
                    None => {
                        state
                            .cover_image_cache
                            .insert(url, CachedImageState::Failed);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn upgrade_remote_http_to_https(url: &str) -> String {
    if let Some(rest) = url.strip_prefix("http://") {
        if !rest.starts_with("localhost") && !rest.starts_with("127.0.0.1") {
            return format!("https://{rest}");
        }
    }
    url.to_string()
}

use super::AppState;
use gpui::Context;
use std::time::Duration;

impl AppState {
    pub fn load_leaderboard(&mut self, cx: &mut Context<Self>) {
        self.pvp.leaderboard_loading = true;
        self.pvp.error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let mode = self.pvp.selected_mode;
        let season = self.pvp.selected_season_id;
        let page = self.pvp.leaderboard_page.max(1);

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.get_leaderboard(mode, season, page, 20))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.pvp.leaderboard_loading = false;
                match res {
                    Ok(p) => state.pvp.leaderboard = Some(p),
                    Err(e) => state.pvp.error = Some(e.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_matches(&mut self, cx: &mut Context<Self>) {
        let target_id = self
            .pvp
            .selected_player
            .as_ref()
            .map(|p| p.id.clone())
            .or_else(|| self.synced_user_id.clone());
        let Some(uid) = target_id else {
            return;
        };

        self.pvp.matches_loading = true;
        self.pvp.error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let mode = self.pvp.selected_mode;
        let season = self.pvp.selected_season_id;
        let page = self.pvp.matches_page.max(1);

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.get_match_history(&uid, mode, season, page, 20))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.pvp.matches_loading = false;
                match res {
                    Ok(p) => state.pvp.matches = Some(p),
                    Err(e) => state.pvp.error = Some(e.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_stats(&mut self, cx: &mut Context<Self>) {
        let target_id = self
            .pvp
            .selected_player
            .as_ref()
            .map(|p| p.id.clone())
            .or_else(|| self.synced_user_id.clone());
        let Some(uid) = target_id else {
            return;
        };

        self.pvp.stats_loading = true;
        self.pvp.error = None;
        cx.notify();

        let bridge = self.bridge.clone();
        let season = self.pvp.selected_season_id;

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.get_player_stats(&uid, season))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                state.pvp.stats_loading = false;
                match res {
                    Ok(s) => state.pvp.stats = Some(s),
                    Err(e) => state.pvp.error = Some(e.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn trigger_player_search(&mut self, debounce: bool, cx: &mut Context<Self>) {
        let trimmed = self.pvp.search_query.trim().to_string();
        self.pvp.search_generation = self.pvp.search_generation.wrapping_add(1);
        let generation = self.pvp.search_generation;

        if trimmed.is_empty() {
            self.pvp.search_results = None;
            self.pvp.search_error = None;
            self.pvp.search_loading = false;
            self.pvp.search_open = false;
            self.pvp.search_page = 1;
            cx.notify();
            return;
        }

        self.pvp.search_open = true;
        self.pvp.search_loading = true;
        self.pvp.search_error = None;
        let page = self.pvp.search_page.max(1);
        cx.notify();

        let bridge = self.bridge.clone();
        cx.spawn(async move |this, cx| {
            if debounce {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
            }

            let still_current = this
                .read_with(cx, |state, _| state.pvp.search_generation == generation)
                .unwrap_or(false);
            if !still_current {
                return;
            }

            let res = cx
                .background_executor()
                .spawn(async move {
                    bridge
                        .runtime_handle()
                        .block_on(bridge.search_user(&trimmed, page, 10))
                })
                .await;

            let _ = this.update(cx, |state, cx| {
                if state.pvp.search_generation != generation {
                    return;
                }
                state.pvp.search_loading = false;
                match res {
                    Ok(results) => state.pvp.search_results = Some(results),
                    Err(err) => state.pvp.search_error = Some(err.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn clear_player_search(&mut self, cx: &mut Context<Self>) {
        self.pvp.search_generation = self.pvp.search_generation.wrapping_add(1);
        self.pvp.search_query.clear();
        self.pvp.search_results = None;
        self.pvp.search_error = None;
        self.pvp.search_loading = false;
        self.pvp.search_open = false;
        self.pvp.search_page = 1;
        cx.notify();
    }
}

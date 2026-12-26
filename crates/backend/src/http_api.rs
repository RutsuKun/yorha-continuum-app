use crate::auth_store;
use crate::config_store;
use crate::logging::log_backend;
use anyhow::{anyhow, Result};
use base64::Engine;
use futures::StreamExt;
use rand::RngCore;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use url::Url;
use yc_shared::{
    current_release_profile, format_bytes, is_nexus_mods_build, logto_app_id, logto_endpoint,
    AuthFlow, AuthUser, DiscordUserWithRoles, DownloadProgress, LeaderboardPage, ManifestCatalog,
    ManifestRelease, MatchHistoryPage, PlayableModManifest, PlayerStats, ProfileUpdatePayload,
    ProfileUpdateResult, RankedMode, RankedSeason, RawManifest, SearchUserPage,
};

pub const MANIFESTS_URL: &str = "https://releases.yasupa.de/manifests.json";
pub const EMBEDDED_DEFAULT_MANIFESTS_JSON: &str =
    include_str!(concat!(env!("OUT_DIR"), "/default_manifests.json"));
pub const LOGTO_CALLBACK_PORT: u16 = 5173;
pub const LOGTO_REDIRECT_URI: &str = "http://localhost:5173/auth.html";
pub const LOGTO_POST_LOGOUT_URI: &str = "http://localhost:5173/";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredAuthSession {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
    pub expires_at: i64,
    pub user: Option<AuthUser>,
}

pub fn with_fresh_release_url(raw_url: &str) -> String {
    let normalized = if let Some(rest) = raw_url.strip_prefix("http://releases.yasupa.de/") {
        format!("https://releases.yasupa.de/{rest}")
    } else if let Some(rest) = raw_url.strip_prefix("http://launcher-updates.yasupa.de/") {
        format!("https://launcher-updates.yasupa.de/{rest}")
    } else {
        raw_url.to_string()
    };

    let should_bust = normalized == MANIFESTS_URL
        || Url::parse(&normalized)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_string()))
            .map(|h| h == "releases.yasupa.de" || h == "launcher-updates.yasupa.de")
            .unwrap_or(false);

    if !should_bust {
        return normalized;
    }

    if let Ok(mut parsed) = Url::parse(&normalized) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let pairs: Vec<(String, String)> = parsed
            .query_pairs()
            .filter(|(k, _)| k != "_t")
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        parsed.query_pairs_mut().clear().extend_pairs(pairs).append_pair("_t", &ts.to_string());
        parsed.to_string()
    } else {
        normalized
    }
}

pub fn parse_manifests_json(raw_json: &str) -> Result<ManifestCatalog> {
    let normalized = raw_json
        .replace("http://releases.yasupa.de/", "https://releases.yasupa.de/")
        .replace("http://launcher-updates.yasupa.de/", "https://launcher-updates.yasupa.de/");
    let raw_list: Vec<RawManifest> = serde_json::from_str(&normalized)?;
    let mut mods = Vec::new();
    let mut launchers = Vec::new();
    for item in raw_list {
        match item {
            RawManifest::Launcher(l) => launchers.push(l),
            RawManifest::Mod(m) => mods.push(PlayableModManifest::Classic(m)),
            RawManifest::NamsMod(n) => mods.push(PlayableModManifest::Nams(n)),
        }
    }
    Ok(ManifestCatalog { mods, launchers })
}

fn is_catalog_populated(catalog: &ManifestCatalog) -> bool {
    !catalog.mods.is_empty() || !catalog.launchers.is_empty()
}

pub fn load_embedded_manifests() -> Result<ManifestCatalog> {
    parse_manifests_json(EMBEDDED_DEFAULT_MANIFESTS_JSON)
}

fn read_cached_manifests_from_path(path: &Path) -> Option<ManifestCatalog> {
    let text = fs::read_to_string(path).ok()?;
    parse_manifests_json(&text).ok()
}

fn write_cached_manifests_to_path(path: &Path, raw_json: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension(format!("json.{}.tmp", std::process::id()));
    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(raw_json.as_bytes())?;
        let _ = file.sync_all();
    }
    if fs::rename(&tmp_path, path).is_err() {
        let _ = fs::remove_file(&tmp_path);
        fs::write(path, raw_json)?;
    }
    Ok(())
}

pub fn read_cached_manifests() -> Option<ManifestCatalog> {
    read_cached_manifests_from_path(&config_store::manifests_cache_path())
}

pub fn write_cached_manifests(raw_json: &str) -> Result<()> {
    write_cached_manifests_to_path(&config_store::manifests_cache_path(), raw_json)
}

/// Loads manifests without hitting the network: prefers the disk cache in
/// `<appData>/cache/manifests.json`, falling back to the build-time embedded default.
pub fn load_offline_manifests() -> Result<ManifestCatalog> {
    if let Some(cached) = read_cached_manifests().filter(is_catalog_populated) {
        return Ok(cached);
    }
    let embedded = load_embedded_manifests()?;
    if is_catalog_populated(&embedded) {
        return Ok(embedded);
    }
    Err(anyhow!("No cached or embedded manifests available"))
}

pub fn user_facing_download_error(err: &anyhow::Error) -> &'static str {
    for cause in err.chain() {
        if let Some(req_err) = cause.downcast_ref::<reqwest::Error>() {
            return classify_reqwest_error(req_err);
        }
        if cause.downcast_ref::<zip::result::ZipError>().is_some() {
            return "Failed to extract the downloaded mod package. Please try again.";
        }
        if let Some(io_err) = cause.downcast_ref::<std::io::Error>() {
            return classify_io_error(io_err);
        }
    }

    let lower = err.to_string().to_ascii_lowercase();
    if lower.contains("bundled") {
        return "Required bundled mod files are missing. Please reinstall the application.";
    }
    if lower.contains("game path") {
        return "Please configure your NieR:Automata game path in Settings first.";
    }
    if lower.contains("coming soon") {
        return "This mod is not available for download yet.";
    }
    if lower.contains("remote file downloads are disabled") {
        return "Remote downloads are disabled in this build.";
    }

    "Unable to download mod files. Please check your internet connection or try again later."
}

fn classify_reqwest_error(req_err: &reqwest::Error) -> &'static str {
    if req_err.is_timeout() {
        return "The server is not responding. Please try again later.";
    }

    if let Some(status) = req_err.status() {
        return classify_http_status(status.as_u16());
    }

    if req_err.is_connect() {
        let detail = format!("{req_err:?}").to_ascii_lowercase();
        if detail.contains("dns")
            || detail.contains("lookup")
            || detail.contains("no such host")
            || detail.contains("failed to resolve")
            || detail.contains("name or service not known")
            || detail.contains("network is unreachable")
            || detail.contains("host is unreachable")
            || detail.contains("no route to host")
        {
            return "No internet access. Please check your connection and try again.";
        }
        if detail.contains("refused")
            || detail.contains("reset")
            || detail.contains("timed out")
            || detail.contains("timeout")
            || detail.contains("tls")
            || detail.contains("handshake")
        {
            return "The server is not responding. Please try again later.";
        }
        return "No internet access or the server is not responding. Please check your connection and try again.";
    }

    if req_err.is_body() || req_err.is_decode() {
        return "The download was interrupted. Please check your internet connection and try again.";
    }

    "No internet access or the server is not responding. Please check your connection and try again."
}

fn classify_http_status(code: u16) -> &'static str {
    match code {
        502 | 503 | 504 => {
            "The server is currently undergoing maintenance. Please try again later."
        }
        500..=599 => "The server is not responding. Please try again later.",
        429 => "The server is busy right now. Please wait a moment and try again.",
        404 | 410 => {
            "The server is undergoing maintenance or this mod is temporarily unavailable. Please try again later."
        }
        401 | 403 => "Unable to access the download server right now. Please try again later.",
        _ => "The server is not responding properly. Please try again later.",
    }
}

fn classify_io_error(io_err: &std::io::Error) -> &'static str {
    use std::io::ErrorKind;
    match io_err.kind() {
        ErrorKind::PermissionDenied => {
            "Permission denied while saving mod files. Check your folder permissions and try again."
        }
        ErrorKind::StorageFull => "Not enough disk space to install the mod.",
        ErrorKind::TimedOut
        | ErrorKind::ConnectionRefused
        | ErrorKind::ConnectionReset
        | ErrorKind::ConnectionAborted
        | ErrorKind::BrokenPipe => "The server is not responding. Please try again later.",
        ErrorKind::NotConnected => "No internet access. Please check your connection and try again.",
        _ => "Failed to save mod files to disk. Please check your disk space and folder permissions.",
    }
}

#[derive(Clone)]
pub struct HttpApiClient {
    client: Client,
}

impl HttpApiClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client }
    }

    async fn fetch_manifests_remote(&self) -> Result<(ManifestCatalog, String)> {
        let url = with_fresh_release_url(MANIFESTS_URL);
        let resp = self
            .client
            .get(&url)
            .timeout(Duration::from_secs(15))
            .header("Cache-Control", "no-store")
            .send()
            .await?
            .error_for_status()?;
        let body = resp.text().await?;
        let catalog = parse_manifests_json(&body)?;
        Ok((catalog, body))
    }

    pub async fn fetch_manifests(&self) -> Result<ManifestCatalog> {
        match self.fetch_manifests_remote().await {
            Ok((catalog, raw_json)) => {
                if let Err(err) = write_cached_manifests(&raw_json) {
                    log_backend(
                        "WARN",
                        "manifests",
                        &format!("Failed to cache manifests.json to disk: {err}"),
                    );
                }
                Ok(catalog)
            }
            Err(err) => {
                log_backend(
                    "WARN",
                    "manifests",
                    &format!("Failed to fetch live manifests.json ({err}); trying offline fallback"),
                );
                if let Some(cached) = read_cached_manifests().filter(is_catalog_populated) {
                    log_backend(
                        "INFO",
                        "manifests",
                        "Loaded manifests.json from local disk cache",
                    );
                    return Ok(cached);
                }
                if let Ok(embedded) = load_embedded_manifests() {
                    if is_catalog_populated(&embedded) {
                        log_backend(
                            "INFO",
                            "manifests",
                            "Loaded manifests.json from embedded build default",
                        );
                        return Ok(embedded);
                    }
                }
                Err(err)
            }
        }
    }

    pub async fn fetch_release(&self, url: &str) -> Result<ManifestRelease> {
        let req_url = with_fresh_release_url(url);
        let resp = self
            .client
            .get(&req_url)
            .header("Cache-Control", "no-store")
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    pub async fn download_file_with_progress<F>(
        &self,
        download_id: &str,
        url: &str,
        target: &Path,
        mut on_progress: F,
    ) -> Result<()>
    where
        F: FnMut(DownloadProgress),
    {
        if is_nexus_mods_build() {
            return Err(anyhow!("Remote file downloads are disabled in Nexus builds"));
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }

        let file_name = target
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file");
        let temp_path = target.with_file_name(format!(".{file_name}.{download_id}.download"));

        let req_url = with_fresh_release_url(url);
        let resp = self
            .client
            .get(&req_url)
            .header("Cache-Control", "no-store")
            .send()
            .await?
            .error_for_status()?;

        let total = resp.content_length();
        let mut loaded: u64 = 0;

        on_progress(DownloadProgress {
            id: download_id.to_string(),
            percent: total.map(|_| 0.0),
            loaded: 0,
            total,
            loaded_formatted: format_bytes(0),
            total_formatted: total.map(format_bytes).unwrap_or_else(|| "Unknown size".to_string()),
        });

        let mut file = File::create(&temp_path)?;
        let mut stream = resp.bytes_stream();
        let mut last_emit = Instant::now();

        let write_result: Result<()> = async {
            while let Some(chunk) = stream.next().await {
                let chunk = chunk?;
                file.write_all(&chunk)?;
                loaded += chunk.len() as u64;

                if last_emit.elapsed() >= Duration::from_millis(150) {
                    let percent = total.map(|t| if t > 0 { (loaded as f64 / t as f64) * 100.0 } else { 100.0 });
                    on_progress(DownloadProgress {
                        id: download_id.to_string(),
                        percent,
                        loaded,
                        total,
                        loaded_formatted: format_bytes(loaded),
                        total_formatted: total
                            .map(format_bytes)
                            .unwrap_or_else(|| "Unknown size".to_string()),
                    });
                    last_emit = Instant::now();
                }
            }
            file.flush()?;
            Ok(())
        }
        .await;

        if let Err(err) = write_result {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(err);
        }

        drop(file);
        if target.exists() {
            let _ = fs::remove_file(target);
        }
        fs::rename(&temp_path, target)?;

        on_progress(DownloadProgress {
            id: download_id.to_string(),
            percent: Some(100.0),
            loaded,
            total: Some(total.unwrap_or(loaded)),
            loaded_formatted: format_bytes(loaded),
            total_formatted: format_bytes(total.unwrap_or(loaded)),
        });

        Ok(())
    }

    // ─── GraphQL Operations ─────────────────────────────────────────────────

    async fn graphql(&self, query: &str, variables: Value, access_token: Option<&str>) -> Result<Value> {
        let endpoint = current_release_profile().api_graphql_endpoint;
        let mut req = self.client.post(&endpoint).json(&json!({
            "query": query,
            "variables": variables,
        }));
        if let Some(token) = access_token {
            req = req.bearer_auth(token);
        }
        let resp = req.send().await?.error_for_status()?;
        let body: Value = resp.json().await?;
        if let Some(errors) = body.get("errors").and_then(|e| e.as_array()) {
            if let Some(first) = errors.first() {
                let msg = first
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("GraphQL error");
                return Err(anyhow!("{msg}"));
            }
        }
        Ok(body.get("data").cloned().unwrap_or(Value::Null))
    }

    pub async fn sync_data(
        &self,
        access_token: &str,
        discord_user_id: Option<&str>,
    ) -> Result<Option<String>> {
        let query = r#"
            mutation SyncData($discordUserId: String) {
                syncData(discordUserId: $discordUserId) { id }
            }
        "#;
        let variables = match discord_user_id.map(str::trim).filter(|s| !s.is_empty()) {
            Some(id) => json!({ "discordUserId": id }),
            None => json!({}),
        };
        let data = self.graphql(query, variables, Some(access_token)).await?;
        Ok(data
            .pointer("/syncData/id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()))
    }

    pub async fn check_discord_user(&self, user_id: &str) -> Result<Option<DiscordUserWithRoles>> {
        let escaped = user_id.replace('"', "");
        let query = format!(
            r#"{{ checkDiscordUser(userId: "{escaped}") {{ user {{ id name username avatar }} hasPatreonRole hasDeveloperRole hasModeratorRole }} }}"#
        );
        let data = self.graphql(&query, json!({}), None).await?;
        let Some(node) = data.get("checkDiscordUser") else {
            return Ok(None);
        };
        if node.is_null() {
            return Ok(None);
        }
        Ok(Some(serde_json::from_value(node.clone())?))
    }

    pub async fn get_ranked_seasons(&self) -> Result<Vec<RankedSeason>> {
        let query = r#"query Seasons { seasons { id name startedAt endedAt isActive } }"#;
        let data = self.graphql(query, json!({}), None).await?;
        let list = data.get("seasons").cloned().unwrap_or(json!([]));
        Ok(serde_json::from_value(list)?)
    }

    pub async fn get_leaderboard(
        &self,
        mode: Option<RankedMode>,
        season_id: Option<i32>,
        page: i32,
        page_size: i32,
    ) -> Result<LeaderboardPage> {
        let query = r#"
            query Leaderboard($mode: RankedMode, $seasonId: Int, $page: Int, $pageSize: Int) {
                leaderboard(mode: $mode, seasonId: $seasonId, page: $page, pageSize: $pageSize) {
                    items {
                        rank mode rating games wins losses draws winRate streak bestStreak lastPlayedAt
                        user { id externalUserId name username avatar roles }
                    }
                    totalCount page pageSize totalPages hasNextPage hasPreviousPage
                }
            }
        "#;
        let data = self
            .graphql(
                query,
                json!({
                    "mode": mode.map(|m| m.as_str()),
                    "seasonId": season_id,
                    "page": page,
                    "pageSize": page_size,
                }),
                None,
            )
            .await?;
        Ok(serde_json::from_value(
            data.get("leaderboard").cloned().unwrap_or(json!({})),
        )?)
    }

    pub async fn get_match_history_by_user_id(
        &self,
        user_id: &str,
        mode: Option<RankedMode>,
        season_id: Option<i32>,
        page: i32,
        page_size: i32,
    ) -> Result<MatchHistoryPage> {
        let query = r#"
            query MatchHistoryByUserId($userId: String!, $mode: RankedMode, $seasonId: Int, $page: Int, $pageSize: Int) {
                matchHistoryByUserId(userId: $userId, mode: $mode, seasonId: $seasonId, page: $page, pageSize: $pageSize) {
                    items {
                        matchId seasonId mode status startedAt endedAt durationSecs ratingBefore ratingAfter ratingDelta
                        participants {
                            userId outcome ratingBefore ratingAfter ratingDelta placement
                            user { id externalUserId name username avatar }
                        }
                    }
                    totalCount page pageSize totalPages hasNextPage hasPreviousPage
                }
            }
        "#;
        let data = self
            .graphql(
                query,
                json!({
                    "userId": user_id,
                    "mode": mode.map(|m| m.as_str()),
                    "seasonId": season_id,
                    "page": page,
                    "pageSize": page_size,
                }),
                None,
            )
            .await?;
        Ok(serde_json::from_value(
            data.get("matchHistoryByUserId").cloned().unwrap_or(json!({})),
        )?)
    }

    pub async fn get_stats_by_user_id(
        &self,
        user_id: &str,
        season_id: Option<i32>,
    ) -> Result<PlayerStats> {
        let query = r#"
            query StatsByUserId($userId: String!, $seasonId: Int) {
                statsByUserId(userId: $userId, seasonId: $seasonId) {
                    userId seasonId rating games wins losses draws winRate bestStreak lastPlayedAt
                    duel { rank seasonId mode rating games wins losses draws winRate streak bestStreak lastPlayedAt }
                    battleRoyale { rank seasonId mode rating games wins losses draws winRate streak bestStreak lastPlayedAt }
                }
            }
        "#;
        let data = self
            .graphql(
                query,
                json!({
                    "userId": user_id,
                    "seasonId": season_id,
                }),
                None,
            )
            .await?;
        Ok(serde_json::from_value(
            data.get("statsByUserId").cloned().unwrap_or(json!({})),
        )?)
    }

    pub async fn search_user(
        &self,
        search_query: &str,
        page: i32,
        page_size: i32,
    ) -> Result<SearchUserPage> {
        let query = r#"
            query SearchUser($query: String!, $page: Int, $pageSize: Int) {
                searchUser(query: $query, page: $page, pageSize: $pageSize) {
                    items { id externalUserId name username avatar }
                    totalCount page pageSize totalPages hasNextPage hasPreviousPage
                }
            }
        "#;
        let data = self
            .graphql(
                query,
                json!({
                    "query": search_query,
                    "page": page,
                    "pageSize": page_size,
                }),
                None,
            )
            .await?;
        Ok(serde_json::from_value(
            data.get("searchUser").cloned().unwrap_or(json!({})),
        )?)
    }

    // ─── Logto OAuth2 PKCE & My Account API ─────────────────────────────────

    pub fn load_auth_session(&self) -> Option<StoredAuthSession> {
        auth_store::load_auth_session()
    }

    pub fn save_auth_session(&self, session: &StoredAuthSession) -> Result<()> {
        auth_store::save_auth_session(session)
    }

    pub fn clear_auth_session(&self) {
        auth_store::clear_auth_session();
    }

    pub async fn run_logto_auth_flow(&self, flow: AuthFlow) -> Result<Option<StoredAuthSession>> {
        let endpoint = logto_endpoint().trim_end_matches('/').to_string();
        let app_id = logto_app_id();

        if flow == AuthFlow::SignOut {
            // Local sign-out only: no Logto end-session page is opened.
            self.clear_auth_session();
            return Ok(None);
        }

        // Bind a constant loopback callback port so the Logto redirect URI never changes
        let port = std::env::var("LOGTO_CALLBACK_PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(LOGTO_CALLBACK_PORT);
        let redirect_uri = std::env::var("LOGTO_REDIRECT_URI")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| LOGTO_REDIRECT_URI.to_string());

        // Cancel any abandoned login attempt still holding the callback port.
        let cancel = Arc::new(AtomicBool::new(false));
        if let Some(prev) = ACTIVE_AUTH_CANCEL.lock().unwrap().replace(cancel.clone()) {
            prev.store(true, Ordering::SeqCst);
        }
        let bind_deadline = Instant::now() + Duration::from_secs(3);
        let listener = loop {
            match TcpListener::bind(("127.0.0.1", port)) {
                Ok(l) => break l,
                Err(e) if Instant::now() < bind_deadline => {
                    let _ = e;
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Err(e) => {
                    return Err(anyhow!(
                        "Failed to bind Logto callback listener on 127.0.0.1:{port} ({e}). \
                         Another program is using port {port}."
                    ));
                }
            }
        };

        // Generate PKCE code_verifier & S256 code_challenge
        let mut verifier_bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut verifier_bytes);
        let code_verifier = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(verifier_bytes);
        let challenge_hash = Sha256::digest(code_verifier.as_bytes());
        let code_challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(challenge_hash);

        let mut state_bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut state_bytes);
        let state = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(state_bytes);

        let scopes = "openid offline_access profile email custom_data identities urn:logto:scope:organizations urn:logto:scope:roles";
        let mut auth_url = Url::parse(&format!("{endpoint}/oidc/auth"))?;
        {
            let mut q = auth_url.query_pairs_mut();
            q.append_pair("client_id", &app_id)
                .append_pair("redirect_uri", &redirect_uri)
                .append_pair("response_type", "code")
                .append_pair("scope", scopes)
                .append_pair("code_challenge", &code_challenge)
                .append_pair("code_challenge_method", "S256")
                .append_pair("state", &state)
                // Always force login; `consent` is required for Logto to issue a refresh_token.
                .append_pair("prompt", "login consent");
            match flow {
                AuthFlow::SignInDiscord => {
                    q.append_pair("direct_sign_in", "social:discord");
                }
                AuthFlow::ReAuth => {
                    q.append_pair("max_age", "600");
                }
                _ => {}
            }
        }

        log_backend("INFO", "auth", &format!("Opening Logto auth URL for flow {:?}", flow));
        open::that(auth_url.as_str())?;

        // Wait for loopback callback (up to 3 minutes)
        let code = tokio::task::spawn_blocking(move || wait_for_oauth_code(listener, &state, &cancel))
            .await??;

        // Exchange authorization code for tokens
        let token_resp = self
            .client
            .post(format!("{endpoint}/oidc/token"))
            .form(&[
                ("grant_type", "authorization_code"),
                ("client_id", &app_id),
                ("code", &code),
                ("redirect_uri", &redirect_uri),
                ("code_verifier", &code_verifier),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;

        let access_token = token_resp
            .get("access_token")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing access_token in Logto response"))?
            .to_string();
        let refresh_token = token_resp
            .get("refresh_token")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let id_token = token_resp
            .get("id_token")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let expires_in = token_resp
            .get("expires_in")
            .and_then(|v| v.as_i64())
            .unwrap_or(3600);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let user = self.fetch_userinfo(&access_token).await.ok();
        let session = StoredAuthSession {
            access_token,
            refresh_token,
            id_token,
            expires_at: now + expires_in,
            user,
        };
        self.save_auth_session(&session)?;
        Ok(Some(session))
    }

    pub async fn refresh_auth_session(
        &self,
        session: &StoredAuthSession,
    ) -> Result<StoredAuthSession> {
        let refresh_token = session
            .refresh_token
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| anyhow!("No refresh_token available"))?;

        let endpoint = logto_endpoint().trim_end_matches('/').to_string();
        let app_id = logto_app_id();

        let token_resp = self
            .client
            .post(format!("{endpoint}/oidc/token"))
            .form(&[
                ("grant_type", "refresh_token"),
                ("client_id", app_id.as_str()),
                ("refresh_token", refresh_token),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;

        let access_token = token_resp
            .get("access_token")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing access_token in refresh response"))?
            .to_string();
        let next_refresh_token = token_resp
            .get("refresh_token")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| session.refresh_token.clone());
        let next_id_token = token_resp
            .get("id_token")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| session.id_token.clone());
        let expires_in = token_resp
            .get("expires_in")
            .and_then(|v| v.as_i64())
            .unwrap_or(3600);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let user = self
            .fetch_userinfo(&access_token)
            .await
            .ok()
            .or_else(|| session.user.clone());

        let updated = StoredAuthSession {
            access_token,
            refresh_token: next_refresh_token,
            id_token: next_id_token,
            expires_at: now + expires_in,
            user,
        };
        self.save_auth_session(&updated)?;
        Ok(updated)
    }

    pub async fn fetch_userinfo(&self, access_token: &str) -> Result<AuthUser> {
        let endpoint = logto_endpoint().trim_end_matches('/').to_string();
        let resp = self
            .client
            .get(format!("{endpoint}/oidc/me"))
            .bearer_auth(access_token)
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;

        let country = resp
            .get("country")
            .and_then(|v| v.as_str())
            .or_else(|| resp.pointer("/custom_data/country").and_then(|v| v.as_str()))
            .map(|s| s.to_string());

        let roles = resp
            .get("roles")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        Ok(AuthUser {
            sub: resp
                .get("sub")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            name: resp.get("name").and_then(|v| v.as_str()).map(|s| s.to_string()),
            username: resp
                .get("username")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            picture: resp
                .get("picture")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            email: resp.get("email").and_then(|v| v.as_str()).map(|s| s.to_string()),
            country,
            roles,
        })
    }

    pub async fn update_user_profile(
        &self,
        access_token: &str,
        payload: &ProfileUpdatePayload,
    ) -> Result<ProfileUpdateResult> {
        let endpoint = logto_endpoint().trim_end_matches('/').to_string();
        let resp = self
            .client
            .patch(format!("{endpoint}/api/my-account"))
            .bearer_auth(access_token)
            .json(payload)
            .send()
            .await?;

        if resp.status().is_success() {
            return Ok(ProfileUpdateResult {
                success: true,
                step_up_required: false,
                error: None,
            });
        }

        let status = resp.status();
        let www_auth = resp
            .headers()
            .get("www-authenticate")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();
        let text = resp.text().await.unwrap_or_default();
        let lower = text.to_lowercase();

        if status.as_u16() == 401
            && (www_auth.contains("insufficient_user_authentication")
                || www_auth.contains("max_age")
                || lower.contains("verification_record.permission_denied")
                || lower.contains("insufficient_user_authentication")
                || lower.contains("re-authenticate"))
        {
            return Ok(ProfileUpdateResult {
                success: false,
                step_up_required: true,
                error: Some("Re-authentication required".to_string()),
            });
        }

        Ok(ProfileUpdateResult {
            success: false,
            step_up_required: false,
            error: Some(format!("Profile update failed ({status}): {text}")),
        })
    }

    pub async fn upload_user_avatar(
        &self,
        access_token: &str,
        file_path: &std::path::Path,
    ) -> Result<String> {
        const MAX_AVATAR_FILE_BYTES: u64 = 8 * 1024 * 1024;

        let metadata = tokio::fs::metadata(file_path)
            .await
            .map_err(|e| anyhow!("Failed to read avatar file: {e}"))?;
        if metadata.len() > MAX_AVATAR_FILE_BYTES {
            return Err(anyhow!("Avatar image must be 8 MB or smaller."));
        }

        let ext = file_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        let mime_type = match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "gif" => "image/gif",
            _ => return Err(anyhow!("Please select a PNG, JPG, WEBP, or GIF image.")),
        };

        let file_name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("avatar.png")
            .to_string();

        let bytes = tokio::fs::read(file_path)
            .await
            .map_err(|e| anyhow!("Failed to read avatar file: {e}"))?;

        let part = reqwest::multipart::Part::bytes(bytes)
            .file_name(file_name)
            .mime_str(mime_type)?;
        let form = reqwest::multipart::Form::new().part("file", part);

        let endpoint = logto_endpoint().trim_end_matches('/').to_string();
        let resp = self
            .client
            .post(format!("{endpoint}/api/my-account/user-assets/avatar"))
            .bearer_auth(access_token)
            .multipart(form)
            .send()
            .await?;

        if !resp.status().is_success() {
            let text = resp.text().await.unwrap_or_default();
            let message = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| {
                    v.get("message")
                        .and_then(|m| m.as_str())
                        .map(|s| s.to_string())
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Failed to upload avatar".to_string());
            return Err(anyhow!("{message}"));
        }

        let payload: Value = resp.json().await?;
        let url = payload
            .get("url")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow!("Logto did not return an avatar URL"))?;

        Ok(url.to_string())
    }
}

impl Default for HttpApiClient {
    fn default() -> Self {
        Self::new()
    }
}

static ACTIVE_AUTH_CANCEL: std::sync::Mutex<Option<Arc<AtomicBool>>> = std::sync::Mutex::new(None);

fn wait_for_oauth_code(
    listener: TcpListener,
    expected_state: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + Duration::from_secs(180);
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(anyhow!("Login cancelled"));
        }
        if Instant::now() >= deadline {
            return Err(anyhow!("Login timed out"));
        }
        let mut stream = match listener.accept() {
            Ok((s, _)) => s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf)?;
        let request = String::from_utf8_lossy(&buf[..n]);
        let first_line = request.lines().next().unwrap_or("");
        let path = first_line.split_whitespace().nth(1).unwrap_or("/");
        let parsed = Url::parse(&format!("http://localhost{path}"))?;

        // Ignore browser auxiliary requests such as /favicon.ico
        if parsed.path() != "/auth.html" && parsed.path() != "/callback" {
            let not_found = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            let _ = stream.write_all(not_found.as_bytes());
            let _ = stream.flush();
            continue;
        }

        let mut code = None;
        let mut state = None;
        let mut error = None;
        for (k, v) in parsed.query_pairs() {
            match k.as_ref() {
                "code" => code = Some(v.into_owned()),
                "state" => state = Some(v.into_owned()),
                "error" => error = Some(v.into_owned()),
                _ => {}
            }
        }

        let html = if error.is_none() && code.is_some() {
            "<html><body style='background:#4e4b42;color:#cdc8b0;font-family:sans-serif;text-align:center;padding-top:80px;'><h2>Authentication Complete</h2><p>You can close this tab and return to YoRHa: Continuum.</p><script>setTimeout(function(){window.open('','_self');window.close();},300);</script></body></html>"
        } else {
            "<html><body style='background:#4e4b42;color:#cdc8b0;font-family:sans-serif;text-align:center;padding-top:80px;'><h2>Authentication Failed</h2><p>Please return to YoRHa: Continuum and try again.</p></body></html>"
        };
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            html.len(),
            html
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();

        if let Some(err) = error {
            return Err(anyhow!("OAuth error: {err}"));
        }
        if state.as_deref() != Some(expected_state) {
            return Err(anyhow!("OAuth state mismatch"));
        }
        return code.ok_or_else(|| anyhow!("Missing OAuth authorization code"));
    }
}

/// Safe ZIP extraction matching `src/main/ipc/registerIpc.ts` (`fs:extractZip`):
/// strips a single root folder if its name case-insensitively matches `target` folder name,
/// and rejects absolute paths / `..` traversal.
pub fn extract_zip_safe(zip_path: &Path, target_dir: &Path) -> Result<()> {
    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    fs::create_dir_all(target_dir)?;

    let target_basename = target_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    // Check if all entries live under a single top-level directory matching target_basename
    let mut top_dirs = std::collections::HashSet::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let name = entry.name().replace('\\', "/");
        if let Some(first) = name.split('/').next() {
            if !first.is_empty() {
                top_dirs.insert(first.to_lowercase());
            }
        }
    }
    let strip_prefix = top_dirs.len() == 1 && top_dirs.contains(&target_basename);

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let raw_name = entry.name().replace('\\', "/");
        let rel_str = if strip_prefix {
            raw_name
                .split_once('/')
                .map(|(_, rest)| rest)
                .unwrap_or("")
        } else {
            raw_name.as_str()
        };
        if rel_str.is_empty() {
            continue;
        }
        let rel_path = Path::new(rel_str);
        if rel_path.is_absolute()
            || rel_path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return Err(anyhow!("Unsafe zip entry path: {raw_name}"));
        }

        let out_path = target_dir.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = File::create(&out_path)?;
            std::io::copy(&mut entry, &mut outfile)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_MANIFESTS: &str = r#"[
        {
            "type": "launcher",
            "id": "nams-launcher",
            "file": "nams.exe",
            "release": "https://releases.yasupa.de/nams/release.json",
            "url": "https://releases.yasupa.de/nams/nams.exe"
        },
        {
            "type": "nams-mod",
            "id": "test-mod",
            "name": "Test Mod",
            "launcher": "nams-launcher",
            "folder": "test-mod"
        }
    ]"#;

    #[test]
    fn parse_manifests_json_splits_launchers_and_mods() {
        let catalog = parse_manifests_json(SAMPLE_MANIFESTS).expect("sample manifests should parse");
        assert_eq!(catalog.launchers.len(), 1);
        assert_eq!(catalog.launchers[0].id, "nams-launcher");
        assert_eq!(catalog.mods.len(), 1);
        assert_eq!(catalog.mods[0].id(), "test-mod");
    }

    #[test]
    fn disk_cache_roundtrip_manifests() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "yorha_manifests_cache_test_{}",
            std::process::id()
        ));
        let cache_file = tmp_dir.join("manifests.json");

        write_cached_manifests_to_path(&cache_file, SAMPLE_MANIFESTS)
            .expect("writing manifests cache should succeed");
        let loaded = read_cached_manifests_from_path(&cache_file)
            .expect("reading manifests cache should succeed");

        assert_eq!(loaded.launchers.len(), 1);
        assert_eq!(loaded.mods.len(), 1);
        assert_eq!(loaded.mods[0].id(), "test-mod");

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn embedded_default_manifests_is_valid_json() {
        let catalog = load_embedded_manifests().expect("embedded manifests should parse");
        let _ = catalog;
    }

    #[test]
    fn user_facing_download_error_hides_urls_and_filenames() {
        let url_err = anyhow!(
            "error sending request for url (https://releases.yasupa.de/secret/mod.zip?_t=123)"
        );
        let msg = user_facing_download_error(&url_err);
        assert!(!msg.contains("http"));
        assert!(!msg.contains("yasupa"));
        assert!(!msg.contains("mod.zip"));

        let io_err: anyhow::Error =
            std::io::Error::new(std::io::ErrorKind::PermissionDenied, "C:\\secret\\file.dll")
                .into();
        let io_msg = user_facing_download_error(&io_err);
        assert!(!io_msg.contains("file.dll"));
        assert!(io_msg.to_ascii_lowercase().contains("permission"));

        assert!(classify_http_status(503)
            .to_ascii_lowercase()
            .contains("maintenance"));
        assert!(classify_http_status(500)
            .to_ascii_lowercase()
            .contains("not responding"));
        assert!(classify_http_status(404)
            .to_ascii_lowercase()
            .contains("maintenance"));
    }
}

use yc_shared::{
    AuthUser, DiscordUserWithRoles, DownloadProgress, UpdateInfo, UpdateProgress, UpdateStatus,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Debug, Clone)]
pub enum BackendEvent {
    GameStatus {
        opened: bool,
    },
    DiscordUser(Option<DiscordUserWithRoles>),
    UpdaterStatus {
        status: UpdateStatus,
        info: Option<UpdateInfo>,
        error: Option<String>,
    },
    UpdaterProgress(UpdateProgress),
    DownloadProgress(DownloadProgress),
    AuthChanged {
        user: Option<AuthUser>,
        access_token: Option<String>,
        synced_user_id: Option<String>,
    },
    LaunchModRequested(String),
    ActivateWindow,
    StartingSteam,
    Toast {
        kind: ToastKind,
        message: String,
    },
}

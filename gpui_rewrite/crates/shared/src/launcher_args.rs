use crate::api::PlayerInfo;
use crate::manifests::PlayableModManifest;
use base64::Engine;
use std::path::Path;

pub fn encode_player_info_to_base64(player_info: &PlayerInfo) -> String {
    let json = serde_json::to_string(player_info).unwrap_or_else(|_| "{}".to_string());
    base64::engine::general_purpose::STANDARD.encode(json.as_bytes())
}

pub fn build_player_info_launcher_args(player_info: &PlayerInfo) -> Vec<String> {
    let encoded = encode_player_info_to_base64(player_info);
    vec![
        "--plugin-arg".to_string(),
        format!("mp-player-info=\"{encoded}\""),
    ]
}

pub fn build_player_access_token_launcher_args(access_token: &str) -> Vec<String> {
    vec![
        "--plugin-arg".to_string(),
        format!("mp-player-access-token=\"{access_token}\""),
    ]
}

pub fn redact_launcher_args(args: &[String]) -> Vec<String> {
    args.iter()
        .map(|arg| {
            if arg.starts_with("mp-player-access-token=") {
                "mp-player-access-token=\"[REDACTED]\"".to_string()
            } else {
                arg.clone()
            }
        })
        .collect()
}

pub struct ModLauncherArgsOptions<'a> {
    pub include_selected_classic_mod: bool,
    pub count: Option<u8>,
    pub player_info: Option<&'a PlayerInfo>,
    pub player_access_token: Option<&'a str>,
    pub multinier: bool,
}

pub fn build_mod_launcher_args(
    manifest: &PlayableModManifest,
    all_manifests: &[PlayableModManifest],
    opts: ModLauncherArgsOptions<'_>,
) -> Vec<String> {
    let mut args = Vec::new();

    match manifest {
        PlayableModManifest::Classic(classic) => {
            if opts.include_selected_classic_mod {
                let basename = Path::new(&classic.file)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&classic.file);
                args.push("--only".to_string());
                args.push(basename.to_string());
            }
        }
        PlayableModManifest::Nams(nams) => {
            for req_id in &nams.required_mods {
                if let Some(PlayableModManifest::Classic(req_classic)) =
                    all_manifests.iter().find(|m| m.id() == req_id)
                {
                    let basename = Path::new(&req_classic.file)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&req_classic.file);
                    args.push("--only".to_string());
                    args.push(basename.to_string());
                }
            }
        }
    }

    if let Some(count) = opts.count {
        if count > 1 {
            args.push("--count".to_string());
            args.push(count.to_string());
        }
    }

    if let Some(info) = opts.player_info {
        args.extend(build_player_info_launcher_args(info));
    }

    if let Some(token) = opts.player_access_token {
        let trimmed = token.trim();
        if !trimmed.is_empty() {
            args.extend(build_player_access_token_launcher_args(trimmed));
        }
    }

    if opts.multinier {
        args.push("--multinier".to_string());
    }

    args
}

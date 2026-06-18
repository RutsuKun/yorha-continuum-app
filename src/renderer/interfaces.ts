export type ControllerType =
    | "xbox"
    | "dualshock"
    | "dualsense"
    | "nintendo"
    | "generic";

export type ModIcon = "swords" | "code-dots" | "sword" | "hanger" | "map-route";

interface ModManifestBase {
    id: string;
}

interface ModDisplayManifestBase extends ModManifestBase {
    hidden: boolean;
    name: string;
    description: string;
    icon?: ModIcon;
    assets: {
        logo: string | null;
        backgroundImage: string | null;
        videos: ModManifestAssetVideo[];
    };
    links: ModManifestLinkType[];
}

export interface LauncherManifest extends ModManifestBase {
    type: "launcher";
    file: string;
    release: string;
    url: string;
}

export interface ModManifest extends ModDisplayManifestBase {
    type: "mod";
    file: string;
    variations: ModManifestVariation[];
}

export interface NamsModManifest extends ModDisplayManifestBase {
    type: "nams-mod";
    launcher: string;
    folder: string;
    required_mods?: string[];
    news: string | null;
    updates: string | null;
    release: string;
    url: string;
}

interface ModManifestAssetVideo {
    type: "youtube";
    name: string;
    description?: string;
    url: string;
}


export interface ModManifestVariation {
    id: string;
    name: string;
    description: string;
    default: boolean;
    launcher: string;
    news: string;
    updates: string;
    release: string;
    url: string;
}

export interface ManifestRelease {
    version: string;
    size: string;
    checksum: string;
}

export type PlayableModManifest = ModManifest | NamsModManifest;

export type Manifest = LauncherManifest | PlayableModManifest;

export type ModManifestLinkType = ModManifestLink | ModManifestModal;

interface ModManifestImageLogo {
    type: "logo";
    url: string;
}

interface ModManifestImageBackgroundImage {
    type: "background-image";
    url: string;
}

interface ModManifestImageBackgroundVideo {
    type: "background-video";
    url: string;
    fallback: string;
}

export type ModManifestImage = ModManifestImageLogo | ModManifestImageBackgroundImage | ModManifestImageBackgroundVideo;

interface ModManifestLink {
    type: "link";
    icon: string;
    name: string;
    link: string;
}

export interface ModManifestModal {
    type: "modal";
    icon: string;
    name: string;
    modal: string;
}

export type IpcClientCommand =
    | "GetPlayerInfo"
    | "ShowOverlay"
    | "SetLobbiesState"
    | "Pong";

export type IpcServerCommand =
    | "UpdatePlayerInfo"
    | "UpdateLoadout"
    | "CreateLobby"
    | "JoinLobby"
    | "LeaveLobby"
    | "UpdateLobbySettings"
    | "StartPracticeMode"
    | "StartGame"
    | "Ping";

export interface PlayerInfo {
    id: string | null;
    name: string | null;
    avatar: string | null;
    country: string | null;
}

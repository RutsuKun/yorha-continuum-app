export type ControllerType =
    | "xbox"
    | "dualshock"
    | "dualsense"
    | "nintendo"
    | "generic"

interface ModManifestBase {
    id: string;
}

export interface ModLoaderManifest extends ModManifestBase {
    type: "mod-loader";
    file: string;
    release: string;
    url: string;
    launch: {
        file: string;
        url: string;
    };
}

export interface ModManifest extends ModManifestBase {
    type: "mod";
    name: string;
    description: string;
    /** 
     * @deprecated Use `images` instead
     */
    image: string;
    /** 
     * @deprecated Use `assets` instead
     */
    images: ModManifestImage[];
    assets: {
        logo: string;
        backgroundImage: string;
        videos: ModManifestAssetVideo[];
    };
    file: string;
    links: ModManifestLinkType[];
    variations: ModManifestVariation[];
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
    modLoader: string;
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

export type Manifest = ModLoaderManifest | ModManifest;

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
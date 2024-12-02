export type GameType = "nier-automata" | "nier-replicant";

interface ModManifestBase {
    id: string;
    name: string;
    description: string;
    image: string;
    author: {
        avatar: string;
        name: string;
    };
    links: ModManifestLinkType[];
}

export interface ModLoaderManifest extends ModManifestBase {
    id: string;
    type: "mod-loader";
    file: string;
    url: string;
    size: string;
    version: string;
    checksum: string;
    canReplace: ["xinput1_4.dll", "dinput8.dll"];
    canInject: boolean;
}

export interface ModDllManifest extends ModManifestBase {
    type: "mod-dll";
    file: string;
    requiredModLoader: string;
    news: string;
    updates: string;
    variations: ModManifestVariation[];
}

export interface ModGameManifest extends ModManifestBase {
    type: "game-mod";
    news: string;
    updates: string;
    variations: ModManifestVariation[];
}

export interface ModManifestVariation {
    id: string;
    name: string;
    description: string;
    url: string;
    size: string;
    version: string;
    checksum: string;
    files: ModManifestGameFile[];
}

interface ModManifestGameFile {
    path: string;
    size: string;
    checksum: string;
}

export type ModManifest = ModLoaderManifest | ModDllManifest | ModGameManifest;

export type ModManifestLinkType = ModManifestLink | ModManifestModal;

interface ModManifestLink {
    type: "link";
    icon: string;
    name: string;
    link: string;
}

interface ModManifestModal {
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

export enum SessionState {
    Connecting = "Connecting",
    Init = "Init",
    Load = "Load",
    WaitReady = "WaitReady",
    Ready = "Ready",
    Countdown = "Countdown",
    Playing = "Playing",
}

export interface LobbiesState {
    loadout: Loadout;
    players: Player[];
    lobbies: Lobby[];
    local_player: Player;
    current_lobby: Lobby | null;
    session_state: SessionState;
}

export interface Player {
    session_id: number;
    port_open: boolean;
    supports_p2p: boolean;
    player_info: PlayerInfo;
}

export interface Loadout {
    plobj_id: keyof typeof Character;
    wp1: keyof typeof Weapon;
    wp2: keyof typeof Weapon;
    wp3: keyof typeof Weapon;
    wp4: keyof typeof Weapon;
    podprogram: keyof typeof PodProgram;
}

export interface Lobby {
    uid: number;
    players: Player[];
    settings: LobbySettings;
}

export interface LobbySettings {
    arena: keyof typeof Arena;
    input_delay: number;
    allow_podprograms: boolean;
    allow_shooting: boolean;
    pods_enabled: boolean;
    pvp: boolean;
    health: number;
    timescale: number;
    xp: number;
    iframe_cap_in_frames: number;
    target_fps: number;
}

export const Arena = {
    ChurchPlaza: "Church Plaza",
    TowerSummit: "Tower Summit",
    AlienRemains: "Alien Remains",
    Collosseum: "Collosseum",
    Theater: "Theater",
    DesertPit: "Desert Pit",
    CrashSite: "Crash Site",
    MooksRoom: "Mooks Room",
    ForestGrave: "Forest Grave",
    Library: "Library",
    FactoryFurnace: "Factory Furnace",
    MachineVillage: "Machine Village",
};

export const Weapon = {
    Faith: "Faith",
    BareFist: "Bare Fist",
    IronPipe: "Iron Pipe",
    Beastbane: "Beastbane",
    AncientOverlord: "Ancient Overlord",
    PhoenixDagger: "Phoenix Dagger",
    Type40Sword: "Type 40 Sword",
    Type3Sword: "Type 3 Sword",
    VirtousContract: "Virtous Contract",
    CruelOath: "Cruel Oath",
    YoRHaIssueBlade: "YoRHa Issue Blade",
    MachineSword: "Machine Sword",
    IronWill: "Iron Will",
    FangOfTheTwins: "Fang Of The Twins",
    Beastlord: "Beastlord",
    PhoenixSword: "Phoenix Sword",
    Type40Blade: "Type 40 Blade",
    Type3Blade: "Type 3 Blade",
    VirtuosTreaty: "Virtuos Treaty",
    CruelBloodOath: "Cruel Blood Oath",
    MachineAxe: "Machine Axe",
    PhoenixLance: "Phoenix Lance",
    Beastcurse: "Beastcurse",
    DragonLance: "Dragon Lance",
    Spear_Of_The_Usurper: "Spear Of The Usurper",
    Type40Lance: "Type 40 Lance",
    Type3Lance: "Type 3 Lance",
    VirtuosDignity: "Virtuos Dignity",
    CruelArrogance: "Cruel Arrogance",
    MachineSpear: "Machine Spear",
    Type3Fists: "Type 3 Fists",
    Type40Fists: "Type 40 Fists",
    VirtuosGrief: "Virtuos Grief",
    CruelLament: "Cruel Lament",
    DemonsCry: "Demons Cry",
    AngelsFolly: "Angels Folly",
    MachineHeads: "Machine Heads",
    EngineBlade: "Engine Blade",
    CypressStick: "Cypress Stick",
    EmilHeads: "Emil Heads",
};

export const PodProgram = {
    None: "None",
    Laser: "Laser",
    Mirage: "Mirage",
    Hammer: "Hammer",
    Blade: "Blade",
    Spear: "Spear",
    MShield: "M Shield",
    PShield: "P Shield",
    Wave: "Wave",
    Wire: "Wire",
    Decoy: "Decoy",
    Slow: "Slow",
    Repair: "Repair",
    Bomb: "Bomb",
    Gravity: "Gravity",
    Volt: "Volt",
    Missle: "Missle",
    Scanner: "Scanner",
};

export const Character = {
    _2B: "2B",
    _9S: "9S",
    _A2: "A2",
};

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

export interface PlayerInfo {
    id: string | null;
    name: string | null;
    avatar: string | null;
    country: string | null;
};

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
    "Church_Plaza": "Church Plaza",
    "Tower_Summit": "Tower Summit",
    "Coloseum": "Coloseum",
    "Alien_Remains": "Alien Remains"
}

export const Weapon = {
    "Faith": "Faith",
    "Bare_Fist": "Bare Fist",
    "Iron_Pipe": "Iron Pipe",
    "Beastbane": "Beastbane",
    "Ancient_Overlord": "Ancient Overlord",
    "Phoenix_Dagger": "Phoenix Dagger",
    "Type_40_Sword": "Type 40 Sword",
    "Type_3_Sword": "Type 3 Sword",
    "Virtous_Contract": "Virtous Contract",
    "Cruel_Oath": "Cruel Oath",
    "YoRHa_Issue_Blade": "YoRHa Issue Blade",
    "Machine_Sword": "Machine Sword",
    "Iron_Will": "Iron Will",
    "Fang_Of_The_Twins": "Fang Of The Twins",
    "Beastlord": "Beastlord",
    "Phoenix_Sword": "Phoenix Sword",
    "Type_40_Blade": "Type 40 Blade",
    "Type_3_Blade": "Type 3 Blade",
    "Virtuos_Treaty": "Virtuos Treaty",
    "Cruel_Blood_Oath": "Cruel Blood Oath",
    "Machine_Axe": "Machine Axe",
    "Phoenix_Lance": "Phoenix Lance",
    "Beastcurse": "Beastcurse",
    "Dragon_Lance": "Dragon Lance",
    "Spear_Of_The_Usurper": "Spear Of The Usurper",
    "Type_40_Lance": "Type 40 Lance",
    "Type_3_Lance": "Type 3 Lance",
    "Virtuos_Dignity": "Virtuos Dignity",
    "Cruel_Arrogance": "Cruel Arrogance",
    "Machine_Spear": "Machine Spear",
    "Type_3_Fists": "Type 3 Fists",
    "Type_40_Fists": "Type 40 Fists",
    "Virtuos_Grief": "Virtuos Grief",
    "Cruel_Lament": "Cruel Lament",
    "Demons_Cry": "Demons Cry",
    "Angels_Folly": "Angels Folly",
    "Machine_Heads": "Machine Heads",
    "Engine_Blade": "Engine Blade",
    "Cypress_Stick": "Cypress Stick",
    "Emil_Heads": "Emil Heads",
}

export const PodProgram = {
    "None": "None",
    "Laser": "Laser",
    "Mirage": "Mirage",
    "Hammer": "Hammer",
    "Blade": "Blade",
    "Spear": "Spear",
    "M_Shield": "M Shield",
    "P_Shield": "P Shield",
    "Wave": "Wave",
    "Wire": "Wire",
    "Decoy": "Decoy",
    "Slow": "Slow",
    "Repair": "Repair",
    "Bomb": "Bomb",
    "Gravity": "Gravity",
    "Volt": "Volt",
    "Missle": "Missle",
    "Scanner": "Scanner",
}

export const Character = {
    "_2B": "2B",
    "_9S": "9S",
    "_A2": "A2"
}
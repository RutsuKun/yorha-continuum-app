export interface AppConfig {
    currentTab: string;
    gamePath: string | null;
    winePath: string | null;
    installed: {
        launchers: InstalledMod[];
        mods: InstalledMod[];
    }
}

export interface InstalledMod {
    id: string;
    variation: string | null;
    version: string;
}

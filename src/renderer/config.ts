export interface AppConfig {
    currentTab: string;
    gamePath: string;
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

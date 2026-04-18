export interface AppConfig {
    currentTab: string;
    gamePath: string;
    installed: {
        modLoaders: InstalledMod[];
        mods:  InstalledMod[];
    }
}

export interface InstalledMod {
    id: string;
    variation: string;
    version: string;
}
export interface AppConfig {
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
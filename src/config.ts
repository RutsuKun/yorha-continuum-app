export interface AppConfig {
    gamePath: string;
    installedMods: InstalledMod[]
}

interface InstalledMod {
    id: string;
    version: string;
}
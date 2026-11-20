export interface AppConfig {
  currentTab: string;
  gamePath: string | null;
  winePath: string | null;
  run_all_mods: boolean;
  gameInstancesCount: number;
  installed: {
    launchers: InstalledMod[];
    mods: InstalledMod[];
  };
}

export interface InstalledMod {
  id: string;
  variation: string | null;
  version: string;
}

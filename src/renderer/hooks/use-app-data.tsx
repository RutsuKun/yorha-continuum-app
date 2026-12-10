import { useCallback, useEffect, useMemo, useState } from "react";
import { toast } from "sonner";

import { currentReleaseProfile, isNexusModsBuild } from "@/renderer/release-profiles";

import { AppConfig } from "../config";
import { core } from "../electron/api";
import { invoke } from "../electron/core";
import * as os from "../electron/os";
import { appDataRoot, homeDir, resolve } from "../electron/path";
import {
  LauncherManifest,
  Manifest,
  ModManifest,
  ModManifestVariation,
  PlayableModManifest,
} from "../interfaces";
import {
  downloadFile,
  exists,
  extractZip,
  installBundledModFile,
  mkdir,
  readTextFile,
  remove,
  rename,
  writeTextFile,
} from "./../electron/fs";
import {
  fetchBundledRelease,
  fetchRelease,
  isClassicModManifest,
  isLauncherManifest,
  isNamsModManifest,
} from "./use-manifests";

const CONFIG_FILE_NAME = "config.json";
const CURRENT_APP_FOLDER = currentReleaseProfile.appDataDirectory;
const LEGACY_APP_FOLDER = "nao-app";
const LEGACY_CONFIG_FILE_NAME = "nier-automata-config.json";
const LEGACY_MODS_FOLDER = "mods";
const PLUGINS_FOLDER = "plugins";
const DOWNLOADS_FOLDER = "downloads";
const NAMS_FOLDER = "nams";
const NAMS_MODS_FOLDER = "mods";

interface Props {
  init: boolean;
  manifests: PlayableModManifest[];
  launchers: LauncherManifest[];
}

export type OnProgressFn = (
  percent: number | null,
  downloaded: string | null,
  total: string | null
) => void;

type InstallModOptions = {
  dependencyChain?: Set<string>;
  showSuccessToast?: boolean;
};

type LegacyAppPath = {
  path: string;
  configFileName: string;
  modsFolder: string;
};

export type WineRuntimeInfo = {
  path: string | null;
  label: string | null;
  source: string | null;
};

export type WineSelectionState = {
  isOpen: boolean;
  candidates: WineRuntimeInfo[];
};

const createInitialConfig = (gamePath: string | null, winePath: string | null): AppConfig => ({
  currentTab: "browse",
  gamePath,
  winePath,
  run_all_mods: false,
  gameInstancesCount: 1,
  installed: {
    launchers: [],
    mods: [],
  },
});

const normalizeConfig = (config: Partial<AppConfig>): AppConfig => ({
  currentTab: config.currentTab ?? "browse",
  gamePath: config.gamePath ?? null,
  winePath: config.winePath ?? null,
  run_all_mods: config.run_all_mods ?? false,
  gameInstancesCount:
    typeof config.gameInstancesCount === "number" && !isNaN(config.gameInstancesCount)
      ? Math.min(Math.max(Math.floor(config.gameInstancesCount), 1), 5)
      : 1,
  installed: {
    launchers: config.installed?.launchers ?? [],
    mods: config.installed?.mods ?? [],
  },
});

const cloneConfig = (config: AppConfig): AppConfig => ({
  ...config,
  installed: {
    launchers: [...config.installed.launchers],
    mods: [...config.installed.mods],
  },
});

const delay = (milliseconds: number) =>
  new Promise((resolveDelay) => {
    window.setTimeout(resolveDelay, milliseconds);
  });

const requirePath = (path: string | undefined, label: string) => {
  if (!path) {
    throw new Error(`${label} is not initialized`);
  }

  return path;
};

const requireVariation = (manifest: ModManifest, variation: ModManifestVariation | null) => {
  if (!variation) {
    throw new Error(`Variation is required for ${manifest.id}`);
  }

  return variation;
};

const requireSafeFolderName = (folder: string) => {
  const value = folder.trim();

  if (!value || value === "." || value === ".." || /[\\/]/.test(value)) {
    throw new Error(`Invalid NAMS mod folder: ${folder}`);
  }

  return value;
};

const getParentDirectory = (filePath: string) => {
  const normalizedPath = filePath.replace(/\\/g, "/");
  const separatorIndex = normalizedPath.lastIndexOf("/");

  if (separatorIndex <= 0) {
    throw new Error(`Invalid game path: ${filePath}`);
  }

  if (separatorIndex === 2 && normalizedPath[1] === ":") {
    return filePath.slice(0, 3);
  }

  return filePath.slice(0, separatorIndex);
};

const getNamsModsPath = async (gamePath: string | null | undefined, folder: string) => {
  const gameDirectory = getParentDirectory(requirePath(gamePath ?? undefined, "Game path"));

  return resolve(gameDirectory, NAMS_FOLDER, NAMS_MODS_FOLDER, requireSafeFolderName(folder));
};

const getReleaseUrl = (manifest: Manifest, variation: ModManifestVariation | null) => {
  if (isClassicModManifest(manifest)) {
    return requireVariation(manifest, variation).release;
  }

  return manifest.release;
};

const getDownloadUrl = (manifest: Manifest, variation: ModManifestVariation | null) => {
  if (isClassicModManifest(manifest)) {
    return requireVariation(manifest, variation).url;
  }

  return manifest.url;
};

const hasCurrentLauncherVersion = async (launcher: LauncherManifest, config: AppConfig) => {
  const installedLauncher = config.installed.launchers.find((item) => item.id === launcher.id);

  if (!installedLauncher) {
    return false;
  }

  const release = isNexusModsBuild
    ? await fetchBundledRelease(launcher.id)
    : await fetchRelease(launcher.release);

  return installedLauncher.version === release.version;
};

export default function useAppData({ init, manifests, launchers }: Props) {
  const [appDataPath, setAppDataPath] = useState<string>();
  const [appConfigPath, setAppConfigPath] = useState<string>();
  const [modsPath, setModsPath] = useState<string>();
  const [wineAppDataPath, setWineAppDataPath] = useState<string | null>(null);
  const [wineRuntime, setWineRuntime] = useState<WineRuntimeInfo>({
    path: null,
    label: null,
    source: null,
  });
  const [wineSelection, setWineSelection] = useState<WineSelectionState>({
    isOpen: false,
    candidates: [],
  });
  const [appConfig, setAppConfig] = useState<AppConfig>(null);
  const [initialization, setInitialization] = useState<{ inProgress: boolean; message: string }>({
    inProgress: false,
    message: null,
  });

  const getLauncherById = useCallback(
    (id: string): LauncherManifest => launchers.find((launcher) => launcher.id === id) ?? null,
    [launchers]
  );

  const getManifestById = useCallback(
    (id: string): PlayableModManifest => manifests.find((item) => item.id === id) ?? null,
    [manifests]
  );

  const saveAppConfig = useCallback(async (configPath: string, nextConfig: AppConfig) => {
    await writeTextFile(configPath, JSON.stringify(nextConfig, null, 2));
    setAppConfig(nextConfig);
  }, []);

  const openWineSelectionModal = useCallback((candidates: WineRuntimeInfo[]) => {
    setWineSelection({
      isOpen: true,
      candidates,
    });
  }, []);

  const closeWineSelectionModal = useCallback(() => {
    setWineSelection((prev) => ({
      ...prev,
      isOpen: false,
    }));
  }, []);

  const findGamePath = useCallback(async () => {
    const gamePath = (await invoke("detect_steam_game_path")) as string;

    return gamePath !== "null" ? gamePath : null;
  }, []);

  const findWineCandidates = useCallback(
    async (gamePath?: string | null): Promise<WineRuntimeInfo[]> => {
      if (!core.isElectron()) {
        return [];
      }

      return (await invoke("detect_wine_candidates", {
        gameExePath: gamePath,
      })) as WineRuntimeInfo[];
    },
    []
  );

  const findWineRuntime = useCallback(
    async (gamePath?: string | null, winePath?: string | null): Promise<WineRuntimeInfo> => {
      if (!core.isElectron()) {
        return {
          path: null,
          label: null,
          source: null,
        };
      }

      return (await invoke("detect_wine_runtime", {
        gameExePath: gamePath,
        winePath,
      })) as WineRuntimeInfo;
    },
    []
  );

  const onInit = useCallback(async () => {
    if (!manifests.length || !core.isElectron()) {
      return;
    }

    const homePath = await homeDir();
    const osType = await os.type();
    const appDataRootPath = await appDataRoot();
    const nextAppDataPath = await resolve(appDataRootPath, CURRENT_APP_FOLDER);
    const nextAppConfigPath = await resolve(nextAppDataPath, CONFIG_FILE_NAME);
    const nextModsPath = await resolve(nextAppDataPath, PLUGINS_FOLDER);

    const legacyAppPaths: LegacyAppPath[] = [
      {
        path: await resolve(appDataRootPath, LEGACY_APP_FOLDER),
        configFileName: LEGACY_CONFIG_FILE_NAME,
        modsFolder: LEGACY_MODS_FOLDER,
      },
    ];

    if (osType !== "windows") {
      legacyAppPaths.unshift({
        path: await resolve(homePath, CURRENT_APP_FOLDER),
        configFileName: CONFIG_FILE_NAME,
        modsFolder: PLUGINS_FOLDER,
      });
    }

    setAppDataPath(nextAppDataPath);
    setAppConfigPath(nextAppConfigPath);
    setModsPath(nextModsPath);

    if (!(await exists(nextAppDataPath))) {
      setInitialization({
        inProgress: true,
        message: "Pre-configuration in progress",
      });
      await mkdir(nextAppDataPath);
    }

    for (const legacyAppPath of legacyAppPaths) {
      if (await exists(legacyAppPath.path)) {
        const legacyAppConfigPath = await resolve(legacyAppPath.path, legacyAppPath.configFileName);
        const legacyModsPath = await resolve(legacyAppPath.path, legacyAppPath.modsFolder);
        let shouldRemoveLegacyAppPath = true;

        setInitialization({
          inProgress: true,
          message: "Migration in progress",
        });

        if (await exists(legacyAppConfigPath)) {
          if (await exists(nextAppConfigPath)) {
            shouldRemoveLegacyAppPath = false;
          } else {
            await rename(legacyAppConfigPath, nextAppConfigPath);
          }
        }

        if (await exists(legacyModsPath)) {
          if (await exists(nextModsPath)) {
            shouldRemoveLegacyAppPath = false;
          } else {
            await rename(legacyModsPath, nextModsPath);
          }
        }

        if (shouldRemoveLegacyAppPath) {
          await remove(legacyAppPath.path);
        }
      }
    }

    if (!(await exists(nextModsPath))) {
      setInitialization({
        inProgress: true,
        message: "Pre-configuration in progress",
      });
      await mkdir(nextModsPath);
    }

    if (await exists(nextAppConfigPath)) {
      const config = await readTextFile(nextAppConfigPath);
      const parsedConfig = JSON.parse(config) as Partial<AppConfig>;
      const nextConfig = normalizeConfig(parsedConfig);
      const shouldDetectWinePath = Boolean(
        nextConfig.gamePath && parsedConfig.winePath === undefined
      );
      const shouldSaveNormalizedConfig =
        shouldDetectWinePath ||
        parsedConfig.run_all_mods === undefined ||
        parsedConfig.gameInstancesCount === undefined;

      if (shouldSaveNormalizedConfig) {
        let runtime: WineRuntimeInfo | null = null;
        if (shouldDetectWinePath) {
          const candidates = await findWineCandidates(nextConfig.gamePath);
          if (candidates.length > 1) {
            runtime = candidates[0];
            openWineSelectionModal(candidates);
          } else if (candidates.length === 1) {
            runtime = candidates[0];
          } else {
            runtime = await findWineRuntime(nextConfig.gamePath);
          }
        }

        await saveAppConfig(nextAppConfigPath, {
          ...nextConfig,
          winePath: runtime?.path ?? nextConfig.winePath,
        });
      } else {
        setAppConfig(nextConfig);
      }
    } else {
      setInitialization({
        inProgress: true,
        message: "Pre-configuration in progress",
      });
      const gamePath = await findGamePath();
      const candidates = await findWineCandidates(gamePath);
      let runtime: WineRuntimeInfo;
      if (candidates.length > 1) {
        runtime = candidates[0];
        openWineSelectionModal(candidates);
      } else if (candidates.length === 1) {
        runtime = candidates[0];
      } else {
        runtime = await findWineRuntime(gamePath);
      }
      await saveAppConfig(nextAppConfigPath, createInitialConfig(gamePath, runtime.path));
    }

    window.setTimeout(() => {
      setInitialization({
        inProgress: false,
        message: null,
      });
    }, 1500);
  }, [
    findGamePath,
    findWineCandidates,
    findWineRuntime,
    manifests.length,
    openWineSelectionModal,
    saveAppConfig,
  ]);

  const setCurrentTab = useCallback(
    async (tab: string) => {
      if (!appConfig || !appConfigPath) {
        return;
      }

      await saveAppConfig(appConfigPath, {
        ...appConfig,
        currentTab: tab,
      });
    },
    [appConfig, appConfigPath, saveAppConfig]
  );

  const setGamePath = useCallback(
    async (path: string, options: { showSuccessToast?: boolean } = {}) => {
      const showSuccessToast = options.showSuccessToast ?? true;
      if (!appConfig || !appConfigPath) {
        return;
      }

      const candidates = await findWineCandidates(path);
      let runtime: WineRuntimeInfo;
      let shouldOpenModal = false;

      if (candidates.length > 1) {
        runtime = candidates[0];
        shouldOpenModal = true;
      } else if (candidates.length === 1) {
        runtime = candidates[0];
      } else {
        runtime = await findWineRuntime(path);
      }

      const nextWineAppDataPath = (await invoke("detect_wine_app_data_path", {
        gameExePath: path,
        winePath: runtime.path,
      })) as string | null;

      await saveAppConfig(appConfigPath, {
        ...appConfig,
        gamePath: path,
        winePath: runtime.path,
      });
      setWineRuntime(runtime);
      setWineAppDataPath(nextWineAppDataPath);

      if (showSuccessToast) {
        toast.success("Game path updated");
      }

      if (shouldOpenModal) {
        openWineSelectionModal(candidates);
      }
    },
    [
      appConfig,
      appConfigPath,
      findWineCandidates,
      findWineRuntime,
      openWineSelectionModal,
      saveAppConfig,
    ]
  );

  const setWinePath = useCallback(
    async (path: string | null, options: { showSuccessToast?: boolean } = {}) => {
      const showSuccessToast = options.showSuccessToast ?? true;
      if (!appConfig || !appConfigPath) {
        return;
      }

      let nextGamePath: string | null = null;
      if (path) {
        if (appConfig.gamePath) {
          const verification = (await invoke("verify_game_in_wine_runtime", {
            gameExePath: appConfig.gamePath,
            winePath: path,
          })) as { valid: boolean; error?: string };

          if (verification.valid) {
            nextGamePath = appConfig.gamePath;
          }
        }

        if (!nextGamePath) {
          const detected = (await invoke("detect_game_path_for_wine_runtime", {
            winePath: path,
          })) as string | null;

          nextGamePath = detected && detected !== "null" ? detected : null;
        }
      }

      const runtime = await findWineRuntime(nextGamePath, path);
      const nextWineAppDataPath = (await invoke("detect_wine_app_data_path", {
        gameExePath: nextGamePath,
        winePath: path,
      })) as string | null;

      await saveAppConfig(appConfigPath, {
        ...appConfig,
        winePath: path,
        gamePath: nextGamePath,
      });

      setWineRuntime(runtime);
      setWineAppDataPath(nextWineAppDataPath);
      setWineSelection((prev) => ({ ...prev, isOpen: false }));

      if (showSuccessToast) {
        toast.success("Wine runtime updated");
      }
    },
    [appConfig, appConfigPath, findWineRuntime, saveAppConfig]
  );

  const refreshWineAppDataPath = useCallback(
    async (targetGamePath?: string | null, targetWinePath?: string | null) => {
      if (!core.isElectron()) {
        return null;
      }

      const currentGamePath =
        targetGamePath !== undefined ? targetGamePath : (appConfig?.gamePath ?? null);
      const currentWinePath =
        targetWinePath !== undefined ? targetWinePath : (appConfig?.winePath ?? null);

      if (!currentWinePath && !currentGamePath) {
        setWineAppDataPath(null);
        return null;
      }

      const nextWineAppDataPath = (await invoke("detect_wine_app_data_path", {
        gameExePath: currentGamePath,
        winePath: currentWinePath,
      })) as string | null;

      setWineAppDataPath(nextWineAppDataPath);
      return nextWineAppDataPath;
    },
    [appConfig?.gamePath, appConfig?.winePath]
  );

  const detectWinePath = useCallback(
    async (
      targetGamePath?: string | null | { ignoreGamePath?: boolean },
      options?: { ignoreGamePath?: boolean }
    ): Promise<WineRuntimeInfo[]> => {
      const opts =
        typeof targetGamePath === "object" && targetGamePath !== null ? targetGamePath : options;
      const explicitGamePath = typeof targetGamePath === "string" ? targetGamePath : null;

      const shouldIgnoreGamePath = opts?.ignoreGamePath === true;
      const gameExe = shouldIgnoreGamePath
        ? null
        : (explicitGamePath ?? appConfig?.gamePath ?? null);

      const candidates = await findWineCandidates(gameExe);

      if (candidates.length > 1) {
        openWineSelectionModal(candidates);
        return candidates;
      }

      if (candidates.length === 1) {
        await setWinePath(candidates[0].path, { showSuccessToast: false });
        return candidates;
      }

      const fallbackRuntime = await findWineRuntime(gameExe);
      if (fallbackRuntime.path) {
        await setWinePath(fallbackRuntime.path, { showSuccessToast: false });
      }
      return candidates;
    },
    [appConfig?.gamePath, findWineCandidates, openWineSelectionModal, setWinePath, findWineRuntime]
  );

  const setRunAllMods = useCallback(
    async (runAllMods: boolean) => {
      if (!appConfig || !appConfigPath) {
        return;
      }

      await saveAppConfig(appConfigPath, {
        ...appConfig,
        run_all_mods: runAllMods,
      });
    },
    [appConfig, appConfigPath, saveAppConfig]
  );

  const setGameInstancesCount = useCallback(
    async (count: number) => {
      if (!appConfig || !appConfigPath) {
        return;
      }

      const clampedCount = Math.min(Math.max(Math.floor(count), 1), 5);

      await saveAppConfig(appConfigPath, {
        ...appConfig,
        gameInstancesCount: clampedCount,
      });
    },
    [appConfig, appConfigPath, saveAppConfig]
  );

  const detectGamePath = useCallback(async () => {
    const gamePath = await findGamePath();

    if (gamePath) {
      await setGamePath(gamePath, { showSuccessToast: false });
    }

    return gamePath;
  }, [findGamePath, setGamePath]);

  const installMod = useCallback(
    async (
      manifest: Manifest,
      variation: ModManifestVariation | null,
      sourceConfig: AppConfig,
      onProgress: OnProgressFn,
      options: InstallModOptions = {}
    ): Promise<AppConfig> => {
      const dependencyChain = options.dependencyChain ?? new Set<string>();
      const showSuccessToast = options.showSuccessToast ?? true;
      let nextConfig = cloneConfig(sourceConfig);

      if (isNexusModsBuild && isNamsModManifest(manifest)) {
        throw new Error("Cosmetic mods cannot be installed in Nexus Mods builds.");
      }

      if (dependencyChain.has(manifest.id)) {
        throw new Error(`Circular mod dependency detected for ${manifest.id}`);
      }

      dependencyChain.add(manifest.id);

      if (isLauncherManifest(manifest)) {
        try {
          if (await hasCurrentLauncherVersion(manifest, nextConfig)) {
            console.log("[INSTALL MOD] launcher already current: ", manifest.id);
            dependencyChain.delete(manifest.id);
            return nextConfig;
          }
        } catch (error) {
          console.log("[INSTALL MOD] launcher version check error", error);
        }
      }

      try {
        if (isNamsModManifest(manifest)) {
          for (const requiredModId of manifest.required_mods ?? []) {
            if (
              nextConfig.installed.mods.some((installedMod) => installedMod.id === requiredModId)
            ) {
              continue;
            }

            const requiredManifest = getManifestById(requiredModId);

            if (!requiredManifest) {
              throw new Error(`Required mod not found: ${requiredModId}`);
            }

            const requiredVariation = isClassicModManifest(requiredManifest)
              ? (requiredManifest.variations.find((item) => item.default) ??
                requiredManifest.variations[0] ??
                null)
              : null;

            nextConfig = await installMod(
              requiredManifest,
              requiredVariation,
              nextConfig,
              onProgress,
              {
                dependencyChain,
                showSuccessToast: false,
              }
            );
          }
        }
      } catch (error) {
        console.log("[INSTALL MOD] dependency error", error);
        if (showSuccessToast) {
          toast.error("Could not install required mods");
        }
        dependencyChain.delete(manifest.id);
        throw error;
      }

      const targetDirectory = isClassicModManifest(manifest)
        ? requirePath(modsPath, "Mods path")
        : requirePath(appDataPath, "App data path");
      const configPath = requirePath(appConfigPath, "App config path");
      const selectedVariation = isClassicModManifest(manifest)
        ? requireVariation(manifest, variation)
        : null;
      const releaseUrl = getReleaseUrl(manifest, selectedVariation);
      const downloadUrl = getDownloadUrl(manifest, selectedVariation);
      const release = isNexusModsBuild
        ? await fetchBundledRelease(manifest.id)
        : await fetchRelease(releaseUrl);
      const filePath = isNamsModManifest(manifest)
        ? await resolve(targetDirectory, DOWNLOADS_FOLDER, `${manifest.id}.zip`)
        : await resolve(targetDirectory, manifest.file);
      const namsModDirectory = isNamsModManifest(manifest)
        ? await getNamsModsPath(nextConfig.gamePath, manifest.folder)
        : null;

      console.log("[INSTALL MOD] manifest: ", manifest);
      console.log("[INSTALL MOD] config: ", nextConfig);
      console.log("[INSTALL MOD] type: ", manifest.type);
      console.log("[INSTALL MOD] release: ", release);
      console.log("[INSTALL MOD] file path: ", filePath);

      onProgress(0, null, null);
      await delay(isNexusModsBuild ? 150 : 500);

      if (isNexusModsBuild) {
        console.log("[INSTALL MOD] copying bundled resource: ", manifest.id);
        await installBundledModFile(manifest.id, filePath);
        onProgress(100, null, null);
      } else {
        console.log("[INSTALL MOD] start download: ", downloadUrl);
        await downloadFile(filePath, downloadUrl, onProgress);
      }

      await delay(isNexusModsBuild ? 150 : 500);
      onProgress(null, null, null);

      try {
        console.log("[INSTALL MOD] complete download");
        console.log("[INSTALL MOD] start install");

        if (namsModDirectory) {
          await remove(namsModDirectory);
          await extractZip(filePath, namsModDirectory);
          await remove(filePath);
        }

        if (isClassicModManifest(manifest) || isNamsModManifest(manifest)) {
          nextConfig = {
            ...nextConfig,
            installed: {
              launchers: nextConfig.installed.launchers,
              mods: [
                ...nextConfig.installed.mods.filter(
                  (installedMod) => installedMod.id !== manifest.id
                ),
                {
                  id: manifest.id,
                  variation: selectedVariation?.id ?? null,
                  version: release.version,
                },
              ],
            },
          };

          await saveAppConfig(configPath, nextConfig);
        }

        if (isLauncherManifest(manifest)) {
          nextConfig = {
            ...nextConfig,
            installed: {
              mods: nextConfig.installed.mods,
              launchers: [
                ...nextConfig.installed.launchers.filter(
                  (installedMod) => installedMod.id !== manifest.id
                ),
                {
                  id: manifest.id,
                  variation: null,
                  version: release.version,
                },
              ],
            },
          };

          await saveAppConfig(configPath, nextConfig);
        }

        if (isClassicModManifest(manifest) && selectedVariation?.launcher) {
          const launcher = getLauncherById(selectedVariation.launcher);

          if (launcher) {
            nextConfig = await installMod(launcher, null, nextConfig, onProgress, {
              dependencyChain,
              showSuccessToast: false,
            });
          }
        }

        if (isNamsModManifest(manifest) && manifest.launcher) {
          const launcher = getLauncherById(manifest.launcher);

          if (launcher) {
            nextConfig = await installMod(launcher, null, nextConfig, onProgress, {
              dependencyChain,
              showSuccessToast: false,
            });
          }
        }

        if (showSuccessToast && !manifest.id.includes("launcher")) {
          toast.success("Mod installed successfully");
        }

        console.log("[INSTALL MOD] complete install");
      } catch (error) {
        console.log("[INSTALL MOD] error", error);
        if (showSuccessToast) {
          toast.error("Could not install mod");
        }
        throw error;
      } finally {
        dependencyChain.delete(manifest.id);
      }

      return nextConfig;
    },
    [appConfigPath, appDataPath, getManifestById, getLauncherById, modsPath, saveAppConfig]
  );

  const updateMod = useCallback(
    async (
      manifest: Manifest,
      variation: ModManifestVariation | null,
      shouldUpdateLauncher: boolean,
      onProgress: OnProgressFn
    ) => {
      if (isNexusModsBuild && isNamsModManifest(manifest)) {
        throw new Error("Cosmetic mods cannot be updated in Nexus Mods builds.");
      }

      if (isLauncherManifest(manifest)) {
        try {
          if (await hasCurrentLauncherVersion(manifest, appConfig)) {
            console.log("[UPDATE MOD] launcher already current: ", manifest.id);
            return;
          }
        } catch (error) {
          console.log("[UPDATE MOD] launcher version check error", error);
        }
      }

      const targetDirectory = isClassicModManifest(manifest)
        ? requirePath(modsPath, "Mods path")
        : requirePath(appDataPath, "App data path");
      const configPath = requirePath(appConfigPath, "App config path");
      const selectedVariation = isClassicModManifest(manifest)
        ? requireVariation(manifest, variation)
        : null;
      const releaseUrl = getReleaseUrl(manifest, selectedVariation);
      const downloadUrl = getDownloadUrl(manifest, selectedVariation);
      const release = isNexusModsBuild
        ? await fetchBundledRelease(manifest.id)
        : await fetchRelease(releaseUrl);
      const filePath = isNamsModManifest(manifest)
        ? await resolve(targetDirectory, DOWNLOADS_FOLDER, `${manifest.id}.zip`)
        : await resolve(targetDirectory, manifest.file);
      const namsModDirectory = isNamsModManifest(manifest)
        ? await getNamsModsPath(appConfig.gamePath, manifest.folder)
        : null;
      let nextConfig = cloneConfig(appConfig);

      console.log("[UPDATE MOD] manifest: ", manifest);
      console.log("[UPDATE MOD] config: ", appConfig);
      console.log("[UPDATE MOD] type: ", manifest.type);
      console.log("[UPDATE MOD] release: ", release);
      console.log("[UPDATE MOD] file path: ", filePath);

      onProgress(0, null, null);
      await delay(isNexusModsBuild ? 150 : 500);

      if (isNexusModsBuild) {
        console.log("[UPDATE MOD] copying bundled resource: ", manifest.id);
        await installBundledModFile(manifest.id, filePath);
        onProgress(100, null, null);
      } else {
        console.log("[UPDATE MOD] start download: ", downloadUrl);
        await downloadFile(filePath, downloadUrl, onProgress);
      }

      await delay(isNexusModsBuild ? 150 : 500);
      onProgress(null, null, null);

      try {
        console.log("[UPDATE MOD] complete download");
        console.log("[UPDATE MOD] start install");

        if (namsModDirectory) {
          await remove(namsModDirectory);
          await extractZip(filePath, namsModDirectory);
          await remove(filePath);
        }

        if (isClassicModManifest(manifest) || isNamsModManifest(manifest)) {
          nextConfig = {
            ...nextConfig,
            installed: {
              launchers: appConfig.installed.launchers,
              mods: appConfig.installed.mods.map((installedMod) =>
                installedMod.id === manifest.id
                  ? {
                      ...installedMod,
                      version: release.version,
                      variation: selectedVariation?.id ?? null,
                    }
                  : installedMod
              ),
            },
          };
        }

        if (isLauncherManifest(manifest)) {
          nextConfig = {
            ...nextConfig,
            installed: {
              launchers: appConfig.installed.launchers.map((installedMod) =>
                installedMod.id === manifest.id
                  ? { ...installedMod, version: release.version, variation: null }
                  : installedMod
              ),
              mods: nextConfig.installed.mods,
            },
          };
        }

        await saveAppConfig(configPath, nextConfig);

        if (isClassicModManifest(manifest) && selectedVariation?.launcher && shouldUpdateLauncher) {
          const launcher = getLauncherById(selectedVariation.launcher);

          if (launcher) {
            nextConfig = await installMod(launcher, null, nextConfig, onProgress);
          }
        }

        if (isNamsModManifest(manifest) && manifest.launcher && shouldUpdateLauncher) {
          const launcher = getLauncherById(manifest.launcher);

          if (launcher) {
            nextConfig = await installMod(launcher, null, nextConfig, onProgress);
          }
        }

        if (!manifest.id.includes("launcher")) {
          toast.success("Mod updated successfully");
        }
      } catch (error) {
        console.log("[UPDATE MOD] error", error);
        throw error;
      }

      console.log("[UPDATE MOD] complete install");
    },
    [appConfig, appConfigPath, appDataPath, getLauncherById, installMod, modsPath, saveAppConfig]
  );

  const uninstallMod = useCallback(
    async (manifest: Manifest, variation: ModManifestVariation | null, sourceConfig: AppConfig) => {
      const targetDirectory = isClassicModManifest(manifest)
        ? requirePath(modsPath, "Mods path")
        : requirePath(appDataPath, "App data path");
      const configPath = requirePath(appConfigPath, "App config path");
      const fileToRemove = isNamsModManifest(manifest)
        ? await getNamsModsPath(sourceConfig.gamePath, manifest.folder)
        : await resolve(targetDirectory, manifest.file);
      const launcherId = isClassicModManifest(manifest)
        ? variation?.launcher
        : isNamsModManifest(manifest)
          ? manifest.launcher
          : null;
      let nextConfig = cloneConfig(sourceConfig);

      console.log("[UNINSTALL MOD] manifest: ", manifest);
      console.log("[UNINSTALL MOD] config: ", sourceConfig);
      console.log("[UNINSTALL MOD] type: ", manifest.type);
      console.log("[UNINSTALL MOD] launcher: ", launcherId);
      console.log("[UNINSTALL MOD] fileToRemove path: ", fileToRemove);
      console.log("[UNINSTALL MOD] start uninstall");

      try {
        await remove(fileToRemove);

        if (isClassicModManifest(manifest) || isNamsModManifest(manifest)) {
          const remainingMods = nextConfig.installed.mods.filter(
            (installedMod) => installedMod.id !== manifest.id
          );
          const shouldLeaveCosmeticModTab =
            isNexusModsBuild &&
            isNamsModManifest(manifest) &&
            nextConfig.currentTab === `mod-${manifest.id}`;

          nextConfig = {
            ...nextConfig,
            currentTab: shouldLeaveCosmeticModTab
              ? remainingMods.length
                ? "library"
                : "browse"
              : nextConfig.currentTab,
            installed: {
              launchers: nextConfig.installed.launchers,
              mods: remainingMods,
            },
          };
        }

        if (isLauncherManifest(manifest)) {
          nextConfig = {
            ...nextConfig,
            installed: {
              mods: nextConfig.installed.mods,
              launchers: nextConfig.installed.launchers.filter(
                (installedMod) => installedMod.id !== manifest.id
              ),
            },
          };
        }

        await saveAppConfig(configPath, nextConfig);

        if (launcherId) {
          const otherInstalledModsWithLauncher = manifests
            .filter((m) =>
              sourceConfig.installed.mods.find((installedMod) => installedMod.id === m.id)
            )
            .filter(
              (m) =>
                m.id !== manifest.id &&
                (isClassicModManifest(m)
                  ? m.variations.some(
                      (manifestVariation) => manifestVariation.launcher === launcherId
                    )
                  : m.launcher === launcherId)
            );

          console.log("otherInstalledModsWithLauncher", otherInstalledModsWithLauncher);

          if (!otherInstalledModsWithLauncher.length) {
            const launcher = getLauncherById(launcherId);

            if (launcher) {
              await uninstallMod(launcher, variation, nextConfig);
            }
          }
        }

        if (!manifest.id.includes("launcher")) {
          toast.success("Mod uninstalled successfully");
        }
      } catch (error) {
        console.log("[UNINSTALL MOD] error", error);
        throw error;
      }

      console.log("[UNINSTALL MOD] complete uninstall");
    },
    [appConfigPath, appDataPath, getLauncherById, manifests, modsPath, saveAppConfig]
  );

  const checkChecksumMod = useCallback(
    async (mod: Manifest) => {
      if (isClassicModManifest(mod)) {
        const filePath = await resolve(requirePath(modsPath, "Mods path"), mod.file);

        console.log("[CHECK CHECKSUM MOD] file path: ", filePath);
        console.log("[CHECK CHECKSUM MOD] start");
        console.log("[CHECK CHECKSUM MOD] complete");
      }

      if (isNamsModManifest(mod)) {
        const filePath = await getNamsModsPath(appConfig?.gamePath, mod.folder);

        console.log("[CHECK CHECKSUM MOD] file path: ", filePath);
        console.log("[CHECK CHECKSUM MOD] start");
        console.log("[CHECK CHECKSUM MOD] complete");
      }

      return true;
    },
    [appConfig?.gamePath, modsPath]
  );

  const gamePath = useMemo(() => (appConfig ? appConfig.gamePath : null), [appConfig]);
  const winePath = useMemo(() => (appConfig ? appConfig.winePath : null), [appConfig]);
  const currentTab = appConfig?.currentTab ?? "browse";
  const [currentSubTab, setCurrentSubTab] = useState("mod");

  useEffect(() => {
    if (!init) {
      return;
    }

    void onInit();
  }, [init, onInit]);

  useEffect(() => {
    if (!init || !core.isElectron()) {
      return;
    }

    if (!gamePath && !winePath) {
      setWineAppDataPath(null);
      return;
    }

    void (async () => {
      const runtime = await findWineRuntime(gamePath, winePath);
      const nextWineAppDataPath = (await invoke("detect_wine_app_data_path", {
        gameExePath: gamePath,
        winePath,
      })) as string | null;

      setWineRuntime(runtime);
      setWineAppDataPath(nextWineAppDataPath);
    })();
  }, [gamePath, winePath, init, findWineRuntime]);

  return useMemo(
    () => ({
      currentTab,
      currentSubTab,
      appDataPath,
      appConfigPath,
      appConfig,
      modsPath,
      wineAppDataPath,
      gamePath,
      winePath,
      wineRuntime,
      wineSelection,
      initialization,
      setCurrentTab,
      setCurrentSubTab,
      setGamePath,
      setWinePath,
      refreshWineAppDataPath,
      detectWinePath,
      findWineCandidates,
      openWineSelectionModal,
      closeWineSelectionModal,
      setRunAllMods,
      setGameInstancesCount,
      detectGamePath,
      getLauncherById,
      installMod,
      updateMod,
      uninstallMod,
      checkChecksumMod,
    }),
    [
      appConfig,
      appConfigPath,
      appDataPath,
      wineAppDataPath,
      checkChecksumMod,
      closeWineSelectionModal,
      currentTab,
      currentSubTab,
      detectGamePath,
      detectWinePath,
      findWineCandidates,
      gamePath,
      winePath,
      wineSelection,
      getLauncherById,
      initialization,
      installMod,
      modsPath,
      openWineSelectionModal,
      refreshWineAppDataPath,
      setCurrentTab,
      setGamePath,
      setWinePath,
      setRunAllMods,
      setGameInstancesCount,
      uninstallMod,
      updateMod,
      wineRuntime,
    ]
  );
}

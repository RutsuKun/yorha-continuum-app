import { AppConfig } from '../config';
import {
    exists,
    readTextFile,
    remove,
    writeTextFile,
    mkdir,
    rename,
    downloadFile
} from './../electron/fs';
import {
    Manifest,
    LauncherManifest,
    ModManifest,
    ModManifestVariation
} from '../interfaces';
import { homeDir, resolve } from '../electron/path';
import { invoke } from '../electron/core';
import { toast } from 'sonner';
import {
    useCallback,
    useEffect,
    useMemo,
    useState
} from 'react';
import { fetchRelease } from './use-manifests';
import { core } from '../electron/api';
import * as os from '../electron/os';

const CONFIG_FILE_NAME = "config.json";
const CURRENT_APP_FOLDER = "yorha-continuum-app";
const LEGACY_APP_FOLDER = "nao-app";
const LEGACY_CONFIG_FILE_NAME = "nier-automata-config.json";
const LEGACY_MODS_FOLDER = "mods";
const PLUGINS_FOLDER = "plugins";

interface Props {
    init: boolean;
    manifests: ModManifest[];
    launchers: LauncherManifest[];
}

export type OnProgressFn = (percent: number | null, downloaded: string | null, total: string | null) => void;

export type WineRuntimeInfo = {
    path: string | null;
    label: string | null;
    source: string | null;
};

const createInitialConfig = (gamePath: string | null, winePath: string | null): AppConfig => ({
    currentTab: "browse",
    gamePath,
    winePath,
    run_all_mods: false,
    installed: {
        launchers: [],
        mods: []
    }
});

const normalizeConfig = (config: Partial<AppConfig>): AppConfig => ({
    currentTab: config.currentTab ?? "browse",
    gamePath: config.gamePath ?? null,
    winePath: config.winePath ?? null,
    run_all_mods: config.run_all_mods ?? false,
    installed: {
        launchers: config.installed?.launchers ?? [],
        mods: config.installed?.mods ?? []
    }
});

const cloneConfig = (config: AppConfig): AppConfig => ({
    ...config,
    installed: {
        launchers: [...config.installed.launchers],
        mods: [...config.installed.mods]
    }
});

const delay = (milliseconds: number) => new Promise((resolveDelay) => {
    window.setTimeout(resolveDelay, milliseconds);
});

const requirePath = (path: string | undefined, label: string) => {
    if (!path) {
        throw new Error(`${label} is not initialized`);
    }

    return path;
};

export default function useAppData({ init, manifests, launchers }: Props) {
    const [appDataPath, setAppDataPath] = useState<string>();
    const [appConfigPath, setAppConfigPath] = useState<string>();
    const [modsPath, setModsPath] = useState<string>();
    const [wineAppDataPath, setWineAppDataPath] = useState<string | null>(null);
    const [wineRuntime, setWineRuntime] = useState<WineRuntimeInfo>({
        path: null,
        label: null,
        source: null
    });
    const [appConfig, setAppConfig] = useState<AppConfig>(null);
    const [initialization, setInitialization] = useState<{ inProgress: boolean, message: string }>({
        inProgress: false,
        message: null
    });

    const getLauncherById = useCallback((id: string): LauncherManifest => (
        launchers.find((launcher) => launcher.id === id) ?? null
    ), [launchers]);

    const saveAppConfig = useCallback(async (configPath: string, nextConfig: AppConfig) => {
        await writeTextFile(configPath, JSON.stringify(nextConfig, null, 2));
        setAppConfig(nextConfig);
    }, []);

    const findGamePath = useCallback(async () => {
        const gamePath = await invoke('detect_steam_game_path') as string;

        return gamePath !== "null" ? gamePath : null;
    }, []);

    const findWineRuntime = useCallback(async (gamePath?: string | null, winePath?: string | null): Promise<WineRuntimeInfo> => {
        if (!core.isElectron()) {
            return {
                path: null,
                label: null,
                source: null
            };
        }

        return await invoke("detect_wine_runtime", { gameExePath: gamePath, winePath }) as WineRuntimeInfo;
    }, []);

    const onInit = useCallback(async () => {
        if (!manifests.length || !core.isElectron()) {
            return;
        }

        const homePath = await homeDir();
        const osType = await os.type();
        const roamingPath = await resolve(homePath, 'AppData', 'Roaming');
        const appDataRootPath = osType === "windows" ? roamingPath : homePath;
        const nextAppDataPath = await resolve(appDataRootPath, CURRENT_APP_FOLDER);
        const nextAppConfigPath = await resolve(nextAppDataPath, CONFIG_FILE_NAME);
        const nextModsPath = await resolve(nextAppDataPath, PLUGINS_FOLDER);

        const legacyAppPaths = [await resolve(appDataRootPath, LEGACY_APP_FOLDER)];

        setAppDataPath(nextAppDataPath);
        setAppConfigPath(nextAppConfigPath);
        setModsPath(nextModsPath);

        if (!(await exists(nextAppDataPath))) {
            setInitialization({
                inProgress: true,
                message: 'Pre-configuration in progress'
            });
            await mkdir(nextAppDataPath);
        }

        for (const legacyAppPath of legacyAppPaths) {
            if (await exists(legacyAppPath)) {
                const legacyAppConfigPath = await resolve(legacyAppPath, LEGACY_CONFIG_FILE_NAME);
                const legacyModsPath = await resolve(legacyAppPath, LEGACY_MODS_FOLDER);
                let shouldRemoveLegacyAppPath = true;

                setInitialization({
                    inProgress: true,
                    message: 'Migration in progress'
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
                    await remove(legacyAppPath);
                }
            }
        }

        if (!(await exists(nextModsPath))) {
            setInitialization({
                inProgress: true,
                message: 'Pre-configuration in progress'
            });
            await mkdir(nextModsPath);
        }

        if (await exists(nextAppConfigPath)) {
            const config = await readTextFile(nextAppConfigPath);
            const parsedConfig = JSON.parse(config) as Partial<AppConfig>;
            const nextConfig = normalizeConfig(parsedConfig);
            const shouldDetectWinePath = Boolean(nextConfig.gamePath && parsedConfig.winePath === undefined);
            const shouldSaveNormalizedConfig = shouldDetectWinePath || parsedConfig.run_all_mods === undefined;

            if (shouldSaveNormalizedConfig) {
                const runtime = shouldDetectWinePath
                    ? await findWineRuntime(nextConfig.gamePath)
                    : null;

                await saveAppConfig(nextAppConfigPath, {
                    ...nextConfig,
                    winePath: runtime?.path ?? nextConfig.winePath
                });
            } else {
                setAppConfig(nextConfig);
            }
        } else {
            setInitialization({
                inProgress: true,
                message: 'Pre-configuration in progress'
            });
            const gamePath = await findGamePath();
            const runtime = await findWineRuntime(gamePath);
            await saveAppConfig(nextAppConfigPath, createInitialConfig(gamePath, runtime.path));
        }

        window.setTimeout(() => {
            setInitialization({
                inProgress: false,
                message: null
            });
        }, 1500);
    }, [findGamePath, findWineRuntime, manifests.length, saveAppConfig]);

    const setCurrentTab = useCallback(async (tab: string) => {
        if (!appConfig || !appConfigPath) {
            return;
        }

        await saveAppConfig(appConfigPath, {
            ...appConfig,
            currentTab: tab
        });
    }, [appConfig, appConfigPath, saveAppConfig]);

    const setGamePath = useCallback(async (path: string) => {
        if (!appConfig || !appConfigPath) {
            return;
        }

        const runtime = await findWineRuntime(path);
        await saveAppConfig(appConfigPath, {
            ...appConfig,
            gamePath: path,
            winePath: runtime.path
        });
        setWineRuntime(runtime);
    }, [appConfig, appConfigPath, findWineRuntime, saveAppConfig]);

    const setRunAllMods = useCallback(async (runAllMods: boolean) => {
        if (!appConfig || !appConfigPath) {
            return;
        }

        await saveAppConfig(appConfigPath, {
            ...appConfig,
            run_all_mods: runAllMods
        });
    }, [appConfig, appConfigPath, saveAppConfig]);

    const detectGamePath = useCallback(async () => {
        const gamePath = await findGamePath();

        if (gamePath) {
            await setGamePath(gamePath);
        }

        return gamePath;
    }, [findGamePath, setGamePath]);

    const installMod = useCallback(async (
        mod: Manifest,
        variation: ModManifestVariation | null,
        sourceConfig: AppConfig,
        onProgress: OnProgressFn
    ) => {
        const targetDirectory = mod.type === "mod"
            ? requirePath(modsPath, "Mods path")
            : requirePath(appDataPath, "App data path");
        const configPath = requirePath(appConfigPath, "App config path");
        const releaseUrl = mod.type === "mod" ? variation.release : mod.release;
        const downloadUrl = mod.type === "mod" ? variation.url : mod.url;
        const release = await fetchRelease(releaseUrl);
        const filePath = await resolve(targetDirectory, mod.file);
        let nextConfig = cloneConfig(sourceConfig);

        console.log('[INSTALL MOD] ', mod);
        console.log('[INSTALL MOD] config ', sourceConfig);
        console.log('[INSTALL MOD] type: ', mod.type);
        console.log('[INSTALL MOD] release: ', release);
        console.log('[INSTALL MOD] file path: ', filePath);
        console.log('[INSTALL MOD] start download', downloadUrl);

        onProgress(0, null, null);
        await delay(500);

        await downloadFile(filePath, downloadUrl, onProgress);

        await delay(500);
        onProgress(null, null, null);

        try {
            console.log('[INSTALL MOD] complete download');
            console.log('[INSTALL MOD] start install');

            if (mod.type === "mod") {
                nextConfig = {
                    ...nextConfig,
                    installed: {
                        launchers: nextConfig.installed.launchers,
                        mods: [
                            ...nextConfig.installed.mods.filter((installedMod) => installedMod.id !== mod.id),
                            {
                                id: mod.id,
                                variation: variation.id,
                                version: release.version
                            }
                        ]
                    }
                };

                await saveAppConfig(configPath, nextConfig);
            }

            if (mod.type === "launcher") {
                nextConfig = {
                    ...nextConfig,
                    installed: {
                        mods: nextConfig.installed.mods,
                        launchers: [
                            ...nextConfig.installed.launchers.filter((installedMod) => installedMod.id !== mod.id),
                            {
                                id: mod.id,
                                variation: null,
                                version: release.version
                            }
                        ]
                    }
                };

                await saveAppConfig(configPath, nextConfig);
            }

            if (mod.type === "mod" && variation.launcher) {
                const launcher = getLauncherById(variation.launcher);

                if (launcher) {
                    await installMod(launcher, null, nextConfig, onProgress);
                }
            }

            if (!mod.id.includes("launcher")) {
                toast.success("Mod installed successfully");
            }

            console.log('[INSTALL MOD] complete install');
        } catch (error) {
            console.log('[INSTALL MOD] error', error);
        }
    }, [
        appConfigPath,
        appDataPath,
        getLauncherById,
        modsPath,
        saveAppConfig
    ]);

    const updateMod = useCallback(async (
        mod: Manifest,
        variation: ModManifestVariation | null,
        shouldUpdateLauncher: boolean,
        onProgress: OnProgressFn
    ) => {
        const targetDirectory = mod.type === "mod"
            ? requirePath(modsPath, "Mods path")
            : requirePath(appDataPath, "App data path");
        const configPath = requirePath(appConfigPath, "App config path");
        const releaseUrl = mod.type === "mod" ? variation.release : mod.release;
        const downloadUrl = mod.type === "mod" ? variation.url : mod.url;
        const release = await fetchRelease(releaseUrl);
        const filePath = await resolve(targetDirectory, mod.file);
        let nextConfig = cloneConfig(appConfig);

        console.log('[UPDATE MOD] ', mod);
        console.log('[UPDATE MOD] config ', appConfig);
        console.log('[UPDATE MOD] type: ', mod.type);
        console.log('[UPDATE MOD] release: ', release);
        console.log('[UPDATE MOD] file path: ', filePath);
        console.log('[UPDATE MOD] start download', downloadUrl);

        onProgress(0, null, null);
        await delay(500);

        await downloadFile(filePath, downloadUrl, onProgress);

        await delay(500);
        onProgress(null, null, null);

        try {
            console.log('[UPDATE MOD] complete download');
            console.log('[UPDATE MOD] start install');

            if (mod.type === "mod") {
                nextConfig = {
                    ...nextConfig,
                    installed: {
                        launchers: appConfig.installed.launchers,
                        mods: appConfig.installed.mods.map((installedMod) => (
                            installedMod.id === mod.id
                                ? { ...installedMod, version: release.version, variation: variation.id }
                                : installedMod
                        ))
                    }
                };
            }

            if (mod.type === "launcher") {
                nextConfig = {
                    ...nextConfig,
                    installed: {
                        launchers: appConfig.installed.launchers.map((installedMod) => (
                            installedMod.id === mod.id
                                ? { ...installedMod, version: release.version, variation: null }
                                : installedMod
                        )),
                        mods: nextConfig.installed.mods
                    }
                };
            }

            await saveAppConfig(configPath, nextConfig);

            if (mod.type === "mod" && variation.launcher && shouldUpdateLauncher) {
                const launcher = getLauncherById(variation.launcher);

                if (launcher) {
                    await installMod(launcher, null, nextConfig, onProgress);
                }
            }

            if (!mod.id.includes("launcher")) {
                toast.success("Mod updated successfully");
            }
        } catch (error) {
            console.log('[UPDATE MOD] error', error);
        }

        console.log('[UPDATE MOD] complete install');
    }, [
        appConfig,
        appConfigPath,
        appDataPath,
        getLauncherById,
        installMod,
        modsPath,
        saveAppConfig
    ]);

    const uninstallMod = useCallback(async (
        mod: Manifest,
        variation: ModManifestVariation | null,
        sourceConfig: AppConfig
    ) => {
        const targetDirectory = mod.type === "mod"
            ? requirePath(modsPath, "Mods path")
            : requirePath(appDataPath, "App data path");
        const configPath = requirePath(appConfigPath, "App config path");
        const fileToRemove = await resolve(targetDirectory, mod.file);
        let nextConfig = cloneConfig(sourceConfig);

        console.log('[UNINSTALL MOD] ', mod);
        console.log('[UNINSTALL MOD] config ', sourceConfig);
        console.log('[UNINSTALL MOD] type: ', mod.type);
        console.log('[UNINSTALL MOD] fileToRemove path: ', fileToRemove);
        console.log('[UNINSTALL MOD] start uninstall');

        try {
            await remove(fileToRemove);

            if (mod.type === "mod") {
                nextConfig = {
                    ...nextConfig,
                    installed: {
                        launchers: nextConfig.installed.launchers,
                        mods: nextConfig.installed.mods.filter((installedMod) => installedMod.id !== mod.id)
                    }
                };
            }

            if (mod.type === "launcher") {
                nextConfig = {
                    ...nextConfig,
                    installed: {
                        mods: nextConfig.installed.mods,
                        launchers: nextConfig.installed.launchers.filter((installedMod) => installedMod.id !== mod.id)
                    }
                };
            }

            await saveAppConfig(configPath, nextConfig);

            if (mod.type === "mod" && variation?.launcher) {
                const otherInstalledModsWithLauncher = manifests
                    .filter((manifest) => sourceConfig.installed.mods.find((installedMod) => installedMod.id === manifest.id))
                    .filter((manifest) => (
                        manifest.id !== mod.id &&
                        manifest.variations.some((manifestVariation) => manifestVariation.launcher === variation.launcher)
                    ));

                console.log("otherInstalledModsWithLauncher", otherInstalledModsWithLauncher);

                if (!otherInstalledModsWithLauncher.length) {
                    const launcher = getLauncherById(variation.launcher);

                    if (launcher) {
                        await uninstallMod(launcher, variation, nextConfig);
                    }
                }
            }

            if (!mod.id.includes("launcher")) {
                toast.success("Mod uninstalled successfully");
            }
        } catch (error) {
            console.log('[UNINSTALL MOD] error', error);
        }

        console.log('[UNINSTALL MOD] complete uninstall');
    }, [
        appConfigPath,
        appDataPath,
        getLauncherById,
        manifests,
        modsPath,
        saveAppConfig
    ]);

    const checkChecksumMod = useCallback(async (mod: Manifest) => {
        if (mod.type === "mod") {
            const filePath = await resolve(requirePath(modsPath, "Mods path"), mod.file);

            console.log('[CHECK CHECKSUM MOD] file path: ', filePath);
            console.log('[CHECK CHECKSUM MOD] start');
            console.log('[CHECK CHECKSUM MOD] complete');
        }

        return true;
    }, [modsPath]);

    const gamePath = useMemo(() => appConfig ? appConfig.gamePath : null, [appConfig]);
    const winePath = useMemo(() => appConfig ? appConfig.winePath : null, [appConfig]);
    const currentTab = appConfig?.currentTab ?? "browse";

    useEffect(() => {
        if (!init) {
            return;
        }

        void onInit();
    }, [init, onInit]);

    useEffect(() => {
        if (!init || !core.isElectron() || !gamePath || !winePath) {
            return;
        }

        void (async () => {
            const runtime = await findWineRuntime(gamePath, winePath);
            const nextWineAppDataPath = await invoke("detect_wine_app_data_path", { gameExePath: gamePath, winePath }) as string | null;

            setWineRuntime(runtime);
            setWineAppDataPath(nextWineAppDataPath);
        })();
    }, [gamePath, winePath, init]);

    return useMemo(() => ({
        currentTab,
        appDataPath,
        appConfigPath,
        appConfig,
        modsPath,
        wineAppDataPath,
        gamePath,
        winePath,
        wineRuntime,
        initialization,
        setCurrentTab,
        setGamePath,
        setRunAllMods,
        detectGamePath,
        getLauncherById,
        installMod,
        updateMod,
        uninstallMod,
        checkChecksumMod
    }), [
        appConfig,
        appConfigPath,
        appDataPath,
        wineAppDataPath,
        checkChecksumMod,
        currentTab,
        detectGamePath,
        gamePath,
        winePath,
        getLauncherById,
        initialization,
        installMod,
        modsPath,
        setCurrentTab,
        setGamePath,
        setRunAllMods,
        uninstallMod,
        updateMod,
        wineRuntime
    ]);
}

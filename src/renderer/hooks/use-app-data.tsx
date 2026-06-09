import { AppConfig } from '../config';
import {
    exists,
    readTextFile,
    remove,
    writeFile,
    writeTextFile,
    mkdir,
    rename
} from './../tauri-compat/plugin-fs';
import {
    Manifest,
    LauncherManifest,
    ModManifest,
    ModManifestVariation
} from '../interfaces';
import { homeDir, resolve } from '../tauri-compat/path';
import { invoke } from '../tauri-compat/core';
import { toast } from 'sonner';
import {
    useCallback,
    useEffect,
    useMemo,
    useState
} from 'react';
import { fetchRelease } from './use-manifests';
import { core } from '../tauri-compat/api';
import { withFreshReleaseRequest } from '../utils/release-fetch';

const CONFIG_FILE_NAME = "config.json";
const CURRENT_APP_FOLDER = "yorha-continuum-app";
const LEGACY_APP_FOLDER = "nao-app";
const LEGACY_CONFIG_FILE_NAME = "nier-automata-config.json";
const LEGACY_MODS_FOLDER = "mods";
const PLUGINS_FOLDER = "plugins";
const DOWNLOAD_PROGRESS_INTERVAL = 150;

interface Props {
    init: boolean;
    manifests: ModManifest[];
    launchers: LauncherManifest[];
}

export type OnProgressFn = (percent: number | null, downloaded: string | null, total: string | null) => void;

const createInitialConfig = (gamePath: string | null): AppConfig => ({
    currentTab: "browse",
    gamePath,
    installed: {
        launchers: [],
        mods: []
    }
});

const normalizeConfig = (config: Partial<AppConfig>): AppConfig => ({
    currentTab: config.currentTab ?? "browse",
    gamePath: config.gamePath ?? null,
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

const formatBytes = (bytes: number) => {
    if (bytes === 0) {
        return "0 B";
    }

    const unit = 1024;
    const sizes = ["B", "KB", "MB", "GB", "TB"];
    const index = Math.floor(Math.log(bytes) / Math.log(unit));

    return `${parseFloat((bytes / Math.pow(unit, index)).toFixed(2))} ${sizes[index]}`;
};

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

    const onInit = useCallback(async () => {
        if (!manifests.length || !core.isTauri()) {
            return;
        }

        const homePath = await homeDir();
        const roamingPath = await resolve(homePath, 'AppData', 'Roaming');
        const nextAppDataPath = await resolve(roamingPath, CURRENT_APP_FOLDER);
        const nextAppConfigPath = await resolve(nextAppDataPath, CONFIG_FILE_NAME);
        const nextModsPath = await resolve(nextAppDataPath, PLUGINS_FOLDER);

        const legacyAppPath = await resolve(roamingPath, LEGACY_APP_FOLDER);
        const legacyAppConfigPath = await resolve(legacyAppPath, LEGACY_CONFIG_FILE_NAME);
        const legacyModsPath = await resolve(legacyAppPath, LEGACY_MODS_FOLDER);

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

        if (await exists(legacyAppPath)) {
            setInitialization({
                inProgress: true,
                message: 'Migration in progress'
            });

            if (await exists(legacyAppConfigPath)) {
                await rename(legacyAppConfigPath, nextAppConfigPath);
            }

            if (await exists(legacyModsPath)) {
                await rename(legacyModsPath, nextModsPath);
            }

            await remove(legacyAppPath);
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
            setAppConfig(normalizeConfig(JSON.parse(config)));
        } else {
            setInitialization({
                inProgress: true,
                message: 'Pre-configuration in progress'
            });
            await saveAppConfig(nextAppConfigPath, createInitialConfig(await findGamePath()));
        }

        window.setTimeout(() => {
            setInitialization({
                inProgress: false,
                message: null
            });
        }, 1500);
    }, [findGamePath, manifests.length, saveAppConfig]);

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

        await saveAppConfig(appConfigPath, {
            ...appConfig,
            gamePath: path
        });
    }, [appConfig, appConfigPath, saveAppConfig]);

    const detectGamePath = useCallback(async () => {
        const gamePath = await findGamePath();

        if (gamePath) {
            await setGamePath(gamePath);
        }

        return gamePath;
    }, [findGamePath, setGamePath]);

    const downloadWithProgress = useCallback(async (url: string, onProgress: OnProgressFn) => {
        const [requestUrl, requestInit] = withFreshReleaseRequest(url);
        const response = await fetch(requestUrl, requestInit);

        if (!response.ok) {
            throw new Error(`Download error: ${response.status} ${response.statusText}`);
        }

        const contentLength = response.headers.get("Content-Length");
        if (!contentLength) {
            console.warn("Content-Length is missing, download progress will be approximate.");
        }

        const total = contentLength ? parseInt(contentLength, 10) : 0;
        const reader = response.body.getReader();
        const chunks: BlobPart[] = [];

        let loaded = 0;
        let lastUpdate = 0;

        while (true) {
            const { done, value } = await reader.read();

            if (done) {
                break;
            }

            chunks.push(new Uint8Array(value));
            loaded += value.length;

            const now = performance.now();
            if (now - lastUpdate >= DOWNLOAD_PROGRESS_INTERVAL) {
                lastUpdate = now;
                onProgress(
                    total ? (loaded / total) * 100 : 0,
                    formatBytes(loaded),
                    total ? formatBytes(total) : "Unknown size"
                );
            }
        }

        if (total) {
            onProgress(100, formatBytes(loaded), formatBytes(total));
        }

        return new Blob(chunks);
    }, []);

    const saveFile = useCallback(async (filePath: string, blob: Blob) => {
        const data = await blob.arrayBuffer();
        await writeFile(filePath, new Uint8Array(data));
    }, []);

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

        const response = await downloadWithProgress(downloadUrl, onProgress);

        await delay(500);
        onProgress(null, null, null);

        try {
            console.log('[INSTALL MOD] complete download');
            console.log('[INSTALL MOD] start install');

            await saveFile(filePath, response);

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
        downloadWithProgress,
        getLauncherById,
        modsPath,
        saveAppConfig,
        saveFile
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

        const response = await downloadWithProgress(downloadUrl, onProgress);

        await delay(500);
        onProgress(null, null, null);

        try {
            console.log('[UPDATE MOD] complete download');
            console.log('[UPDATE MOD] start install');

            await saveFile(filePath, response);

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
        downloadWithProgress,
        getLauncherById,
        installMod,
        modsPath,
        saveAppConfig,
        saveFile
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
    const currentTab = appConfig?.currentTab ?? "browse";

    useEffect(() => {
        if (!init) {
            return;
        }

        void onInit();
    }, [init, onInit]);

    return useMemo(() => ({
        currentTab,
        appDataPath,
        appConfigPath,
        appConfig,
        modsPath,
        gamePath,
        initialization,
        setCurrentTab,
        setGamePath,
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
        checkChecksumMod,
        currentTab,
        detectGamePath,
        gamePath,
        getLauncherById,
        initialization,
        installMod,
        modsPath,
        setCurrentTab,
        setGamePath,
        uninstallMod,
        updateMod
    ]);
}

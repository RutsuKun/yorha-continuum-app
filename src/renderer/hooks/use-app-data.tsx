import { AppConfig, InstalledMod } from '../config';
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

interface Props {
    init: boolean;
    manifests: ModManifest[];
    launchers: LauncherManifest[];
}

export type OnProgressFn = (percent: number, downloaded: string, total: string) => void;


export default function useAppData({ init, manifests, launchers }: Props) {
    const [appDataPath, setAppDataPath] = useState<string>();
    const [appConfigPath, setAppConfigPath] = useState<string>();
    const [modsPath, setModsPath] = useState<string>();
    const [appConfig, setAppConfig] = useState<AppConfig>(null);

    const [initialization, setInitialization] = useState<{ inProgress: boolean, message: string }>({
        inProgress: false,
        message: null
    });

    const getLauncherById = useCallback((id: string): LauncherManifest => launchers.length ? launchers.find((m) => m.id === id) : null, [launchers]);

    const saveAppConfig = async (appConfigPath: string, appConfig: AppConfig) => {
        await writeTextFile(appConfigPath, JSON.stringify(appConfig, null, 2))
        setAppConfig(() => appConfig);
    }

    const onInit = async () => {
        if (!manifests.length || !core.isTauri()) {
            return;
        }

        const homePath = await homeDir();

        const roamingPath = await resolve(homePath, 'AppData', 'Roaming');
        const appPath = await resolve(roamingPath, "yorha-continuum-app");
        const _appConfigPath = await resolve(appPath, `config.json`);
        const pluginsPath = await resolve(appPath, 'plugins');

        const legacyAppPath = await resolve(roamingPath, "nao-app");
        const legacyAppConfigPath = await resolve(legacyAppPath, `nier-automata-config.json`);
        const legacyModsPath = await resolve(legacyAppPath, 'mods');
        const legacyModLoadersPath = await resolve(legacyAppPath, `nier-automata-mod-loaders`);
        const legacyLaunchNierPath = await resolve(legacyAppPath, `launch_nier.exe`);

        setAppDataPath(appPath);
        setAppConfigPath(_appConfigPath);
        setModsPath(pluginsPath);

        const existsAppPath = await exists(appPath);
        const existsLegacyAppPath = await exists(legacyAppPath);
        const existsLegacyModLoadersPath = await exists(legacyModLoadersPath);
        const existsLegacyLaunchNierPath = await exists(legacyLaunchNierPath);
        const existsLegacyAppConfigPath = await exists(legacyAppConfigPath);
        const existsLegacyModsPath = await exists(legacyModsPath);

        const existsPluginsPath = await exists(pluginsPath);
        const existsAppConfigPath = await exists(_appConfigPath);

        if (!existsAppPath) {
            // legacy mod loader path migration
            if (existsLegacyModLoadersPath) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Migration in progress'
                }));
                await remove(legacyModLoadersPath);
            }

            // legacy mod loader path migration
            if (existsLegacyLaunchNierPath) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Migration in progress'
                }));
                await remove(legacyLaunchNierPath);
            }

            // legacy config path migration
            if (existsLegacyAppConfigPath) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Migration in progress'
                }));
                await rename(legacyAppConfigPath, _appConfigPath);
            }

            // legacy mods path migration
            if (existsLegacyModsPath) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Migration in progress'
                }));
                await rename(legacyModsPath, pluginsPath);
            }

            // legacy app path migration
            if (existsLegacyAppPath) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Migration in progress'
                }));
                await rename(legacyAppPath, appPath);
            }
        }

        if(existsLegacyAppPath) {
            await remove(legacyAppPath)
        }

        if (!existsAppPath) {
            setInitialization(() => ({
                inProgress: true,
                message: 'Pre-configuration in progress'
            }));
            await mkdir(appPath);
        }

        if (!existsPluginsPath) {
            setInitialization(() => ({
                inProgress: true,
                message: 'Pre-configuration in progress'
            }));
            await mkdir(pluginsPath);
        }

        if (existsAppConfigPath) {
            const config = await readTextFile(_appConfigPath);
            const parsed: AppConfig = JSON.parse(config);
            const { currentTab, gamePath, installed } = parsed;

            setAppConfig(() => ({
                currentTab: currentTab ?? "browse",
                gamePath: gamePath ?? null,
                installed: {
                    launchers: installed && installed.launchers ? installed.launchers : [],
                    mods: installed && installed.mods ? installed.mods : [],
                }
            }));
        } else {
            setInitialization(() => ({
                inProgress: true,
                message: 'Pre-configuration in progress'
            }));
            const gamePath = await invoke('detect_steam_game_path') as string;
            const initialConfig: AppConfig = {
                currentTab: "browse",
                gamePath: gamePath !== "null" ? gamePath : null,
                installed: {
                    launchers: [],
                    mods: []
                }
            }
            await saveAppConfig(_appConfigPath, initialConfig);
        }

        setTimeout(() => {
            setInitialization(() => ({
                inProgress: false,
                message: null
            }));
        }, 1500);
    }

    const setCurrentTab = async (tab: string) => {
        const newConfig = {
            ...appConfig,
            currentTab: tab
        } as AppConfig;

        await saveAppConfig(appConfigPath, newConfig);
    }

    const setGamePath = async (path: string) => {
        const newConfig = {
            ...appConfig,
            gamePath: path
        }

        await saveAppConfig(appConfigPath, newConfig);
    }

    async function downloadWithProgress(url: string, onProgress: OnProgressFn) {
        const response = await fetch(url);

        if (!response.ok) {
            throw new Error(`Download error: ${response.status} ${response.statusText}`);
        }

        const contentLength = response.headers.get("Content-Length");
        if (!contentLength) {
            console.warn("Brak nagłówka Content-Length – nie można obliczyć progresu dokładnie.");
        }

        const total = contentLength ? parseInt(contentLength, 10) : 0;
        const reader = response.body.getReader();

        let loaded = 0;
        const chunks = [];

        const formatBytes = (bytes: number) => {
            if (bytes === 0) return "0 B";
            const k = 1024;
            const sizes = ["B", "KB", "MB", "GB", "TB"];
            const i = Math.floor(Math.log(bytes) / Math.log(k));
            return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
        };

        const THROTTLE_INTERVAL = 150; // ms
        let lastUpdate = 0;

        while (true) {
            const { done, value } = await reader.read();
            if (done) break;

            chunks.push(value);
            loaded += value.length;

            const now = performance.now();

            if (now - lastUpdate >= THROTTLE_INTERVAL) {
                lastUpdate = now;

                if (total) {
                    const percent = (loaded / total) * 100;
                    onProgress(percent, formatBytes(loaded), formatBytes(total));
                } else {
                    onProgress(0, formatBytes(loaded), "Unknown size");
                }
            }
        }

        if (total) {
            onProgress(100, formatBytes(loaded), formatBytes(total));
        }

        return new Blob(chunks);
    }

    const saveFile = async (filePath: string, blob: Blob) => {
        const data = await blob.arrayBuffer();

        const arr = new Uint8Array(data);

        return writeFile(
            filePath, // Change this to where the file should be saved
            arr
        );
    }

    const installMod = useCallback(async (mod: Manifest, variation: ModManifestVariation, appConfig: AppConfig, onProgress: OnProgressFn) => {
        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));

        const filePath = await resolve(mod.type === "mod" ? modsPath : appDataPath, mod.file);
        const releaseUrl = mod.type === "mod" ? variation.release : mod.release;
        const release = await fetchRelease(releaseUrl);

        console.log('[INSTALL MOD] ', mod);
        console.log('[INSTALL MOD] config ', appConfig);
        console.log('[INSTALL MOD] type: ', mod.type);
        console.log('[INSTALL MOD] release: ', release);

        console.log('[INSTALL MOD] file path: ', filePath);

        console.log('[INSTALL MOD] start download', mod.type === "launcher" ? mod.url : variation.url);

        onProgress(0, null, null);

        await new Promise((resolve) => {
            setTimeout(resolve, 500);
        });

        const response = await downloadWithProgress(mod.type === "launcher" ? mod.url : variation.url, onProgress);

        await new Promise((resolve) => {
            setTimeout(resolve, 500);
        });

        onProgress(null, null, null);

        try {
            console.log('[INSTALL MOD] complete download');
            console.log('[INSTALL MOD] start install');

            await saveFile(
                filePath,
                response
            );

            if (mod.type === "mod") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        launchers: newConfig.installed.launchers,
                        mods: [
                            ...newConfig.installed.mods.filter((m) => m.id !== mod.id),
                            {
                                id: mod.id,
                                variation: variation.id,
                                version: release.version
                            }
                        ]
                    }
                }

                await saveAppConfig(appConfigPath, newConfig);
            }

            if (mod.type === "launcher") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        mods: newConfig.installed.mods,
                        launchers: [
                            ...newConfig.installed.launchers.filter((m) => m.id !== mod.id),
                            {
                                id: mod.id,
                                variation: null,
                                version: release.version
                            }
                        ]
                    }
                }

                await saveAppConfig(appConfigPath, newConfig);
            }

            if (mod.type === "mod" && variation.launcher) {
                await installMod(getLauncherById(variation.launcher), null, newConfig, onProgress);
            }

            if (!mod.id.includes("launcher")) {
                toast.success("Mod installed successfully");
            }

            console.log('[INSTALL MOD] complete install');
        } catch (error) {
            console.log('[INSTALL MOD] error', error);
        }
    }, [appConfig, launchers]);

    const updateMod = async (mod: Manifest, variation: ModManifestVariation, updateLauncher: boolean, onProgress: OnProgressFn) => {
        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));
        const filePath = await resolve(mod.type === "mod" ? modsPath : appDataPath, mod.file);

        const releaseUrl = mod.type === "mod" ? variation.release : mod.release;
        const release = await fetchRelease(releaseUrl);

        console.log('[UPDATE MOD] ', mod);
        console.log('[UPDATE MOD] config ', appConfig);
        console.log('[UPDATE MOD] type: ', mod.type);
        console.log('[UPDATE MOD] release: ', release);

        console.log('[UPDATE MOD] file path: ', filePath);

        console.log('[UPDATE MOD] start download', mod.type === "launcher" ? mod.url : variation.url);

        onProgress(0, null, null);

        await new Promise((resolve) => {
            setTimeout(resolve, 500);
        });

        const response = await downloadWithProgress(mod.type === "launcher" ? mod.url : variation.url, onProgress);

        await new Promise((resolve) => {
            setTimeout(resolve, 500);
        });

        onProgress(null, null, null);

        try {
            console.log('[UPDATE MOD] complete download');
            console.log('[UPDATE MOD] start install');

            await saveFile(
                filePath,
                response
            );

            if (mod.type === "mod") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        launchers: appConfig.installed.launchers,
                        mods: JSON.parse(JSON.stringify(appConfig.installed.mods)).map((m: InstalledMod) => { if (m.id === mod.id) { m.version = release.version; m.variation = variation.id; } return m })
                    }
                }
            }

            if (mod.type === "launcher") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        launchers: JSON.parse(JSON.stringify(appConfig.installed.launchers)).map((m: InstalledMod) => { if (m.id === mod.id) { m.version = release.version; m.variation = null; } return m }),
                        mods: newConfig.installed.mods
                    }
                }

            }

            await saveAppConfig(appConfigPath, newConfig);

            if (mod.type === "mod" && variation.launcher && updateLauncher) {
                await installMod(getLauncherById(variation.launcher), null, newConfig, onProgress);
            }

            if (!mod.id.includes("launcher")) {
                toast.success("Mod updated successfully");
            }
        } catch (error) {
            console.log('[UPDATE MOD] error', error);
        }

        console.log('[UPDATE MOD] complete install');
    }

    const uninstallMod = useCallback(async (mod: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => {
        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));
        const fileToRemove = await resolve(mod.type === "mod" ? modsPath : appDataPath, mod.file);

        console.log('[UNINSTALL MOD] ', mod);
        console.log('[UNINSTALL MOD] config ', appConfig);
        console.log('[UNINSTALL MOD] type: ', mod.type);
        console.log('[UNINSTALL MOD] fileToRemove path: ', fileToRemove);
        console.log('[UNINSTALL MOD] start uninstall');

        remove(fileToRemove).then(async () => {
            if (mod.type === "mod") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        launchers: newConfig.installed.launchers,
                        mods: newConfig.installed.mods.filter((m) => m.id !== mod.id)
                    }
                }
            }

            if (mod.type === "launcher") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        mods: newConfig.installed.mods,
                        launchers: newConfig.installed.launchers.filter((m) => m.id !== mod.id)
                    }
                }
            }

            await saveAppConfig(appConfigPath, newConfig);

            if (mod.type === "mod" && variation.launcher) {
                const otherManifestsWithThatLauncher = manifests.filter((m) => appConfig.installed.mods.find((i) => i.id === m.id)).filter((m) => m.type === "mod" && m.id !== mod.id && m.variations.find((v) => v.launcher === variation.launcher));

                console.log("otherManifestsWithThatLauncher", otherManifestsWithThatLauncher);

                if (otherManifestsWithThatLauncher.length) {
                    return;
                }

                const launcher = getLauncherById(variation.launcher);

                await uninstallMod(launcher, variation, newConfig);
            }

            if (!mod.id.includes("launcher")) {
                toast.success("Mod uninstalled successfully");
            }
        }).catch((error) => {
            console.log('[UNINSTALL MOD] error', error);
        });

        console.log('[UNINSTALL MOD] complete uninstall');

    }, [appConfig, manifests, launchers])

    const checkChecksumMod = (mod: Manifest) => {
        return new Promise<boolean>(async (res) => {
            if (mod.type === "mod") {
                const filePath = await resolve(modsPath, mod.file);

                console.log('[CHECK CHECKSUM MOD] file path: ', filePath);
                console.log('[CHECK CHECKSUM MOD] start');

                // const data = await readBinaryFile(filePath)

                // const checksum = md5(data);

                console.log('[CHECK CHECKSUM MOD] complete');
                // console.log('[CHECK CHECKSUM MOD] valid ', checksum === mod.checksum);

                res(true);

                // if (checksum === mod.checksum) {
                //     res(true);
                // } else {
                //     res(false);
                // }
            }

            res(true);
        })
    }

    const gamePath = useMemo(() => appConfig ? appConfig.gamePath : null, [appConfig]);

    useEffect(() => {
        if (!init) {
            return;
        }

        onInit()
    }, [manifests]);

    return {
        currentTab: appConfig && appConfig.currentTab ? appConfig.currentTab : "browse",
        appDataPath,
        appConfigPath,
        appConfig,
        modsPath,
        gamePath,
        initialization,
        setCurrentTab,
        setGamePath,
        getLauncherById,
        installMod,
        updateMod,
        uninstallMod,
        checkChecksumMod
    }
}
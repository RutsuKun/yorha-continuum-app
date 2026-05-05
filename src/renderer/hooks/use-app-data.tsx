import { AppConfig, InstalledMod } from '../config';
import {
    exists,
    readTextFile,
    remove,
    writeFile,
    writeTextFile,
    mkdir
} from './../tauri-compat/plugin-fs';
import {
    Manifest,
    ModLoaderManifest,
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
    modLoaders: ModLoaderManifest[];
}

export type OnProgressFn = (percent: number, downloaded: string, total: string) => void;


export default function useAppData({ init, manifests, modLoaders }: Props) {
    const [appDataPath, setAppDataPath] = useState<string>();
    const [appConfigPath, setAppConfigPath] = useState<string>();
    const [modLoadersPath, setModLoadersPath] = useState<string>();
    const [modsPath, setModsPath] = useState<string>();
    const [appConfig, setAppConfig] = useState<AppConfig>(null);

    const [initialization, setInitialization] = useState<{ inProgress: boolean, message: string }>({
        inProgress: false,
        message: null
    });

    // const getManifestById = useCallback((id: string) => manifests.length ? manifests.find((m) => m.id === id) : null, [manifests]);
    const getModLoaderById = useCallback((id: string): ModLoaderManifest => modLoaders.length ? modLoaders.find((m) => m.id === id) : null, [modLoaders]);

    const saveAppConfig = async (appConfigPath: string, appConfig: AppConfig) => {
        await writeTextFile(appConfigPath, JSON.stringify(appConfig, null, 2))
        setAppConfig(() => appConfig);
    }

    const onInit = async () => {
        if (!manifests.length || !core.isTauri()) {
            return;
        }

        const homePath = await homeDir();

        const appDataPath = await resolve(homePath, 'AppData', 'Roaming');
        const appPath = await resolve(appDataPath, "nao-app");
        const _appConfigPath = await resolve(appPath, `nier-automata-config.json`);
        const _modLoadersPath = await resolve(appPath, `nier-automata-mod-loaders`);
        const _modsPath = await resolve(appPath, 'mods');

        setAppDataPath(appPath);
        setAppConfigPath(_appConfigPath);
        setModLoadersPath(_modLoadersPath);
        setModsPath(_modsPath);

        exists(appPath).then(async (exists) => {
            if (!exists) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Pre-configuration in progress'
                }));
                await mkdir(appPath);
            }
        }).catch((error) => {
            console.log('exists error', error);
        });

        exists(_modsPath).then(async (exists) => {
            if (!exists) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Pre-configuration in progress'
                }));
                await mkdir(_modsPath);
            }
        }).catch((error) => {
            console.log('exists error', error);
        });

        exists(_modLoadersPath).then(async (exists) => {
            if (!exists) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Pre-configuration in progress'
                }));
                await mkdir(_modLoadersPath);
            }
        }).catch((error) => {
            console.log('error', error);
        });

        exists(_appConfigPath).then(async (exists) => {
            if (exists) {
                const config = await readTextFile(_appConfigPath);
                setAppConfig(JSON.parse(config));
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
                        modLoaders: [],
                        mods: []
                    }
                }
                await saveAppConfig(_appConfigPath, initialConfig);
            }
        }).catch((error) => {
            console.log('exists error', error);
        });

        setTimeout(() => {
            setInitialization(() => ({
                inProgress: false,
                message: null
            }));
        }, 1500);

        // const tray = await TrayIcon.new({ tooltip: 'awesome tray tooltip' });
        // tray.setTooltip('new tooltip');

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

        const filePath = await resolve(mod.type === "mod" ? modsPath : modLoadersPath, mod.file);
        const releaseUrl = mod.type === "mod" ? variation.release : mod.release;
        const release = await fetchRelease(releaseUrl);

        console.log('[INSTALL MOD] ', mod);
        console.log('[INSTALL MOD] config ', appConfig);
        console.log('[INSTALL MOD] type: ', mod.type);
        console.log('[INSTALL MOD] release: ', release);

        console.log('[INSTALL MOD] file path: ', filePath);

        console.log('[INSTALL MOD] start download', mod.type === "mod-loader" ? mod.url : variation.url);

        onProgress(0, null, null);

        await new Promise((resolve) => {
            setTimeout(resolve, 500);
        });

        if(mod.type === "mod-loader") {
            const path = await resolve(appDataPath, mod.launch.file);
            const response = await downloadWithProgress(mod.launch.url, onProgress);
            await saveFile(
                path,
                response
            );
            onProgress(null, null, null);
        }

        const response = await downloadWithProgress(mod.type === "mod-loader" ? mod.url : variation.url, onProgress);

        await new Promise((resolve) => {
            setTimeout(resolve, 500);
        });

        onProgress(null, null, null);

        try {
            console.log('[INSTALL MOD] complete download');
            console.log('[INSTALL MOD] start install');

            await saveFile(
                filePath, // Change this to where the file should be saved
                response
            );

            if (mod.type === "mod") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        ...newConfig.installed,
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

            if (mod.type === "mod-loader") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        ...newConfig.installed,
                        modLoaders: [
                            ...newConfig.installed.modLoaders.filter((m) => m.id !== mod.id),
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

            if (mod.type === "mod" && variation.modLoader) {
                await installMod(getModLoaderById(variation.modLoader), null, newConfig, onProgress);
            }

            if (mod.id !== "nao-modloader" && mod.id !== "nao-modloader-beta") {
                toast.success("Mod installed successfully");
            }

            console.log('[INSTALL MOD] complete install');
        } catch (error) {
            console.log('[INSTALL MOD] error', error);
        }
    }, [appConfig, modLoaders]);

    const updateMod = async (mod: Manifest, variation: ModManifestVariation, updateModLoader: boolean, onProgress: OnProgressFn) => {
        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));
        const filePath = await resolve(mod.type === "mod" ? modsPath : modLoadersPath, mod.file);

        const releaseUrl = mod.type === "mod" ? variation.release : mod.release;
        const release = await fetchRelease(releaseUrl);

        console.log('[UPDATE MOD] ', mod);
        console.log('[UPDATE MOD] config ', appConfig);
        console.log('[UPDATE MOD] type: ', mod.type);
        console.log('[UPDATE MOD] release: ', release);

        console.log('[UPDATE MOD] file path: ', filePath);

        console.log('[UPDATE MOD] start download', mod.type === "mod-loader" ? mod.url : variation.url);

        onProgress(0, null, null);

        await new Promise((resolve) => {
            setTimeout(resolve, 500);
        });

        if(mod.type === "mod-loader") {
            const path = await resolve(appDataPath, mod.launch.file);
            const response = await downloadWithProgress(mod.launch.url, onProgress);
            await saveFile(
                path,
                response
            );
            onProgress(null, null, null);
        }

        const response = await downloadWithProgress(mod.type === "mod-loader" ? mod.url : variation.url, onProgress);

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
                        modLoaders: appConfig.installed.modLoaders,
                        mods: JSON.parse(JSON.stringify(appConfig.installed.mods)).map((m: InstalledMod) => { if (m.id === mod.id) { m.version = release.version; m.variation = variation.id; } return m })
                    }
                }
            }

            if (mod.type === "mod-loader") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        modLoaders: JSON.parse(JSON.stringify(appConfig.installed.modLoaders)).map((m: InstalledMod) => { if (m.id === mod.id) { m.version = release.version; m.variation = null; } return m }),
                        mods: newConfig.installed.mods
                    }
                }

            }

            await saveAppConfig(appConfigPath, newConfig);

            if (mod.type === "mod" && variation.modLoader && updateModLoader) {
                await installMod(getModLoaderById(variation.modLoader), null, newConfig, onProgress);
            }

            if (mod.id !== "nao-modloader" && mod.id !== "nao-modloader-beta") {
                toast.success("Mod updated successfully");
            }
        } catch (error) {
            console.log('[UPDATE MOD] error', error);
        }

        console.log('[UPDATE MOD] complete install');
    }

    const uninstallMod = useCallback(async (mod: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => {
        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));
        const fileToRemove = await resolve(mod.type === "mod" ? modsPath : modLoadersPath, mod.file);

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
                        ...newConfig.installed,
                        mods: newConfig.installed.mods.filter((m) => m.id !== mod.id)
                    }
                }
            }

            if (mod.type === "mod-loader") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        ...newConfig.installed,
                        modLoaders: newConfig.installed.modLoaders.filter((m) => m.id !== mod.id)
                    }
                }
            }

            await saveAppConfig(appConfigPath, newConfig);

            if (mod.type === "mod" && variation.modLoader) {
                const otherManifestsWithThatModLoader = manifests.filter((m) => appConfig.installed.mods.find((i) => i.id === m.id)).filter((m) => m.type === "mod" && m.id !== mod.id && m.variations.find((v) => v.modLoader === variation.modLoader));

                console.log("otherManifestsWithThatModLoader", otherManifestsWithThatModLoader);

                if (otherManifestsWithThatModLoader.length) {
                    return;
                }

                const modLoader = getModLoaderById(variation.modLoader);

                await uninstallMod(modLoader, variation, newConfig);
            }

            if (mod.id !== "nao-modloader" && mod.id !== "nao-modloader-beta") {
                toast.success("Mod uninstalled successfully");
            }
        }).catch((error) => {
            console.log('[UNINSTALL MOD] error', error);
        });

        console.log('[UNINSTALL MOD] complete uninstall');

    }, [appConfig, manifests, modLoaders])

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
        modLoadersPath,
        gamePath,
        initialization,
        setCurrentTab,
        setGamePath,
        getModLoaderById,
        installMod,
        updateMod,
        uninstallMod,
        checkChecksumMod
    }
}
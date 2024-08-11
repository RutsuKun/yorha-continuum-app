import { AppConfig, InstalledMod } from '../config';
import { appLocalDataDir, homeDir, resolve } from '@tauri-apps/api/path';
import {
    createDir,
    exists,
    readBinaryFile,
    readTextFile,
    removeFile,
    writeTextFile
} from '@tauri-apps/api/fs';
import { fs, invoke, notification } from '@tauri-apps/api';
import { getClient, ResponseType } from '@tauri-apps/api/http';
import { md5 } from 'js-md5';
import { ModManifest } from '../interfaces';
import { useEffect, useMemo, useState } from 'react';

interface Props {
    init: boolean;
}

export default function useAppData(props?: Props) {
    const { init } = props || { init: false };
    const [appDataPath, setAppDataPath] = useState<string>();
    const [appConfigPath, setAppConfigPath] = useState<string>();
    const [modLoaderPath, setModLoaderPath] = useState<string>();
    const [modsPath, setModsPath] = useState<string>();
    const [appConfig, setAppConfig] = useState<AppConfig>(null);

    const [manifests, setManifests] = useState<ModManifest[]>([]);
    const [initialization, setInitialization] = useState<{ inProgress: boolean, message: string }>({
        inProgress: false,
        message: null
    })
    const [modLoaderValid, setModLoaderValid] = useState(false);

    const modLoaderManifest = useMemo(() => manifests.find((m) => m.id === "mod-loader"), [manifests]);
    const modLoaderInstalled = useMemo(() => appConfig ? appConfig.installedMods.find((m) => m.id === "mod-loader") : null, [appConfig?.installedMods]);

    const saveAppConfig = async (appConfigPath: string, appConfig: AppConfig) => {
        console.log('save app config', appConfig);
        await writeTextFile(appConfigPath, JSON.stringify(appConfig, null, 2))
        setAppConfig(appConfig);
        console.log('saved app config');
    }

    const onInit = async () => {
        if (!manifests.length || !modLoaderManifest) {
            return;
        }

        const homePath = await homeDir();
        appLocalDataDir
        const appDataPath = await resolve(homePath, 'AppData', 'Roaming');
        const appPath = await resolve(appDataPath, "nao-app");
        const _appConfigPath = await resolve(appPath, "config.json");
        const _modLoaderPath = await resolve(appPath, "mod-loader.dll");
        const _modsPath = await resolve(appPath, "mods");

        setAppDataPath(appPath);
        setAppConfigPath(_appConfigPath);
        setModLoaderPath(_modLoaderPath);
        setModsPath(_modsPath);

        exists(appPath).then(async (exists) => {
            if (!exists) {
                setInitialization({
                    inProgress: true,
                    message: 'Pre-configuration in progress'
                });
                await createDir(appPath);
                console.log('app dir created');
            }
        });

        exists(_modsPath).then(async (exists) => {
            if (!exists) {
                setInitialization({
                    inProgress: true,
                    message: 'Pre-configuration in progress'
                });
                await createDir(_modsPath);
                console.log('mods dir created');
            }
        });

        exists(_appConfigPath).then(async (exists) => {
            console.log('APP CONFIG FILE exists: ', exists);
            if (appConfig) {
                return;
            }

            if (exists) {
                const config = await readTextFile(_appConfigPath);
                console.log('APP CONFIG EXISTS')
                console.log('content', JSON.parse(config));
                setAppConfig(JSON.parse(config));
            } else {
                setInitialization({
                    inProgress: true,
                    message: 'Pre-configuration in progress'
                });
                const gamePath = await invoke('detect_steam_game_path') as string;
                const initialConfig: AppConfig = {
                    gamePath: gamePath !== "null" ? gamePath : null,
                    modLoaderPath: _modLoaderPath,
                    installedMods: []
                }
                await saveAppConfig(_appConfigPath, initialConfig);

                console.log('APP CONFIG CREATED');
            }
        })

        setInitialization({
            inProgress: false,
            message: null
        });

        // const tray = await TrayIcon.new({ tooltip: 'awesome tray tooltip' });
        // tray.setTooltip('new tooltip');

    }

    const setGamePath = async (path: string) => {
        const newConfig = {
            ...appConfig,
            gamePath: path
        }

        await saveAppConfig(appConfigPath, newConfig);

        if (await notification.isPermissionGranted()) {
            notification.sendNotification({ title: 'Saved Game Path', body: 'The path ' + path + ' was set as game path', sound: "Default" })
        } else {
            notification.requestPermission().then(() => {
                notification.sendNotification({ title: 'Saved Game Path', body: 'The path ' + path + ' was set as game path', sound: "Default" })
            })
        }
    }

    const installModLoader = async () => {
        console.log('MOD LOADER MANIFEST ', modLoaderManifest);
        return installMod(modLoaderManifest);
    }

    const installMod = async (mod: ModManifest) => {
        const client = await getClient();

        const filePath = mod.id === "mod-loader" ? modLoaderPath : await resolve(modsPath, mod.file);

        console.log('[INSTALL MOD] file path: ', filePath);

        console.log('[INSTALL MOD] start download');

        const { data } = await client.get<Uint8Array>(mod.url, {
            responseType: ResponseType.Binary,
        })

        console.log('[INSTALL MOD] complete download');
        console.log('[INSTALL MOD] start install');

        await fs.writeBinaryFile(
            filePath, // Change this to where the file should be saved
            data
        );

        const newConfig: AppConfig = {
            ...appConfig,
            installedMods: [
                ...appConfig.installedMods,
                {
                    id: mod.id,
                    version: mod.version
                }
            ]
        }

        await saveAppConfig(appConfigPath, newConfig);


        if (mod.id !== "mod-loader") {
            if (await notification.isPermissionGranted()) {
                notification.sendNotification({ title: 'Mod Installed', body: 'Mod installed successfully', sound: "Default" });
            } else {
                notification.requestPermission().then(() => {
                    notification.sendNotification({ title: 'Mod Installed', body: 'Mod installed successfully', sound: "Default" });
                });
            }
        }

        console.log('[INSTALL MOD] complete install');
    }

    const updateMod = async (mod: ModManifest) => {
        const client = await getClient();
        const filePath = mod.id === "mod-loader" ? modLoaderPath : await resolve(modsPath, mod.file);

        const { data } = await client.get<Uint8Array>(mod.url, {
            responseType: ResponseType.Binary,
        })

        await fs.writeBinaryFile(
            filePath, // Change this to where the file should be saved
            data
        );

        const newConfig: AppConfig = {
            ...appConfig,
            installedMods: JSON.parse(JSON.stringify(appConfig.installedMods)).map((m: InstalledMod) => { if (m.id === mod.id) { m.version = mod.version } return m }),
        }

        await saveAppConfig(appConfigPath, newConfig);

        if (mod.id !== "mod-loader") {
            if (await notification.isPermissionGranted()) {
                notification.sendNotification({ title: 'Mod Updated', body: 'Mod updated successfully', sound: "Default" });
            } else {
                notification.requestPermission().then(() => {
                    notification.sendNotification({ title: 'Mod Updated', body: 'Mod updated successfully', sound: "Default" });
                });
            }
        }
    }

    const uninstallMod = async (mod: ModManifest) => {
        const fileToRemove = await resolve(modsPath, mod.file);

        removeFile(fileToRemove).then(async () => {
            const newConfig: AppConfig = {
                ...appConfig,
                installedMods: appConfig.installedMods.filter((m) => m.id !== mod.id)
            }

            await saveAppConfig(appConfigPath, newConfig);

            if (await notification.isPermissionGranted()) {
                notification.sendNotification({ title: 'Mod Uninstalled', body: 'Mod uninstalled successfully', sound: "Default" });
            } else {
                notification.requestPermission().then(() => {
                    notification.sendNotification({ title: 'Mod Uninstalled', body: 'Mod uninstalled successfully', sound: "Default" })
                });
            }
        })
    }

    const checkChecksumMod = (mod: ModManifest) => {
        return new Promise<boolean>(async (res) => {
            const filePath = mod.id === "mod-loader" ? modLoaderPath : await resolve(modsPath, mod.file);

            console.log('[CHECK CHECKSUM MOD] file path: ', filePath);
            console.log('[CHECK CHECKSUM MOD] start');

            const data = await readBinaryFile(filePath)

            const checksum = md5(data);

            console.log('[CHECK CHECKSUM MOD] complete');
            console.log('[CHECK CHECKSUM MOD] valid ', checksum === mod.checksum);

            if (checksum === mod.checksum) {
                res(true)
            } else {
                res(false);
            }
        })
    }

    const checkModLoader = async () => {
        if (!appConfig || !modLoaderManifest || modLoaderValid || initialization.inProgress) {
            return;
        }

        exists(modLoaderPath).then(async (exists) => {
            if (!exists) {
                setInitialization(() => ({
                    inProgress: true,
                    message: 'Installing mod loader in progress'
                }));
                await installModLoader();
                await checkChecksumMod(modLoaderManifest);
                setInitialization(() => ({
                    inProgress: false,
                    message: null
                }));
                setModLoaderValid(true);
                console.log('installed mod loader');
            }
        });

        const validChecksum = await checkChecksumMod(modLoaderManifest);

        if (!validChecksum || modLoaderInstalled && modLoaderInstalled.version !== modLoaderManifest.version) {
            console.log('Updating mod loader in progress!!!');
            setInitialization(() => ({
                inProgress: true,
                message: 'Updating mod loader in progress'
            }));
            await updateMod(modLoaderManifest);
            setInitialization(() => ({
                inProgress: false,
                message: null
            }));
        }

        console.log('end');
        setModLoaderValid(true);
        setInitialization(() => ({
            inProgress: false,
            message: null
        }));
    }

    const gamePath = useMemo(() => appConfig ? appConfig.gamePath : null, [appConfig]);

    useEffect(() => {
        if (!init) {
            return;
        }

        onInit()
    }, [manifests, modLoaderManifest, appConfig]);

    useEffect(() => {
        if (!init) {
            return;
        }

        console.log('MOD LOADER IS INSTALLED ', !!modLoaderInstalled);
        console.log('MOD LOADER MANIFEST ', modLoaderManifest);

        checkModLoader();
    }, [modLoaderManifest, !!modLoaderInstalled, initialization.inProgress]);


    return {
        appDataPath,
        appConfigPath,
        appConfig,
        modLoaderPath,
        modsPath,
        gamePath,
        initialization,
        manifests,
        setGamePath,
        setManifests,
        installMod,
        updateMod,
        uninstallMod,
        checkChecksumMod
    }
}
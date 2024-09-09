import { AppConfig, InstalledMod } from '../config';
import {
    createDir,
    exists,
    readTextFile,
    removeFile,
    writeTextFile
} from '@tauri-apps/api/fs';
import { fs, invoke, notification } from '@tauri-apps/api';
import {
    GameType,
    ModDllManifest,
    ModLoaderManifest,
    ModManifest,
    ModManifestVariation
} from '../interfaces';
import { getClient, ResponseType } from '@tauri-apps/api/http';
import { homeDir, resolve } from '@tauri-apps/api/path';
import { toast } from 'sonner';
import {
    useCallback,
    useEffect,
    useMemo,
    useState
} from 'react';

interface Props {
    init: boolean;
    gameType: GameType;
    manifests: ModManifest[];
    modLoaders: ModLoaderManifest[];
}

const isNaoApp = true;

export default function useAppData({ init, gameType, manifests, modLoaders }: Props) {
    const [appDataPath, setAppDataPath] = useState<string>();
    const [appConfigPath, setAppConfigPath] = useState<string>();
    const [modLoadersPath, setModLoadersPath] = useState<string>();
    const [modsPath, setModsPath] = useState<string>();
    const [appConfig, setAppConfig] = useState<AppConfig>(null);

    const [initialization, setInitialization] = useState<{ inProgress: boolean, message: string }>({
        inProgress: false,
        message: null
    });

    const modLoaderManifest = useMemo(() => modLoaders.find((m) => m.id === "nao-modloader"), [modLoaders]);
    const modLoaderInstalled = useMemo(() => appConfig ? appConfig.installed.modLoaders.find((m) => m.id === "nao-modloader") : null, [appConfig?.installed]);
    const getModLoaderInstalledByModManifest = useCallback((manifest: ModDllManifest) => {
        if (!appConfig) {
            return null;
        }

        return appConfig.installed.modLoaders.find((m) => m.id === manifest.requiredModLoader)
    }, [appConfig?.installed]);
    // const getManifestById = useCallback((id: string) => manifests.length ? manifests.find((m) => m.id === id) : null, [manifests]);
    const getModLoaderById = useCallback((id: string) => modLoaders.length ? modLoaders.find((m) => m.id === id) : null, [modLoaders]);

    const saveAppConfig = async (appConfigPath: string, appConfig: AppConfig) => {
        console.log('save app config', appConfig);
        await writeTextFile(appConfigPath, JSON.stringify(appConfig, null, 2))
        setAppConfig(() => appConfig);
        console.log('saved app config');
    }

    const onInit = async () => {
        if (!manifests.length || !modLoaderManifest) {
            return;
        }

        const homePath = await homeDir();

        const appDataPath = await resolve(homePath, 'AppData', 'Roaming');
        const appPath = await resolve(appDataPath, "nao-app");
        const _appConfigPath = await resolve(appPath, `${gameType}-config.json`);
        const _modLoadersPath = await resolve(appPath, `${gameType}-mod-loaders`);
        const _modsPath = await resolve(appPath, isNaoApp ? 'mods' : `${gameType}-mods`);

        setAppDataPath(appPath);
        setAppConfigPath(_appConfigPath);
        setModLoadersPath(_modLoadersPath);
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

        exists(_modLoadersPath).then(async (exists) => {
            if (!exists) {
                setInitialization({
                    inProgress: true,
                    message: 'Pre-configuration in progress'
                });
                await createDir(_modLoadersPath);
                console.log('mod loaders dir created');
            }
        });

        exists(_appConfigPath).then(async (exists) => {
            console.log('APP CONFIG FILE exists: ', exists);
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
                    installed: {
                        modLoaders: [],
                        mods: []
                    }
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

    const installMod = useCallback(async (mod: ModManifest, variation: ModManifestVariation, appConfig: AppConfig) => {
        const client = await getClient();
        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));

        console.log('[INSTALL MOD] ', mod);
        console.log('[INSTALL MOD] config ', appConfig);

        if (mod.type === "mod-dll" || mod.type === "mod-loader") {
            const filePath = await resolve(mod.type === "mod-dll" ? modsPath : modLoadersPath, mod.file);

            console.log('[INSTALL MOD] type: ', mod.type);

            console.log('[INSTALL MOD] file path: ', filePath);

            console.log('[INSTALL MOD] start download');

            const { data } = await client.get<Uint8Array>(mod.type === "mod-loader" ? mod.url : variation.url, {
                responseType: ResponseType.Binary,
            })

            console.log('[INSTALL MOD] complete download');
            console.log('[INSTALL MOD] start install');

            await fs.writeBinaryFile(
                filePath, // Change this to where the file should be saved
                data
            );

            if (mod.type === "mod-dll") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        ...newConfig.installed,
                        mods: [
                            ...newConfig.installed.mods,
                            {
                                id: mod.id,
                                variation: variation.id,
                                version: variation.version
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
                            ...newConfig.installed.modLoaders,
                            {
                                id: mod.id,
                                variation: null,
                                version: mod.version
                            }
                        ]
                    }
                }

                await saveAppConfig(appConfigPath, newConfig);
            }

            if (mod.type === "mod-dll" && mod.requiredModLoader && !modLoaderInstalled) {
                await installMod(getModLoaderById(mod.requiredModLoader), null, newConfig);
            }


            if (mod.id !== "nao-modloader") {
                toast.success("Mod installed successfully");
            }

            console.log('[INSTALL MOD] complete install');
        }

    }, [appConfig, modLoaders]);

    const updateMod = async (mod: ModManifest, variation: ModManifestVariation) => {
        const client = await getClient();
        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));

        if (mod.type === "mod-dll" || mod.type === "mod-loader") {
            const filePath = await resolve(mod.type === "mod-dll" ? modsPath : modLoadersPath, mod.file);

            const { data } = await client.get<Uint8Array>(mod.type === "mod-loader" ? mod.url : variation.url, {
                responseType: ResponseType.Binary,
            })

            await fs.writeBinaryFile(
                filePath, // Change this to where the file should be saved
                data
            );

            if (mod.type === "mod-dll") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        modLoaders: appConfig.installed.modLoaders,
                        mods: JSON.parse(JSON.stringify(appConfig.installed.mods)).map((m: InstalledMod) => { if (m.id === mod.id) { m.version = variation.version; m.variation = variation.id; } return m })
                    }
                }
            }

            if (mod.type === "mod-loader") {
                newConfig = {
                    ...newConfig,
                    installed: {
                        modLoaders: JSON.parse(JSON.stringify(appConfig.installed.modLoaders)).map((m: InstalledMod) => { if (m.id === mod.id) { m.version = mod.version; m.variation = null; } return m }),
                        mods: newConfig.installed.mods
                    }
                }

            }

            await saveAppConfig(appConfigPath, newConfig);

            if (mod.id !== "nao-modloader") {
                toast.success("Mod updated successfully");
            }
        }


    }

    const uninstallMod = useCallback(async (mod: ModManifest, appConfig: AppConfig) => {

        let newConfig: AppConfig = JSON.parse(JSON.stringify(appConfig));

        console.log('[UNINSTALL MOD] ', mod);
        console.log('[UNINSTALL MOD] config ', appConfig);

        if (mod.type === "mod-dll" || mod.type === "mod-loader") {
            const fileToRemove = await resolve(mod.type === "mod-dll" ? modsPath : modLoadersPath, mod.file);

            removeFile(fileToRemove).then(async () => {

                if (mod.type === "mod-dll") {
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

                if (mod.type === "mod-dll" && mod.requiredModLoader) {
                    const otherManifestsWithThatModLoader = manifests.filter((m) => appConfig.installed.mods.find((i) => i.id === m.id)).filter((m) => m.type === "mod-dll" && m.id !== mod.id && m.requiredModLoader === mod.requiredModLoader);

                    console.log("otherManifestsWithThatModLoader", otherManifestsWithThatModLoader);

                    if (otherManifestsWithThatModLoader.length) {
                        return;
                    }

                    await uninstallMod(getModLoaderById(mod.requiredModLoader), newConfig);
                }

                if (mod.id !== "nao-modloader") {
                    toast.success("Mod uninstalled successfully");
                }
            })
        }
    }, [appConfig, manifests, modLoaders])

    const checkUpdates = useCallback(() => {
        const modLoadersToUpdate = appConfig.installed.modLoaders.filter((m) => getModLoaderById(m.id).version !== m.version);

        console.log('>> checkUpdates')
        console.log('>> appConfig.installed.modLoaders ', appConfig.installed.modLoaders);
        console.log('>> modLoadersToUpdate ', modLoadersToUpdate);

        if (modLoadersToUpdate.length) {

            setInitialization(() => ({
                inProgress: true,
                message: 'Updating mod loader in progress'
            }));

            Promise.all(
                modLoadersToUpdate.map((m) => updateMod(getModLoaderById(m.id), null))
            ).then(() => {
                console.log('ALL MOD LOADERS UPDATED');

                setInitialization(() => ({
                    inProgress: false,
                    message: null
                }));
            });
        }

    }, [appConfig, modLoaders]);

    const checkChecksumMod = (mod: ModManifest) => {
        return new Promise<boolean>(async (res) => {
            if (mod.type === "mod-dll") {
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

    // const checkModLoader = async () => {
    //     if (!appConfig || !modLoaderManifest || modLoaderValid || initialization.inProgress) {
    //         return;
    //     }

    //     exists(modLoaderPath).then(async (exists) => {
    //         if (!exists) {
    //             setInitialization(() => ({
    //                 inProgress: true,
    //                 message: 'Installing mod loader in progress'
    //             }));
    //             await installModLoader();
    //             await checkChecksumMod(modLoaderManifest);
    //             setInitialization(() => ({
    //                 inProgress: false,
    //                 message: null
    //             }));
    //             setModLoaderValid(true);
    //             console.log('installed mod loader');
    //         }
    //     });

    //     const validChecksum = await checkChecksumMod(modLoaderManifest);

    //     if (!validChecksum || modLoaderInstalled && modLoaderManifest.type === "nao-mod" && modLoaderInstalled.version !== modLoaderManifest.version) {
    //         console.log('Updating mod loader in progress!!!');
    //         setInitialization(() => ({
    //             inProgress: true,
    //             message: 'Updating mod loader in progress'
    //         }));
    //         await updateMod(modLoaderManifest);
    //         setInitialization(() => ({
    //             inProgress: false,
    //             message: null
    //         }));
    //     }

    //     console.log('end');
    //     setModLoaderValid(true);
    //     setInitialization(() => ({
    //         inProgress: false,
    //         message: null
    //     }));
    // }

    const gamePath = useMemo(() => appConfig ? appConfig.gamePath : null, [appConfig]);

    useEffect(() => {
        if (!init) {
            return;
        }

        onInit()
    }, [manifests, modLoaderManifest, gameType]);

    useEffect(() => {
        if (!init) {
            return;
        }

        console.log('MOD LOADER IS INSTALLED ', !!modLoaderInstalled);
        console.log('MOD LOADER MANIFEST ', modLoaderManifest);

        // checkModLoader();
    }, [modLoaderManifest, !!modLoaderInstalled, initialization.inProgress]);


    return {
        appDataPath,
        appConfigPath,
        appConfig,
        modsPath,
        modLoadersPath,
        gamePath,
        initialization,
        getModLoaderInstalledByModManifest,
        setGamePath,
        getModLoaderById,
        installMod,
        updateMod,
        uninstallMod,
        checkUpdates,
        checkChecksumMod
    }
}
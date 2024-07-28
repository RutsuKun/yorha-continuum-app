import { createDir, exists, readTextFile, writeTextFile } from "@tauri-apps/api/fs";
import { homeDir, resolve } from "@tauri-apps/api/path";
import { useEffect, useMemo, useState } from "react";
import { AppConfig } from "../config";
import { notification } from "@tauri-apps/api";

export default function useAppData() {
    const [appDataPath, setAppDataPath] = useState<string>();
    const [appConfigPath, setAppConfigPath] = useState<string>();
    const [modLoaderPath, setModLoaderPath] = useState<string>();
    const [appConfig, setAppConfig] = useState<AppConfig>(null);

    const saveAppConfig = async (appConfigPath: string, appConfig: AppConfig) => {
        console.log('save app config', appConfig);
        await writeTextFile(appConfigPath, JSON.stringify(appConfig, null, 2))
        setAppConfig(appConfig);
        console.log('saved app config');
    }

    const init = async () => {
        const dir = await homeDir();
        const appDir = await resolve(dir, "nao-app");
        const _appConfigPath = await resolve(appDir, "config.json");
        const _modLoaderPath = await resolve(appDir, "mod-loader.dll");
        setAppDataPath(appDir);
        setAppConfigPath(_appConfigPath);
        setModLoaderPath(_modLoaderPath);

        exists(appDir).then(async (exists) => {
            console.log('app dir exists ', exists);
            if (!exists) {
                await createDir(appDir);
                console.log('app dir created');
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
                const initialConfig: AppConfig = {
                    gamePath: null,
                    installedMods: []
                }
                await saveAppConfig(_appConfigPath, initialConfig);

                console.log('APP CONFIG CREATED');
            }
        })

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

    const gamePath = useMemo(() => appConfig ? appConfig.gamePath : null, [appConfig]);

    useEffect(() => {
        init();
    }, [])

    return {
        appDataPath,
        appConfigPath,
        appConfig,
        modLoaderPath,
        gamePath,
        setGamePath
    }
}
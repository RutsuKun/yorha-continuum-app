import { AppConfig } from '../config';
import { Button } from '@nextui-org/react';
import { IconDownload, IconTrashFilled } from '@tabler/icons-react';
import { ModInfo, ModManifest } from '../interfaces';
import { useEffect, useMemo, useState } from 'react';

interface Props {
    appConfig: AppConfig;
    mod: ModInfo;
    allMods: ModManifest[];
    isGameOpened: boolean;
    installMod: (mod: ModManifest) => Promise<void>;
    updateMod: (mod: ModManifest) => Promise<void>;
    uninstallMod: (mod: ModManifest) => Promise<void>;
    checkChecksumMod: (mod: ModManifest) => Promise<boolean>;
    runGame: () => void;
    setLoading: (loading: boolean) => void;
}

export default function ModBox({
    appConfig,
    mod,
    allMods,
    isGameOpened,
    installMod,
    updateMod,
    uninstallMod,
    checkChecksumMod,
    setLoading
}: Props) {

    const [isDownloading, setIsDownloading] = useState(false);
    const [isUninstalling, setIsUninstalling] = useState(false);
    const [isVerifying, setIsVerifying] = useState(false);


    const modManifest = useMemo(() => allMods.find((m) => m.id === mod.id), [mod, allMods]);

    const appData = useMemo(() => appConfig ? appConfig.installedMods.find((m) => m.id === mod.id) : null, [mod, appConfig, modManifest]);

    const isInstalled = useMemo(() => appConfig ? !!appConfig.installedMods.find((m) => m.id === mod.id) : false, [mod, appConfig]);

    const isReleased = useMemo(() => allMods.find((m) => m.id === mod.id)?.version !== null, [mod]);
    const hasUpdate = useMemo(() => appData ? appData.version !== modManifest?.version : false, [appData, mod, modManifest]);


    const onAction = async (action: 'install' | 'uninstall' | 'update' | 'check') => {
        try {
            setLoading(true);
            switch (action) {
                case "install":
                    setIsDownloading(true);
                    await installMod(modManifest);
                    setIsDownloading(false);

                    setIsVerifying(true);
                    await checkChecksumMod(modManifest);
                    setIsVerifying(false);
                    break;
                case "uninstall":
                    setIsUninstalling(true);
                    await uninstallMod(modManifest);
                    setIsUninstalling(false);
                    break;
                case "update":
                    setIsDownloading(true);
                    await updateMod(modManifest);
                    setIsDownloading(false);

                    setIsVerifying(true);
                    await checkChecksumMod(modManifest);
                    setIsVerifying(false);
                    break;
                case "check":
                    setIsVerifying(true);
                    await checkChecksumMod(modManifest);
                    setIsVerifying(false);
                    break;
            }
            setLoading(false);
        } catch (error) {
            console.log('error', error, modManifest);
        }
    }

    useEffect(() => {
        setIsDownloading(false);
        setIsUninstalling(false);

        if (isInstalled) {
            onAction("check");
        }
    }, [mod, modManifest])

    return (
        <div
            className="mod-box"
        >
            <div className="mod-bg" style={{ background: `url(${mod.image})` }}></div>
            <div className="flex flex-col justify-end items-start gap-5 p-4 h-full cursor-default">
                <div className="font-extrabold text-4xl text-white">
                    NieR Automata: {mod.name}
                </div>

                <p className="w-full max-w-[800px] text-left">{mod.description}</p>

                {!isInstalled ?
                    !isReleased || !modManifest ? (
                        <Button className="tab-button" size="md" radius="full" isDisabled>
                            Coming soon
                        </Button>) : (
                        <Button
                            className="tab-button"
                            size="md"
                            radius="full"
                            isLoading={isDownloading}
                            isDisabled={isGameOpened}
                            onClick={() => onAction('install')}
                        >
                            {!isDownloading ? <IconDownload size={18} /> : null}
                            {isDownloading ? 'Installing the mod in progress' : `Install (${modManifest?.size})`}
                        </Button>)
                    : (
                        <div className="flex flex-col items-start gap-2">
                            Installed version: {appData.version}
                            {hasUpdate ? <span>Available version: {modManifest?.version}</span> : null}

                            <div className="flex gap-3 mt-4">
                                {hasUpdate && !isVerifying ? (
                                    <Button
                                        className="tab-button"
                                        size="md"
                                        radius="full"
                                        isLoading={isDownloading}
                                        isDisabled={isGameOpened}
                                        onClick={() => onAction('update')}
                                    >
                                        {!isDownloading ? <IconDownload size={18} /> : null}
                                        {isDownloading ? 'Updating the mod in progress' : `Update (${modManifest?.size})`}
                                    </Button>
                                ) : null}
                                <Button
                                    className="tab-button"
                                    size="md"
                                    radius="full"
                                    isLoading={isUninstalling || isVerifying}
                                    isDisabled={isDownloading || isGameOpened}
                                    onClick={() => onAction('uninstall')}
                                >
                                    {!isUninstalling && !isVerifying ? <IconTrashFilled size={20} /> : null}
                                    {isVerifying ? 'Verifying the mod in progress' : 'Uninstall'}
                                </Button>
                            </div>
                        </div>
                    )
                }
            </div>
        </div>
    )
}
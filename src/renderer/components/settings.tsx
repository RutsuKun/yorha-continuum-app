import * as dialog from '../electron/dialog.ts';
import { Button, Input } from '@nextui-org/react';
import {
    IconEyeFilled,
    IconFilePencil,
    IconFileSearch
} from '@tabler/icons-react';
import { useCallback, useState } from 'react';
import { toast } from 'sonner';
import { useAppContext } from '../context.tsx';
import { invoke } from '../electron/core.ts';

interface ISettings {
    isEasterEggActive: boolean;
}

export default function Settings({ isEasterEggActive }: ISettings) {
    const {
        appConfig,
        appDataPath,
        gamePath,
        wineRuntime,
        setGamePath,
        detectGamePath
    } = useAppContext();

    const [isDetectingGamePath, setIsDetectingGamePath] = useState(false);
    const wineRuntimePath = wineRuntime.path
        ?? (wineRuntime.source === "native" ? "Not required on Windows" : "Not detected");
    const wineRuntimeLabel = wineRuntime.label && wineRuntime.label !== "Windows"
        ? `${wineRuntime.label} Path`
        : "Wine Path";

    const openFileDialog = useCallback(async () => {
        const selected = await dialog.open({
            directory: false,
            multiple: false,
            title: "Select game executable",
            filters: [
                {
                    name: "File",
                    extensions: ["exe"]
                }
            ]
        });

        if (selected) {
            await setGamePath(selected as string);
        }
    }, [setGamePath]);

    const autoDetectGamePath = useCallback(async () => {
        setIsDetectingGamePath(true);

        try {
            const detectedGamePath = await detectGamePath();

            if (detectedGamePath) {
                toast.success("Game executable detected");
            } else {
                toast.error("Could not auto-detect game executable");
            }
        } catch (error) {
            console.error(error);
            toast.error("Could not auto-detect game executable");
        } finally {
            setIsDetectingGamePath(false);
        }
    }, [detectGamePath]);

    return (
        <div className='flex flex-col gap-4 max-w-[500px]'>
            {isEasterEggActive ? (
                <Button
                    className='tab-button'
                    onPress={() => invoke('open_devtools')}
                >
                    Open DevTools
                </Button>
            ) : null}
            {isEasterEggActive ? (
                <Input
                    label="Build MODE"
                    defaultValue={import.meta.env.MODE}
                    isDisabled
                    size="sm"
                />
            ) : null}
            {isEasterEggActive ? (
                <Input
                    label="Meta URL"
                    defaultValue={import.meta.url}
                    isDisabled
                    size="sm"
                />
            ) : null}
            {isEasterEggActive ? (
                <Input
                    label="Location HREF"
                    defaultValue={window.location.href}
                    isDisabled
                    size="sm"
                />
            ) : null}
            <div className="flex gap-2">
                <Input
                    label="App Data Path"
                    defaultValue={appDataPath}
                    isDisabled
                    size="sm"
                />
                <Button
                    className="!opacity-1 !text-white !pointer-events-auto active tab-button"
                    size="lg"
                    isIconOnly
                    radius="sm"
                    onPress={() => invoke("open_folder", { path: appDataPath })}
                >
                    <IconEyeFilled
                        size={24}
                    />
                </Button>
            </div>
            <div className="flex gap-2">
                <Input
                    label="Nier Automata Path"
                    value={gamePath}
                    isDisabled
                    size="sm"
                    title={gamePath}
                />
                <Button
                    className="!opacity-1 !text-white !pointer-events-auto active tab-button"
                    size="lg"
                    isIconOnly
                    radius="sm"
                    title="Auto-detect game executable"
                    aria-label="Auto-detect game executable"
                    isLoading={isDetectingGamePath}
                    isDisabled={isDetectingGamePath}
                    onPress={autoDetectGamePath}
                >
                    <IconFileSearch
                        size={24}
                    />
                </Button>
                <Button
                    className="!opacity-1 !text-white !pointer-events-auto active tab-button"
                    size="lg"
                    isIconOnly
                    radius="sm"
                    title="Select game executable"
                    aria-label="Select game executable"
                    onPress={openFileDialog}
                >
                    <IconFilePencil
                        size={24}
                    />
                </Button>
            </div>
            {wineRuntime.source !== "native" ? (
                <Input
                    label={wineRuntimeLabel}
                    value={wineRuntimePath}
                    isDisabled
                    size="sm"
                    title={wineRuntime.source ? `${wineRuntimePath} (${wineRuntime.source})` : wineRuntimePath}
                />
            ) : null}

            {isEasterEggActive ? (
                <code className='text-sm'>
                    <pre className='text-wrap'>
                        {JSON.stringify(appConfig, null, 4)}
                    </pre>
                </code>
            ) : null}
        </div>
    )
}

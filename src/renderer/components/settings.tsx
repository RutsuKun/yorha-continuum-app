import * as dialog from '../electron/dialog.ts';
import { Button, Card, CardBody, CardHeader } from '@nextui-org/react';
import {
    IconCode,
    IconDeviceGamepad2,
    IconEyeFilled,
    IconFilePencil,
    IconFileSearch,
    IconFolderOpen,
    IconPackage,
    IconPuzzle,
    IconLink,
    IconRocket,
    IconTerminal2
} from '@tabler/icons-react';
import { ReactNode, useCallback, useState } from 'react';
import { toast } from 'sonner';
import { InstalledMod } from '../config.ts';
import { useAppContext } from '../context.tsx';
import { invoke } from '../electron/core.ts';

interface ISettings {
    isEasterEggActive: boolean;
}

interface SettingsSectionProps {
    title: string;
    icon: ReactNode;
    children: ReactNode;
}

interface SettingsInfoRowProps {
    label: string;
    value: ReactNode;
    icon: ReactNode;
    actions?: ReactNode;
    title?: string;
}

function SettingsSection({ title, icon, children }: SettingsSectionProps) {
    return (
        <Card className="bg-light/95 rounded-lg max-w-[760px] !text-dark/80 nier-card">
            <CardHeader className="flex items-center gap-2 px-3 py-2 font-bold text-xs uppercase tracking-[0.08em]">
                {icon}
                <span>{title}</span>
            </CardHeader>
            <CardBody className="flex flex-col gap-2 px-2 pt-0 pb-2">
                {children}
            </CardBody>
        </Card>
    );
}

function SettingsInfoRow({ label, value, icon, actions, title }: SettingsInfoRowProps) {
    return (
        <div className="flex items-stretch gap-2 min-w-0">
            <div className="flex flex-1 items-center gap-3 bg-light border-2 border-dark/50 px-3 py-3 rounded-md min-w-0 text-dark">
                <div className="flex justify-center items-center bg-dark/10 rounded-full w-9 h-9 shrink-0">
                    {icon}
                </div>
                <div className="flex flex-col min-w-0">
                    <span className="font-bold text-[11px] uppercase tracking-[0.08em] opacity-70">
                        {label}
                    </span>
                    <div
                        className="mt-0.5 min-w-0 overflow-hidden font-semibold text-sm text-ellipsis whitespace-nowrap"
                        title={title}
                    >
                        {value}
                    </div>
                </div>
            </div>
            {actions ? (
                <div className="flex gap-2 shrink-0">
                    {actions}
                </div>
            ) : null}
        </div>
    );
}

function EmptyValue({ children }: { children: ReactNode }) {
    return <span className="!text-dark/90 italic">{children}</span>;
}

function InstalledItemList({
    emptyLabel,
    icon,
    items
}: {
    emptyLabel: string;
    icon: ReactNode;
    items: Array<InstalledMod & { name: string; variationName?: string | null }>;
}) {
    if (!items.length) {
        return (
            <div className="bg-light border-2 border-dark/50 px-3 py-4 rounded-md text-dark">
                <EmptyValue>{emptyLabel}</EmptyValue>
            </div>
        );
    }

    return (
        <div className="flex flex-col gap-2">
            {items.map((item) => (
                <div
                    className="flex items-center gap-3 bg-light border-2 border-dark/50 px-3 py-3 rounded-md min-w-0 text-dark"
                    key={`${item.id}-${item.variation ?? "default"}`}
                    title={`${item.name} ${item.version}`}
                >
                    <div className="flex justify-center items-center bg-dark/10 rounded-full w-9 h-9 shrink-0">
                        {icon}
                    </div>
                    <div className="flex flex-col min-w-0">
                        <div className="flex items-center gap-2 min-w-0">
                            <span className="overflow-hidden font-bold text-sm text-ellipsis whitespace-nowrap">
                                {item.name}
                            </span>
                            <span className="bg-dark/10 px-2 py-0.5 rounded-full font-bold text-[11px] uppercase shrink-0">
                                v{item.version}
                            </span>
                        </div>
                        {item.variationName ? (
                            <span className="overflow-hidden text-xs text-dark/80 text-ellipsis whitespace-nowrap">
                                Variation: {item.variationName}
                            </span>
                        ) : null}
                    </div>
                </div>
            ))}
        </div>
    );
}

const iconButtonClassName = "!h-full aspect-square !min-w-0 !w-auto !opacity-1 !text-white !pointer-events-auto active tab-button";

export default function Settings({ isEasterEggActive }: ISettings) {
    const {
        appConfig,
        appDataPath,
        gamePath,
        launchers,
        manifests,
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
    const installedMods = (appConfig?.installed.mods ?? []).map((installedMod) => {
        const manifest = manifests.find((manifest) => manifest.id === installedMod.id);
        const variation = manifest?.variations.find((variation) => variation.id === installedMod.variation);

        return {
            ...installedMod,
            name: manifest?.name ?? installedMod.id,
            variationName: variation?.name ?? installedMod.variation
        };
    });
    const installedLaunchers = (appConfig?.installed.launchers ?? []).map((installedLauncher) => {
        return {
            ...installedLauncher,
            name: installedLauncher.id,
            variationName: installedLauncher.variation
        };
    });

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
        <div className='flex flex-col gap-4 w-full max-w-[760px]'>
            {isEasterEggActive ? (
                <SettingsSection
                    title="Environment"
                    icon={<IconCode size={18} />}
                >
                    <SettingsInfoRow
                        label="Build mode"
                        value={import.meta.env.MODE}
                        icon={<IconTerminal2 size={20} />}
                        title={import.meta.env.MODE}
                        actions={(
                            <Button
                                className='h-auto active tab-button'
                                radius="sm"
                                onPress={() => invoke('open_devtools')}
                            >
                                Open DevTools
                            </Button>
                        )}
                    />
                    <SettingsInfoRow
                        label="Meta URL"
                        value={import.meta.url}
                        icon={<IconLink size={20} />}
                        title={import.meta.url}
                    />
                    <SettingsInfoRow
                        label="Location"
                        value={window.location.href}
                        icon={<IconLink size={20} />}
                        title={window.location.href}
                    />
                </SettingsSection>
            ) : null}

            <SettingsSection
                title="Storage"
                icon={<IconFolderOpen size={18} />}
            >
                <SettingsInfoRow
                    label="App data path"
                    value={appDataPath || <EmptyValue>Not available</EmptyValue>}
                    icon={<IconFolderOpen size={20} />}
                    title={appDataPath}
                    actions={(
                        <Button
                            className={iconButtonClassName}
                            size="lg"
                            isIconOnly
                            radius="sm"
                            title="Open app data folder"
                            aria-label="Open app data folder"
                            isDisabled={!appDataPath}
                            onPress={() => invoke("open_folder", { path: appDataPath })}
                        >
                            <IconEyeFilled
                                size={24}
                            />
                        </Button>
                    )}
                />
            </SettingsSection>

            <SettingsSection
                title="Game"
                icon={<IconDeviceGamepad2 size={18} />}
            >
                <SettingsInfoRow
                    label="NieR:Automata executable"
                    value={gamePath || <EmptyValue>Not configured</EmptyValue>}
                    icon={<IconDeviceGamepad2 size={20} />}
                    title={gamePath}
                    actions={(
                        <>
                            <Button
                                className={iconButtonClassName}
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
                                className={iconButtonClassName}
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
                        </>
                    )}
                />

                {wineRuntime.source !== "native" ? (
                    <SettingsInfoRow
                        label={wineRuntimeLabel}
                        value={(
                            <div className="flex items-center gap-2 min-w-0">
                                <span className="overflow-hidden text-ellipsis whitespace-nowrap">
                                    {wineRuntimePath}
                                </span>
                                {wineRuntime.source ? (
                                    <span className="bg-dark/10 px-2 py-0.5 rounded-sm font-bold text-[11px] uppercase shrink-0">
                                        {wineRuntime.source}
                                    </span>
                                ) : null}
                            </div>
                        )}
                        icon={<IconTerminal2 size={20} />}
                        title={wineRuntime.source ? `${wineRuntimePath} (${wineRuntime.source})` : wineRuntimePath}
                    />
                ) : null}
            </SettingsSection>

            <SettingsSection
                title="Installed"
                icon={<IconPackage size={18} />}
            >
                <InstalledItemList
                    emptyLabel="No installed mods"
                    icon={<IconPuzzle size={20} />}
                    items={installedMods}
                />
                <InstalledItemList
                    emptyLabel="No installed launchers"
                    icon={<IconRocket size={20} />}
                    items={installedLaunchers}
                />
            </SettingsSection>

            {isEasterEggActive ? (
                <SettingsSection
                    title="Configuration"
                    icon={<IconCode size={18} />}
                >
                    <code className='block bg-light border-2 border-dark/50 p-3 rounded-md max-h-[300px] overflow-auto text-dark text-xs'>
                        <pre className='whitespace-pre-wrap'>
                            {JSON.stringify(appConfig, null, 4)}
                        </pre>
                    </code>
                </SettingsSection>
            ) : null}
        </div>
    )
}

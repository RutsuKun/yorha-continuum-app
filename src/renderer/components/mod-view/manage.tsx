import { IconAlertSquareRounded, IconArrowDown, IconCpu, IconDeviceDesktopPlus, IconGitBranch, IconInfoCircleFilled, IconInfoSmall, IconMenu2, IconPlayerPlayFilled, IconSettingsFilled, IconTrashFilled } from "@tabler/icons-react";
import { AppConfig, InstalledMod } from "@renderer/config";
import { Manifest, LauncherManifest, ModManifestVariation, PlayableModManifest } from "@renderer/interfaces"
import { Button, ButtonGroup, Chip, CircularProgress, Divider, DropdownItem, DropdownSection, Spinner } from "@nextui-org/react";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import SpatialButton from "@components/spatial-button";
import { SpatialDropdown, SpatialDropdownMenu, SpatialDropdownTrigger } from "@components/spatial-dropdown";
import classNames from "classnames";
import { DownloadProgress } from ".";
import { invoke } from "@electron/core";
import { toast } from "sonner";
import { ReactNode, useCallback, useMemo, useState } from "react";
import { getManifestLauncherId, isClassicModManifest } from "@/renderer/hooks/use-manifests";
import { buildModLauncherArgs } from "@utils/launcher-args";

export interface RequiredModStatus {
    id: string;
    name: string;
    installed: boolean;
}

const DownloadProgressIndicator = ({ progress }: { progress: DownloadProgress | null }) => {
    if (!progress) {
        return <Spinner size='sm' color='current' />;
    }

    return (
        <CircularProgress
            classNames={{
                svg: "w-8 h-8 drop-shadow-md",
                indicator: "stroke-current",
                track: "stroke-white/20",
                value: "text-xs font-bold text-current",
            }}
            strokeWidth={2}
            showValueLabel={true}
            formatOptions={{
                style: "decimal"
            }}
            value={Math.round(progress.percent)}
        />
    );
};

interface Props {
    manifest: PlayableModManifest;
    manifests: PlayableModManifest[];
    variation: ModManifestVariation | null;
    appConfig: AppConfig;
    gamePath: string;
    hasUpdate: boolean;
    hasLauncherUpdate: boolean;
    installedMod: InstalledMod;
    installedLauncher: InstalledMod;
    requiredMods: RequiredModStatus[];
    isUninstalling: boolean;
    isDownloading: boolean;
    downloadProgress: DownloadProgress;
    canRunGame: boolean;
    isGameOpened: boolean;
    getLauncherById: (id: string) => LauncherManifest;
    onAction: (action: 'install' | 'uninstall' | 'update', manifest: Manifest, variation: ModManifestVariation | null, appConfig: AppConfig) => Promise<void>;
    runGame: (launcher: string, extraLauncherArgs?: string[]) => void;
    openSettings: () => void;
}

const hasInstallableManifest = (manifest: PlayableModManifest) => (
    isClassicModManifest(manifest) ? manifest.variations.length > 0 : true
);

export default function ModViewManage({
    manifest,
    manifests,
    variation,
    appConfig,
    gamePath,
    hasUpdate,
    hasLauncherUpdate,
    installedMod,
    installedLauncher,
    requiredMods,
    isUninstalling,
    isDownloading,
    downloadProgress,
    canRunGame,
    isGameOpened,
    getLauncherById,
    onAction,
    runGame,
    openSettings
}: Props) {
    const [isCreatingShortcut, setIsCreatingShortcut] = useState(false);
    const { ref, focusKey } = useFocusable({
        focusKey: `mod-manage-${manifest.id}`,
        preferredChildFocusKey: "run-game"
    });

    const createDesktopShortcut = useCallback(async () => {
        const launcherId = manifest ? getManifestLauncherId(manifest, variation) : null;
        const launcher = launcherId ? getLauncherById(launcherId) : null;

        if (!launcher || !manifest?.id || !gamePath) {
            toast.error("Install the mod and set the game path first");
            return;
        }

        try {
            setIsCreatingShortcut(true);
            await invoke("create_desktop_shortcut", {
                modId: manifest.id,
                shortcutName: manifest.name
            });
            toast.success("Desktop shortcut created");
        } catch (error) {
            console.error("[CREATE DESKTOP SHORTCUT] error", error);
            toast.error("Could not create desktop shortcut");
        } finally {
            setIsCreatingShortcut(false);
        }
    }, [gamePath, getLauncherById, manifest, variation]);

    const uninstallMod = useCallback(async () => {
        try {
            await invoke("delete_desktop_shortcut", {
                modId: manifest.id,
                shortcutName: manifest.name
            });
        } catch (error) {
            console.error("[DELETE DESKTOP SHORTCUT] error", error);
        }

        await onAction("uninstall", manifest, variation, appConfig);
    }, [appConfig, manifest, onAction, variation]);

    const hasMissingRequiredMods = useMemo(() => (
        requiredMods.some((requiredMod) => !requiredMod.installed)
    ), [requiredMods]);

    const manageModButtonIcon = useMemo<ReactNode>(() => {
        if (!manifest) {
            return null
        }

        if (!hasInstallableManifest(manifest)) {
            return <IconInfoSmall className='transition-all' size={36} />;
        }

        if (isDownloading || isUninstalling) {
            return <DownloadProgressIndicator progress={downloadProgress} />;
        }

        if ((installedMod && installedLauncher && (hasUpdate || hasLauncherUpdate || hasMissingRequiredMods)) || !installedMod || !installedLauncher) {
            return <IconArrowDown className='transition-all' size={24} />;
        }

        return <IconPlayerPlayFilled className='transition-all' size={24} />;

    }, [downloadProgress, hasLauncherUpdate, hasMissingRequiredMods, hasUpdate, installedLauncher, installedMod, isDownloading, isUninstalling, manifest])

    const manageModButtonText = useMemo(() => {
        if (!manifest) {
            return null
        }

        if (hasInstallableManifest(manifest)) {
            if (installedMod && installedLauncher) {
                if (hasMissingRequiredMods) {
                    return isDownloading ? "Installing" : "Install required mods";
                }

                if ((hasUpdate || hasLauncherUpdate)) {
                    return isDownloading ? "Updating" : "Update"
                }

                return isDownloading ? 'Installing' : isGameOpened ? 'Game Started' : `Play Game`
            } else {
                return isDownloading ? 'Installing' : `Install`
            }
        }

        return "Coming soon";

    }, [manifest, installedMod, installedLauncher, hasMissingRequiredMods, isDownloading, isGameOpened, hasUpdate, hasLauncherUpdate])

    const onPrimaryAction = useCallback(() => {
        if (isDownloading || isUninstalling || !appConfig || !manifest) {
            return;
        }

        const launcherId = getManifestLauncherId(manifest, variation);

        if (installedMod && installedLauncher && launcherId) {
            if (hasMissingRequiredMods) {
                void onAction('install', manifest, variation, appConfig);
                return;
            }

            if (hasUpdate) {
                void onAction('update', manifest, variation, appConfig);
                return;
            }

            if (hasLauncherUpdate) {
                void onAction('update', getLauncherById(installedLauncher.id), variation, appConfig);
                return;
            }

            if (canRunGame) {
                const launcherArgs = buildModLauncherArgs(manifest, manifests, {
                    includeSelectedClassicMod: !appConfig.run_all_mods
                });
                runGame(launcherId, launcherArgs);
            }

            return;
        }

        if (isClassicModManifest(manifest) && manifest.variations[0]) {
            void onAction("install", manifest, manifest.variations[0], appConfig);
            return;
        }

        if (!isClassicModManifest(manifest)) {
            void onAction("install", manifest, null, appConfig);
        }
    }, [
        appConfig,
        canRunGame,
        getLauncherById,
        hasLauncherUpdate,
        hasMissingRequiredMods,
        hasUpdate,
        installedLauncher,
        installedMod,
        isDownloading,
        isUninstalling,
        manifest,
        manifests,
        onAction,
        runGame,
        variation
    ]);

    const manageModButton = useMemo(() => {
        if (!manifest) {
            return null
        }

        return (
            <SpatialButton
                size="lg"
                className="px-[10px] w-[250px] lg tab-button"
                isDisabled={isGameOpened || isUninstalling || !gamePath}
                focusKey="run-game"
                controllerButton={!isDownloading && !isUninstalling && !isGameOpened && gamePath ? "a" : null}
                controllerButtonClassName="absolute right-4"
                onPress={onPrimaryAction}
            >
                <div
                    className='flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box'>
                    {manageModButtonIcon}
                </div>

                <div className='flex flex-col flex-1'>
                    {manageModButtonText}

                    {
                        downloadProgress && downloadProgress.downloaded ? (
                            <>
                                <div className='text-xs'>
                                    {downloadProgress.downloaded} /  {downloadProgress.total}
                                </div>
                            </>
                        ) : null
                    }
                </div>
            </SpatialButton>
        )
    }, [downloadProgress, gamePath, isDownloading, isGameOpened, isUninstalling, manageModButtonIcon, manageModButtonText, manifest, onPrimaryAction])

    return (
        <FocusContext.Provider value={focusKey}>
            <div className='flex flex-1 justify-between items-end gap-2 w-full' ref={ref}>

                {
                    manifest ? (
                        <div className='flex flex-wrap items-end gap-2'>
                            {appConfig && (installedMod || installedLauncher) ? (
                                <div
                                    className='flex flex-col justify-end items-start gap-1 bg-light px-2 py-1 rounded-lg min-w-0 select-none'>
                                    {appConfig && installedLauncher ? (
                                        <div
                                            className='flex justify-start items-center gap-1 rounded-full min-w-0 font-semibold text-dark text-md'>
                                            <IconCpu size={20} />
                                            <div
                                                className='overflow-hidden text-sm text-ellipsis whitespace-nowrap'>
                                                Launcher: {installedLauncher.version}
                                            </div>
                                        </div>
                                    ) : isDownloading ? (
                                        <Spinner size='sm' color='current' className='text-dark' />
                                    ) : null
                                    }

                                    {appConfig && manifest && isClassicModManifest(manifest) && variation ? (
                                        <>
                                            {installedLauncher ? (<Divider className="bg-dark opacity-30" />) : null}
                                            <div
                                                className='flex justify-start items-center gap-1 rounded-full min-w-0 font-semibold text-dark text-md'
                                                title={variation.name}>
                                                <IconGitBranch size={20} style={{ flexShrink: "0" }} />
                                                <div
                                                    className='overflow-hidden text-sm text-ellipsis whitespace-nowrap'>
                                                    Variation: {variation.name} {installedMod.version}
                                                </div>
                                            </div>
                                        </>
                                    ) : appConfig && manifest && !isClassicModManifest(manifest) && installedMod ? (
                                        <>
                                            {installedLauncher ? (<Divider className="bg-dark opacity-30" />) : null}
                                            <div
                                                className='flex justify-start items-center gap-1 rounded-full min-w-0 font-semibold text-dark text-md'>
                                                <IconGitBranch size={20} style={{ flexShrink: "0" }} />
                                                <div
                                                    className='overflow-hidden text-sm text-ellipsis whitespace-nowrap'>
                                                    Mod: {installedMod.version}
                                                </div>
                                            </div>
                                        </>
                                    ) : null}
                                </div>
                            ) : null}

                            {appConfig && !gamePath ? (
                                <div
                                    className='flex justify-start items-center gap-1 bg-light px-2 py-1 rounded-lg min-w-0 font-semibold text-dark text-md'>
                                    <IconInfoCircleFilled size={20} />
                                    <div className='flex items-center text-sm'>
                                        Set game path in

                                        <SpatialButton
                                            className='ml-2 h-[18px] active tab-button'
                                            size='sm'
                                            radius='full'
                                            onPress={openSettings}
                                        >
                                            Settings
                                        </SpatialButton>
                                    </div>
                                </div>
                            ) : null}
                        </div>
                    ) : null}

                {
                    manifest ? (
                        <div className='flex flex-col items-end gap-2'>
                            {requiredMods.length ? (
                                <div className='flex flex-col items-start gap-1 bg-light px-2 py-1 rounded-lg min-w-0 text-dark select-none'>
                                    <div className='flex items-center gap-1 font-semibold text-sm'>
                                        <IconAlertSquareRounded size={18} />
                                        Required mods
                                    </div>

                                    <div className='flex flex-col gap-1 w-full'>
                                        {requiredMods.map((requiredMod) => (
                                            <div
                                                key={requiredMod.id}
                                                className='flex justify-between items-center gap-4 w-full text-xs'
                                                title={requiredMod.id}
                                            >
                                                <span className='overflow-hidden text-ellipsis whitespace-nowrap'>
                                                    {requiredMod.name}
                                                </span>

                                                <Chip
                                                    color={requiredMod.installed ? "success" : "warning"}
                                                    variant="solid"
                                                    size="sm"
                                                >
                                                    {requiredMod.installed ? "Installed" : "Will install"}
                                                </Chip>
                                            </div>
                                        ))}
                                    </div>
                                </div>
                            ) : null}

                            <ButtonGroup
                                variant="flat"
                                radius="sm"
                                size="lg"
                            >
                                {manageModButton}
                                <SpatialDropdown
                                    classNames={{ content: "max-w-[400px] min-w-[120px]" }}
                                    className={classNames("bg-light p-0 ")}
                                    placement="top-start"
                                >
                                    <SpatialDropdownTrigger focusKey="mod-manage-actions">
                                        <Button
                                            size="lg"
                                            className="z-[5] rounded-r-lg active lg tab-button"
                                            isDisabled={isGameOpened || isDownloading || isUninstalling}
                                            isIconOnly
                                        >
                                            <IconMenu2 size={26} />
                                        </Button>
                                    </SpatialDropdownTrigger>
                                    <SpatialDropdownMenu variant="faded" aria-label="Dropdown menu with description">
                                        {
                                            isClassicModManifest(manifest) && manifest.variations.length > 1 && variation ? (
                                                <DropdownSection
                                                    title="Switch to"
                                                    classNames={{
                                                        heading: "text-light font-bold text-center",
                                                        base: "bg-dark rounded-lg p-1 text-center gap-1",
                                                        group: "flex flex-col gap-1"
                                                    }}
                                                >
                                                    {
                                                        manifest.variations.filter((v) => v.id !== variation.id).map((variation) => (
                                                            <DropdownItem
                                                                key={variation.id}
                                                                className='outline-none text-left outlined tab-button-dark !rounded-md'
                                                                as={Button}
                                                                isDisabled={isDownloading}
                                                                onPress={() => onAction("install", manifest, variation, appConfig)}
                                                                textValue={variation.name}
                                                            >
                                                                <div className='flex flex-col'>
                                                                    <span className='font-bold text-center'>
                                                                        {variation.name}
                                                                    </span>
                                                                    {/* <span className='font-bold text-[12px] text-center'>
                                                                Version: { }
                                                            </span> */}
                                                                </div>
                                                            </DropdownItem>
                                                        ))
                                                    }

                                                </DropdownSection>
                                            ) : null
                                        }

                                        {installedMod ? (
                                            <DropdownItem
                                                className='outline-none text-left tab-button !rounded-md'
                                                as={Button}
                                                startContent={<IconTrashFilled size={16} />}
                                                onPress={uninstallMod}
                                                isDisabled={isDownloading || isUninstalling}
                                                textValue='Uninstall'
                                                key={'uninstall'}
                                            >
                                                <b>Uninstall</b>
                                            </DropdownItem>
                                        ) : null}

                                        {installedMod && installedLauncher ? (
                                            <DropdownItem
                                                className='outline-none text-left tab-button !rounded-md'
                                                as={Button}
                                                startContent={<IconDeviceDesktopPlus size={16} />}
                                                onPress={createDesktopShortcut}
                                                isDisabled={isCreatingShortcut || isDownloading || !gamePath}
                                                textValue='Create desktop shortcut'
                                                key={'create-desktop-shortcut'}
                                            >
                                                <b>{isCreatingShortcut ? "Creating shortcut" : "Shortcut"}</b>
                                            </DropdownItem>
                                        ) : null}

                                        <DropdownItem
                                            className='outline-none text-left tab-button !rounded-md'
                                            as={Button}
                                            startContent={<IconSettingsFilled size={16} />}
                                            onPress={openSettings}
                                            textValue='Settings'
                                            key={'settings'}
                                        >
                                            <b>Settings</b>
                                        </DropdownItem>
                                    </SpatialDropdownMenu>
                                </SpatialDropdown>
                            </ButtonGroup>



                        </div>
                    ) : null
                }
            </div>
        </FocusContext.Provider>
    )
}

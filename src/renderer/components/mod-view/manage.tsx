import { IconArrowDown, IconCpu, IconDeviceDesktop, IconDeviceDesktopPlus, IconGitBranch, IconInfoCircleFilled, IconInfoSmall, IconMenu2, IconPlayerPlayFilled, IconSettingsFilled, IconTrashFilled } from "@tabler/icons-react";
import { AppConfig, InstalledMod } from "../../config";
import { Manifest, LauncherManifest, ModManifest, ModManifestVariation } from "../../interfaces"
import { Button, ButtonGroup, CircularProgress, Divider, Dropdown, DropdownItem, DropdownMenu, DropdownSection, DropdownTrigger, Spinner } from "@nextui-org/react";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import SpatialButton from "../spatial-button";
import classNames from "classnames";
import { DownloadProgress } from ".";
import { invoke } from "../../tauri-compat/core";
import { toast } from "sonner";
import { useMemo, useState } from "react";

interface Props {
    manifest: ModManifest;
    variation: ModManifestVariation;
    appConfig: AppConfig;
    gamePath: string;
    hasUpdate: boolean;
    hasLauncherUpdate: boolean;
    installedMod: InstalledMod;
    installedLauncher: InstalledMod;
    isReleased: boolean;
    isUninstalling: boolean;
    isDownloading: boolean;
    downloadProgress: DownloadProgress;
    canRunGame: boolean;
    isGameOpened: boolean;
    getLauncherById: (id: string) => LauncherManifest;
    onAction: (action: 'install' | 'uninstall' | 'update', manifest: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => Promise<void>;
    runGame: (launcher: string) => void;
    openSettings: () => void;
}
export default function ModViewManage({
    manifest,
    variation,
    appConfig,
    gamePath,
    hasUpdate,
    hasLauncherUpdate,
    installedMod,
    installedLauncher,
    isReleased,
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

    const createDesktopShortcut = async () => {
        const launcher = variation ? getLauncherById(variation.launcher) : null;

        if (!launcher || !manifest?.file || !gamePath) {
            toast.error("Install the mod and set the game path first");
            return;
        }

        try {
            setIsCreatingShortcut(true);
            await invoke("create_desktop_shortcut", {
                launcherFile: launcher.file,
                modFile: manifest.file,
                gameExePath: gamePath,
                shortcutName: manifest.name
            });
            toast.success("Desktop shortcut created");
        } catch (error) {
            console.error("[CREATE DESKTOP SHORTCUT] error", error);
            toast.error("Could not create desktop shortcut");
        } finally {
            setIsCreatingShortcut(false);
        }
    }

    const uninstallMod = async () => {
        try {
            await invoke("delete_desktop_shortcut", {
                modFile: manifest.file,
                shortcutName: manifest.name
            });
        } catch (error) {
            console.error("[DELETE DESKTOP SHORTCUT] error", error);
        }

        await onAction("uninstall", manifest, variation, appConfig);
    }

    const getManageModButtonIcon = useMemo(() => {

        if (!manifest) {
            return null
        }

        if (manifest.variations.length) {
            if (installedMod && installedLauncher) {
                if ((hasUpdate || hasLauncherUpdate)) {
                    return !isDownloading ? (
                        <IconArrowDown
                            size={24}
                            className='transition-all'
                        />
                    ) : downloadProgress ? (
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
                            value={Math.round(downloadProgress.percent)}
                        />
                    ) :
                        <Spinner size='sm' color='current' />
                }

                return !isUninstalling && !isDownloading ?
                    (
                        <IconPlayerPlayFilled
                            className='transition-all'
                            size={24}
                        />
                    ) : downloadProgress ? (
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
                            value={Math.round(downloadProgress.percent)}
                        />
                    ) :
                        <Spinner size='sm' color='current' />
            } else {
                return !isDownloading ? (
                    <IconArrowDown
                        className='transition-all'
                        size={24}
                    />
                ) : downloadProgress ? (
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
                        value={Math.round(downloadProgress.percent)}
                    />
                ) :
                    <Spinner size='sm' color='current' />
            }
        }

        return (
            <IconInfoSmall className='transition-all' size={36} />
        )

    }, [appConfig, manifest, isReleased, installedMod, installedLauncher, isDownloading, isGameOpened, hasUpdate, hasLauncherUpdate, downloadProgress])

    const getManageModButtonText = useMemo(() => {
        if (!manifest) {
            return null
        }

        if (manifest.variations.length) {
            if (installedMod && installedLauncher) {
                if ((hasUpdate || hasLauncherUpdate)) {
                    return isDownloading ? "Updating" : "Update"
                }

                return isDownloading ? 'Installing' : isGameOpened ? 'Game Started' : `Play Game`
            } else {
                return isDownloading ? 'Installing' : `Install`
            }
        }

        return "Coming soon";

    }, [manifest, isReleased, installedMod, installedLauncher, isDownloading, isGameOpened, hasUpdate, hasLauncherUpdate])

    const getManageModButton = useMemo(() => {

        if (!manifest) {
            return null
        }

        return (
            <SpatialButton
                size="lg"
                className="px-[10px] w-[250px] lg tab-button"
                isDisabled={isGameOpened || !gamePath}
                focusKey="run-game"
                controllerButton={!isDownloading && !isGameOpened && gamePath ? "a" : null}
                controllerButtonClassName="absolute right-4"
                onPress={() => {
                    if (!isDownloading) {

                        if (installedMod && installedLauncher) {

                            if (hasUpdate) {
                                return onAction('update', manifest, variation, appConfig)
                            }

                            if (hasLauncherUpdate) {
                                return onAction('update', getLauncherById(installedLauncher.id), variation, appConfig)
                            }

                            if (canRunGame) {
                                return runGame(variation.launcher);
                            }

                        } else {
                            onAction("install", manifest, manifest.variations[0], appConfig)
                        }

                    }
                }}
            >
                <div
                    className='flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box'>
                    {getManageModButtonIcon}
                </div>

                <div className='flex flex-col flex-1'>
                    {getManageModButtonText}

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
    }, [appConfig, manifest, isReleased, installedMod, installedLauncher, isDownloading, isGameOpened, installedMod, hasUpdate, hasLauncherUpdate, downloadProgress])

    return (
        <FocusContext.Provider value={focusKey}>
            <div className='flex flex-1 justify-between items-end gap-2 w-full' ref={ref}>

                {
                    manifest ? (
                        <div className='flex flex-wrap gap-2'>
                            {appConfig && !gamePath ? (
                                <div
                                    className='flex justify-start items-center gap-1 bg-light px-2 py-1 rounded-full min-w-0 font-semibold text-dark text-md'>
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


                            {
                                appConfig && variation ? (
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

                                        {appConfig && manifest && variation ? (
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
                                        ) : null}
                                    </div>
                                ) : null}
                        </div>
                    ) : null}

                {
                    manifest ? (
                        <div className='flex justify-end'>

                            <ButtonGroup
                                variant="flat"
                                radius="sm"
                                size="lg"
                            >
                                {getManageModButton}
                                <Dropdown
                                    classNames={{ content: "max-w-[400px] min-w-[120px]" }}
                                    className={classNames("bg-light p-0 nier-automata")}
                                    placement="top-start"
                                >
                                    <DropdownTrigger>
                                        <Button
                                            size="lg"
                                            className="z-[5] rounded-r-lg active lg tab-button"
                                            isDisabled={isGameOpened}
                                            isIconOnly
                                        >
                                            <IconMenu2 size={26} />
                                        </Button>
                                    </DropdownTrigger>
                                    <DropdownMenu variant="faded" aria-label="Dropdown menu with description">
                                        {
                                            manifest.variations.length > 1 && variation ? (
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
                                    </DropdownMenu>
                                </Dropdown>
                            </ButtonGroup>



                        </div>
                    ) : null
                }
            </div>
        </FocusContext.Provider>
    )
}

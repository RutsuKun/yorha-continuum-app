import { IconArrowDown, IconBrandDiscord, IconBrandPatreon, IconBrandPaypal, IconBrandYoutube, IconCash, IconCircleArrowDown, IconCpu, IconGitBranch, IconHome, IconInfoCircle, IconInfoCircleFilled, IconInfoSmall, IconMenu2, IconNews, IconPlayerPlayFilled, IconSettingsFilled, IconTrashFilled, IconVideo, IconX } from "@tabler/icons-react";
import { Manifest, ManifestRelease, ModManifest, ModManifestLinkType, ModManifestModal, ModManifestVariation } from "../interfaces";
import { ReactNode, useCallback, useContext, useEffect, useMemo, useState } from "react";
import { Button, Chip, CircularProgress, Divider, Dropdown, DropdownItem, DropdownMenu, DropdownSection, DropdownTrigger, Modal, ModalBody, ModalContent, Spinner, useDisclosure } from "@nextui-org/react";
import classNames from "classnames";
import * as shell from "@tauri-apps/plugin-shell"
import { AppContext } from "../context";
import { OnProgressFn } from "../hooks/use-app-data";
import { AppConfig } from "../config";
import { fetchRelease } from "../hooks/use-manifests";

interface MenuItem {
    id: string;
    icon: ReactNode;
    name: string;
}

interface IModView {
    manifest: ModManifest;
    isGameInitializing: boolean;
    isGameOpened: boolean;
    isLoading: boolean;
    setLoading: (loading: boolean) => void;
    openSettings: () => void;
    runGame: (modLoader: string) => void;
}

export default function ModView({ manifest, isGameInitializing, isGameOpened, isLoading, setLoading, openSettings, runGame }: IModView) {
    const [activeTab, setActiveTab] = useState("mod");
    const { isOpen: isInfoOpen, onOpen: onInfoOpen, onOpenChange: onInfoOpenChange } = useDisclosure();

    const { appConfig, gamePath, getModLoaderById, installMod, updateMod, uninstallMod } = useContext(AppContext);

    const [isDownloading, setIsDownloading] = useState(false);
    const [isUninstalling, setIsUninstalling] = useState(false);
    // const [isVerifying] = useState(false);
    const [downloadProgress, setDownloadProgress] = useState<{ percent: number, downloaded: string, total: string }>(null);

    const [release, setRelease] = useState<ManifestRelease>(null);
    const [modLoaderRelease, setModLoaderRelease] = useState<ManifestRelease>(null);

    const installedMod = useMemo(() => {
        if (!appConfig || !manifest) {
            return null;
        }

        const mod = appConfig.installed.mods.find((m) => m.id === manifest.id);

        return mod ? mod : null
    }, [manifest, appConfig, appConfig?.installed]);

    const variation = useMemo(() => {
        if (!installedMod) {
            return null;
        }

        return manifest.variations.find((v) => v.id === installedMod.variation)
    }, [installedMod, manifest]);

    const installedModLoader = useMemo(() => {
        if (!appConfig || !manifest || !variation) {
            return null;
        }

        return appConfig.installed.modLoaders.find((m) => m.id === variation.modLoader)
    }, [manifest, variation, appConfig, appConfig?.installed]);

    const isInstalled = useMemo(() => appConfig && manifest ? !!appConfig.installed.mods.find((m) => m.id === manifest.id) : false, [manifest, appConfig]);

    const hasModLoaderUpdate = useMemo(() => {
        const modLoader = installedModLoader ? getModLoaderById(installedModLoader.id) : null;

        if (!modLoader || !modLoaderRelease) {
            return false;
        }

        return installedModLoader ? installedModLoader.version !== modLoaderRelease.version : false
    }, [installedMod, manifest, modLoaderRelease]);

    const isReleased = useMemo(() => manifest ? manifest.variations && manifest.variations.length !== null : false, [manifest]);
    const hasUpdate = useMemo(() => {
        if (!installedMod || !variation || !release) {
            return false;
        }

        return installedMod.version !== release.version
    }, [installedMod, manifest, variation, release]);

    const canRunGame = useMemo(() => !isLoading && !isGameInitializing && !isDownloading && !isUninstalling && !isGameOpened && !!gamePath, [isLoading, isGameInitializing, isDownloading, isUninstalling, isGameOpened, gamePath]);

    // const osType = useOsType();

    const modLoader = useMemo(() => {
        if (!manifest || !appConfig || !variation) {
            return null;
        }

        return getModLoaderById(variation.modLoader);
    }, [manifest, variation, appConfig, appConfig?.installed]);

    const onDownloadProgress: OnProgressFn = (percent, downloaded, total) => {
        if (percent === null) {
            setDownloadProgress(() => null);
            return;
        }

        setDownloadProgress(() => ({
            percent,
            downloaded,
            total
        }));
    }

    const onAction = useCallback(async (action: 'install' | 'uninstall' | 'update', manifest: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => {
        try {
            setLoading(true);
            switch (action) {
                case "install":
                    setIsDownloading(() => true);
                    await installMod(manifest, variation, appConfig, onDownloadProgress);
                    setIsDownloading(() => false);

                    // setIsVerifying(true);
                    // await checkChecksumMod(manifest);
                    // setIsVerifying(false);
                    break;
                case "uninstall":
                    setIsUninstalling(() => true);
                    await uninstallMod(manifest, variation, appConfig);
                    setIsUninstalling(() => false);
                    break;
                case "update":
                    setIsDownloading(() => true);
                    await updateMod(manifest, variation, hasModLoaderUpdate, onDownloadProgress);
                    setIsDownloading(() => false);
                    break;
            }
            setLoading(false);
        } catch (error) {
            console.log('error', error, manifest);
            setLoading(false);
            setIsDownloading(() => false);
            setIsUninstalling(() => false);
        }
    }, [manifest, hasModLoaderUpdate, appConfig]);

    const menu = useMemo((): MenuItem[] => {
        const list = [
            {
                id: "mod",
                icon: <IconHome size={20} />,
                name: "Mod"
            }
        ];

        // if (manifest) {
        //     list.push({
        //         id: "news",
        //         icon: <IconNews size={20} />,
        //         name: `News`
        //     });
        // }

        // if (manifest) {
        //     list.push({
        //         id: "updates",
        //         icon: <IconCircleArrowDown size={20} />,
        //         name: `Updates`
        //     });
        // }

        if (manifest && manifest.assets.videos.length) {
            list.push({
                id: "videos",
                icon: <IconVideo size={20} />,
                name: `Videos`
            });
        }

        return list;
    }, [manifest]);

    const fetchModRelease = async () => {
        try {
            const release = await fetchRelease(variation.release);
            setRelease(() => release);
        } catch (error) { }
    }

    const fetchModLoaderRelease = async () => {
        try {
            const release = await fetchRelease(modLoader.release);
            setModLoaderRelease(() => release);
        } catch (error) { }
    }

    useEffect(() => {
        if (!variation) {
            setRelease(() => null);
            setModLoaderRelease(() => null);
            return;
        }

        fetchModRelease();
    }, [manifest, variation]);

    useEffect(() => {
        if (!variation) {
            return;
        }

        fetchModLoaderRelease();
    }, [manifest, modLoader]);

    useEffect(() => {
        setActiveTab("mod");

        if (!manifest) {
            return;
        }

        // fetchNews();
        // fetchUpdates();

        setIsDownloading(() => false);
        setIsUninstalling(() => false);
    }, [manifest?.id])

    // useEffect(() => {
    //     if (activeTab === "news") {
    //         fetchNews();
    //     }

    //     if (activeTab === "updates") {
    //         fetchUpdates();
    //     }
    // }, [activeTab]);

    const getManageModButtonIcon = useMemo(() => {

        if (!manifest) {
            return null
        }

        if (manifest.variations.length) {
            if (isInstalled) {
                if ((hasUpdate || hasModLoaderUpdate)) {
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

    }, [appConfig, manifest, isReleased, isInstalled, isDownloading, isGameOpened, installedMod, hasUpdate, hasModLoaderUpdate, downloadProgress])

    const getManageModButtonText = useMemo(() => {
        if (!manifest) {
            return null
        }

        if (manifest.variations.length) {
            if (isInstalled) {
                if ((hasUpdate || hasModLoaderUpdate)) {
                    return isDownloading ? "Updating" : "Update"
                }

                return isDownloading ? 'Installing' : isGameOpened ? 'Game Started' : `Play Game`
            } else {
                return isDownloading ? 'Installing' : `Install`
            }
        }

        return "Coming soon";

    }, [manifest, isReleased, isInstalled, isDownloading, isGameOpened, hasUpdate, hasModLoaderUpdate])

    const getManageModButton = useMemo(() => {

        if (!manifest) {
            return null
        }

        return (
            <Button
                className="px-[10px] rounded-l-lg w-[250px] lg tab-button"
                size="lg"
                radius="none"
                isDisabled={isGameOpened || !gamePath}
                onPress={() => {
                    if (!isDownloading) {

                        if (isInstalled) {

                            if (hasUpdate) {
                                return onAction('update', manifest, variation, appConfig)
                            }

                            if (hasModLoaderUpdate) {
                                return onAction('update', getModLoaderById(installedModLoader.id), variation, appConfig)
                            }

                            if (canRunGame) {
                                return runGame(variation.modLoader);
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
            </Button>
        )
    }, [appConfig, manifest, isReleased, isInstalled, isDownloading, isGameOpened, installedMod, hasUpdate, hasModLoaderUpdate, downloadProgress])


    const openLinkInBrowser = (link: string) => {
        shell.open(link);
    }

    const getIconByName = (name: string) => {
        switch (name) {
            case "discord":
                return <IconBrandDiscord size={18} />
            case "youtube":
                return <IconBrandYoutube size={18} />
            case "cash":
                return <IconCash size={18} />
            case "paypal":
                return <IconBrandPaypal size={18} />
            case "patreon":
                return <IconBrandPatreon size={18} />
            case "info-square-rounded":
                return <IconInfoCircle size={18} />
            default:
                return null
        }
    }

    const getManifestLink = (link: ModManifestLinkType, index: number) => {
        switch (link.type) {
            case "link":
                return (
                    <Button
                        className="tab-button"
                        size="sm"
                        radius="full"
                        onPress={() => openLinkInBrowser(link.link)}
                        key={index}
                    >
                        {getIconByName(link.icon)}
                        {link.name}
                    </Button>
                )
            case "modal":
                return (
                    <Button
                        className="tab-button"
                        size="sm"
                        radius="full"
                        onPress={onInfoOpen}
                        key={index}
                        isIconOnly={!link.name}
                    >
                        {getIconByName(link.icon)}
                        {link.name ? link.name : null}
                    </Button>
                )
            default:
                return null
        }
    }

    const imageBackground = manifest?.assets.backgroundImage;
    // const imageVideo = manifest.images.find((i) => i.type === "background-video");

    return (
        <section className='mod-view' style={{
            // @ts-ignore
            "--mod-bg": imageBackground ? `url(${imageBackground})` : null
        }}>
            <div className="flex flex-row justify-between w-full">
                <div className="flex gap-3">
                    {
                        menu.map((item) => (
                            <Button
                                className={classNames("tab-button drop-shadow-lg", item.id === activeTab ? "active" : null)}
                                variant="solid"
                                radius='full'
                                size='sm'
                                onPress={() => setActiveTab(item.id)}
                                key={item.id}
                            >
                                {item.icon}
                                {item.name}
                            </Button>
                        ))
                    }
                </div>

                {/* <Button
                        className={classNames("tab-button", activeTab === "settings" ? "active" : null)}
                        variant="solid"
                        radius='full'
                        size='sm'
                        onClick={() => setActiveTab("settings")}
                        isIconOnly
                    >
                        <IconSettingsFilled size={20} />
                    </Button> */}
            </div>

            {
                activeTab === "mod" ? (
                    <div className="flex-1 items-start gap-4 grid grid-rows-[1fr_57px] w-full">
                        <div className="relative rounded-xl w-full h-full overflow-hidden select-none'">
                            <h1 className="text-light mod-name">
                                {manifest.name}
                            </h1>

                            <p className="w-full max-w-[800px] text-light text-md text-left mod-description">{manifest?.description}</p>

                            {manifest && !!manifest.links?.length ? (
                                <div className="flex justify-start gap-2 mt-4 w-auto">
                                    {
                                        manifest.links.map((link, index) => getManifestLink(link, index))
                                    }
                                </div>
                            ) : null}

                            {import.meta.env.MODE !== "production" ? (
                                <>
                                    {
                                        isInstalled ? (
                                            <>
                                                <div className='flex flex-row gap-2 mt-4 w-full'>
                                                    <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                        <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod</span>
                                                        <pre style={{ fontSize: "8px" }}>
                                                            ID: {manifest?.id} <br />
                                                            FILE: {manifest?.file} <br />
                                                        </pre>
                                                    </div>

                                                    <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                        <span className='font-bold text-center' style={{ fontSize: "8px" }}>Variation</span>
                                                        <pre style={{ fontSize: "8px" }}>
                                                            ID: {variation?.id} <br />
                                                            NAME: {variation?.name} <br />
                                                            MOD LOADER: {variation?.modLoader}<br />
                                                        </pre>
                                                    </div>

                                                    <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                        <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod Loader</span>
                                                        <pre style={{ fontSize: "8px" }}>
                                                            ID: {modLoader?.id} <br />
                                                            RELEASE: {modLoader?.release} <br />
                                                            FILE: {modLoader?.file}<br />
                                                        </pre>
                                                    </div>

                                                    <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                        <span className='font-bold text-center' style={{ fontSize: "8px" }}>Releases</span>
                                                        <pre style={{ fontSize: "8px" }}>
                                                            MOD VERSION: {release?.version} <br />
                                                            MOD LOADER VERSION: {modLoaderRelease?.version} <br />
                                                        </pre>
                                                    </div>

                                                    <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                        <span className='font-bold text-center' style={{ fontSize: "8px" }}>Installed</span>
                                                        <pre style={{ fontSize: "8px" }}>
                                                            MOD VERSION: {installedMod?.version} - {installedMod?.variation} <br />
                                                            MOD LOADER VERSION: {installedModLoader?.version} - {installedModLoader?.id} <br />
                                                        </pre>
                                                    </div>
                                                </div>
                                            </>
                                        ) : (
                                            <>
                                                <div className='flex flex-col bg-light mt-4 p-1 rounded-lg h-auto max-h-[80px] overflow-auto text-dark'>
                                                    <span className='font-bold text-center' style={{ fontSize: "8px" }}>Manifest</span>
                                                    <pre style={{ fontSize: "8px", textWrap: "wrap" }}>{JSON.stringify(manifest, null, 4)}</pre>
                                                </div>
                                            </>
                                        )
                                    }


                                    <div className="flex gap-2 mt-4">
                                        <Chip
                                            color={isInstalled ? "success" : "danger"}
                                            variant="solid"
                                            size="md"
                                        >
                                            Mod installed
                                        </Chip>

                                        <Chip
                                            color={installedModLoader ? "success" : "danger"}
                                            variant="solid"
                                            size="md"
                                        >
                                            Mod loader installed
                                        </Chip>

                                        <Chip
                                            color={hasUpdate ? "success" : "danger"}
                                            variant="solid"
                                            size="md"
                                        >
                                            Mod update
                                        </Chip>

                                        <Chip
                                            color={hasModLoaderUpdate ? "success" : "danger"}
                                            variant="solid"
                                            size="md"
                                        >
                                            Mod loader update
                                        </Chip>

                                        <Chip
                                            color={isDownloading ? "success" : "danger"}
                                            variant="solid"
                                            size="md"
                                        >
                                            Downloading
                                        </Chip>
                                    </div>
                                </>

                            ) : null}
                        </div>

                        <div className='flex flex-1 justify-between items-end gap-2 w-full'>

                            {
                                manifest ? (
                                    <div className='flex flex-wrap gap-2'>
                                        {appConfig && !gamePath ? (
                                            <div
                                                className='flex justify-start items-center gap-1 bg-light px-2 py-1 rounded-full min-w-0 font-semibold text-dark text-md'>
                                                <IconInfoCircleFilled size={20} />
                                                <div className='flex items-center text-sm'>
                                                    Set game path in

                                                    <Button
                                                        className='ml-2 h-[18px] active tab-button'
                                                        size='sm'
                                                        radius='full'
                                                        onPress={openSettings}
                                                    >
                                                        Settings
                                                    </Button>
                                                </div>
                                            </div>
                                        ) : null}


                                        {
                                            appConfig && variation ? (
                                                <div
                                                    className='flex flex-col justify-end items-start gap-1 bg-light px-2 py-1 rounded-lg min-w-0 select-none'>
                                                    {appConfig && installedModLoader ? (
                                                        <div
                                                            className='flex justify-start items-center gap-1 rounded-full min-w-0 font-semibold text-dark text-md'>
                                                            <IconCpu size={20} />
                                                            <div
                                                                className='overflow-hidden text-sm text-ellipsis whitespace-nowrap'>
                                                                Mod Loader: {installedModLoader.version}
                                                            </div>
                                                        </div>
                                                    ) :
                                                        <Spinner size='sm' color='current' className='text-dark' />
                                                    }

                                                    {appConfig && manifest && variation ? (
                                                        <>
                                                            <Divider className="bg-dark opacity-30" />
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

                                        {getManageModButton}

                                        <Dropdown
                                            classNames={{ content: "max-w-[400px] min-w-[120px]" }}
                                            radius='sm'
                                            className={classNames("bg-light p-0 nier-automata")}
                                            placement="top-start"
                                        >
                                            <DropdownTrigger>
                                                <Button
                                                    className="rounded-r-lg active lg lg tab-button"
                                                    size="md"
                                                    radius="none"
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
                                                                        className='outline-none text-left outlined tab-button-dark'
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

                                                {isInstalled ? (
                                                    <DropdownItem
                                                        className='outline-none text-left tab-button'
                                                        as={Button}
                                                        startContent={<IconTrashFilled size={16} />}
                                                        onPress={() => onAction("uninstall", manifest, variation, appConfig)}
                                                        textValue='Uninstall'
                                                        key={'uninstall'}
                                                    >
                                                        <b>Uninstall</b>
                                                    </DropdownItem>
                                                ) : null}

                                                <DropdownItem
                                                    className='outline-none text-left tab-button'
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
                                    </div>
                                ) : null
                            }
                        </div>
                    </div>
                ) : null
            }

            {
                activeTab === "videos" ? (
                    <div className="flex-col flex-1 items-start w-full overflow-auto select-none">
                        {
                            manifest.assets.videos.map((video, index) => (
                                <div className="relative mb-4 rounded-xl w-full h-auto" key={"asset-video-" + index}>
                                    <h1 className="text-light asset-name">
                                        {video.name}
                                    </h1>

                                    {
                                        video.description ? (
                                            <p className="w-full max-w-[800px] text-light text-md text-left asset-description">
                                                {video.description}
                                            </p>
                                        ) : null
                                    }

                                    {
                                        video.type === "youtube" ? (
                                            <iframe
                                                className="rounded-xl"
                                                width="560"
                                                height="300"
                                                src="https://www.youtube.com/embed/kFfPiH2uyf8?si=pD0QTxnkRFJZMDYO"
                                                title="YouTube video player"
                                                frameBorder="0"
                                                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                                                referrerPolicy="strict-origin-when-cross-origin"
                                                sandbox="allow-forms allow-scripts allow-pointer-lock allow-same-origin allow-popups allow-popups-to-escape-sandbox"
                                                allowFullScreen></iframe>
                                        ) : null
                                    }
                                </div>
                            ))
                        }
                    </div>
                ) : null
            }

            {/* INFO MODAL */}
            <Modal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isInfoOpen}
                onOpenChange={onInfoOpenChange}
                scrollBehavior="inside"
                closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
                size='2xl'
            >
                <ModalContent>
                    {() => (
                        <ModalBody
                            className="gap-2 p-4 pt-2"
                            dangerouslySetInnerHTML={{
                                __html: (manifest.links.find((link) => link.type === "modal") as ModManifestModal)?.modal
                            }}
                        />
                    )}
                </ModalContent>
            </Modal>

        </section>
    )
}
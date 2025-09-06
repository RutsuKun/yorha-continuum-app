import classNames from 'classnames';
// import useOsType from '../hooks/use-os-type';
import { AppConfig } from '../config';
import {
    Avatar,
    Button,
    Card,
    CardBody,
    CardHeader, Divider,
    Dropdown,
    DropdownItem,
    DropdownMenu,
    DropdownSection,
    DropdownTrigger,
    Modal,
    ModalBody,
    ModalContent,
    Skeleton,
    Spinner,
    useDisclosure
} from '@nextui-org/react';
import {
    IconArrowDown,
    IconBrandDiscord,
    IconBrandPatreon,
    IconBrandPaypal,
    IconBrandYoutube,
    IconCash,
    IconCpu,
    IconGitBranch,
    IconHome,
    IconInfoCircle,
    IconInfoCircleFilled,
    IconInfoSmall,
    IconMenu2,
    IconPlayerPlayFilled,
    IconSettingsFilled,
    IconTrashFilled,
    IconX
} from '@tabler/icons-react';
import { Manifest, ModLoaderManifest, ModManifest, ModManifestLinkType, ModManifestVariation, ManifestRelease } from '../interfaces';
import {
    ReactNode,
    useCallback,
    useEffect,
    useMemo,
    useState
} from 'react';
import * as shell from "@tauri-apps/plugin-shell"
import { fetchRelease } from '../hooks/use-manifests';

interface MenuItem {
    id: string;
    icon: ReactNode;
    name: string;
}

// interface NewsItem {
//     author: {
//         avatar: string;
//         name: string;
//         username: string;
//     };
//     title: string;
//     message: string;
//     date: string;
// }

interface Props {
    appConfig: AppConfig;
    manifest: ModManifest;
    isGameInitializing: boolean;
    isGameOpened: boolean;
    gamePath: string;
    isLoading: boolean;
    getModLoaderById: (id: string) => ModLoaderManifest;
    installMod: (mod: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => Promise<void>;
    updateMod: (mod: Manifest, variation: ModManifestVariation) => Promise<void>;
    uninstallMod: (mod: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => Promise<void>;
    checkChecksumMod: (mod: Manifest) => Promise<boolean>;
    runGame: (modLoader: string) => void;
    setLoading: (loading: boolean) => void;
    openSettings: () => void;
}

export default function ModBox({
    appConfig,
    manifest,
    isGameInitializing,
    isGameOpened,
    gamePath,
    isLoading,
    getModLoaderById,
    installMod,
    updateMod,
    uninstallMod,
    setLoading,
    runGame,
    openSettings
}: Props) {
    const [activeTab, setActiveTab] = useState("mod");

    const { isOpen: isInfoOpen, onOpen: onInfoOpen, onOpenChange: onInfoOpenChange } = useDisclosure();

    const [isDownloading, setIsDownloading] = useState(false);
    const [isUninstalling, setIsUninstalling] = useState(false);
    const [isVerifying] = useState(false);

    // const [news, setNews] = useState<NewsItem[]>([]);
    // const [updates, setUpdates] = useState<NewsItem[]>([]);
    const [release, setRelease] = useState<ManifestRelease>(null);
    const [modLoaderRelease, setModLoaderRelease] = useState<ManifestRelease>(null);

    const changelogs = useMemo((): any[] => {
        return [];

        // if (activeTab === "news") {
        //     return news;
        // }

        // if (activeTab === "updates") {
        //     return updates
        // }

        // return [];
    }, [activeTab]);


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

    const canRunGame = useMemo(() => !isLoading && !isGameInitializing && !isDownloading && !isUninstalling && !isVerifying && !isGameOpened && !!gamePath, [isLoading, isGameInitializing, isDownloading, isUninstalling, isVerifying, isGameOpened, gamePath]);

    // const osType = useOsType();



    const modLoader = useMemo(() => {
        if (!manifest || !appConfig || !variation) {
            return null;
        }

        return getModLoaderById(variation.modLoader);
    }, [manifest, variation, appConfig, appConfig?.installed]);

    const onAction = useCallback(async (action: 'install' | 'uninstall' | 'update' | 'check', manifest: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => {
        try {
            setLoading(true);
            switch (action) {
                case "install":
                    setIsDownloading(() => true);
                    await installMod(manifest, variation, appConfig);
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
                    await updateMod(manifest, variation);
                    setIsDownloading(() => false);

                    // setIsVerifying(true);
                    // await checkChecksumMod(manifest);
                    // setIsVerifying(false);
                    break;
                case "check":
                    // setIsVerifying(true);
                    // await checkChecksumMod(manifest);
                    // setIsVerifying(false);
                    break;
            }
            setLoading(false);
        } catch (error) {
            console.log('error', error, manifest);
            setLoading(false);
            setIsDownloading(() => false);
            setIsUninstalling(() => false);
        }
    }, [manifest, appConfig]);

    const menu = useMemo((): MenuItem[] => {
        const list = [
            {
                id: "mod",
                icon: <IconHome size={20} />,
                name: "Mod"
            }
        ];

        // if (manifest  && manifest.news) {
        //     list.push({
        //         id: "news",
        //         icon: <IconNews size={20} />,
        //         name: `News (${news.length})`
        //     });
        // }

        // if (manifest && manifest.updates) {
        //     list.push({
        //         id: "updates",
        //         icon: <IconCircleArrowDown size={20} />,
        //         name: `Updates (${updates.length})`
        //     });
        // }

        return list;
    }, [manifest]);

    // const fetchNews = async () => {

    //     if (manifest && !manifest.news) {
    //         return;
    //     }

    //     const response = await fetch((manifest as ModManifest).news, { method: "GET" });

    //     try {
    //         const data: NewsItem[] = await response.json();

    //         if (data) {
    //             setNews(data);
    //             return;
    //         }

    //         setNews([]);
    //     } catch (error) { }
    // }

    // const fetchUpdates = async () => {

    //     if (manifest && !manifest.updates) {
    //         return;
    //     }

    //     const response = await fetch((manifest as ModManifest).updates, { method: "GET" });

    //     try {
    //         const data: NewsItem[] = await response.json();

    //         if (data) {
    //             setUpdates(data);
    //             return;
    //         }

    //         setUpdates([]);
    //     } catch (error) {

    //     }
    // }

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

        if (isInstalled) {
            onAction("check", manifest, variation, appConfig);
        }
    }, [manifest?.id])

    // useEffect(() => {
    //     if (activeTab === "news") {
    //         fetchNews();
    //     }

    //     if (activeTab === "updates") {
    //         fetchUpdates();
    //     }
    // }, [activeTab]);

    const getManageModButton = useMemo(() => {

        if (!manifest) {
            return null
        }

        if (manifest.variations.length) {
            if (isInstalled) {
                if ((hasUpdate || hasModLoaderUpdate) && !isVerifying) {
                    return (
                        <Button
                            className="px-[10px] rounded-l-lg w-[250px] lg tab-button"
                            size="lg"
                            radius="none"
                            isDisabled={isGameOpened}
                            onClick={() => {
                                if (!isDownloading) {
                                    hasModLoaderUpdate ? onAction('update', getModLoaderById(installedModLoader.id), variation, appConfig) : onAction('update', manifest, variation, appConfig)
                                }
                            }}
                        >
                            <div
                                className='flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box'>
                                {!isDownloading ? <IconArrowDown size={24} className='transition-all' /> :
                                    <Spinner size='sm' color='current' />}
                            </div>

                            <span>
                                {isDownloading ? hasModLoaderUpdate ? "Updating Mod Loader" : 'Updating Mod' : hasModLoaderUpdate ? "Update Mod Loader" : "Update Mod"}
                            </span>
                        </Button>
                    )
                }

                return (
                    <Button
                        className="px-[10px] rounded-l-lg w-[250px] lg tab-button"
                        radius="none"
                        size="lg"
                        isDisabled={!gamePath || isGameOpened}
                        onPress={() => canRunGame ? runGame(variation.modLoader) : null}
                    >

                        <div className='flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box'>
                            {!isUninstalling && !isVerifying && !isDownloading ?
                                <IconPlayerPlayFilled className='transition-all' size={24} /> :
                                <Spinner size='sm' color='current' />}
                        </div>
                        <span>
                            {isVerifying ? 'Verifying Mod' : isDownloading ? 'Installing Mod' : isGameOpened ? 'Game Started' : `Play Game`}
                        </span>
                    </Button>
                )
            } else {
                return (
                    <Button
                        className="px-[10px] rounded-l-lg w-[250px] lg tab-button"
                        size="lg"
                        radius="none"
                        isDisabled={isGameOpened}
                        onClick={() => !isDownloading ? onAction("install", manifest, manifest.variations[0], appConfig) : null}
                    >
                        <div className='flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box'>
                            {!isDownloading ? <IconArrowDown className='transition-all' size={24} /> :
                                <Spinner size='sm' color='current' />}
                        </div>
                        <span>
                            {isDownloading ? 'Installing Mod' : `Install Mod`}
                        </span>
                    </Button>
                )
            }
        }

        return (
            <Button
                className="px-[10px] rounded-l-lg w-[250px] lg tab-button"
                size="lg"
                radius="none"
                isDisabled
            >
                <div className='flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box'>
                    <IconInfoSmall className='transition-all' size={36} />
                </div>
                <span>
                    Coming soon
                </span>
            </Button>
        )

    }, [appConfig, manifest, isReleased, isInstalled, isVerifying, isDownloading, isGameOpened, installedMod, hasUpdate, hasModLoaderUpdate])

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
                        className="tab-button-dark"
                        size="sm"
                        radius="full"
                        onClick={() => openLinkInBrowser(link.link)}
                        key={index}
                    >
                        {getIconByName(link.icon)}
                        {link.name}
                    </Button>
                )
            case "modal":
                return (
                    <Button
                        className="tab-button-dark"
                        size="sm"
                        radius="full"
                        onClick={onInfoOpen}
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

    return (
        <div
            className="mod-box"
        >
            <div className="mod-bg"></div>
            <div className="flex flex-col items-start gap-4 p-4 h-full cursor-default">

                <div className="flex flex-row justify-between w-full">
                    <div className="flex gap-3">
                        {
                            menu.map((item) => (
                                <Button
                                    className={classNames("tab-button", item.id === activeTab ? "active" : null)}
                                    variant="solid"
                                    radius='full'
                                    size='sm'
                                    onClick={() => setActiveTab(item.id)}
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

                {activeTab === "mod" ? <div className='flex-1 items-start gap-4 grid grid-rows-[1fr_57px] w-full'>

                    <div className='relative rounded-xl w-full h-full overflow-hidden select-none'>
                        {manifest ? <div
                            draggable={false}
                            className='flex flex-col justify-start items-start p-4 gap-2'
                            style={{
                                width: "100%",
                                height: "100%",
                                backgroundImage: `url("${manifest?.image}")`,
                                backgroundSize: "cover",
                                backgroundPosition: "center"
                            }}
                        >
                            {import.meta.env.MODE !== "production" ? (
                                isInstalled ? (
                                    <>
                                        <div className='flex flex-row gap-2 w-full'>
                                            <div className='text-dark bg-light rounded-lg p-1 flex-1 overflow-auto flex flex-col'>
                                                <span className='font-bold text-center' style={{ fontSize: "8px" }}>Variation</span>
                                                <pre style={{ fontSize: "8px", textWrap: "wrap" }}>{JSON.stringify(variation, null, 4)}</pre>
                                            </div>
                                            <div className='text-dark bg-light rounded-lg p-1 flex-1 overflow-auto flex flex-col'>
                                                <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod Loader</span>
                                                <pre style={{ fontSize: "8px", textWrap: "wrap" }}>{JSON.stringify(modLoader, null, 4)}</pre>
                                            </div>
                                        </div>
                                        <div className='flex flex-row gap-2 w-full'>
                                            <div className='text-dark bg-light rounded-lg p-1 flex-1 flex flex-col'>
                                                <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod Release</span>
                                                <pre style={{ fontSize: "8px" }}>{JSON.stringify(release, null, 4)}</pre>
                                            </div>

                                            <div className='text-dark bg-light rounded-lg p-1 flex-1 flex flex-col'>
                                                <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod Loader Release</span>
                                                <pre style={{ fontSize: "8px" }}>{JSON.stringify(modLoaderRelease, null, 4)}</pre>
                                            </div>
                                            <div className='text-dark bg-light rounded-lg p-1 flex-1 flex flex-col'>
                                                <span className='font-bold text-center' style={{ fontSize: "8px" }}>Installed Mod</span>
                                                <pre style={{ fontSize: "8px" }}>{JSON.stringify(installedMod, null, 4)}</pre>
                                            </div>
                                            <div className='text-dark bg-light rounded-lg p-1 flex-1 flex flex-col'>
                                                <span className='font-bold text-center' style={{ fontSize: "8px" }}>Installed Mod Loader</span>
                                                <pre style={{ fontSize: "8px" }}>{JSON.stringify(installedModLoader, null, 4)}</pre>
                                            </div>
                                            <div className='text-dark bg-light rounded-lg p-1 flex-1 flex flex-col'>
                                                <span className='font-bold text-center' style={{ fontSize: "8px" }}>State</span>
                                                <pre style={{ fontSize: "8px" }}>
                                                    Mod installed: {String(!!isInstalled)} <br />
                                                    Mod loader installed: {String(!!installedModLoader)} <br />
                                                    Mod update: {String(hasUpdate)}<br />
                                                    Mod loader update: {String(hasModLoaderUpdate)} <br />
                                                    Is downloading: {String(isDownloading)} <br />
                                                </pre>
                                            </div>
                                        </div>
                                    </>
                                ) : (
                                    <>
                                        <div className='text-dark bg-light rounded-lg p-1 overflow-auto flex flex-col h-auto max-h-[225px]'>
                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Manifest</span>
                                            <pre style={{ fontSize: "8px", textWrap: "wrap" }}>{JSON.stringify(manifest, null, 4)}</pre>
                                        </div>
                                    </>
                                )

                            ) : null}
                        </div> : <Skeleton className="rounded-lg w-full skeleton" />}

                        {manifest ? <div className='bottom-0 z-50 absolute p-4 w-full'
                            style={{ background: "rgba(78, 75, 66, 0.5)" }}>
                            <div className="font-extrabold text-light text-xl">
                                {manifest?.name}
                            </div>

                            <p className="w-full max-w-[800px] text-left text-light text-sm">{manifest?.description}</p>

                            {manifest && !!manifest.links?.length ? (
                                <div className="flex justify-start gap-2 mt-4 w-auto">
                                    {
                                        manifest.links.map((link, index) => getManifestLink(link, index))
                                    }
                                </div>
                            ) : null}
                        </div> : null}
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
                                                    onClick={openSettings}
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
                                                            className='text-ellipsis text-sm whitespace-nowrap overflow-hidden'>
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
                                                                className='text-ellipsis text-sm whitespace-nowrap overflow-hidden'>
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
                                                                    className='text-left outline-none outlined tab-button-dark'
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
                                                    className='text-left outline-none tab-button'
                                                    as={Button}
                                                    startContent={<IconTrashFilled size={16} />}
                                                    onClick={() => onAction("uninstall", manifest, variation, appConfig)}
                                                    textValue='Uninstall'
                                                    key={'uninstall'}
                                                >
                                                    <b>Uninstall</b>
                                                </DropdownItem>
                                            ) : null}

                                            <DropdownItem
                                                className='text-left outline-none tab-button'
                                                as={Button}
                                                startContent={<IconSettingsFilled size={16} />}
                                                onClick={openSettings}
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
                </div> : null}

                {
                    (activeTab === "news" || activeTab === "updates") ? (
                        <div
                            className='w-full overflow-auto'
                        >
                            {
                                changelogs.map((item, index) => (
                                    <Card className="w-full nier-card"
                                        style={{ marginBottom: changelogs.length - 1 !== index ? "1rem" : null }}
                                        key={'news' + index}>
                                        <CardHeader className="justify-between">
                                            <div className="flex gap-3">
                                                <Avatar radius="full" size="md" src={item.author.avatar} />
                                                <div className="flex flex-col justify-center items-start gap-1">
                                                    <h4 className="font-bold text-nier-dark text-small leading-none">
                                                        {item.author.name}
                                                    </h4>
                                                    <h5 className="text-nier-dark text-xs leading-none tracking-tight">
                                                        {item.author.username}
                                                    </h5>
                                                </div>
                                            </div>

                                            <span className='text-nier-dark text-xs leading-none tracking-tight'>
                                                {item.date}
                                            </span>
                                        </CardHeader>
                                        <CardBody className="px-3 pt-0 h-full text-small">
                                            <h2 className='mb-3 font-bold text-lg'>{item.title}</h2>
                                            <p dangerouslySetInnerHTML={{ __html: item.message }}></p>
                                        </CardBody>
                                        {/* <CardFooter className="gap-3">
                                            <div className="flex gap-1">
                                                <p className="font-semibold text-default-400 text-small">50.4K</p>
                                                <p className="text-default-400 text-small">likes</p>
                                            </div>
                                            <div className="flex gap-1">
                                                <p className="font-semibold text-default-400 text-small">97.1K</p>
                                                <p className="text-default-400 text-small">views</p>
                                            </div>
                                        </CardFooter> */}
                                    </Card>
                                ))
                            }
                        </div>
                    ) : null
                }
            </div>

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
                                __html: manifest.links.find((link) => link.type === "modal")?.modal
                            }}
                        />
                    )}
                </ModalContent>
            </Modal>
        </div>
    )
}
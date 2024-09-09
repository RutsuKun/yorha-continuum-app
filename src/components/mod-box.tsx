import classNames from 'classnames';
import useOsType from '../hooks/use-os-type';
import { AppConfig, InstalledMod } from '../config';
import {
    Avatar,
    Button,
    Card,
    CardBody,
    CardHeader,
    Chip,
    Dropdown,
    DropdownItem,
    DropdownMenu,
    DropdownTrigger,
    Image,
    Input,
    Skeleton
} from '@nextui-org/react';
import { fetch } from '@tauri-apps/api/http';
import {
    IconCircleArrowDown,
    IconHome,
    IconNews,
    IconTrash
} from '@tabler/icons-react';
import { ModDllManifest, ModManifest, ModManifestVariation } from '../interfaces';
import {
    ReactNode,
    useCallback,
    useEffect,
    useMemo,
    useState
} from 'react';

interface MenuItem {
    id: string;
    icon: ReactNode;
    name: string;
}

interface NewsItem {
    author: {
        avatar: string;
        name: string;
        username: string;
    };
    title: string;
    message: string;
    date: string;
}

interface Props {
    appConfig: AppConfig;
    activeGame: string;
    manifest: ModManifest;
    installedModLoader: InstalledMod;
    isGameOpened: boolean;
    isOverlay: boolean;
    installMod: (mod: ModManifest, variation: ModManifestVariation, appConfig: AppConfig) => Promise<void>;
    updateMod: (mod: ModManifest, variation: ModManifestVariation) => Promise<void>;
    uninstallMod: (mod: ModManifest, appConfig: AppConfig) => Promise<void>;
    checkChecksumMod: (mod: ModManifest) => Promise<boolean>;
    runGame: () => void;
    setLoading: (loading: boolean) => void;
}

export default function ModBox({
    isOverlay,
    appConfig,
    activeGame,
    manifest,
    installedModLoader,
    isGameOpened,
    installMod,
    updateMod,
    uninstallMod,
    setLoading
}: Props) {
    const [activeTab, setActiveTab] = useState("mod");

    const [isDownloading, setIsDownloading] = useState(false);
    const [isUninstalling, setIsUninstalling] = useState(false);
    const [isVerifying] = useState(false);

    const [news, setNews] = useState<NewsItem[]>([]);
    const [updates, setUpdates] = useState<NewsItem[]>([]);

    const changelogs = useMemo(() => {
        if (activeTab === "news") {
            return news;
        }

        if (activeTab === "updates") {
            return updates
        }

        return [];
    }, [activeTab, news, updates]);


    const appData = useMemo(() => appConfig && manifest ? appConfig.installed.mods.find((m) => m.id === manifest.id) : null, [manifest, appConfig]);

    const isInstalled = useMemo(() => appConfig && manifest ? !!appConfig.installed.mods.find((m) => m.id === manifest.id) : false, [manifest, appConfig]);

    const isReleased = useMemo(() => manifest && manifest.type === "mod-dll" ? manifest.variations && manifest.variations.length !== null : false, [manifest]);
    const hasUpdate = useMemo(() => appData && manifest && manifest.type === "mod-dll" ? appData.version !== manifest?.variations.find((v) => v.id === appData.variation).version : false, [appData, manifest]);

    const variation = useMemo(() => {
        if (!appData || manifest.type === "mod-loader") {
            return
        }

        return manifest.variations.find((v) => v.id === appData.variation)
    }, [appData, manifest]);


    const osType = useOsType();


    const onAction = useCallback(async (action: 'install' | 'uninstall' | 'update' | 'check', variation: ModManifestVariation, appConfig: AppConfig) => {
        try {
            setLoading(true);
            switch (action) {
                case "install":
                    setIsDownloading(true);
                    await installMod(manifest, variation, appConfig);
                    setIsDownloading(false);

                    // setIsVerifying(true);
                    // await checkChecksumMod(manifest);
                    // setIsVerifying(false);
                    break;
                case "uninstall":
                    setIsUninstalling(true);
                    await uninstallMod(manifest, appConfig);
                    setIsUninstalling(false);
                    break;
                case "update":
                    setIsDownloading(true);
                    await updateMod(manifest, variation);
                    setIsDownloading(false);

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

        if (manifest && manifest.type !== "mod-loader" && manifest.news) {
            list.push({
                id: "news",
                icon: <IconNews size={20} />,
                name: `News (${news.length})`
            });
        }

        if (manifest && manifest.type !== "mod-loader" && manifest.updates) {
            list.push({
                id: "updates",
                icon: <IconCircleArrowDown size={20} />,
                name: `Updates (${updates.length})`
            });
        }

        return list;
    }, [manifest, news, updates]);

    const fetchNews = async () => {

        if (manifest && manifest.type !== "mod-loader" && !manifest.news) {
            return;
        }

        const { data } = await fetch<NewsItem[]>((manifest as ModDllManifest).news, { method: "GET" });

        if (data) {
            setNews(data);
            return;
        }

        setNews([]);
    }

    const fetchUpdates = async () => {

        if (manifest && manifest.type !== "mod-loader" && !manifest.updates) {
            return;
        }

        const { data } = await fetch<NewsItem[]>((manifest as ModDllManifest).updates, { method: "GET" });

        if (data) {
            setUpdates(data);
            return;
        }

        setUpdates([]);
    }

    useEffect(() => {
        setActiveTab("mod");

        if (!manifest) {
            return;
        }

        fetchNews();
        fetchUpdates();

        setIsDownloading(false);
        setIsUninstalling(false);

        if (isInstalled) {
            onAction("check", variation, appConfig);
        }
    }, [manifest])

    useEffect(() => {
        if (activeTab === "news") {
            fetchNews();
        }

        if (activeTab === "updates") {
            fetchUpdates();
        }
    }, [activeTab]);

    const getManageModContent = useMemo(() => {

        if (!manifest) {
            return null
        }

        if (manifest.type !== "mod-loader" && manifest.variations.length) {
            if (isInstalled) {
                if (hasUpdate && !isVerifying) {
                    return (
                        <div className="flex gap-3 mt-4">
                            <Button
                                className="tab-button"
                                size="md"
                                radius="full"
                                isLoading={isDownloading}
                                isDisabled={isGameOpened}
                                onClick={() => onAction('update', variation, appConfig)}
                            >
                                {!isDownloading ? <IconCircleArrowDown size={18} /> : null}
                                {isDownloading ? 'Updating the mod in progress' : `Update ${variation.version} (${variation.size})`}
                            </Button>

                            <Button
                                className="tab-button"
                                size="md"
                                radius="full"
                                isLoading={isUninstalling || isVerifying}
                                isDisabled={isDownloading || isGameOpened}
                                onClick={() => onAction('uninstall', variation, appConfig)}
                            >
                                {!isUninstalling && !isVerifying ? <IconTrash size={18} /> : null}
                                {isVerifying ? 'Verifying the mod in progress' : `Uninstall (${appData.version})`}
                            </Button>
                        </div>
                    )
                }

                return (
                    <Button
                        className="tab-button"
                        size="md"
                        radius="full"
                        isLoading={isUninstalling || isVerifying || isDownloading}
                        isDisabled={isDownloading || isGameOpened}
                        onClick={() => onAction('uninstall', variation, appConfig)}
                    >
                        {!isUninstalling && !isVerifying && !isDownloading ? <IconTrash size={18} /> : null}
                        {isVerifying ? 'Verifying the mod in progress' : isDownloading ? 'Installing the mod in progress' : `Uninstall (${appData.version})`}
                    </Button>
                )
            } else {

                if (manifest.variations.length === 1) {
                    return (
                        <Button
                            className="tab-button"
                            size="md"
                            radius="full"
                            isLoading={isDownloading}
                            isDisabled={isGameOpened}
                            onClick={() => onAction("install", manifest.variations[0], appConfig)}
                        >
                            {!isDownloading ? <IconCircleArrowDown size={18} /> : null}
                            {isDownloading ? 'Installing the mod in progress' : `Install`}
                        </Button>
                    )
                }

                return (
                    <Dropdown
                        classNames={{ content: "max-w-[400px] min-w-[170px]" }}
                        radius='sm'
                        className={classNames("bg-light p-0", activeGame)}
                        placement="top-start"
                    >
                        <DropdownTrigger>
                            <Button
                                className="tab-button"
                                size="md"
                                radius="full"
                                isLoading={isDownloading}
                                isDisabled={isGameOpened}
                            >
                                {!isDownloading ? <IconCircleArrowDown size={18} /> : null}
                                {isDownloading ? 'Installing the mod in progress' : `Install`}
                            </Button>
                        </DropdownTrigger>
                        <DropdownMenu variant="faded" aria-label="Dropdown menu with description">
                            {
                                manifest.variations.map((variation) => (
                                    <DropdownItem
                                        key={variation.id}
                                        className='text-left outline-none tab-button'
                                        as={Button}
                                        onClick={() => onAction("install", variation, appConfig)}
                                    >
                                        <div className='flex flex-col'>
                                            <span className='font-bold'>{variation.name} v{variation.version} ({variation.size})</span>
                                            <span className='text-sm'>{variation.description}</span>
                                        </div>
                                    </DropdownItem>
                                ))
                            }
                        </DropdownMenu>
                    </Dropdown>
                )
            }
        }

        return (
            <Button className="tab-button" size="md" radius="full" isDisabled>
                Coming soon
            </Button>
        )

    }, [appConfig, manifest, isReleased, isInstalled, isVerifying, isDownloading, isGameOpened, appData, hasUpdate])

    return (
        <div
            className="mod-box"
        >
            <div className="mod-bg"></div>
            <div className="flex flex-col justify-between items-start gap-4 p-4 h-full cursor-default">

                <div className="flex flex-row justify-between w-full">
                    <div className="flex flex-row gap-3">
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

                {activeTab === "mod" ? <div className='flex flex-col justify-between items-start gap-1 w-full h-full'>

                    <div className='relative rounded-xl overflow-hidden'>
                        {manifest ? <Image
                            src={manifest?.image}
                            height="280px"
                        /> : <Skeleton className="rounded-lg w-[492px] h-[280px] skeleton" />}

                        {manifest ? <div className='bottom-0 z-50 absolute px-2 py-4 w-full' style={{ background: "rgba(0,0,0,.4)" }}>
                            <div className="font-extrabold text-white text-xl">
                                {manifest?.name}
                            </div>

                            <p className="w-full max-w-[800px] text-left text-sm">{manifest?.description}</p>
                        </div> : null}
                    </div>

                    {!isOverlay ? (
                        <div className='flex justify-between items-end gap-5 w-full'>
                            <div className='flex flex-col justify-end items-start gap-5'>
                                {getManageModContent}
                            </div>


                            {
                                installedModLoader ? (
                                    <Chip
                                        className={classNames("tab-button chip")}
                                        size='sm'
                                        radius='sm'
                                    >
                                        Installed Mod Loader: {installedModLoader.version}
                                    </Chip>
                                ) : null
                            }
                        </div>
                    ) : null}
                </div> : null}

                {
                    (activeTab === "news" || activeTab === "updates") ? (
                        <div
                            className='w-full overflow-auto'
                            style={{ height: osType === "macos" ? "329px" : '356px' }}
                        >
                            {
                                changelogs.map((item, index) => (
                                    <Card className="w-full nier-card" style={{ marginBottom: changelogs.length - 1 !== index ? "1rem" : null }} key={'news' + index}>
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

                {
                    activeTab === "settings" ? (
                        <div className='flex flex-col justify-between items-start p-3 rounded-[10px] w-full h-full nier-card'>
                            <div>
                                <div className='flex flex-row gap-3 max-w-[300px]'>
                                    <Input
                                        label="Server Host"
                                        size="sm"
                                        classNames={{
                                            inputWrapper: "bg-dark",
                                            label: "text-light",
                                            description: "text-dark font-semibold"
                                        }}
                                        maxLength={15}
                                        description="e.g. 127.0.0.1"
                                    />

                                    <Input
                                        label="Server Port"
                                        size="sm"
                                        className='max-w-[100px]'
                                        classNames={{
                                            inputWrapper: "bg-dark",
                                            label: "text-light",
                                            description: "text-dark font-semibold"
                                        }}
                                        maxLength={5}
                                        description="e.g. 12345"
                                    />
                                </div>
                            </div>

                            <Button
                                className="active tab-button"
                                variant="solid"
                                radius='full'
                                size='sm'
                                onClick={() => { }}
                            >
                                Save
                            </Button>
                        </div>
                    ) : null
                }
            </div>
        </div>
    )
}
import classNames from 'classnames';
import useOsType from '../hooks/use-os-type';
import { AppConfig } from '../config';
import {
    Avatar,
    Button,
    Card,
    CardBody,
    CardHeader,
    Input
} from '@nextui-org/react';
import { fetch } from '@tauri-apps/api/http';
import {
    IconCircleArrowDown,
    IconHome,
    IconNews,
    IconTrash
} from '@tabler/icons-react';
import { ModInfo, ModManifest } from '../interfaces';
import {
    ReactNode,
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
    mod: ModInfo;
    manifests: ModManifest[];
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
    manifests,
    isGameOpened,
    installMod,
    updateMod,
    uninstallMod,
    checkChecksumMod,
    setLoading
}: Props) {
    const [activeTab, setActiveTab] = useState("mod");

    const [isDownloading, setIsDownloading] = useState(false);
    const [isUninstalling, setIsUninstalling] = useState(false);
    const [isVerifying, setIsVerifying] = useState(false);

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


    const modManifest = useMemo(() => manifests.find((m) => m.id === mod.id), [mod, manifests]);

    const appData = useMemo(() => appConfig ? appConfig.installedMods.find((m) => m.id === mod.id) : null, [mod, appConfig, modManifest]);

    const isInstalled = useMemo(() => appConfig ? !!appConfig.installedMods.find((m) => m.id === mod.id) : false, [mod, appConfig]);

    const isReleased = useMemo(() => manifests.find((m) => m.id === mod.id)?.version !== null, [mod, manifests]);
    const hasUpdate = useMemo(() => appData ? appData.version !== modManifest?.version : false, [appData, mod, modManifest]);

    const osType = useOsType();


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


    const menu = useMemo((): MenuItem[] => {
        if (mod.id === "pvp") {
            return [
                {
                    id: "mod",
                    icon: <IconHome size={20} />,
                    name: "Mod"
                },
                // {
                //     id: "servers",
                //     icon: <IconServer size={20} />,
                //     name: "Servers"
                // },
                {
                    id: "news",
                    icon: <IconNews size={20} />,
                    name: `News (${news.length})`
                },
                {
                    id: "updates",
                    icon: <IconCircleArrowDown size={20} />,
                    name: `Updates (${updates.length})`
                },
            ]
        }

        return [
            {
                id: "mod",
                icon: <IconHome size={20} />,
                name: "Mod"
            }
        ]
    }, [mod, news, updates]);

    const fetchNews = async () => {
        const { data } = await fetch<{ [index: string]: NewsItem[] }>('https://git.yasupa.de/RutsuKun/nams-releases/raw/branch/master/news.json', { method: "GET" });

        if (data[mod.id]) {
            setNews(data[mod.id]);
            return;
        }

        setNews([]);
    }

    const fetchUpdates = async () => {
        const { data } = await fetch<{ [index: string]: NewsItem[] }>('https://git.yasupa.de/RutsuKun/nams-releases/raw/branch/master/updates.json', { method: "GET" });

        if (data[mod.id]) {
            setUpdates(data[mod.id]);
            return;
        }

        setUpdates([]);
    }

    useEffect(() => {
        setActiveTab("mod");
        fetchNews();
        fetchUpdates();

        setIsDownloading(false);
        setIsUninstalling(false);

        if (isInstalled) {
            onAction("check");
        }
    }, [mod, modManifest])

    useEffect(() => {
        if (activeTab === "news") {
            fetchNews();
        }

        if (activeTab === "updates") {
            fetchUpdates();
        }
    }, [activeTab]);

    return (
        <div
            className="mod-box"
        >
            <div className="mod-bg" style={{ background: activeTab === "mod" ? `url(${mod.image})` : 'rgba(205, 200, 176, 0.5)' }}></div>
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

                {activeTab === "mod" ? <div className='flex flex-col justify-end items-start gap-5'>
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
                                {!isDownloading ? <IconCircleArrowDown size={18} /> : null}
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
                                            {!isDownloading ? <IconCircleArrowDown size={18} /> : null}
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
                                        {!isUninstalling && !isVerifying ? <IconTrash size={18} /> : null}
                                        {isVerifying ? 'Verifying the mod in progress' : 'Uninstall'}
                                    </Button>
                                </div>
                            </div>
                        )
                    }
                </div> : null}

                {
                    (activeTab === "news" || activeTab === "updates") ? (
                        <div
                            className='w-full overflow-auto'
                            style={{ height: osType === "macos" ? "315px" : '342px' }}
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
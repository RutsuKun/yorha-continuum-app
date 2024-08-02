import { AppConfig } from '../config';
import { Avatar, Button, Card, CardBody, CardFooter, CardHeader } from '@nextui-org/react';
import { IconBrandReddit, IconBrandTwitter, IconCircleArrowDown, IconDownload, IconHome, IconNews, IconServer, IconTrashFilled } from '@tabler/icons-react';
import { ModInfo, ModManifest } from '../interfaces';
import { ReactNode, useEffect, useMemo, useState } from 'react';
import classNames from 'classnames';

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
}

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
    const [activeTab, setActiveTab] = useState("mod");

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

    const menu = useMemo((): MenuItem[] => {
        if (mod.id === "pvp") {
            return [
                {
                    id: "mod",
                    icon: <IconHome size={20} />,
                    name: "Mod"
                },
                {
                    id: "servers",
                    icon: <IconServer size={20} />,
                    name: "Servers"
                },
                {
                    id: "news",
                    icon: <IconNews size={20} />,
                    name: "News (5)"
                },
                {
                    id: "updates",
                    icon: <IconCircleArrowDown size={20} />,
                    name: "Updates (2)"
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
    }, [mod]);

    const news: NewsItem[] = [
        {
            author: {
                avatar: "https://cdn.discordapp.com/guilds/1082424815803179089/users/259060705775452170/avatars/a_4aab1cc25cb887aff0abe5f4435d3679.gif?size=128",
                name: "RutsuKun",
                username: "@rutsukun"
            },
            title: "Automata Online PvP Tournament and Alpha Release",
            message: `Hey ,

We know it’s been a while, but we’ve been hard at work, and we have some thrilling news to share! <br /><br />

Announcing the Nier: Automata Online PvP Tournament and Alpha Release!<br /><br />

<b>Join the Action:</b><br /><br />

&bull; <a href="#">Register for the Tournament or Join Our Discord for Updates</a><br />

&bull; <a href="#">Showcase</a><br />

&bull; Download the Alpha Release on Nexus Mods: Coming Sunday<br /><br />

<b>Tournament Details:</b><br /><br />

We’re excited to host our first-ever Nier: Automata online PvP tournament! This is your chance to showcase your skills and experience the competitive multiplayer mode we've been developing.<br /><br />

&bull; <b>Date:</b> Sunday, August 4th<br />

&bull; <b>Time:</b> 5 PM UTC / 17:00 GMT (suitable for both European and American players) <br />

&bull; <b>Format:</b> Single-elimination <br /><br />

<b>Alpha Release:</b> <br /><br />

Immediately following the tournament, we’ll be rolling out the alpha version of our multiplayer mod! Here’s what you can expect: <br /><br />

&bull; <b>Frame-Perfect Sync:</b> Experience multiplayer with perfectly synchronized attacks, thanks to our innovative rollback netcode. Our P2P netcode ensures smooth gameplay, even under high latency conditions. <br />

&bull; <b>Simple installation and usage:</b> RutsuKun has worked on a launcher that installs and starts the mod with a single click! <br />

&bull; <b>All Attacks Supported:</b> We support all attacks from the single-player game without any imperfections. <br />

&bull; <b>PvP Mode:</b> So far, we have crafted the PvP mode for you to enjoy competitive battles. <br /><br />

<b>Why This Matters:</b> <br /><br />

Nier: Automata has hundreds of unique attacks and a deep combat system that we know you love. We have been working tirelessly to bring you a multiplayer experience that stays true to the game’s essence. The community has been eagerly awaiting this, and we can’t wait for you to try it out! <br /><br />

<b>Why Now?</b> <br /><br />

We decided to release the alpha on Sunday because we fixed the last major source of desyncs, ensuring a smooth and enjoyable experience for all players. <br /><br />

Your feedback will be invaluable as we move forward, so we’re looking forward to your participation and thoughts! <br /><br />

Let’s make history together in Nier: Automata!
            `
        },
        {
            author: {
                avatar: "https://cdn.discordapp.com/guilds/1082424815803179089/users/259060705775452170/avatars/a_4aab1cc25cb887aff0abe5f4435d3679.gif?size=128",
                name: "RutsuKun",
                username: "@rutsukun"
            },
            title: "Test",
            message: "Hello in News"
        },
        {
            author: {
                avatar: "https://cdn.discordapp.com/guilds/1082424815803179089/users/259060705775452170/avatars/a_4aab1cc25cb887aff0abe5f4435d3679.gif?size=128",
                name: "RutsuKun",
                username: "@rutsukun"
            },
            title: "Test",
            message: "Hello in News"
        },
        {
            author: {
                avatar: "https://cdn.discordapp.com/guilds/1082424815803179089/users/259060705775452170/avatars/a_4aab1cc25cb887aff0abe5f4435d3679.gif?size=128",
                name: "RutsuKun",
                username: "@rutsukun"
            },
            title: "Test",
            message: "Hello in News"
        }
    ]

    useEffect(() => {
        // setActiveTab("mod");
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
            <div className="mod-bg" style={{ background: activeTab === "mod" ? `url(${mod.image})` : 'rgba(205, 200, 176, 0.5)' }}></div>
            <div className="flex flex-col justify-between items-start gap-4 p-4 h-full cursor-default">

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
                </div> : null}

                {
                    activeTab === "news" ? (
                        <div className='w-full h-[342px] overflow-auto'>
                            {
                                news.map((item, index) => (
                                    <Card className="w-full nier-card" style={{ marginBottom: news.length - 1 !== index ? "1rem" : null }}>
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
                                            <div className='flex gap-3'>
                                                <Button
                                                    className='active tab-button'
                                                    color="primary"
                                                    radius="full"
                                                    size="md"
                                                    variant="solid"
                                                    isIconOnly
                                                >
                                                    <IconBrandReddit size={18} />
                                                </Button>
                                                <Button
                                                    className='active tab-button'
                                                    color="primary"
                                                    radius="full"
                                                    size="md"
                                                    variant="solid"
                                                    isIconOnly
                                                >
                                                    <IconBrandTwitter size={18} />
                                                </Button>
                                            </div>
                                        </CardHeader>
                                        <CardBody className="px-3 h-full text-small pT-0">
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
        </div>
    )
}
import * as dialog from '@tauri-apps/plugin-dialog';
import * as updater from '@tauri-apps/plugin-updater';
import classNames from 'classnames';
import appIcon from './../assets/app-icon.svg';
import nierAutomataBg from './../assets/bg.png';
import useApi, { CheckDiscordUser } from '../hooks/use-api.tsx';
import useOsType from '../hooks/use-os-type.tsx';
import { app, core, webviewWindow } from '@tauri-apps/api';
import {
    Avatar,
    Button,
    Chip,
    Dropdown,
    DropdownItem,
    DropdownMenu,
    DropdownSection,
    DropdownTrigger,
    Image,
    Input,
    Modal,
    ModalBody,
    ModalContent,
    ModalFooter,
    ModalHeader,
    Skeleton,
    Spinner,
    useDisclosure
} from '@nextui-org/react';
import {
    IconBrandDiscordFilled,
    IconCircleArrowDown,
    IconCode,
    IconCodeDots,
    IconCrownFilled,
    IconEyeFilled,
    IconFileSettings,
    IconKey,
    IconLayoutGridFilled,
    IconSettingsFilled,
    IconSwords,
    IconUserFilled,
    IconX
} from '@tabler/icons-react';
import { invoke } from '@tauri-apps/api/core';
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import { PlayerInfo } from '../interfaces.ts';
import { parseIpcCommand, sendIpcCommand } from '../services/ipc.ts';
import { resolve } from '@tauri-apps/api/path';
import {
    useContext,
    useEffect,
    useMemo,
    useRef,
    useState
} from 'react';
import { Controller, useForm } from 'react-hook-form';
import { useLogto } from '@logto/react';
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { toast } from 'sonner';
import Browse from '../components/browse.tsx';
import Container from '../components/container.tsx';
import { AppContext } from '../context.tsx';
import ModView from '../components/mod-view.tsx';

interface ProfileForm {
    name: string;
    username: string;
}

export default function MainV2Screen() {
    const mainRef = useRef<webviewWindow.WebviewWindow>();
    // const overlayButtonRef = useRef<tauriWindow.WebviewWindow>();
    // const overlayRef = useRef<tauriWindow.WebviewWindow>();

    const [appVersion, setAppVersion] = useState<string>();

    const {
        currentTab,
        setCurrentTab,
        manifests,
        manifestsState,
        fetchManifests,
        appConfig,
        appDataPath,
        modLoadersPath,
        gamePath,
        initialization,
        getModLoaderById,
        setGamePath
    } = useContext(AppContext);

    const { signOut } = useLogto();
    const api = useApi();

    const [isLoading, setIsLoading] = useState(false);
    const [isGameInitializing, setIsGameInitializing] = useState(false);
    const [isGameOpened, setIsGameOpened] = useState(false);
    const [discordUser, setDiscordUser] = useState<CheckDiscordUser>(null);

    // const [appConfig, setAppConfig] = useState<AppConfig>();

    const {
        isOpen: isUpdaterOpen,
        onOpen: onUpdaterOpen,
        onOpenChange: onUpdaterChange,
        onClose: onUpdaterClose
    } = useDisclosure();
    const {
        isOpen: isInitializationOpen,
        onOpen: onInitializationOpen,
        onOpenChange: onInitializationChange,
        onClose: onInitializationClose
    } = useDisclosure();
    const {
        isOpen: isProfileOpen,
        onOpen: onProfileOpen,
        onClose: onProfileClose,
        onOpenChange: onProfileOpenChange
    } = useDisclosure();
    const [updaterManifest, setUpdaterManifest] = useState<updater.Update>(null);

    const [_gameStatus, setGameStatus] = useState<"opened" | "closed">("closed");
    const [_, setUnlistenIpcCommand] = useState<UnlistenFn>();
    const [__, setDiscordUsernameUnlistenFn] = useState<UnlistenFn>();
    const [___, setGameStatusUnlistenFn] = useState<UnlistenFn>();

    const { control, setValue, watch, handleSubmit, reset } = useForm<ProfileForm>({
        criteriaMode: "firstError",
        mode: "onChange"
    });

    const [isEasterEggActive, setIsEasterEggActive] = useState(false);


    const osType = useOsType();


    const openFileDialog = async () => {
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
        })

        if (selected) {
            await setGamePath(selected as string);
        }
    }

    const subscribeIpcCommand = async () => {
        console.log(`[IPC] subscribeIpcCommand()`);

        const unlisten = await listen("IpcCommand", (event) => {
            let { command, payload } = parseIpcCommand(event.payload as object)

            if (payload) {
                console.log(`[IPC] received command: (${command}) with payload: `, payload);
            } else {
                console.log(`[IPC] received command: (${command})`);
            }

            // if (command === "Pong") {
            //     setTimeout(() => {
            //         setModState(() => "connected");
            //     }, 1000);
            // }

            if (command === "GetPlayerInfo") {
                const isVip = discordUser && discordUser.hasPatreonRole;
                const isDev = discordUser && discordUser.hasDeveloperRole;

                if (!api.user && discordUser) {
                    sendIpcCommand("UpdatePlayerInfo", {
                        id: null,
                        name: `${discordUser.user.username} ${isVip ? "(VIP)" : isDev ? '(DEV)' : ''}`,
                        avatar: discordUser.user.avatar,
                        country: null
                    } as PlayerInfo);
                    return;
                }
                if (api.user) {
                    sendIpcCommand("UpdatePlayerInfo", {
                        id: api.user.sub,
                        name: `${api.user.name ? api.user.name : api.user.username} ${isVip ? "(VIP)" : isDev ? '(DEV)' : ''}`,
                        avatar: api.user.picture,
                        country: null
                    } as PlayerInfo);
                    return;
                }
            }

        });

        setUnlistenIpcCommand((oldUnlisten) => {
            if (oldUnlisten) {
                oldUnlisten();
            }

            return unlisten
        });
    }

    const subscribeDiscordUser = async () => {
        const unlisten = await listen<{
            id: string,
            username: string
        }>("discord-user", async (event) => {
            if (event.payload) {
                console.log("[DISCORD USER] IPC", event.payload);

                const user = await api.checkDiscordUserById(event.payload.id);

                console.log("[DISCORD USER] ", user);

                if (user) {
                    setDiscordUser((prev) => {
                        if (!prev || prev && prev.user.username !== user.user.username) {
                            console.log("[DISCORD USERNAME] ", event.payload.username);
                            return user;
                        }


                        return prev;
                    });
                } else {
                    setDiscordUser((prev) => {
                        if (!prev || prev && prev.user.username !== event.payload.username) {
                            console.log("[DISCORD USERNAME] ", event.payload.username);
                            return {
                                user: {
                                    id: event.payload.id,
                                    name: null,
                                    username: event.payload.username,
                                    avatar: null,
                                },
                                hasPatreonRole: false,
                                hasDeveloperRole: false
                            };
                        }

                        return prev;
                    });
                }


            } else {
                setDiscordUser(() => null);
            }
        });

        setDiscordUsernameUnlistenFn((oldUnlisten) => {
            if (oldUnlisten) {
                oldUnlisten();
            }

            return unlisten
        });
    }

    const checkGameStatus = async () => {
        const unlisten = await listen("game-status", (event) => {
            if (event.payload === "opened") {
                setGameStatus("opened");
                setIsGameOpened(() => true);
            }

            if (event.payload === "closed") {
                setGameStatus("closed");
                setIsGameOpened(() => false);
            }
        });

        setGameStatusUnlistenFn((oldUnlisten) => {
            if (oldUnlisten) {
                oldUnlisten();
            }

            return unlisten
        });
    }

    const runGame = async (modLoader: string) => {
        try {
            const modLoaderPath = await resolve(modLoadersPath, getModLoaderById(modLoader).file);

            const config = {
                os: osType,
                gameExePath: gamePath,
                modLoaderPath
            }

            console.log("[RUN GAME] ", config);

            setIsGameInitializing(true);
            await invoke('run_game', config);

            setIsGameOpened(true);

            setTimeout(() => {
                setIsGameInitializing(false);
            }, 6000);
        } catch (error) {
        }
    }

    const checkAppUpdate = async () => {
        if (!core.isTauri()) {
            return;
        }

        const result = await updater.check();

        console.log('[APP UPDATER] result', result);
        if (result && result.available) {
            setUpdaterManifest(result);
            onUpdaterOpen();
        } else {
            setUpdaterManifest(null);
            onUpdaterClose();
        }
    }

    const init = async () => {
        if (!core.isTauri()) {
            return;
        }

        const version = await app.getVersion();
        setAppVersion(version);


        checkAppUpdate();
        subscribeDiscordUser();
        checkGameStatus();
    }

    const updateLauncher = async () => {
        await updaterManifest.downloadAndInstall();
    }

    const updateForm = () => {
        if (api.user) {
            reset();
            setValue("name", api.user.name ?? "");
            setValue("username", api.user.username ?? "");
        }
    }

    useEffect(() => {
        updateForm();

        if (!core.isTauri()) {
            return;
        }

        subscribeIpcCommand();
    }, [api.user, discordUser]);

    useEffect(() => {
        init();
        const onContextMenu = (event: MouseEvent) => {
            event.preventDefault()
        }

        if (import.meta.env.PROD) {
            document.addEventListener('contextmenu', onContextMenu);
        }

        mainRef.current = core.isTauri() ? webviewWindow.getCurrentWebviewWindow() : null;

        if (core.isTauri()) {
            listen("authenticated", () => {
                location.reload();
            });

            listen("tauri://focus", () => {
                console.log("[APP] MAIN WINDOW FOCUS");
                check();
            });
        }

        const check = async () => {
            console.log("[APP] CHECK LATEST DATA");
            await fetchManifests();
            await checkAppUpdate();
        }

        const polling = setInterval(check, 10000);

        return () => {

            clearInterval(polling);

            if (!import.meta.env.PROD) {
                return;
            }


            document.removeEventListener('contextmenu', onContextMenu);
        }
    }, [])

    useEffect(() => {
        if (initialization.inProgress) {
            onInitializationOpen();
        } else {
            onInitializationClose();
        }
    }, [initialization])

    const createAuthWindow = (): Promise<webviewWindow.WebviewWindow> => {
        return new Promise((resolve) => {
            const webview = new WebviewWindow("auth", {
                "title": "Auth - NieR Automata: Online",
                "width": 900,
                "height": import.meta.env.PROD ? 600 : 710,
                "visible": true,
                "resizable": false,
                "focus": true,
                "skipTaskbar": false,
                "center": true,
                "parent": "main",
                "url": import.meta.env.PROD ? "/auth" : "http://localhost:1420/auth"
            });

            webview.once('tauri://created', function () {
                resolve(webview);
            })
        })
    }

    // const onGameStatus = useCallback(async (status: "opened" | "closed") => {
    //     switch (status) {
    //         case "opened":
    //             initOverlay();
    //             break;
    //         case "closed":
    //             clearOverlay();
    //             break;
    //     }
    // }, [mainRef?.current, overlayRef?.current, overlayButtonRef?.current, activeGame]);

    // useEffect(() => {
    //     if (isOverlay) {
    //         return;
    //     }
    //
    //     console.log('[GAME STATUS] ', gameStatus);
    //     try {
    //         onGameStatus(gameStatus);
    //     } catch (error) {
    //         alert(JSON.stringify(error));
    //     }
    // }, [gameStatus]);

    // useEffect(() => {
    //     if (!manifests.length) {
    //         return;
    //     }

    //     setActiveTab(manifests[0].id);
    // }, [activeGame, manifests]);

    const currentManifest = useMemo(() => manifests.length ? manifests.find((m) => currentTab.includes("mod") ? m.id === currentTab.replace("mod-", "") : null) : null, [currentTab, manifests]);

    const windowAction = async (action: "minimize" | "close") => {
        const main = webviewWindow.getCurrentWebviewWindow();

        switch (action) {
            case "minimize":
                await main.minimize();
                break;
            case "close":
                await main.close();
        }
    }

    return (
        <>
            <div data-tauri-drag-region className='top-0 z-20 fixed w-full h-6'></div>
            <div
                className="app"
            // style={{
            //     height: `calc(100vh - ${getTitleVarHeightByOsType()})`,
            // }}
            >
                {/* <div
                    className="bg-dark rounded-xl w-full h-full overflow-hidden app-bg"
                    // style={import.meta.env.MODE !== "production" ? {
                    //     willChange: "auto",
                    //     transition: "100ms easy-in-out",
                    //     borderWidth: "10px",
                    //     borderStyle: "solid",
                    //     borderImage: "repeating-linear-gradient(-45deg, rgba(243, 104, 18, 0.90), rgba(243, 104, 18, 0.90) 6px, rgba(243, 104, 18, 0.11) 6px, rgba(243, 104, 18, 0.11) 12px) 15"
                    // } : null}
                >
                    <img src={nierAutomataBg} className='select-none' />
                </div> */}

                {
                    osType === "windows" ? (
                        <div className='top-4 right-4 z-30 absolute flex gap-2'>
                            <Button
                                className='tab-button'
                                isIconOnly
                                size='sm'
                                onPress={() => windowAction("minimize")}
                            >
                                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                                    xmlns="http://www.w3.org/2000/svg">
                                    <path d="M17 12H11.5H6" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
                                </svg>

                            </Button>
                            <Button
                                className='tab-button'
                                isIconOnly
                                size='sm'
                                onPress={() => windowAction("close")}
                            >
                                <IconX />
                            </Button>
                        </div>
                    ) : null
                }

                <div className={classNames("side-navigation", {
                    "pt-8": osType === "macos"
                })}>

                    <div className='logo'>
                        <Image radius='none' src={appIcon} data-tauri-drag-region />

                        {/* {import.meta.env.MODE !== "production" ? (
                            <div
                                className='flex justify-center items-center p-[5px_5px] rounded-lg w-full font-bold text-sm'
                                style={{
                                    fontFamily: "Open Sans",
                                    background: "repeating-linear-gradient(-45deg, rgba(243, 104, 18, 0.90), rgba(243, 104, 18, 0.90) 6px, rgba(243, 104, 18, 0.70) 6px, rgba(243, 104, 18, 0.70) 12px)"
                                }}
                            >
                                <IconExclamationMark />
                                {import.meta.env.MODE.toUpperCase()}
                                <IconExclamationMark />
                            </div>
                        ) : null} */}
                    </div>

                    <div className="wrapper">

                        {/* <Button
                            className={classNames("nav-button", {
                                active: currentTab === "home" ? "active" : null
                            })}
                            variant="solid"
                            isDisabled={isLoading}
                            onPress={() => setCurrentTab("home")}
                            key="nav-home"
                            radius='sm'
                            title="Home"
                        >
                            <IconHomeFilled />
                        </Button> */}

                        <Button
                            className={classNames("nav-button", {
                                active: currentTab === "browse" ? "active" : null
                            })}
                            variant="solid"
                            isDisabled={isLoading}
                            onPress={() => setCurrentTab("browse")}
                            key="nav-browse"
                            radius='sm'
                            title="Browse mods"
                        >
                            <IconLayoutGridFilled />
                        </Button>

                        {
                            manifests.length ? manifests.map((manifest) => (
                                <Button
                                    className={classNames("nav-button", {
                                        active: currentTab === `mod-${manifest.id}` ? "active" : null
                                    })}
                                    variant="solid"
                                    isDisabled={isLoading}
                                    onPress={() => setCurrentTab(`mod-${manifest.id}`)}
                                    key={manifest.id}
                                    radius='sm'
                                    title={manifest.name}
                                >
                                    {manifest.id === "nao-pvp" ? <IconSwords /> : <IconCodeDots />}

                                    {!manifest.variations.length ? <Chip
                                        className={classNames("tab-button chip", manifest.id !== currentTab ? "active" : null)}
                                        size='sm'
                                        radius='sm'
                                    >
                                        Soon
                                    </Chip> : null}
                                </Button>
                            )) : manifestsState === "loading" ? Array.from({ length: 3 }).map((_, index) => <Skeleton
                                className='rounded-lg w-full h-10 skeleton' key={"skeleton-" + index} />) : (
                                <div className='text-center'>No mods</div>
                            )
                        }

                        <Button
                            className={classNames("nav-button", {
                                active: currentTab === "settings" ? "active" : null
                            })}
                            variant="solid"
                            isDisabled={isLoading}
                            onPress={() => setCurrentTab("settings")}
                            key="nav-settings"
                            radius='sm'
                            title="Settings"
                        >
                            <IconSettingsFilled />
                        </Button>
                    </div>

                    <div className="bottom-4 absolute flex flex-col justify-center items-center gap-3 w-full">
                        {
                            (!api.user && !discordUser) ? (
                                <Button className='rounded-full w-12 tab-button' isIconOnly radius='sm' onPress={() => createAuthWindow()}>
                                    <IconKey size={18} />
                                </Button>
                            ) : (
                                <Dropdown
                                    placement="bottom-end"
                                    className='bg-dark'
                                >
                                    <DropdownTrigger>
                                        <div className='relative'>
                                            <Avatar
                                                as="button"
                                                className="relative w-12 h-12 transition-transform"
                                                src={api.user ? api.user.picture : discordUser.user.avatar}
                                            />
                                            {
                                                discordUser && discordUser.hasPatreonRole ? (
                                                    <div className='right-0 bottom-0 z-10 absolute bg-yellow-600 shadow-lg p-0.5 rounded-full'>
                                                        <IconCrownFilled className='text-yellow-50' size={16} />
                                                    </div>
                                                ) : discordUser && discordUser.hasDeveloperRole ? (
                                                    (
                                                        <div className='right-0 bottom-0 z-10 absolute bg-light shadow-lg p-0.5 rounded-full'>
                                                            <IconCode className='text-dark' size={16} />
                                                        </div>
                                                    )
                                                ) : null
                                            }
                                        </div>
                                    </DropdownTrigger>
                                    <DropdownMenu aria-label="Profile Actions" variant="flat">
                                        <DropdownSection
                                            // @ts-ignore
                                            title={<>
                                                <IconUserFilled size={12} /> NAO Account
                                            </>}
                                            classNames={{
                                                heading: "flex gap-1 items-center text-white !font-semibold"
                                            }}
                                        >
                                            {
                                                api.user ? (
                                                    <>
                                                        <DropdownItem key="nao-profile-username" onPress={onProfileOpen}>
                                                            {api.user ? api.user.name ? api.user.name : api.user.username : discordUser.user.username}
                                                        </DropdownItem>
                                                        <DropdownItem key="profile-settings" onPress={onProfileOpen}>Profile</DropdownItem>
                                                        <DropdownItem key="logout" onPress={() => signOut(import.meta.env.PROD ? "http://tauri.localhost" : "http://localhost:1420")}>Logout</DropdownItem>
                                                    </>
                                                ) : (
                                                    <DropdownItem key="signin" onPress={() => createAuthWindow()}>Sign in</DropdownItem>
                                                )
                                            }
                                        </DropdownSection>

                                        {
                                            discordUser ? (
                                                <DropdownSection
                                                    // @ts-ignore
                                                    title={<>
                                                        <IconBrandDiscordFilled size={12} /> Discord Account
                                                    </>}
                                                    classNames={{
                                                        heading: "flex gap-1 items-center text-white !font-semibold"
                                                    }}
                                                >
                                                    <DropdownItem key="discord-info" className="gap-2 hover:!bg-transparent cursor-default">
                                                        {discordUser.user.name} ({discordUser.user.username})
                                                        {
                                                            discordUser.hasPatreonRole ? (
                                                                <p className="flex items-center gap-1 bg-yellow-600 mt-2 px-2 py-1 rounded-full w-max font-bold text-yellow-50">
                                                                    <IconCrownFilled className='text-yellow-50' size={16} />
                                                                    Supporter
                                                                </p>
                                                            ) : null
                                                        }

                                                        {
                                                            discordUser.hasDeveloperRole ? (
                                                                <p className="flex items-center gap-1 bg-light mt-2 px-2 py-1 rounded-full w-max font-bold text-dark">
                                                                    <IconCode className='text-dark' size={16} />
                                                                    Developer
                                                                </p>
                                                            ) : null
                                                        }
                                                    </DropdownItem>
                                                </DropdownSection>
                                            ) : null
                                        }
                                    </DropdownMenu>
                                </Dropdown>
                            )
                        }

                    </div>
                </div>

                <div className="container" style={{
                    // @ts-ignore
                    "--container-bg": `url(${nierAutomataBg})`
                }}>
                    {
                        currentTab === "browse" ? (
                            <Container title='Browse mods'>
                                <Browse
                                    manifests={manifests}
                                />
                            </Container>
                        ) : currentTab === "settings" ? (
                            <Container title='Settings'>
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
                                            onPress={openFileDialog}
                                        >
                                            <IconFileSettings
                                                size={24}
                                            />
                                        </Button>
                                    </div>

                                    {isEasterEggActive ? (
                                        <code className='text-sm'>
                                            <pre className='text-wrap'>
                                                {JSON.stringify(appConfig, null, 4)}
                                            </pre>
                                        </code>
                                    ) : null}
                                </div>
                            </Container>
                        ) : currentTab && currentManifest ? (
                            <ModView
                                manifest={currentManifest}
                                isGameInitializing={isGameInitializing}
                                isGameOpened={isGameOpened}
                                isLoading={isLoading}
                                setLoading={setIsLoading}
                                openSettings={() => setCurrentTab("settings")}
                                runGame={runGame}
                                key={`mod-view-${currentManifest.id}`}
                            />
                        ) : null}
                </div>

                {appVersion ? (
                    <div
                        className="right-0 bottom-0 fixed flex items-center px-[8px] py-[0.5px] text-[var(--nier-bg-light)] text-xs select-none"
                        style={{ lineHeight: '20px' }}
                        onDoubleClick={() => setIsEasterEggActive(true)}
                    >
                        v{appVersion}
                    </div>
                ) : null}
            </div>

            {/* INITIALIZATION MODAL */}
            <Modal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isInitializationOpen}
                onOpenChange={onInitializationChange}
                scrollBehavior="inside"
                hideCloseButton
                isDismissable={false}
            >
                <ModalContent>
                    {() => (
                        <>
                            <ModalBody className="p-4 pt-2">
                                <div
                                    className="flex flex-col justify-center items-center gap-5 min-h-[150px] text-center">
                                    <Spinner color="current" />
                                    {initialization.message}
                                </div>
                            </ModalBody>
                        </>
                    )}
                </ModalContent>
            </Modal>

            {/* UPDATER MODAL */}
            <Modal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isUpdaterOpen}
                onOpenChange={onUpdaterChange}
                scrollBehavior="inside"
                closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
                hideCloseButton
                isDismissable={false}
            >
                <ModalContent>
                    {() => (
                        <>
                            <ModalHeader className="flex flex-col justify-center items-center gap-1 p-2 h-12">
                                <span className="flex items-center gap-2 h-6">
                                    <IconCircleArrowDown />
                                    Update Available
                                </span>
                            </ModalHeader>
                            <ModalBody className="p-4 pt-2">
                                <p>The new update is available for download</p>

                                <div className="flex flex-col gap-1">
                                    <p><b>Version:</b> {appVersion} {'->'} {updaterManifest.version}</p>
                                    <p><b>Notes:</b></p>
                                    <p dangerouslySetInnerHTML={{ __html: updaterManifest.body }}></p>
                                </div>
                            </ModalBody>
                            <ModalFooter className="justify-center">
                                <Button color="primary" className="active tab-button" onPress={updateLauncher}>
                                    Update Launcher
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </ModalContent>
            </Modal>

            {/* PROFILE MODAL */}
            <Modal
                className="nier-automata"
                classNames={{ base: "modal !my-2" }}
                isOpen={isProfileOpen}
                onOpenChange={onProfileOpenChange}
                onClose={() => { onProfileClose(); api.fetchUser(); }}
                scrollBehavior="inside"
                size='xs'
                closeButton={
                    <Button
                        variant="bordered"
                        size="sm"
                        isIconOnly
                        className='top-2 right-2 z-50 absolute'
                        style={{ zIndex: "16" }}
                    >
                        <IconX />
                    </Button>
                }
            >
                <ModalContent>
                    {() => (
                        <>
                            <ModalHeader className="flex flex-col justify-center items-center gap-1 p-2 h-12">
                                <span className="h-6">Profile</span>
                            </ModalHeader>
                            <ModalBody className="gap-1 p-4 pt-2">

                                <Controller
                                    control={control}
                                    name='name'
                                    render={({ field }) => (
                                        <Input
                                            label="Name"
                                            size='sm'
                                            type='text'
                                            description={<span className='font-bold text-dark'>Name overwrites the username</span>}
                                            {...field}
                                        />
                                    )}
                                />

                                <Controller
                                    control={control}
                                    name='username'
                                    rules={{
                                        required: {
                                            value: true,
                                            message: "Username is required"
                                        }
                                    }}
                                    render={({ field, fieldState }) => (
                                        <Input
                                            label="Username"
                                            size='sm'
                                            type='text'
                                            isRequired
                                            isInvalid={fieldState.invalid}
                                            errorMessage={fieldState.error?.message}
                                            {...field}
                                        />
                                    )}
                                />

                                <Button
                                    size='sm'
                                    className='mt-3 active tab-button'
                                    // isDisabled={!formState.isValid}
                                    onPress={
                                        () => handleSubmit(async () => {
                                            await api.updateUser(watch());
                                            onProfileClose();
                                            toast.success("Profile updated successfully");
                                        },
                                            (errors) => {
                                                if (errors.username) {
                                                    toast.error(errors.username.message);
                                                }
                                            })()
                                    }
                                >
                                    Save
                                </Button>
                            </ModalBody>
                        </>
                    )}
                </ModalContent>
            </Modal>
        </>
    )
}
import * as dialog from '@tauri-apps/plugin-dialog';
import * as updater from '@tauri-apps/plugin-updater';
import classNames from 'classnames';
import appIcon from './../assets/app-icon.svg';
import ModBox from '../components/mod-box.tsx';
import nierAutomataBg from './../assets/bg.png';
import useApi from '../hooks/use-api.tsx';
import useOsType from '../hooks/use-os-type.tsx';
import { app, core, webviewWindow } from '@tauri-apps/api';
import {
    Button,
    Chip,
    Image,
    Input,
    Modal,
    ModalBody,
    ModalContent,
    ModalFooter,
    ModalHeader,
    Skeleton,
    Spinner,
    useDisclosure,
    User
} from '@nextui-org/react';
import {
    IconAssemblyFilled,
    IconCircleArrowDown,
    IconCodeDots,
    IconEyeFilled,
    IconFileSettings,
    IconHomeFilled,
    IconKey,
    IconLayoutDashboardFilled,
    IconLayoutGridFilled,
    IconLogout,
    IconSwords,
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
        installMod,
        updateMod,
        uninstallMod,
        checkChecksumMod,
        setGamePath
    } = useContext(AppContext);

    const { signOut } = useLogto();
    const api = useApi();

    const [isLoading, setIsLoading] = useState(false);
    const [isGameInitializing, setIsGameInitializing] = useState(false);
    const [isGameOpened, setIsGameOpened] = useState(false);
    const [discordUsername, setDiscordUsername] = useState<string>(null);

    // const [appConfig, setAppConfig] = useState<AppConfig>();

    const { isOpen: isSettingsOpen, onOpen: onSettingsOpen, onOpenChange: onSettingsOpenChange } = useDisclosure();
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


    const getTitleVarHeightByOsType = () => {
        switch (osType) {
            case "macos":
                return "28px"
            case "linux":
            case "windows":
                return "0px";
            default:
                return "32px";
        }
    }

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
                if (!api.user) {
                    sendIpcCommand("UpdatePlayerInfo", {
                        id: null,
                        name: discordUsername ? discordUsername : null,
                        avatar: null,
                        country: null
                    } as PlayerInfo);
                } else {
                    sendIpcCommand("UpdatePlayerInfo", {
                        id: api.user.sub,
                        name: api.user.name ? api.user.name : api.user.username,
                        avatar: api.user.picture,
                        country: null
                    } as PlayerInfo);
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

    const subscribeDiscordUsername = async () => {
        const unlisten = await listen<string>("discord-username", (event) => {
            if (event.payload && event.payload.length) {
                setDiscordUsername((prev) => {
                    if (prev !== event.payload) {
                        console.log("[DISCORD USERNAME] ", event.payload);
                        return event.payload;
                    }

                    return prev;
                });
            } else {
                setDiscordUsername(() => null);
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
        subscribeDiscordUsername();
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
    }, [api.user, discordUsername]);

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
                    className="bg-dark app-bg rounded-xl w-full h-full overflow-hidden"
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

                        <Button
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
                        </Button>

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
                    </div>

                    <div className="flex flex-col justify-between gap-3 w-full hidden">


                        {/*{!isOverlay ? <div className="flex flex-wrap justify-between gap-2">*/}

                        {/*    {import.meta.env.DEV ? (*/}
                        {/*        <div className='flex justify-center gap-1 w-full'>*/}
                        {/*            <Button*/}
                        {/*                className="flex-1 tab-button"*/}
                        {/*                radius="sm"*/}
                        {/*                size="sm"*/}
                        {/*                onClick={() => initOverlay(true)}*/}
                        {/*            >*/}
                        {/*                Init Overlay*/}
                        {/*            </Button>*/}

                        {/*            <Button*/}
                        {/*                className="flex-1 tab-button"*/}
                        {/*                radius="sm"*/}
                        {/*                size="sm"*/}
                        {/*                onClick={() => clearOverlay(true)}*/}
                        {/*            >*/}
                        {/*                Clear Overlay*/}
                        {/*            </Button>*/}
                        {/*        </div>*/}
                        {/*    ) : null}*/}

                        {/*</div> : null}*/}

                        {
                            (!api.user) ? (
                                <Button className='tab-button' size='sm' radius='sm' onPress={() => createAuthWindow()}>
                                    <IconKey size={18} />
                                    Sign In
                                </Button>
                            ) : (
                                <div className='flex flex-row gap-2'>
                                    <User
                                        avatarProps={{
                                            src: api.user.picture,
                                            style: {
                                                width: "24px",
                                                minWidth: "24px",
                                                height: "24px",
                                                minHeight: "24px"
                                            }
                                        }}
                                        className="justify-between p-2 w-full min-w-0 font-bold tab-button truncate transition-transform cursor-pointer select-none"
                                        classNames={{
                                            wrapper: "w-full truncate",
                                            name: "mr-2 truncate min-w-0 w-full text-center"
                                        }}
                                        name={api.user.name ? api.user.name : api.user.username}
                                        onClick={() => onProfileOpen()}
                                        as={Button}
                                    />

                                    <Button
                                        size='md'
                                        radius='sm'
                                        className='p-2 !aspect-square tab-button'
                                        // isDisabled={!formState.isValid}
                                        onPress={() => signOut(import.meta.env.PROD ? "http://tauri.localhost" : "http://localhost:1420")}
                                        isIconOnly
                                    >
                                        <IconLogout size={18} />
                                    </Button>
                                </div>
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
                                <Browse manifests={manifests} />
                            </Container>
                        ) : currentTab && currentManifest ? (
                            <ModBox
                                appConfig={appConfig}
                                manifest={currentManifest}
                                isGameInitializing={isGameInitializing}
                                isGameOpened={isGameOpened}
                                gamePath={gamePath}
                                isLoading={isLoading}
                                getModLoaderById={getModLoaderById}
                                installMod={installMod}
                                updateMod={updateMod}
                                uninstallMod={uninstallMod}
                                checkChecksumMod={checkChecksumMod}
                                setLoading={setIsLoading}
                                runGame={runGame}
                                openSettings={onSettingsOpen}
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


            {/* SETTINGS MODAL */}
            <Modal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isSettingsOpen}
                onOpenChange={onSettingsOpenChange}
                scrollBehavior="inside"
                closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
            >
                <ModalContent>
                    {() => (
                        <>
                            <ModalHeader className="flex flex-col justify-center items-center gap-1 p-2 h-12">
                                <span className="h-6">Settings</span>
                            </ModalHeader>
                            <ModalBody className="p-4 pt-2">
                                {isEasterEggActive ? (
                                    <Button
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
                            </ModalBody>
                        </>
                    )}
                </ModalContent>
            </Modal>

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
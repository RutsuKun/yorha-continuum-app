import classNames from 'classnames';
import logoNAO from './../assets/nier-automata-online-logo.png';
import ModBox from '../components/mod-box';
import nierAutomataBg from './../assets/bg.png';
import nierReplicantBg from './../assets/nier-replicant-bg.png';
import useAppData from '../hooks/use-app-data';
import useManifests from '../hooks/use-manifests';
import useOsType from '../hooks/use-os-type';
import {
    app,
    dialog,
    invoke,
    shell,
    updater,
    window as tauriWindow
} from '@tauri-apps/api';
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
    useDisclosure
} from '@nextui-org/react';
import { GameType, ModDllManifest, ModManifestLinkType } from '../interfaces';
import {
    IconBrandDiscord,
    IconBrandPatreon,
    IconBrandPaypal,
    IconBrandYoutube,
    IconCash,
    IconCircleArrowDown,
    IconFileFilled,
    IconInfoCircle,
    IconInfoSquareRoundedFilled,
    IconPlayerPlayFilled,
    IconSettingsFilled,
    IconX
} from '@tabler/icons-react';
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import { PhysicalPosition, PhysicalSize, WebviewWindow } from '@tauri-apps/api/window';
import { register, unregister } from '@tauri-apps/api/globalShortcut';
import { resolve } from '@tauri-apps/api/path';
import { UpdateResult } from '@tauri-apps/api/updater';
import {
    useCallback,
    useEffect,
    useMemo,
    useRef,
    useState
} from 'react';
// import logoHUB from './../assets/nier-hub-logo.png';

// import nierAutomataLogo from './../assets/nier-automata-logo.png';
// import nierReplicantLogo from './../assets/nier-replicant-logo.png';

const bg = {
    "nier-automata": nierAutomataBg,
    "nier-replicant": nierReplicantBg
}

interface Props {
    isOverlay?: boolean;
}

export default function ScreenMain(props: Props) {
    const { isOverlay } = props || { isOverlay: false };

    const mainRef = useRef<tauriWindow.WebviewWindow>();
    const overlayButtonRef = useRef<tauriWindow.WebviewWindow>();
    const overlayRef = useRef<tauriWindow.WebviewWindow>();

    const [appVersion, setAppVersion] = useState<string>();

    const [activeGame] = useState<GameType>("nier-automata");
    const [activeTab, setActiveTab] = useState("pvp");

    const {
        manifests,
        manifestsState,
        modLoaders,
        fetchManifests
    } = useManifests({ game: activeGame });

    const {
        appConfig,
        appDataPath,
        modLoadersPath,
        gamePath,
        initialization,
        getModLoaderInstalledByModManifest,
        getModLoaderById,
        installMod,
        updateMod,
        uninstallMod,
        checkUpdates,
        checkChecksumMod,
        setGamePath
    } = useAppData({ init: true, gameType: activeGame, manifests, modLoaders });

    const [isLoading, setIsLoading] = useState(false);
    const [isGameInitializing, setIsGameInitializing] = useState(false);
    const [isGameOpened, setIsGameOpened] = useState(false);

    // const [appConfig, setAppConfig] = useState<AppConfig>();
    const { isOpen: isInfoOpen, onOpen: onInfoOpen, onOpenChange: onInfoOpenChange } = useDisclosure();
    const { isOpen: isSettignsOpen, onOpen: onSettingsOpen, onOpenChange: onSettingsOpenChange } = useDisclosure();
    const { isOpen: isUpdaterOpen, onOpen: onUpdaterOpen, onOpenChange: onUpdaterChange, onClose: onUpdaterClose } = useDisclosure();
    const { isOpen: isInitializationOpen, onOpen: onInitializationOpen, onOpenChange: onInitializationChange, onClose: onInitializationClose } = useDisclosure();
    const [updaterManifest, setUpdaterManifest] = useState<UpdateResult["manifest"]>(null);
    const [updaterUnlistenFn, setUpdaterUnlistenFn] = useState<UnlistenFn>();

    const [gameStatus, setGameStatus] = useState<"opened" | "closed">("closed");
    const [gameStatusUnlistenFn, setGameStatusUnlistenFn] = useState<UnlistenFn>();

    // const [isEasterEggActive, setIsEasterEggActive] = useState(false);

    // async function greet() {
    //   // Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
    //   setGreetMsg(await invoke("greet", { name }));
    // }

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

    // const games = [
    //     {
    //         id: 'nier-automata',
    //         name: "NieR: Automata",
    //         image: nierAutomataLogo
    //     },
    //     {
    //         id: 'nier-replicant',
    //         name: "NieR: Replicant",
    //         image: nierReplicantLogo
    //     }
    // ]

    // const currentGame = useMemo(() => {
    //     return games.find((game) => game.id === activeGame)
    // }, [activeGame])

    const changeTab = (tab: string) => {
        setActiveTab(tab);
    }

    // const fetchConfig = (appDir: string) => {
    //   // readTextFile()
    // }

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
            setGamePath(selected as string);
        }
    }

    const openLinkInBrowser = (link: string) => {
        shell.open(link);
    }

    const checkGameStatus = async () => {
        if (gameStatusUnlistenFn && typeof gameStatusUnlistenFn === "function") {
            return
        }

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

        setGameStatusUnlistenFn(() => unlisten);
    }

    const runGame = async () => {
        try {
            const modLoaderPath = await resolve(modLoadersPath, getModLoaderById("nao-modloader").file);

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
        } catch (error) { }
    }

    const checkUpdate = async () => {
        const result = await updater.checkUpdate();

        console.log('[updater] result', result);
        if (result.shouldUpdate) {
            setUpdaterManifest(result.manifest);
            onUpdaterOpen();
        } else {
            setUpdaterManifest(null);
            onUpdaterClose();
        }
    }

    const init = async () => {
        const version = await app.getVersion();
        setAppVersion(version);

        if (isOverlay) {
            return;
        }

        checkUpdate();

        const unlisten = await updater.onUpdaterEvent((result) => {
            console.log('[updater] event', result);
        });

        setUpdaterUnlistenFn(unlisten);

        checkGameStatus();
    }

    const updateLauncher = async () => {
        await updater.installUpdate();
        checkUpdate();
    }

    useEffect(() => {
        // invoke("open_devtools");
        // invoke("set_window_fullscreen");
        // appWindow.getCurrent().maximize(); 

        init();

        return () => {
            if (!!updaterUnlistenFn && typeof updaterUnlistenFn === "function") {
                updaterUnlistenFn();
            }
        }
    }, [])

    useEffect(() => {
        const onContextMenu = (event: MouseEvent) => {
            event.preventDefault()
        }

        if (import.meta.env.PROD) {
            document.addEventListener('contextmenu', onContextMenu);
        }

        mainRef.current = tauriWindow.getAll().find((w) => w.label === "main");

        return () => {
            if (!import.meta.env.PROD) {
                return;
            }

            document.removeEventListener('contextmenu', onContextMenu);
        }
    }, [])

    useEffect(() => {

        console.log('>>main checkUpdates', !!(appConfig && modLoaders))

        if (!(appConfig && modLoaders)) {
            return;
        }

        checkUpdates();
    }, [!!(appConfig && modLoaders)]);

    useEffect(() => {
        if (initialization.inProgress) {
            onInitializationOpen();
        } else {
            onInitializationClose();
        }
    }, [initialization])

    useEffect(() => {
        if (document.visibilityState === "visible") {
            fetchManifests();
            checkUpdate();
        }
    }, [document.visibilityState])

    const createOverlayWindow = (): Promise<tauriWindow.WebviewWindow> => {
        return new Promise((resolve) => {
            const webview = new WebviewWindow("overlay", {
                "title": "NAO - Overlay",
                "width": window.screen.width,
                "height": window.screen.height,
                "transparent": true,
                "decorations": false,
                "alwaysOnTop": true,
                "visible": false,
                "resizable": false,
                "focus": true,
                "skipTaskbar": true
            });

            webview.once('tauri://created', function () {
                resolve(webview);
            })
        })
    }

    const createOverlayButtonWindow = (activeGame: string): Promise<tauriWindow.WebviewWindow> => {
        return new Promise((resolve) => {
            const webview = new WebviewWindow("overlay-button", {
                "title": `NAO - Overlay Button | ${activeGame}`,
                "width": 55,
                "height": 75,
                "maxWidth": 55,
                "maxHeight": 75,
                "transparent": true,
                "decorations": false,
                "alwaysOnTop": true,
                "visible": false,
                "resizable": false,
                "focus": true,
                "skipTaskbar": true,
                "x": window.screen.width - 55 - 20,
                "y": 20
            });

            webview.once('tauri://created', function () {
                resolve(webview);
            })
        })
    }

    const closeOverlay = async (overlay: tauriWindow.WebviewWindow, overlayButton: tauriWindow.WebviewWindow) => {
        await overlay.hide();
        await overlayButton.unminimize();
    }

    const toggleOverlay = async (overlay: tauriWindow.WebviewWindow, overlayButton: tauriWindow.WebviewWindow) => {
        console.log('toggleOverlay');

        const overlayVisible = await overlay.isVisible();

        console.log('overlay visible', overlayVisible);

        if (overlayVisible) {
            await closeOverlay(overlay, overlayButton);
        } else {
            await overlayButton.minimize();

            await overlay.setSize(new PhysicalSize(window.screen.width, window.screen.height));
            await overlay.setPosition(new PhysicalPosition(0, 0));

            setTimeout(async () => {
                await overlay.show();
                await overlay.setFocus();
            }, 100);
        }
    }

    const initOverlay = useCallback(async (debug = false) => {
        const overlayButton = await createOverlayButtonWindow(activeGame);
        const overlay = await createOverlayWindow();

        overlayButtonRef.current = overlayButton;
        overlayRef.current = overlay;

        if (mainRef.current && !debug) {
            await mainRef.current.hide();
        }

        await register("Shift+O", async () => {
            toggleOverlay(overlay, overlayButton);
        });

        await overlayButton.setSize(new PhysicalSize(55, 75));
        await overlayButton.minimize();

        setTimeout(async () => {
            await overlayButton.show();
            await overlayButton.unminimize();
        }, 100);

    }, [mainRef?.current, overlayRef?.current, overlayButtonRef?.current, activeGame]);

    const clearOverlay = useCallback(async (debug = false) => {

        if (overlayButtonRef.current) {
            await overlayButtonRef.current.minimize();
            await overlayButtonRef.current.close();
            overlayButtonRef.current = null;
        }

        if (overlayRef.current) {
            await overlayRef.current.hide();
            await overlayRef.current.close();
            overlayRef.current = null;
        }

        if (mainRef.current && !debug) {
            await mainRef.current.show();
            await mainRef.current.setFocus();
        }

        unregister("Shift+O");

    }, [mainRef?.current, overlayRef?.current, overlayButtonRef?.current, activeGame]);

    const onGameStatus = useCallback(async (status: "opened" | "closed") => {
        switch (status) {
            case "opened":
                initOverlay();
                break;
            case "closed":
                clearOverlay();
                break;
        }
    }, [mainRef?.current, overlayRef?.current, overlayButtonRef?.current, activeGame]);

    useEffect(() => {
        if (isOverlay || import.meta.env.PROD) {
            return;
        }

        console.log('[GAME STATUS] ', gameStatus);
        try {
            onGameStatus(gameStatus);
        } catch (error) {
            alert(JSON.stringify(error));
        }
    }, [gameStatus]);

    useEffect(() => {
        if (!manifests.length) {
            return;
        }

        setActiveTab(manifests[0].id);
    }, [activeGame, manifests]);

    const currentManifest = useMemo(() => manifests.length ? manifests.find((m) => m.id === activeTab) : null, [activeTab, manifests]);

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
                        className="tab-button"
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
        <>
            {!isOverlay ? <div data-tauri-drag-region style={{ width: '100%', height: getTitleVarHeightByOsType() }}></div> : null}
            <div className={classNames("flex gap-4 app p-2", activeGame)} style={{ height: isOverlay ? '100%' : `calc(100vh - ${getTitleVarHeightByOsType()})` }}>
                <div className="app-bg">
                    <img src={bg[activeGame]} />
                </div>

                <div className='flex flex-col justify-between items-center p-2 rounded-xl w-[250px] min-w-[250px] h-full nav'>

                    <div className='flex flex-col items-center gap-2 w-full'>
                        <Image className='my-2 w-[235px]' radius='none' src={logoNAO} />
                    </div>

                    <div className="flex flex-col gap-3 w-full">
                        {
                            manifests.length ? manifests.map((manifest) => (
                                <Button
                                    className={classNames("tab-button justify-between", manifest.id === activeTab ? "active" : null)}
                                    variant="solid"
                                    isDisabled={isLoading}
                                    onClick={() => changeTab(manifest.id)}
                                    key={manifest.id}
                                    radius='sm'
                                >
                                    <div className='flex flex-col items-start gap-0.5'>
                                        <span>
                                            {manifest.name}
                                        </span>

                                        <span className='!text-[0.55rem] leading-[0.55rem]'>
                                            {manifest.author.name}
                                        </span>
                                    </div>

                                    {manifest?.type === "mod-dll" ? <Chip
                                        className={classNames("tab-button chip", manifest.id !== activeTab ? "active" : null)}
                                        size='sm'
                                        radius='sm'
                                    >
                                        {!!(manifest as ModDllManifest)?.variations[0]?.version ? `v${(manifest as ModDllManifest)?.variations[0].version}` : 'Soon'}
                                    </Chip> : null}
                                </Button>
                            )) : manifestsState === "loading" ? Array.from({ length: 3 }).map((_, index) => <Skeleton className='rounded-lg w-full h-10 skeleton' key={"skeleton-" + index} />) : (
                                <div className='text-center'>No mods</div>
                            )
                        }
                    </div>

                    <div className="flex flex-col justify-between gap-3 w-full">


                        {!isOverlay ? <div className="flex flex-wrap justify-between gap-2">

                            {import.meta.env.DEV ? (
                                <div className='flex justify-center gap-1 w-full'>
                                    <Button
                                        className="flex-1 tab-button"
                                        radius="sm"
                                        size="sm"
                                        onClick={() => initOverlay(true)}
                                    >
                                        Init Overlay
                                    </Button>

                                    <Button
                                        className="flex-1 tab-button"
                                        radius="sm"
                                        size="sm"
                                        onClick={() => clearOverlay(true)}
                                    >
                                        Clear Overlay
                                    </Button>
                                </div>
                            ) : null}

                            {appConfig && !gamePath ? <div className='flex justify-center gap-1 w-full text-xs'>
                                <IconInfoSquareRoundedFilled size={14} />
                                Set game path in settings
                            </div> : null}
                            <Button
                                className="flex-1 tab-button"
                                radius="sm"
                                size="lg"
                                onClick={runGame}
                                isDisabled={isLoading || isGameInitializing || isGameOpened || !gamePath || activeGame === "nier-replicant"}
                            >
                                PLAY
                                <IconPlayerPlayFilled />
                            </Button>
                            <Button
                                isIconOnly
                                className="tab-button"
                                radius="sm"
                                onClick={onSettingsOpen}
                                size="lg"
                                isDisabled={activeGame === "nier-replicant"}
                            >
                                <IconSettingsFilled />
                            </Button>
                        </div> : null}
                    </div>

                </div>

                <div className="flex flex-col gap-4 pl-0 w-full h-full">
                    {currentManifest && currentManifest.links ? (
                        <div className="flex justify-between items-center">
                            <div></div>
                            {/* <Dropdown
                            classNames={{ content: "min-w-[170px]" }}
                            radius='sm'
                            className={classNames("bg-light p-0", activeGame)}
                        >
                            <DropdownTrigger>
                                <Button
                                    className='tab-button'
                                    size='sm'
                                    radius='full'
                                >
                                    <Image className='w-6 min-w-6 h-6 min-h-6' src={currentGame.image} />

                                    <span className='font-bold'>
                                        {currentGame.name}
                                    </span>
                                </Button>
                            </DropdownTrigger>
                            <DropdownMenu variant="faded" aria-label="Dropdown menu with icons">
                                {
                                    games.filter((g) => g.id !== activeGame).map((game) => (
                                        <DropdownItem
                                            key={game.id}
                                            startContent={<Image className='w-8 h-8' radius='sm' src={game.image} />}
                                            onClick={() => setActiveGame(game.id as any)}
                                            className='tab-button'
                                            as={Button}
                                        >
                                            <span className='font-bold'>
                                                {game.name}
                                            </span>
                                        </DropdownItem>
                                    ))
                                }
                            </DropdownMenu>
                        </Dropdown> */}

                            {currentManifest && !!currentManifest.links?.length ? <div className="flex justify-end gap-2 w-auto">
                                {
                                    currentManifest.links.map((link, index) => getManifestLink(link, index))
                                }
                            </div> : null}
                        </div>
                    ) : null}

                    {activeTab ? (
                        <ModBox
                            isOverlay={isOverlay}
                            appConfig={appConfig}
                            activeGame={activeGame}
                            manifest={currentManifest}
                            installedModLoader={currentManifest && currentManifest.type === "mod-dll" ? getModLoaderInstalledByModManifest(currentManifest) : null}
                            isGameOpened={isGameOpened}
                            installMod={installMod}
                            updateMod={updateMod}
                            uninstallMod={uninstallMod}
                            checkChecksumMod={checkChecksumMod}
                            setLoading={setIsLoading}
                            runGame={runGame}
                        />
                    ) : null}
                </div>

                {appVersion ? (
                    <div
                        className="right-0 bottom-0 fixed flex items-center px-[8px] py-[0.5px] text-[var(--nier-bg-light)] text-xs"
                        style={{ lineHeight: '20px' }}
                    // onDoubleClick={() => setIsEasterEggActive(true)}
                    >
                        v{appVersion}
                    </div>
                ) : null}
            </div>

            {/* INFO MODAL */}
            <Modal
                className={activeGame}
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
                                __html: currentManifest.links.find((link) => link.type === "modal")?.modal
                            }}
                        />
                    )}
                </ModalContent>
            </Modal>

            {/* SETTINGS MODAL */}
            <Modal
                className={activeGame}
                classNames={{ base: "modal" }}
                isOpen={isSettignsOpen}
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
                                <Input
                                    label="App Data Path"
                                    defaultValue={appDataPath}
                                    isDisabled
                                    size="sm"
                                />
                                <div className="flex gap-2">
                                    <Input
                                        label="Nier Automata Path"
                                        value={gamePath}
                                        isDisabled
                                        size="sm"
                                        title={gamePath}
                                    />
                                    <Button className="!opacity-1 !text-white !pointer-events-auto active tab-button" size="lg" isIconOnly radius="sm" onClick={openFileDialog}><IconFileFilled size={16} /></Button>
                                </div>
                            </ModalBody>
                            {/* <ModalFooter>
                <Button color="danger" variant="light" onPress={onClose}>
                  Close
                </Button>
                <Button color="primary" onPress={onClose}>
                  Action
                </Button>
              </ModalFooter> */}
                        </>
                    )}
                </ModalContent>
            </Modal>

            {/* INITIALIZATION MODAL */}
            <Modal
                className={activeGame}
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
                                <div className="flex flex-col justify-center items-center gap-5 min-h-[150px] text-center">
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
                className={activeGame}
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
                                <Button color="primary" className="active tab-button" onClick={updateLauncher}>
                                    Update Launcher
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </ModalContent>
            </Modal>
        </>
    )
}
import logo from './../assets/logo.png';
import bg from './../assets/bg.png';
import bg2 from './../assets/bg2.jpg';
import bg3 from './../assets/bg3.jpg';
import { Button, Chip, Modal, ModalContent, ModalBody, Spinner, ModalHeader, ModalFooter, Input, useDisclosure } from "@nextui-org/react";
import { IconBrandDiscord, IconBrandYoutube, IconCash, IconInfoSquareRoundedFilled, IconPlayerPlayFilled, IconSettingsFilled, IconX, IconCircleArrowDown, IconFileFilled, IconInfoSquareRounded } from "@tabler/icons-react";
import classNames from "classnames";
import ModBox from "../components/mod-box";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { UpdateResult } from "@tauri-apps/api/updater";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import useAppData from "../hooks/use-app-data";
import useOsType from "../hooks/use-os-type";
import { ModInfo, ModManifest } from "../interfaces";
import { dialog, shell, invoke, updater, app, window as tauriWindow } from "@tauri-apps/api";
import { fetch } from '@tauri-apps/api/http';
import { PhysicalPosition, PhysicalSize, WebviewWindow } from '@tauri-apps/api/window';
import { register, unregister } from '@tauri-apps/api/globalShortcut';

interface Props {
    isOverlay?: boolean;
}

export default function ScreenMain(props: Props) {
    const { isOverlay } = props || { isOverlay: false };

    const mainRef = useRef<tauriWindow.WebviewWindow>();
    const overlayButtonRef = useRef<tauriWindow.WebviewWindow>();
    const overlayRef = useRef<tauriWindow.WebviewWindow>();

    const [appVersion, setAppVersion] = useState<string>();

    const {
        appConfig,
        appDataPath,
        modLoaderPath,
        gamePath,
        initialization,
        manifests,
        installMod,
        updateMod,
        uninstallMod,
        checkChecksumMod,
        setManifests,
        setGamePath
    } = useAppData({ init: true });

    const [mods, setMods] = useState<ModInfo[]>([]);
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

    const [isEasterEggActive, setIsEasterEggActive] = useState(false);

    // async function greet() {
    //   // Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
    //   setGreetMsg(await invoke("greet", { name }));
    // }

    const osType = useOsType();

    const [activeTab, setActiveTab] = useState("pvp");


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

    useEffect(() => {
        let newMods: ModInfo[] = [];

        if (import.meta.env.DEV || isEasterEggActive) {
            newMods.push({
                id: "dev-tools",
                name: "Dev Tools",
                description: "Only for development",
                image: bg
            })
        }

        newMods.push(...[
            {
                id: "pvp",
                name: "PVP",
                description: "Fight your friends in a competietive 3D fighting mode. 2B vs 2B.",
                image: bg
            },
            {
                id: "battle-royale",
                name: "Battle Royale",
                description: "In this exciting mod for NieR: Automata, players can now experience intense and dynamic battles in a battle royale mode. The mod transforms the classic NieR world into an arena where up to 100 players fight to the death until only one victor remains.",
                image: bg2
            },
            {
                id: "pair-play",
                name: "Co-op Story",
                description: "Take on the role of 2B and play with a friend who will be 9S in Co-op Story gameplay.",
                image: bg3
            },
        ]);

        setMods(newMods);

    }, [isEasterEggActive]);

    const changeTab = (tab: string) => {
        setActiveTab(tab);
    }

    const fetchMods = async () => {
        const { data } = await fetch<ModManifest[]>('https://git.yasupa.de/RutsuKun/nams-releases/raw/branch/master/mods.json', { method: "GET" });
        setManifests(data);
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
            setIsGameInitializing(true);
            await invoke('run_game', {
                os: osType,
                gameExePath: gamePath,
                modLoaderPath
            });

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

        fetchMods();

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

    const getModManifest = (id: string) => manifests.find((m) => m.id === id);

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
        if (initialization.inProgress) {
            onInitializationOpen();
        } else {
            onInitializationClose();
        }
    }, [initialization])

    useEffect(() => {
        if (document.visibilityState === "visible") {
            fetchMods();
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

    const createOverlayButtonWindow = (): Promise<tauriWindow.WebviewWindow> => {
        return new Promise((resolve) => {
            const webview = new WebviewWindow("overlay-button", {
                "title": "NAO - Overlay Button",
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
                "skipTaskbar": true
            });

            webview.once('tauri://created', function () {
                resolve(webview);
            })
        })
    }

    const toggleOverlay = async (overlay: tauriWindow.WebviewWindow, overlayButton: tauriWindow.WebviewWindow) => {
        console.log('toggleOverlay');

        const overlayVisible = await overlay.isVisible();

        console.log('overlay visible', overlayVisible);

        if (overlayVisible) {
            await overlay.hide();
            await overlayButton.unminimize();
        } else {
            await overlayButton.minimize();

            await overlay.setSize(new PhysicalSize(window.screen.width, window.screen.height));
            await overlay.setPosition(new PhysicalPosition(0, 0));

            setTimeout(() => {
                overlay.show();
            }, 100);
        }
    }

    const onGameStatus = useCallback(async (status: "opened" | "closed") => {
        switch (status) {
            case "opened":
                const overlayButton = await createOverlayButtonWindow();
                const overlay = await createOverlayWindow();

                overlayButtonRef.current = overlayButton;
                overlayRef.current = overlay;

                if (mainRef.current) {
                    await mainRef.current.hide();
                }

                await register("Shift+O", async () => {
                    toggleOverlay(overlay, overlayButton);
                });

                await overlayButton.setSize(new PhysicalSize(55, 75));
                await overlayButton.minimize();
                await overlayButton.show();
                await overlayButton.unminimize();
                break;
            case "closed":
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

                if (mainRef.current) {
                    await mainRef.current.show();
                    await mainRef.current.setFocus();
                }

                unregister("Shift+O");
                break;
        }
    }, [mainRef, overlayRef, overlayButtonRef]);

    useEffect(() => {
        if (isOverlay) {
            return;
        }

        console.log('[GAME STATUS] ', gameStatus);
        try {
            onGameStatus(gameStatus);
        } catch (error) {
            alert(JSON.stringify(error));
        }
    }, [gameStatus]);

    const currentMod = useMemo(() => mods.find((m) => m.id === activeTab), [activeTab, mods]);

    return (
        <>
            {!isOverlay ? <div data-tauri-drag-region style={{ width: '100%', height: getTitleVarHeightByOsType() }}></div> : null}
            <div className="gap-4 app" style={{ height: isOverlay ? '100%' : `calc(100vh - ${getTitleVarHeightByOsType()})` }}>
                <div className="app-bg">
                    <img src={bg} />
                </div>

                <div className="flex justify-between items-center">

                    <img src={logo} className="logo" />

                    {!isOverlay ? <div className="flex gap-2">
                        <Button className="tab-button" size="sm" radius="full" onClick={() => openLinkInBrowser("https://discord.com/invite/ybrNMCRT5G")}>
                            <IconBrandDiscord size={18} />
                            Discord
                        </Button>
                        <Button className="tab-button" size="sm" radius="full" onClick={() => openLinkInBrowser("https://www.youtube.com/@nieronline")}>
                            <IconBrandYoutube size={18} />
                            You Tube
                        </Button>
                        <Button className="tab-button" size="sm" radius="full" onClick={() => openLinkInBrowser("https://www.paypal.com/donate?campaign_id=FALH4FANVWGYU")}>
                            <IconCash size={18} />
                            Donate
                        </Button>
                        <Button className="tab-button" size="sm" radius="full" onClick={onInfoOpen}>
                            <IconInfoSquareRounded size={18} />
                            Info
                        </Button>
                    </div> : null}
                </div>

                <div className="flex gap-4 h-full">
                    <div className="flex flex-col justify-between gap-3 w-[200px]">
                        <div className="flex flex-col gap-3 lex">
                            {
                                mods.map((mod) => (
                                    <Button
                                        className={classNames("tab-button justify-between", mod.id === activeTab ? "active" : null)}
                                        variant="solid"
                                        isDisabled={isLoading}
                                        onClick={() => changeTab(mod.id)}
                                        key={mod.id}
                                    >
                                        {mod.name}

                                        <Chip
                                            className={classNames("tab-button", mod.id !== activeTab ? "active" : null)}
                                            size='sm'
                                            radius='sm'
                                        >
                                            {!!getModManifest(mod.id)?.version ? `v${getModManifest(mod.id)?.version}` : 'Soon'}
                                        </Chip>
                                    </Button>
                                ))
                            }
                        </div>

                        {!isOverlay ? <div className="flex flex-wrap justify-between gap-2">
                            {appConfig && !gamePath ? <div className='flex justify-center gap-1 w-full text-xs'>
                                <IconInfoSquareRoundedFilled size={14} />
                                Set game path in settings
                            </div> : null}
                            <Button
                                className="flex-1 tab-button"
                                radius="full"
                                size="lg"
                                onClick={runGame}
                                isDisabled={isLoading || isGameInitializing || isGameOpened || !gamePath}
                            >
                                PLAY
                                <IconPlayerPlayFilled />
                            </Button>
                            <Button isIconOnly className="tab-button" radius="full" onClick={onSettingsOpen} size="lg">
                                <IconSettingsFilled />
                            </Button>
                        </div> : null}
                    </div>

                    {currentMod ? (
                        <ModBox
                            appConfig={appConfig}
                            mod={currentMod}
                            manifests={manifests}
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
                        className="right-0 bottom-0 fixed flex items-center px-[8px] py-[0.5px] text-[var(--nier-bg-light)] text-sm"
                        style={{ lineHeight: '20px' }}
                        onDoubleClick={() => setIsEasterEggActive(true)}
                    >
                        v{appVersion}
                    </div>
                ) : null}
            </div>

            {/* INFO MODAL */}
            <Modal
                isOpen={isInfoOpen}
                onOpenChange={onInfoOpenChange}
                scrollBehavior="inside"
                classNames={{ base: "modal" }}
                closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
                size='2xl'
            >
                <ModalContent>
                    {() => (
                        <>
                            <ModalBody className="gap-2 p-4 pt-2">
                                <span>
                                    Mods created by <b>Jasper</b>, <b>Vluurie</b> and <b>Lizardy</b>
                                </span>

                                <span>
                                    Gigachad assmbly wizard: <b>Ken Masters</b>
                                </span>

                                <span>
                                    Based on frameworks from <b>RaiderB</b>, <b>WoefulWolf</b> and many others
                                </span>

                                <span>
                                    Launcher created and designed by <b>RutsuKun</b> but with help from <b>Ken Masters</b>
                                </span>

                                <span>
                                    Thanks to whole NieR Automata community and PlatinumGames!
                                </span>

                                <span>
                                    This launcher, mod loader and the mods are not affilated with Square Enix or PlatinumGames
                                </span>

                                <span>
                                    All rights are reserved by the respective IP owners
                                </span>
                            </ModalBody>
                        </>
                    )}
                </ModalContent>
            </Modal>

            {/* SETTINGS MODAL */}
            <Modal
                isOpen={isSettignsOpen}
                onOpenChange={onSettingsOpenChange}
                scrollBehavior="inside"
                classNames={{ base: "modal" }}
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
                                <Input
                                    label="Mod Loader Path"
                                    defaultValue={modLoaderPath}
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
                isOpen={isInitializationOpen}
                onOpenChange={onInitializationChange}
                scrollBehavior="inside"
                classNames={{ base: "modal" }}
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
                isOpen={isUpdaterOpen}
                onOpenChange={onUpdaterChange}
                scrollBehavior="inside"
                classNames={{ base: "modal" }}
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
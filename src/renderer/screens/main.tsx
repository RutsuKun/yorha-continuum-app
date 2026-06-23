import nierAutomataBg from '@assets/bg.png';
import useApi, { CheckDiscordUser } from '@hooks/use-api';
import useOsType from '@hooks/use-os-type';
import { app, appWindow, core, windows } from '@electron/api';
import {
    Button,
    ModalBody,
    ModalContent,
    ModalFooter,
    ModalHeader,
    Spinner,
    useDisclosure
} from '@nextui-org/react';
import {
    IconCircleArrowDown,
    IconX
} from '@tabler/icons-react';
import { invoke } from '@electron/core';
import { listen, UnlistenFn } from '@electron/event';
import { exists } from '@electron/fs';
import { PlayerInfo } from '@renderer/interfaces';
import { parseIpcCommand, sendIpcCommand } from '@services/ipc';
import { resolve } from '@electron/path';
import { toast } from 'sonner';
import {
    CSSProperties,
    useCallback,
    useEffect,
    useMemo,
    useRef,
    useState
} from 'react';
import Browse from '@components/browse';
import Container from '@components/container';
import { useAppContext } from '@renderer/context';
import Library from '@components/library';
import ModView from '@components/mod-view';
import Settings from '@components/settings';
import { ElectronWindow } from '@electron/windows';
import { useUpdater } from '@hooks/use-updater';
import { fetchRelease, isClassicModManifest } from '@hooks/use-manifests';
import { buildModLauncherArgs } from '@utils/launcher-args';
import TopNavigation from '../components/top-navigation';
import SpatialButton from '@components/spatial-button';
import SpatialModal from '@components/spatial-modal';

export default function MainScreen() {
    const mainRef = useRef<ElectronWindow | null>(null);
    const isWindowActiveRef = useRef(
        typeof document === "undefined" ? true : document.visibilityState === "visible" && document.hasFocus()
    );
    const [appVersion, setAppVersion] = useState<string>();

    const {
        currentTab,
        currentSubTab,
        setCurrentTab,
        setCurrentSubTab,
        manifests,
        fetchManifests,
        appConfig,
        appDataPath,
        modsPath,
        gamePath,
        winePath,
        initialization,
        getLauncherById
    } = useAppContext();

    const api = useApi();
    const {
        status: updaterStatus,
        progress: updaterProgress,
        info: updaterInfo,
        check: checkUpdater,
        download: downloadUpdate,
        install: installUpdate
    } = useUpdater();

    const [isLoading, setIsLoading] = useState(false);
    const [isGameInitializing, setIsGameInitializing] = useState(false);
    const [isGameOpened, setIsGameOpened] = useState(false);
    const [discordUser, setDiscordUser] = useState<CheckDiscordUser>(null);
    const [queuedLaunchModId, setQueuedLaunchModId] = useState<string | null>(null);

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
    const [_gameStatus, setGameStatus] = useState<"opened" | "closed">("closed");

    const [isEasterEggActive, setIsEasterEggActive] = useState(false);

    const osType = useOsType();
    const containerStyle = useMemo(() => ({
        "--container-bg": `url(${nierAutomataBg})`
    }) as CSSProperties, []);

    const subscribeIpcCommand = useCallback(async () => {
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

        return unlisten;
    }, [api.user, discordUser]);

    const subscribeDiscordUser = useCallback(async () => {
        let currentDiscordUser = discordUser;

        const unlisten = await listen<{
            id: string,
            avatar: string | null,
            username: string
        }>("discord-user", async (event) => {
            console.log("discord-user", event);
            if (event.payload) {

                if (currentDiscordUser && currentDiscordUser.user.username === event.payload.username) {
                    return;
                }

                console.log("[DISCORD USER] IPC", event.payload);

                const user = await api.checkDiscordUserById(event.payload.id);

                console.log("[DISCORD USER] checkDiscordUserById", user);

                if (user && user.user) {
                    setDiscordUser(() => user);
                    currentDiscordUser = user;
                } else {
                    const newUser: any = {
                        user: {
                            id: event.payload.id,
                            name: null,
                            username: event.payload.username,
                            avatar: event.payload.avatar,
                        },
                        hasPatreonRole: false,
                        hasDeveloperRole: false
                    };

                    setDiscordUser(() => newUser);
                    currentDiscordUser = newUser;
                }

            } else {
                setDiscordUser(() => null);
                currentDiscordUser = null;
            }
        });

        return unlisten;
    }, [api.checkDiscordUserById, discordUser]);

    const subscribeGameStatus = useCallback(async () => {
        const unlisten = await listen("game-status", (event) => {
            if (event.payload === "opened") {
                setGameStatus("opened");
                setIsGameOpened(true);
            }

            if (event.payload === "closed") {
                setGameStatus("closed");
                setIsGameOpened(false);
            }
        });

        return unlisten;
    }, []);

    const runGame = useCallback(async (launcher: string, extraLauncherArgs: string[] = []) => {
        try {
            const launcherManifest = getLauncherById(launcher);

            if (!appDataPath || !launcherManifest) {
                throw new Error("Launcher is not ready");
            }

            const launcherExePath = await resolve(appDataPath, launcherManifest.file);

            const config = {
                os: osType,
                launcherExePath,
                gameExePath: gamePath,
                winePath,
                extraLauncherArgs
            }

            console.log("[RUN GAME] ", config);

            setIsGameInitializing(true);
            await invoke('run_game', config);

            setIsGameOpened(true);

            window.setTimeout(() => {
                setIsGameInitializing(false);
            }, 6000);
        } catch (error) {
            console.error("[RUN GAME] error", error);
            toast.error(error instanceof Error ? error.message : "Failed to launch game");
            setIsGameInitializing(false);
        }
    }, [appDataPath, gamePath, getLauncherById, osType, winePath]);

    const consumeLaunchModRequest = useCallback(async () => {
        const modId = await invoke("consume_launch_mod_request") as string | null;

        if (modId) {
            setQueuedLaunchModId(modId);
        }
    }, []);

    const handleLaunchModRequest = useCallback(async (modId: string) => {
        try {
            const manifest = manifests.find((item) => item.id === modId);

            if (!manifest) {
                toast.error("Shortcut mod was not found in the launcher manifest");
                return;
            }

            await setCurrentTab(`mod-${manifest.id}`);

            if (!appConfig || !appDataPath || !modsPath) {
                toast.error("Launcher is still preparing mod data");
                return;
            }

            if (!gamePath) {
                toast.error("Set the game path before launching from a shortcut");
                await setCurrentTab("settings");
                return;
            }

            if (isGameOpened || isGameInitializing) {
                toast.error("The game is already starting or running");
                return;
            }

            const installedMod = appConfig.installed.mods.find((item) => item.id === manifest.id);

            if (!installedMod) {
                toast.error("Install this mod before launching it from a shortcut");
                return;
            }

            const variation = isClassicModManifest(manifest)
                ? manifest.variations.find((item) => item.id === installedMod.variation) ?? null
                : null;

            if (isClassicModManifest(manifest) && !variation) {
                toast.error("Installed mod variation is not available");
                return;
            }

            const launcherId = isClassicModManifest(manifest) ? variation.launcher : manifest.launcher;
            const launcher = getLauncherById(launcherId);
            const installedLauncher = appConfig.installed.launchers.find((item) => item.id === launcherId);

            if (!launcher || !installedLauncher) {
                toast.error("Install this mod's launcher before launching from a shortcut");
                return;
            }

            const modPath = isClassicModManifest(manifest)
                ? await resolve(modsPath, manifest.file)
                : null;
            const launcherPath = await resolve(appDataPath, launcher.file);

            if (modPath && !(await exists(modPath))) {
                toast.error("Installed mod files are missing. Reinstall or update the mod first");
                return;
            }

            if (!(await exists(launcherPath))) {
                toast.error("Installed launcher files are missing. Reinstall or update the mod first");
                return;
            }

            const [modRelease, launcherRelease] = await Promise.all([
                fetchRelease(isClassicModManifest(manifest) ? variation.release : manifest.release),
                fetchRelease(launcher.release)
            ]);

            if (installedMod.version !== modRelease.version) {
                toast.error("Update this mod before launching it from a shortcut");
                return;
            }

            if (installedLauncher.version !== launcherRelease.version) {
                toast.error("Update this mod's launcher before launching from a shortcut");
                return;
            }

            await runGame(
                launcherId,
                buildModLauncherArgs(manifest, manifests, {
                    includeSelectedClassicMod: true
                })
            );
        } catch (error) {
            console.error("[LAUNCH MOD SHORTCUT] error", error);
            toast.error(error instanceof Error ? error.message : "Could not launch this mod from the shortcut");
        }
    }, [
        appConfig,
        appDataPath,
        gamePath,
        getLauncherById,
        isGameInitializing,
        isGameOpened,
        manifests,
        modsPath,
        runGame,
        setCurrentTab
    ]);

    const checkAppUpdate = useCallback(async () => {
        if (!core.isElectron()) {
            return;
        }

        const currentWindow = mainRef.current ?? windows.getCurrentWindow();
        isWindowActiveRef.current = document.visibilityState === "visible" && document.hasFocus();

        if (!(await currentWindow.isVisible()) || !isWindowActiveRef.current) {
            return;
        }

        checkUpdater();
    }, [checkUpdater]);

    const onUpdaterStatus = useCallback(async () => {
        const currentWindow = mainRef.current ?? windows.getCurrentWindow();
        isWindowActiveRef.current = document.visibilityState === "visible" && document.hasFocus();

        if (!(await currentWindow.isVisible()) || !isWindowActiveRef.current) {
            return;
        }

        if (updaterStatus === "available" && updaterInfo) {
            onUpdaterOpen();
        }

        if (updaterStatus === "not-available") {
            onUpdaterClose();
        }

        if (updaterStatus === "downloaded") {
            installUpdate();
        }
    }, [onUpdaterClose, onUpdaterOpen, updaterInfo, updaterStatus])

    const init = useCallback(async () => {
        if (!core.isElectron()) {
            return;
        }

        const version = await app.getVersion();
        setAppVersion(version);


        await checkAppUpdate();
    }, [checkAppUpdate]);

    const updateLauncher = useCallback(async () => {
        downloadUpdate();
    }, [downloadUpdate]);

    useEffect(() => {
        onUpdaterStatus();
    }, [updaterInfo, updaterStatus]);

    useEffect(() => {
        if (!core.isElectron()) {
            return;
        }

        void consumeLaunchModRequest();
    }, [consumeLaunchModRequest]);

    useEffect(() => {
        if (!core.isElectron()) {
            return;
        }

        let isDisposed = false;
        let unlisten: UnlistenFn | undefined;

        void listen("launch-mod-requested", () => {
            void consumeLaunchModRequest();
        }).then((nextUnlisten) => {
            if (isDisposed) {
                nextUnlisten();
                return;
            }

            unlisten = nextUnlisten;
        });

        return () => {
            isDisposed = true;
            unlisten?.();
        };
    }, [consumeLaunchModRequest]);

    useEffect(() => {
        if (
            !queuedLaunchModId ||
            initialization.inProgress ||
            !appConfig ||
            !appDataPath ||
            !modsPath ||
            !manifests.length
        ) {
            return;
        }

        const modId = queuedLaunchModId;
        setQueuedLaunchModId(null);
        void handleLaunchModRequest(modId);
    }, [
        appConfig,
        appDataPath,
        handleLaunchModRequest,
        initialization.inProgress,
        manifests.length,
        modsPath,
        queuedLaunchModId
    ]);

    useEffect(() => {
        if (!core.isElectron()) {
            return;
        }

        let isDisposed = false;
        let unlisten: UnlistenFn | undefined;
        void subscribeIpcCommand().then((nextUnlisten) => {
            if (isDisposed) {
                nextUnlisten();
                return;
            }

            unlisten = nextUnlisten;
        });

        return () => {
            isDisposed = true;
            unlisten?.();
        };
    }, [subscribeIpcCommand]);

    useEffect(() => {
        if (!core.isElectron()) {
            return;
        }

        let isDisposed = false;
        let unlisten: UnlistenFn | undefined;
        void subscribeDiscordUser().then((nextUnlisten) => {
            if (isDisposed) {
                nextUnlisten();
                return;
            }

            unlisten = nextUnlisten;
        });

        return () => {
            isDisposed = true;
            unlisten?.();
        };
    }, [subscribeDiscordUser]);

    useEffect(() => {
        if (!core.isElectron()) {
            return;
        }

        let isDisposed = false;

        void (async () => {
            const opened = await invoke("is_game_opened", { gameExePath: gamePath, winePath });
            if (!isDisposed) {
                const isOpened = Boolean(opened);
                setIsGameOpened(isOpened);
                setGameStatus(isOpened ? "opened" : "closed");
            }
        })();

        return () => {
            isDisposed = true;
        };
    }, [gamePath, winePath]);

    useEffect(() => {
        if (!core.isElectron()) {
            return;
        }

        let isDisposed = false;
        let unlisten: UnlistenFn | undefined;
        void subscribeGameStatus().then((nextUnlisten) => {
            if (isDisposed) {
                nextUnlisten();
                return;
            }

            unlisten = nextUnlisten;
        });

        return () => {
            isDisposed = true;
            unlisten?.();
        };
    }, [subscribeGameStatus]);

    useEffect(() => {
        void init();
        const onContextMenu = (event: MouseEvent) => {
            event.preventDefault()
        }
        const syncWindowActiveState = () => {
            isWindowActiveRef.current = document.visibilityState === "visible" && document.hasFocus();
        }
        const check = async () => {
            console.log("[APP] CHECK LATEST DATA");
            await fetchManifests();

            if (isWindowActiveRef.current) {
                await checkAppUpdate();
            }
        }
        const onWindowFocus = () => {
            syncWindowActiveState();
            console.log("[APP] MAIN WINDOW FOCUS");
            void check();
        }
        const onWindowBlur = () => {
            syncWindowActiveState();
        }

        if (import.meta.env.PROD) {
            document.addEventListener('contextmenu', onContextMenu);
        }

        mainRef.current = core.isElectron() ? windows.getCurrentWindow() : null;

        const authEventUnlisteners: UnlistenFn[] = [];
        let areAuthEventListenersDisposed = false;

        if (core.isElectron()) {
            const reloadWindow = () => location.reload();
            const subscribeAuthEvent = (event: "authenticated" | "signed-out") => {
                void listen(event, reloadWindow).then((unlisten) => {
                    if (areAuthEventListenersDisposed) {
                        unlisten();
                        return;
                    }

                    authEventUnlisteners.push(unlisten);
                });
            };

            subscribeAuthEvent("authenticated");
            subscribeAuthEvent("signed-out");
        }

        window.addEventListener("focus", onWindowFocus);
        window.addEventListener("blur", onWindowBlur);
        document.addEventListener("visibilitychange", syncWindowActiveState);

        const polling = setInterval(check, 10000);

        return () => {

            clearInterval(polling);
            window.removeEventListener("focus", onWindowFocus);
            window.removeEventListener("blur", onWindowBlur);
            document.removeEventListener("visibilitychange", syncWindowActiveState);
            areAuthEventListenersDisposed = true;
            authEventUnlisteners.forEach((unlisten) => unlisten());

            if (!import.meta.env.PROD) {
                return;
            }


            document.removeEventListener('contextmenu', onContextMenu);
        }
    }, [checkAppUpdate, fetchManifests, init])

    useEffect(() => {
        if (initialization.inProgress) {
            onInitializationOpen();
        } else {
            onInitializationClose();
        }
    }, [initialization, onInitializationClose, onInitializationOpen])

    const createAuthWindow = useCallback((flow?: "sign-in" | "sign-out") => {
        return appWindow.openAuthWindow(flow);
    }, []);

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

    const currentManifest = useMemo(() => {
        if (!currentTab.startsWith("mod-")) {
            return null;
        }

        const manifestId = currentTab.replace("mod-", "");

        return manifests.find((manifest) => manifest.id === manifestId) ?? null;
    }, [currentTab, manifests]);

    const windowAction = useCallback(async (action: "minimize" | "close") => {
        const main = windows.getCurrentWindow();

        switch (action) {
            case "minimize":
                await main.minimize();
                break;
            case "close":
                await main.close();
        }
    }, []);

    return (
        <>
            <div data-electron-drag-region className='top-0 z-20 fixed w-full h-4'></div>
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
                            <SpatialButton
                                className='tab-button'
                                focusKey='window-minimize'
                                isIconOnly
                                size='sm'
                                onPress={() => windowAction("minimize")}
                            >
                                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                                    xmlns="http://www.w3.org/2000/svg">
                                    <path d="M17 12H11.5H6" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
                                </svg>

                            </SpatialButton>
                            <SpatialButton
                                className='tab-button'
                                focusKey='window-close'
                                isIconOnly
                                size='sm'
                                onPress={() => windowAction("close")}
                            >
                                <IconX />
                            </SpatialButton>
                        </div>
                    ) : null
                }

                <TopNavigation
                    currentManifest={currentManifest}
                    isLoading={isLoading}
                    createAuthWindow={createAuthWindow}
                    discordUser={discordUser}
                />

                <div className="container" style={containerStyle}>
                    {
                        currentTab === "browse" ? (
                            <Container title='Browse mods'>
                                <Browse
                                    manifests={manifests}
                                    isEasterEggActive={isEasterEggActive}
                                />
                            </Container>
                        ) : currentTab === "library" ? (
                            <Container title='Library'>
                                <Library setLoading={setIsLoading} />
                            </Container>
                        ) : (currentTab === "settings" || currentSubTab === "settings") ? (
                            <Container title='Settings'>
                                <Settings
                                    isEasterEggActive={isEasterEggActive}
                                />
                            </Container>
                        ) : currentTab && currentManifest ? (
                            <ModView
                                manifest={currentManifest}
                                isGameInitializing={isGameInitializing}
                                isGameOpened={isGameOpened}
                                isLoading={isLoading}
                                setLoading={setIsLoading}
                                openSettings={() => setCurrentSubTab("settings")}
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
            <SpatialModal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isInitializationOpen}
                onOpenChange={onInitializationChange}
                scrollBehavior="inside"
                hideCloseButton
                isDismissable={false}
                focusKey="initialization-modal"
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
            </SpatialModal>

            {/* UPDATER MODAL */}
            <SpatialModal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isUpdaterOpen}
                onOpenChange={onUpdaterChange}
                scrollBehavior="inside"
                closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
                hideCloseButton
                isDismissable={false}
                focusKey="updater-modal"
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
                                    <p><b>Version:</b> {appVersion} {'->'} {updaterInfo?.version}</p>
                                    <p><b>Notes:</b></p>
                                    <p dangerouslySetInnerHTML={{ __html: updaterInfo?.notes ?? "" }}></p>
                                </div>
                            </ModalBody>
                            <ModalFooter className="justify-center">
                                <Button
                                    color="primary"
                                    className="active tab-button"
                                    onPress={updateLauncher}
                                    isLoading={!!updaterProgress}
                                >
                                    {updaterProgress ? "Updating" : "Update"}
                                </Button>
                            </ModalFooter>
                        </>
                    )}
                </ModalContent>
            </SpatialModal>
        </>
    )
}

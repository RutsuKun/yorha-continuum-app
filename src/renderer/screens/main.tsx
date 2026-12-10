import nierAutomataBg from "@assets/bg.png";
import Browse from "@components/browse";
import Container from "@components/container";
import Library from "@components/library";
import ModView from "@components/mod-view";
import Settings from "@components/settings";
import SpatialButton from "@components/spatial-button";
import SpatialModal from "@components/spatial-modal";
import WineSelectionModal from "@components/wine-selection-modal";
import { appWindow, core, windows } from "@electron/api";
import { invoke } from "@electron/core";
import { listen, UnlistenFn } from "@electron/event";
import { exists } from "@electron/fs";
import { resolve } from "@electron/path";
import { ElectronWindow } from "@electron/windows";
import { Modal, Spinner, useOverlayState } from "@heroui/react";
import useApi, { CheckDiscordUser } from "@hooks/use-api";
import {
  fetchBundledRelease,
  fetchRelease,
  isClassicModManifest,
  isNamsModManifest,
} from "@hooks/use-manifests";
import useOsType from "@hooks/use-os-type";
import { useUpdater } from "@hooks/use-updater";
import { PlayerInfo } from "@renderer/interfaces";
import { isNexusModsBuild } from "@renderer/release-profiles";
import { IconX } from "@tabler/icons-react";
import {
  buildModLauncherArgs,
  buildPlayerAccessTokenLauncherArgs,
  buildPlayerInfoLauncherArgs,
  redactLauncherArgs,
} from "@utils/launcher-args";
import { CSSProperties, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { toast } from "sonner";

import TopNavigation from "../components/top-navigation";
import { useAppContext } from "../hooks/use-context";

export default function MainScreen() {
  const mainRef = useRef<ElectronWindow | null>(null);
  const isWindowActiveRef = useRef(true);
  const appVersion = typeof APP_VERSION !== "undefined" ? APP_VERSION : undefined;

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
    wineSelection,
    setWinePath,
    closeWineSelectionModal,
    initialization,
    getLauncherById,
  } = useAppContext();

  const api = useApi();
  const isOpeningUpdateSplashRef = useRef(false);
  const lastCheckedDiscordUserIdRef = useRef<string | null>(null);
  const { status: updaterStatus, info: updaterInfo, check: checkUpdater } = useUpdater();

  const [isLoading, setIsLoading] = useState(false);
  const [isGameInitializing, setIsGameInitializing] = useState(false);
  const [isGameOpened, setIsGameOpened] = useState(false);
  const [discordUser, setDiscordUser] = useState<CheckDiscordUser>(null);
  const [queuedLaunchModId, setQueuedLaunchModId] = useState<string | null>(null);

  // const [appConfig, setAppConfig] = useState<AppConfig>();

  const initializationModal = useOverlayState();
  const [_gameStatus, setGameStatus] = useState<"opened" | "closed">("closed");

  const [isEasterEggActive, setIsEasterEggActive] = useState(false);

  const osType = useOsType();
  const containerStyle = useMemo(
    () =>
      ({
        "--container-bg": `url(${nierAutomataBg})`,
      }) as CSSProperties,
    []
  );

  const subscribeDiscordUser = useCallback(async () => {
    const unlisten = await listen<{
      id: string;
      avatar: string | null;
      username: string;
    } | null>("discord-user", async (event) => {
      console.log("discord-user", event);
      const payload = event.payload;

      if (!payload?.id) {
        if (lastCheckedDiscordUserIdRef.current !== null) {
          lastCheckedDiscordUserIdRef.current = null;
          setDiscordUser(null);
        }
        return;
      }

      if (lastCheckedDiscordUserIdRef.current === payload.id) {
        return;
      }

      lastCheckedDiscordUserIdRef.current = payload.id;
      console.log("[DISCORD USER] IPC", payload);

      let user: CheckDiscordUser | null = null;
      try {
        user = await api.checkDiscordUserById(payload.id);
      } catch (error) {
        console.error("[DISCORD USER] checkDiscordUserById failed", error);
      }

      if (lastCheckedDiscordUserIdRef.current !== payload.id) {
        return;
      }

      console.log("[DISCORD USER] checkDiscordUserById", user);

      if (user && user.user) {
        setDiscordUser(user);
      } else {
        const newUser = {
          user: {
            id: payload.id,
            name: null,
            username: payload.username,
            avatar: payload.avatar,
          },
          hasPatreonRole: false,
          hasDeveloperRole: false,
          hasModeratorRole: false,
        };

        setDiscordUser(newUser);
      }
    });

    return unlisten;
  }, [api.checkDiscordUserById]);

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

  const getPlayerInfo = useCallback((): PlayerInfo => {
    const isVip = Boolean(discordUser?.hasPatreonRole);
    const isDev = Boolean(discordUser?.hasDeveloperRole);
    const isMod = Boolean(discordUser?.hasModeratorRole);
    const roleTag = isVip ? " (VIP)" : isDev ? " (DEV)" : isMod ? " (MOD)" : "";

    if (api.user) {
      const baseName = api.user.name ?? api.user.username ?? "";
      const name = `${baseName}${roleTag}`.trim() || null;
      const userRecord = api.user as Record<string, unknown>;
      const customData = userRecord.custom_data as Record<string, unknown> | undefined;
      const country =
        (typeof userRecord.country === "string" ? userRecord.country : null) ??
        (typeof customData?.country === "string" ? customData.country : null);

      return {
        id: api.syncedUserId,
        name,
        avatar: api.user.picture ?? null,
        country,
      };
    }

    if (discordUser) {
      const baseName = discordUser.user.name ?? discordUser.user.username ?? "";
      const name = `${baseName}${roleTag}`.trim() || null;

      return {
        id: null,
        name,
        avatar: discordUser.user.avatar ?? null,
        country: null,
      };
    }

    return {
      id: null,
      name: null,
      avatar: null,
      country: null,
    };
  }, [api.syncedUserId, api.user, discordUser]);

  const playerInfo = useMemo(() => getPlayerInfo(), [getPlayerInfo]);

  const runGame = useCallback(
    async (launcher: string, extraLauncherArgs: string[] = []) => {
      try {
        const launcherManifest = getLauncherById(launcher);

        if (!appDataPath || !launcherManifest) {
          throw new Error("Launcher is not ready");
        }

        const launcherExePath = await resolve(appDataPath, launcherManifest.file);

        const playerInfo = getPlayerInfo();
        const hasPlayerInfoArg = extraLauncherArgs.some((arg) => arg.includes("mp-player-info"));
        const hasPlayerAccessTokenArg = extraLauncherArgs.some((arg) =>
          arg.includes("mp-player-access-token")
        );
        const finalLauncherArgs = hasPlayerInfoArg
          ? [...extraLauncherArgs]
          : [...extraLauncherArgs, ...buildPlayerInfoLauncherArgs(playerInfo)];

        if (!hasPlayerAccessTokenArg && api.isAuthenticated) {
          try {
            const accessToken = await api.getAccessToken();
            const trimmedAccessToken = accessToken?.trim();

            if (trimmedAccessToken) {
              finalLauncherArgs.push(...buildPlayerAccessTokenLauncherArgs(trimmedAccessToken));
            }
          } catch (tokenError) {
            console.warn("[RUN GAME] Failed to get player access token", tokenError);
          }
        }

        const config = {
          os: osType,
          launcherExePath,
          gameExePath: gamePath,
          winePath,
          extraLauncherArgs: finalLauncherArgs,
        };

        console.log("[RUN GAME] ", {
          ...config,
          extraLauncherArgs: redactLauncherArgs(config.extraLauncherArgs),
        });

        setIsGameInitializing(true);
        await invoke("run_game", config);

        setIsGameOpened(true);

        window.setTimeout(() => {
          setIsGameInitializing(false);
        }, 6000);
      } catch (error) {
        console.error("[RUN GAME] error", error);
        toast.error(error instanceof Error ? error.message : "Failed to launch game");
        setIsGameInitializing(false);
      }
    },
    [api, appDataPath, gamePath, getLauncherById, getPlayerInfo, osType, winePath]
  );

  const consumeLaunchModRequest = useCallback(async () => {
    const modId = (await invoke("consume_launch_mod_request")) as string | null;

    if (modId) {
      setQueuedLaunchModId(modId);
    }
  }, []);

  const handleLaunchModRequest = useCallback(
    async (modId: string) => {
      try {
        const manifest = manifests.find((item) => item.id === modId);

        if (!manifest) {
          toast.error("Shortcut mod was not found in the launcher manifest");
          return;
        }

        if (isNexusModsBuild && isNamsModManifest(manifest)) {
          toast.error("Cosmetic mods cannot be launched from shortcuts in Nexus Mods builds");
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
          ? (manifest.variations.find((item) => item.id === installedMod.variation) ?? null)
          : null;

        if (isClassicModManifest(manifest) && !variation) {
          toast.error("Installed mod variation is not available");
          return;
        }

        const launcherId = isClassicModManifest(manifest) ? variation.launcher : manifest.launcher;
        const launcher = getLauncherById(launcherId);
        const installedLauncher = appConfig.installed.launchers.find(
          (item) => item.id === launcherId
        );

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

        const [modRelease, launcherRelease] = isNexusModsBuild
          ? await Promise.all([
              fetchBundledRelease(manifest.id),
              fetchBundledRelease(launcher.id),
            ])
          : await Promise.all([
              fetchRelease(isClassicModManifest(manifest) ? variation.release : manifest.release),
              fetchRelease(launcher.release),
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
            includeSelectedClassicMod: true,
            playerInfo,
          })
        );
      } catch (error) {
        console.error("[LAUNCH MOD SHORTCUT] error", error);
        toast.error(
          error instanceof Error ? error.message : "Could not launch this mod from the shortcut"
        );
      }
    },
    [
      appConfig,
      appDataPath,
      gamePath,
      getLauncherById,
      isGameInitializing,
      isGameOpened,
      manifests,
      modsPath,
      playerInfo,
      runGame,
      setCurrentTab,
    ]
  );

  const checkAppUpdate = useCallback(async () => {
    if (!core.isElectron()) {
      return;
    }

    const currentWindow = mainRef.current ?? windows.getCurrentWindow();
    isWindowActiveRef.current = document.visibilityState === "visible" && document.hasFocus();

    if (!(await currentWindow.isVisible()) || (!isWindowActiveRef.current && !isNexusModsBuild)) {
      return;
    }

    checkUpdater();
  }, [checkUpdater]);

  const onUpdaterStatus = useCallback(async () => {
    if (updaterStatus !== "available" || !updaterInfo || isOpeningUpdateSplashRef.current) {
      return;
    }

    const isMandatoryUpdate = Boolean(
      updaterInfo.mandatory || updaterInfo.updateAction === "nexus"
    );
    const currentWindow = mainRef.current ?? windows.getCurrentWindow();
    isWindowActiveRef.current = document.visibilityState === "visible" && document.hasFocus();

    if (!isMandatoryUpdate && (!(await currentWindow.isVisible()) || !isWindowActiveRef.current)) {
      return;
    }

    // Hand the update flow over to the splash window and close the main window.
    isOpeningUpdateSplashRef.current = true;

    try {
      await appWindow.openUpdateSplash();
    } catch (error) {
      isOpeningUpdateSplashRef.current = false;
      console.error("[UPDATER] Failed to open update splash", error);
    }
  }, [updaterInfo, updaterStatus]);

  const init = useCallback(async () => {
    if (!core.isElectron()) {
      return;
    }

    await checkAppUpdate();
  }, [checkAppUpdate]);

  useEffect(() => {
    onUpdaterStatus();
  }, [onUpdaterStatus, updaterInfo, updaterStatus]);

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
    queuedLaunchModId,
  ]);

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
      event.preventDefault();
    };
    const syncWindowActiveState = () => {
      isWindowActiveRef.current = document.visibilityState === "visible" && document.hasFocus();
    };
    const check = async () => {
      console.log("[APP] CHECK LATEST DATA");
      await fetchManifests();

      if (isWindowActiveRef.current || isNexusModsBuild) {
        await checkAppUpdate();
      }
    };
    const onWindowFocus = () => {
      syncWindowActiveState();
      console.log("[APP] MAIN WINDOW FOCUS");
      void check();
    };
    const onWindowBlur = () => {
      syncWindowActiveState();
    };

    if (import.meta.env.PROD) {
      document.addEventListener("contextmenu", onContextMenu);
    }

    mainRef.current = core.isElectron() ? windows.getCurrentWindow() : null;

    window.addEventListener("focus", onWindowFocus);
    window.addEventListener("blur", onWindowBlur);
    document.addEventListener("visibilitychange", syncWindowActiveState);

    const polling = setInterval(check, 10000);

    return () => {
      clearInterval(polling);
      window.removeEventListener("focus", onWindowFocus);
      window.removeEventListener("blur", onWindowBlur);
      document.removeEventListener("visibilitychange", syncWindowActiveState);

      if (!import.meta.env.PROD) {
        return;
      }

      document.removeEventListener("contextmenu", onContextMenu);
    };
  }, [checkAppUpdate, fetchManifests, init]);

  useEffect(() => {
    if (initialization.inProgress) {
      initializationModal.open();
    } else {
      initializationModal.close();
    }
  }, [initialization, initializationModal.close, initializationModal.open]);

  const createAuthWindow = useCallback(
    (flow?: "sign-in" | "sign-in-discord" | "sign-out" | "re-auth") => {
      return appWindow.openAuthWindow(flow);
    },
    []
  );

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
    const manifest = manifests.find((item) => item.id === manifestId) ?? null;

    if (
      manifest &&
      isNexusModsBuild &&
      isNamsModManifest(manifest) &&
      appConfig &&
      !appConfig.installed.mods.some((installedMod) => installedMod.id === manifest.id)
    ) {
      return null;
    }

    return manifest;
  }, [appConfig, currentTab, manifests]);

  useEffect(() => {
    if (!isNexusModsBuild || !appConfig || !currentTab.startsWith("mod-")) {
      return;
    }

    const manifestId = currentTab.replace("mod-", "");
    const manifest = manifests.find((item) => item.id === manifestId);

    if (
      manifest &&
      isNamsModManifest(manifest) &&
      !appConfig.installed.mods.some((installedMod) => installedMod.id === manifest.id)
    ) {
      void setCurrentTab(appConfig.installed.mods.length ? "library" : "browse");
    }
  }, [appConfig, currentTab, manifests, setCurrentTab]);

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
      <div data-electron-drag-region className="top-0 z-20 fixed w-full h-4"></div>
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

        {osType !== "macos" ? (
          <div className="top-4 right-4 z-30 absolute flex gap-2">
            <SpatialButton
              className="rounded-lg tab-button"
              focusKey="window-minimize"
              isIconOnly
              size="sm"
              onPress={() => windowAction("minimize")}
            >
              <svg
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                xmlns="http://www.w3.org/2000/svg"
              >
                <path
                  d="M17 12H11.5H6"
                  strokeWidth="2"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                />
              </svg>
            </SpatialButton>
            <SpatialButton
              className="rounded-lg tab-button"
              focusKey="window-close"
              isIconOnly
              size="sm"
              onPress={() => windowAction("close")}
            >
              <IconX />
            </SpatialButton>
          </div>
        ) : null}

        <TopNavigation
          currentManifest={currentManifest}
          isLoading={isLoading}
          createAuthWindow={createAuthWindow}
          discordUser={discordUser}
        />

        <div className="container" style={containerStyle}>
          {currentTab === "browse" ? (
            <Container title="Browse mods">
              <Browse manifests={manifests} isEasterEggActive={isEasterEggActive} />
            </Container>
          ) : currentTab === "library" ? (
            <Container title="Library">
              <Library setLoading={setIsLoading} />
            </Container>
          ) : currentTab === "settings" || currentSubTab === "settings" ? (
            <Container title="Settings">
              <Settings isEasterEggActive={isEasterEggActive} />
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
              playerInfo={playerInfo}
              isEasterEggActive={isEasterEggActive}
              key={`mod-view-${currentManifest.id}`}
            />
          ) : null}
        </div>

        {appVersion ? (
          <div
            className="right-0 bottom-0 fixed flex items-center px-2 py-[0.5px] text-light text-xs select-none"
            style={{ lineHeight: "20px" }}
            onDoubleClick={() => setIsEasterEggActive(true)}
          >
            v{appVersion}
          </div>
        ) : null}
      </div>

      {/* INITIALIZATION MODAL */}
      <SpatialModal
        className="nier-automata modal"
        isOpen={initializationModal.isOpen}
        onOpenChange={initializationModal.setOpen}
        scroll="inside"
        isDismissable={false}
        isKeyboardDismissDisabled
        focusKey="initialization-modal"
      >
        <Modal.Body className="p-4 pt-2">
          <div className="flex flex-col justify-center items-center gap-5 min-h-37.5 text-center">
            <Spinner color="current" />
            {initialization.message}
          </div>
        </Modal.Body>
      </SpatialModal>

      {/* WINE SELECTION MODAL */}
      <WineSelectionModal
        isOpen={wineSelection.isOpen}
        candidates={wineSelection.candidates}
        currentWinePath={winePath}
        onSelect={(candidate) => {
          if (candidate.path) {
            setWinePath(candidate.path).catch((error) => {
              toast.error(
                error instanceof Error ? error.message : "Wine runtime verification failed"
              );
            });
          }
        }}
        onClose={closeWineSelectionModal}
      />
    </>
  );
}

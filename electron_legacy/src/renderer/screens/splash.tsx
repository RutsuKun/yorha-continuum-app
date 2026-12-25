import { Button, Spinner } from "@heroui/react";
import { IconArrowRight, IconCircleArrowDown, IconCircleCheck, IconX } from "@tabler/icons-react";
import classNames from "classnames";
import { useEffect, useMemo, useRef, useState } from "react";

import { appWindow, windows } from "../electron/api";
import { LogicalSize } from "../electron/geometry";
import { exit, relaunch } from "../electron/process";
import { open } from "../electron/shell";
import { useUpdater } from "../hooks/use-updater";
import debounce from "../utils/debounce";

export default function SplashScreen() {
  const appVersion = typeof APP_VERSION !== "undefined" ? APP_VERSION : undefined;
  const [isUpdateWindowReady, setIsUpdateWindowReady] = useState(false);
  const updateShowTimeoutRef = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const updateWindowPreparationRef = useRef(0);

  const { status, progress, info, check, download, install, openStore } = useUpdater();

  const currentWindow = useMemo(() => windows.getCurrentWindow(), []);

  const checkUpdate = useMemo(
    () =>
      debounce(() => {
        check();
      }, 500),
    [check]
  );

  const updateLauncher = useMemo(
    () =>
      debounce(() => {
        download();
      }, 500),
    [download]
  );

  useEffect(() => {
    const onDOMContentLoaded = () => {
      windows.getCurrentWindow().setFocus();
    };

    document.addEventListener("DOMContentLoaded", onDOMContentLoaded);

    const checkUpdateTimeout = setTimeout(() => {
      checkUpdate();
    }, 1000);

    return () => {
      document.removeEventListener("DOMContentLoaded", onDOMContentLoaded);
      clearTimeout(checkUpdateTimeout);
      checkUpdate.cancel();
      updateLauncher.cancel();
    };
  }, []);

  const onUpToDate = useMemo(
    () =>
      debounce(async () => {
        // Recreates the main window if it was closed to show the update splash.
        await appWindow.showMainWindow();
        await windows.getCurrentWindow().close();
      }, 500),
    []
  );

  const onUpdateAvailable = debounce(async () => {
    const preparationId = updateWindowPreparationRef.current + 1;
    updateWindowPreparationRef.current = preparationId;

    setIsUpdateWindowReady(false);

    if (updateShowTimeoutRef.current) {
      clearTimeout(updateShowTimeoutRef.current);
      updateShowTimeoutRef.current = undefined;
    }

    await currentWindow.setTitle(
      info?.mandatory
        ? "Mandatory Update Required - YoRHa: Continuum"
        : "Update Available - YoRHa: Continuum"
    );
    await currentWindow.setResizable(true);
    await currentWindow.setSize(new LogicalSize(600, 400));
    await currentWindow.center();
    await currentWindow.setResizable(false);

    updateShowTimeoutRef.current = setTimeout(async () => {
      await currentWindow.setFocus();

      if (updateWindowPreparationRef.current === preparationId) {
        setIsUpdateWindowReady(true);
      }
    }, 50);
  }, 10);

  const installUpdate = useMemo(
    () =>
      debounce(() => {
        install();
      }, 500),
    [install]
  );

  useEffect(() => {
    if (status === "not-available") {
      onUpToDate();
    }

    if (status === "available" && info) {
      onUpdateAvailable();
    }

    if (status === "downloaded") {
      installUpdate();
    }

    return () => {
      onUpToDate.cancel();
      onUpdateAvailable.cancel();
      installUpdate.cancel();

      if (updateShowTimeoutRef.current) {
        clearTimeout(updateShowTimeoutRef.current);
        updateShowTimeoutRef.current = undefined;
      }
    };
  }, [status, info]);

  const shouldShowUpdateInfo = status === "available" && !!info && isUpdateWindowReady;

  const packageBadge = useMemo(() => {
    if (info?.updateAction === "nexus") {
      return "Nexus Mods";
    }
    if (!info?.packageType) return null;
    switch (info.packageType) {
      case "flatpak":
        return "Flathub / Flatpak";
      case "snap":
        return "Snap Store";
      case "appimage":
        return "AppImage (Auto-update)";
      case "native":
      case "deb":
      case "rpm":
        return "Linux Package";
      default:
        return null;
    }
  }, [info?.packageType, info?.updateAction]);

  return (
    <div
      className={classNames(
        "flex flex-col items-center w-full min-h-screen select-none nier-automata transition-all relative",
        shouldShowUpdateInfo ? "gap-2 justify-start pt-4" : "gap-8 justify-center pt-0"
      )}
      style={{
        backgroundColor: "#4E4B42",
      }}
    >
      <h3
        className={classNames(
          "text-nier select-none transition-all text-light text-4xl tracking-wider",
          shouldShowUpdateInfo || status === "error" ? "text-lg absolute" : null
        )}
        data-electron-drag-region
      >
        YoRHa: Continuum
      </h3>

      {status === "checking" ? (
        <Spinner className="text-light pointer-events-none select-none" size="lg" color="current" />
      ) : null}

      {status === "not-available" ? (
        <IconCircleCheck size={40} className="text-light pointer-events-none select-none" />
      ) : null}

      {status === "checking" ? (
        <span className="flex flex-col justify-center items-center gap-4 text-light">
          Checking updates
        </span>
      ) : null}

      {status === "not-available" ? (
        <span className="flex flex-col justify-center items-center gap-4 text-light">
          Launching now...
        </span>
      ) : null}

      {shouldShowUpdateInfo ? (
        <div className="flex flex-row flex-1 justify-evenly items-center gap-12 p-6 w-full">
          <div className="flex flex-col justify-center items-center gap-2">
            <IconCircleArrowDown size={72} className="text-light" />
            <span className="flex flex-col items-center gap-1 font-bold text-light text-center">
              <span>{info.mandatory ? "Mandatory Update Required" : "Update Available"}</span>

              {packageBadge ? (
                <span className="bg-black/40 px-2 py-0.5 border border-light/20 rounded-sm font-semibold text-[11px] text-light tracking-wide">
                  {packageBadge}
                </span>
              ) : null}

              <span className="flex flex-row items-center gap-2">
                {appVersion} <IconArrowRight stroke={3} size={18} /> {info.version}
              </span>

              {info.mandatory ? (
                <span className="max-w-52 font-normal text-light/85 text-xs">
                  You must update to the latest version to continue using this application.
                </span>
              ) : null}
            </span>
          </div>

          <div className="flex flex-col gap-1 bg-light p-2 rounded-md min-w-50 max-w-75 max-h-32.5 overflow-x-hidden overflow-y-auto text-dark text-sm wrap-break-word">
            <p>
              <b>{info.updateAction === "nexus" ? "Changelog:" : "Notes:"}</b>
            </p>
            {/* eslint-disable-next-line @eslint-react/dom-no-dangerously-set-innerhtml */}
            <div dangerouslySetInnerHTML={{ __html: info.notes ?? "" }}></div>
          </div>

          <div className="right-4 bottom-4 absolute flex flex-row items-center gap-2">
            {info.updateAction === "store" ||
            info.updateAction === "manual" ||
            info.updateAction === "nexus" ? (
              <>
                <Button
                  variant="primary"
                  size="sm"
                  className="rounded-full tab-button"
                  onPress={() => exit()}
                >
                  Exit
                </Button>

                <Button
                  variant="primary"
                  size="sm"
                  className="rounded-full tab-button"
                  onPress={() => {
                    openStore(info.storeUrl, info.storeFallbackUrl);
                    exit();
                  }}
                >
                  {info.updateAction === "nexus"
                    ? "Open Nexus Mods"
                    : info.packageType === "flatpak"
                      ? "Update via Flathub"
                      : info.packageType === "snap"
                        ? "Update via Snap Store"
                        : info.updateAction === "manual"
                          ? "Download Update"
                          : `Open ${info.storeName ?? "Store"}`}
                </Button>
              </>
            ) : (
              <Button
                variant="primary"
                size="sm"
                className="rounded-full tab-button"
                onPress={updateLauncher}
                isPending={!!progress}
              >
                {progress ? <Spinner color="current" size="sm" /> : null}
                {progress ? `Updating ${Math.round(progress)}%` : "Update Launcher"}
              </Button>
            )}
          </div>
        </div>
      ) : null}

      {status === "error" ? (
        <div className="flex flex-col flex-1 justify-center items-center gap-2">
          <IconX size={30} className="text-light" />
          <span className="flex flex-col items-center gap-1 font-bold text-light">
            <span>An error occurred</span>
          </span>

          <div className="flex flex-col gap-1 bg-light p-2 rounded-md max-w-75 max-h-32.5 overflow-auto text-dark text-sm">
            <p>
              Check your Internet connection, if the problem persists report it on the&nbsp;
              <a
                href="#"
                className="font-bold hover:underline"
                onClick={() =>
                  open("https://discord.com/channels/1082424815803179089/1269686336416387218")
                }
              >
                Discord channel
              </a>
              .<br />
              If you do not have access to the channel,&nbsp;
              <a
                href="#"
                className="font-bold hover:underline"
                onClick={() => open("https://discord.com/invite/ybrNMCRT5G")}
              >
                there is an invitation
              </a>{" "}
              to the server.
            </p>
          </div>

          <div className="flex gap-2 mt-4">
            <Button
              variant="primary"
              size="sm"
              className="rounded-lg tab-button"
              onPress={() => relaunch()}
            >
              Restart Launcher
            </Button>

            <Button
              variant="primary"
              size="sm"
              className="rounded-lg tab-button"
              onPress={() => exit()}
            >
              Exit Launcher
            </Button>
          </div>
        </div>
      ) : null}
    </div>
  );
}

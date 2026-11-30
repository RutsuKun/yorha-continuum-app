import { Button, Spinner } from "@nextui-org/react";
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

    await currentWindow.setTitle("Update Available - YoRHa: Continuum");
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
  }, [info?.packageType]);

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
          shouldShowUpdateInfo || status === "error" ? "text-large absolute" : null
        )}
        data-electron-drag-region
      >
        YoRHa: Continuum
      </h3>

      {/* {
                shouldShowUpdateInfo && isManualUpdate ? (
                    <span className="flex flex-row items-center gap-1 mt-8 py-1 px-1.5 bg-light text-dark text-center font-medium text-medium rounded-md absolute">
                        <IconInfoCircle /> This update must be downloaded manually.
                    </span>
                ) : null
            } */}

      {status === "checking" ? (
        <Spinner
          classNames={{ wrapper: "text-light select-none pointer-events-none" }}
          size="lg"
          color="current"
        />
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
            <span className="flex flex-col items-center gap-1 font-bold text-light">
              <span>Update Available</span>

              {packageBadge ? (
                <span className="text-[11px] font-semibold tracking-wide px-2 py-0.5 rounded bg-black/40 text-light border border-light/20">
                  {packageBadge}
                </span>
              ) : null}

              <span className="flex flex-row items-center gap-2">
                {appVersion} <IconArrowRight stroke={3} size={18} /> {info.version}
              </span>
            </span>
          </div>

          <div className="flex flex-col gap-1 bg-light p-2 rounded-md min-w-[200px] max-w-[300px] max-h-[130px] overflow-x-hidden overflow-y-auto text-dark text-small break-words">
            <p>
              <b>Notes:</b>
            </p>
            {/* eslint-disable-next-line @eslint-react/dom-no-dangerously-set-innerhtml */}
            <p dangerouslySetInnerHTML={{ __html: info.notes ?? "" }}></p>
          </div>

          <div className="right-4 bottom-4 absolute flex flex-row items-center gap-2">
            {info.updateAction === "store" || info.updateAction === "manual" ? (
              <>
                {
                  //   <Button
                  //   size="sm"
                  //   variant="flat"
                  //   className="rounded-full tab-button"
                  //   onPress={onUpToDate}
                  // >
                  //   Launch Anyway
                  // </Button>
                }
                <Button
                  color="primary"
                  size="sm"
                  className="rounded-full tab-button"
                  onPress={() => exit()}
                >
                  Exit
                </Button>

                <Button
                  color="primary"
                  size="sm"
                  className="rounded-full tab-button"
                  onPress={() => openStore(info.storeUrl, info.storeFallbackUrl)}
                >
                  {info.packageType === "flatpak"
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
                color="primary"
                size="sm"
                className="rounded-full tab-button"
                onPress={updateLauncher}
                isLoading={!!progress}
              >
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

          <div className="flex flex-col gap-1 bg-light p-2 rounded-md max-w-[300px] max-h-[130px] overflow-auto text-dark text-small">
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
            <Button color="primary" size="sm" className="tab-button" onPress={() => relaunch()}>
              Restart Launcher
            </Button>

            <Button color="primary" size="sm" className="tab-button" onPress={() => exit()}>
              Exit Launcher
            </Button>
          </div>
        </div>
      ) : null}
    </div>
  );
}

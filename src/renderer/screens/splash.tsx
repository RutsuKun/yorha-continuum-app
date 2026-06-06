import "./splash.css";
import { Button, Image, Spinner } from '@nextui-org/react';

import logoNAO from './../assets/nier-automata-online-logo.png';
import { useEffect, useMemo, useRef, useState } from "react";
import { webviewWindow, app } from "../tauri-compat/api";

import { IconArrowRight, IconCircleArrowDown, IconCircleCheck, IconInfoCircle, IconX } from "@tabler/icons-react";
import classNames from "classnames";
import { open } from "../tauri-compat/plugin-shell";
import { relaunch, exit } from '../tauri-compat/plugin-process';
import { LogicalSize } from "../tauri-compat/dpi";
import { useUpdater } from "../hooks/use-updater";
import debounce from "../utils/debounce";

export default function SplashScreen() {
    const [appVersion, setAppVersion] = useState<string>();
    const [isUpdateWindowReady, setIsUpdateWindowReady] = useState(false);
    const updateShowTimeoutRef = useRef<ReturnType<typeof setTimeout>>();
    const updateWindowPreparationRef = useRef(0);

    const { status, progress, info, check, download, install } = useUpdater();

    const currentWindow = useMemo(() => webviewWindow.getCurrentWebviewWindow(), []);

    const checkUpdate = useMemo(() => debounce(() => {
        check();
    }, 500), [check]);

    const isManualUpdate = !!info?.downloadURL;

    const updateLauncher = useMemo(() => debounce(async () => {
        if (info?.downloadURL) {
            try {
                await open(info.downloadURL);
            } finally {
                await exit();
            }
            return;
        }

        download();
    }, 500), [download, info?.downloadURL]);

    const initVersion = useMemo(() => debounce(async () => {
        const version = await app.getVersion();
        setAppVersion(version);
    }, 500), []);

    useEffect(() => {
        const onDOMContentLoaded = () => {
            webviewWindow.getCurrentWebviewWindow().setFocus();
        };

        document.addEventListener("DOMContentLoaded", onDOMContentLoaded);

        initVersion();

        const checkUpdateTimeout = setTimeout(() => {
            checkUpdate();
        }, 1000);

        return () => {
            document.removeEventListener("DOMContentLoaded", onDOMContentLoaded);
            clearTimeout(checkUpdateTimeout);
            initVersion.cancel();
            checkUpdate.cancel();
        };
    }, []);

    useEffect(() => {
        return () => {
            updateLauncher.cancel();
        };
    }, [updateLauncher]);

    const onUpToDate = useMemo(() => debounce(async () => {
        const windows = await webviewWindow.getAllWebviewWindows();
        const main = windows.find((w) => w.label === "main");
        await main.show()
        await main.setFocus();
        await webviewWindow.getCurrentWebviewWindow().close();
    }, 500), []);

    const onUpdateAvailable = useMemo(() => debounce(async () => {
        const preparationId = updateWindowPreparationRef.current + 1;
        updateWindowPreparationRef.current = preparationId;

        setIsUpdateWindowReady(false);

        if (updateShowTimeoutRef.current) {
            clearTimeout(updateShowTimeoutRef.current);
            updateShowTimeoutRef.current = undefined;
        }

        await currentWindow.hide();
        await new Promise((resolve) => setTimeout(resolve, 10));
        await currentWindow.setTitle("Update Available - YoRHa: Continuum");
        await currentWindow.setResizable(true);
        await currentWindow.setSize(new LogicalSize(600, 400));
        await currentWindow.center();
        await currentWindow.setResizable(false);

        updateShowTimeoutRef.current = setTimeout(async () => {
            await currentWindow.show();
            await currentWindow.setFocus();

            if (updateWindowPreparationRef.current === preparationId) {
                setIsUpdateWindowReady(true);
            }
        }, 50);
    }, 10), [currentWindow]);

    const installUpdate = useMemo(() => debounce(() => {
        install();
    }, 500), [install]);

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

    return (
        <div
            className={
                classNames("flex flex-col items-center rounded-md w-full min-h-screen select-none nier-automata transition-all relative",
                    (shouldShowUpdateInfo) ? "gap-2 justify-start pt-4" : "gap-8 justify-center pt-0"
                )
            }
            style={{
                backgroundColor: "#4E4B42"
            }}>

            <Image
                className='w-[300px]'
                classNames={{
                    wrapper: classNames("select-none transition-all", (shouldShowUpdateInfo || status === "error") ? "w-[200px] absolute" : "w-[300px]")
                }}
                radius='none' src={logoNAO}
                data-tauri-drag-region
            />

            {
                shouldShowUpdateInfo && isManualUpdate ? (
                    <span className="flex flex-row items-center gap-1 mt-8 py-1 px-1.5 bg-light text-dark text-center font-medium text-medium rounded-md absolute">
                        <IconInfoCircle  /> This update must be downloaded manually.
                    </span>
                ) : null
            }


            {
                status === "checking" ? (
                    <Spinner
                        classNames={{ wrapper: "text-light select-none pointer-events-none" }}
                        size="lg"
                        color="current"
                    />
                ) : null
            }

            {
                status === "not-available" ? (
                    <IconCircleCheck
                        size={40}
                        className="text-light pointer-events-none select-none"
                    />
                ) : null
            }

            {
                status === "checking" ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        Checking updates
                    </span>
                ) : null
            }

            {
                status === "not-available" ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        Launching now...
                    </span>
                ) : null
            }

            {
                shouldShowUpdateInfo ? (
                    <div className="flex flex-row flex-1 justify-evenly items-center gap-20 p-6 w-full">
                        <div className="flex flex-col justify-center items-center gap-2">
                            <IconCircleArrowDown size={80} className="text-light" />
                            <span className="flex flex-col items-center gap-1 font-bold text-light">

                                <span>
                                    Update Available
                                </span>

                                <span className="flex flex-row items-center gap-2">
                                    {appVersion} <IconArrowRight stroke={3} size={18} /> {info.version}
                                </span>
                            </span>
                        </div>

                        <div className="flex flex-col gap-1 bg-light p-2 rounded-md min-w-[200px] max-w-[300px] max-h-[130px] overflow-x-hidden overflow-y-auto text-dark text-small break-words">
                            <p><b>Notes:</b></p>
                            <p dangerouslySetInnerHTML={{ __html: info.notes ?? "" }}></p>
                        </div>

                        <Button
                            color="primary"
                            size="sm"
                            className="right-4 bottom-4 absolute mt-4 rounded-full tab-button"
                            onPress={updateLauncher}
                            isLoading={!isManualUpdate && !!progress}
                        >
                            {isManualUpdate ? "Download Update" : progress ? "Updating" : "Update Launcher"}
                        </Button>
                    </div>
                ) : null
            }

            {
                status === "error" ? (
                    <div className="flex flex-col flex-1 justify-center items-center gap-2">
                        <IconX size={30} className="text-light" />
                        <span className="flex flex-col items-center gap-1 font-bold text-light">
                            <span>
                                An error occurred
                            </span>
                        </span>

                        <div className="flex flex-col gap-1 bg-light p-2 rounded-md max-w-[300px] max-h-[130px] overflow-auto text-dark text-small">
                            <p>
                                Check your Internet connection, if the problem persists report it on the&nbsp;
                                <a
                                    href="#"
                                    className="font-bold hover:underline"
                                    onClick={() => open("https://discord.com/channels/1082424815803179089/1269686336416387218")}
                                >
                                    Discord channel
                                </a>.<br />
                                If you do not have access to the channel,&nbsp;
                                <a
                                    href="#"
                                    className="font-bold hover:underline"
                                    onClick={() => open("https://discord.com/invite/ybrNMCRT5G")}
                                >
                                    there is an invitation
                                </a> to the server.

                            </p>
                        </div>

                        <div className="flex gap-2 mt-4">
                            <Button
                                color="primary"
                                size="sm"
                                className="tab-button"
                                onPress={() => relaunch()}
                            >
                                Restart Launcher
                            </Button>

                            <Button
                                color="primary"
                                size="sm"
                                className="tab-button"
                                onPress={() => exit()}
                            >
                                Exit Launcher
                            </Button>
                        </div>
                    </div>
                ) : null
            }


        </div>
    )
}

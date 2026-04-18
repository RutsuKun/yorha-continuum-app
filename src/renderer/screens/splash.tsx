import "./splash.css";
import { Button, Image, Spinner } from '@nextui-org/react';

import logoNAO from './../assets/nier-automata-online-logo.png';
import { useEffect, useState } from "react";
import { webviewWindow, app } from "../tauri-compat/api";

import { IconArrowRight, IconCircleArrowDown, IconCircleCheck, IconX } from "@tabler/icons-react";
import classNames from "classnames";
import * as updater from "../tauri-compat/plugin-updater"
import { open } from "../tauri-compat/plugin-shell";
import { relaunch, exit } from '../tauri-compat/plugin-process';
import { LogicalSize } from "../tauri-compat/dpi";
import { ProgressBarStatus } from "../tauri-compat/window";

export default function SplashScreen() {
    const [appVersion, setAppVersion] = useState<string>();
    const [updateProgress, setUpdateProgress] = useState<updater.DownloadEvent>(null);
    const [updateError, setUpdateError] = useState(false);
    const [updateResult, setUpdateResult] = useState<Partial<updater.Update>>(undefined);

    const currentWindow = webviewWindow.getCurrentWebviewWindow();

    const checkUpdate = async () => {
        // updater.check().then(async (result) => {
        //     console.log("[TAURI UPDATER] result: ", result);
        //     await currentWindow.hide();

        //     setTimeout(() => {
        //         setUpdateResult(() => result);
        //     }, 100);
        // }).catch((err) => {
        //     console.log("[UPDATER] error:", err);
        //     setUpdateResult(() => undefined);
        //     setUpdateError(() => true);
        // });

        setTimeout(() => {
            setUpdateResult(() => null);
        }, 1000);
    }

    const updateLauncher = async () => {
        console.log("updateLauncher()");

        await currentWindow.setProgressBar({
            status: ProgressBarStatus.Indeterminate
        });

        updateResult.download((progress) => {
            setUpdateProgress(() => progress);
            console.log("[UPDATER] progress: ", progress);
        }).then(() => {
            setUpdateProgress(() => null);
            updateResult.install();
        }).catch((err) => {
            console.log("[UPDATER] error:", err);
            setUpdateError(() => true);
        });
    }

    const subscribeEvents = async () => {
        const splash = webviewWindow.getCurrentWebviewWindow();

        splash.once("tauri://update", (e) => {
            console.log('[TAURI EVENT] update: ', e);
        });

        splash.once("tauri://update-download-progress", (e) => {
            console.log('[TAURI EVENT] update-download-progress: ', e);
        });

        splash.once("tauri://update-install", (e) => {
            console.log('[TAURI EVENT] update-install: ', e);
        });

        splash.once("tauri://update-status", (e) => {
            // setUpdateStatus(e.payload);
            console.log('[TAURI EVENT] update-status: ', e);
        });

        splash.once("tauri://update-available", (e) => {
            console.log('[TAURI EVENT] update-available: ', e);
        });
    }

    const initVersion = async () => {
        const version = await app.getVersion();
        setAppVersion(version);
    }

    useEffect(() => {
        document.addEventListener("DOMContentLoaded", () => {
            webviewWindow.getCurrentWebviewWindow().setFocus();
        });

        initVersion();

        setTimeout(() => {
            subscribeEvents();
            checkUpdate();
        }, 1000);
    }, []);

    const onUpToDate = async () => {
        const windows = await webviewWindow.getAllWebviewWindows();
        const main = windows.find((w) => w.label === "main");
        await main.show()
        await main.setFocus();
        await webviewWindow.getCurrentWebviewWindow().close();
    }

    const onUpdateAvailable = async () => {
        await currentWindow.setTitle("Update Available - NieR Automata: Online")
        await currentWindow.setResizable(true);
        await currentWindow.setSize(new LogicalSize(600, 400));
        await currentWindow.center();
        await currentWindow.setResizable(false);

        setTimeout(async () => {
            await currentWindow.show();
            await currentWindow.setFocus();
        }, 250);
    }

    useEffect(() => {
        if (updateResult === null) {
            onUpToDate();
        }

        if (updateResult) {
            onUpdateAvailable();
        }
    }, [updateResult]);

    return (
        <div
            data-tauri-drag-region
            className={
                classNames("flex flex-col items-center rounded-md w-full min-h-screen select-none nier-automata transition-all relative",
                    (updateResult || updateError) ? "gap-2 justify-start pt-4" : "gap-8 justify-center pt-0"
                )
            }
            style={{
                backgroundColor: "#4E4B42"
            }}>

            <Image
                className='w-[300px]'
                classNames={{
                    wrapper: classNames("select-none transition-all", (updateResult && updateResult.available || updateError) ? "w-[200px] absolute" : "w-[300px]")
                }}
                radius='none' src={logoNAO}
                data-tauri-drag-region
            />

            {
                (updateResult === undefined && !updateError) ? (
                    <Spinner
                        classNames={{ wrapper: "text-light select-none pointer-events-none" }}
                        size="lg"
                        color="current"
                        data-tauri-drag-region
                    />
                ) : null
            }

            {
                (updateResult === null && !updateError) ? (
                    <IconCircleCheck
                        size={40}
                        className="text-light pointer-events-none select-none"
                    />
                ) : null
            }

            {
                updateResult === undefined && !updateError ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        Checking updates
                    </span>
                ) : null
            }

            {
                updateResult === null ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        Launching now...
                    </span>
                ) : null
            }

            {
                updateResult && updateResult.available && !updateError ? (
                    <div className="flex flex-row flex-1 justify-evenly items-center gap-20 p-6 w-full" data-tauri-drag-region>
                        <div className="flex flex-col justify-center items-center gap-2">
                            <IconCircleArrowDown data-tauri-drag-region size={80} className="text-light" />
                            <span className="flex flex-col items-center gap-1 font-bold text-light" data-tauri-drag-region>

                                <span>
                                    Update Available
                                </span>

                                <span className="flex flex-row items-center gap-2">
                                    {appVersion} <IconArrowRight stroke={3} size={18} /> {updateResult.version}
                                </span>
                            </span>
                        </div>

                        <div className="flex flex-col gap-1 bg-light p-2 rounded-md min-w-[200px] max-w-[300px] max-h-[130px] overflow-x-hidden overflow-y-auto text-dark text-small break-words" data-tauri-drag-region>
                            <p><b data-tauri-drag-region>Notes:</b></p>
                            <p data-tauri-drag-region dangerouslySetInnerHTML={{ __html: updateResult.body }}></p>
                        </div>

                        <Button
                            color="primary"
                            size="sm"
                            className="right-4 bottom-4 absolute mt-4 rounded-full tab-button"
                            onPress={updateLauncher}
                            isLoading={!!updateProgress}
                        >
                            {updateProgress ? "Updating" : "Update Launcher"}
                        </Button>
                    </div>
                ) : null
            }

            {
                updateError ? (
                    <div className="flex flex-col flex-1 justify-center items-center gap-2" data-tauri-drag-region>
                        <IconX data-tauri-drag-region size={30} className="text-light" />
                        <span className="flex flex-col items-center gap-1 font-bold text-light" data-tauri-drag-region>
                            <span>
                                An error occurred
                            </span>
                        </span>

                        <div className="flex flex-col gap-1 bg-light p-2 rounded-md max-w-[300px] max-h-[130px] overflow-auto text-dark text-small" data-tauri-drag-region>
                            <p data-tauri-drag-region>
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
                                onClick={() => relaunch()}
                            >
                                Restart Launcher
                            </Button>

                            <Button
                                color="primary"
                                size="sm"
                                className="tab-button"
                                onClick={() => exit()}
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
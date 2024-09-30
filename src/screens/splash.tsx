import "./splash.css";
import { Button, Image, Spinner } from '@nextui-org/react';

import logoNAO from './../assets/nier-automata-online-logo.png';
import { useEffect, useState } from "react";
import { updater, window as tauriWindow, app } from "@tauri-apps/api";
import { UpdateResult, UpdateStatusResult } from "@tauri-apps/api/updater";
import { IconCircleArrowDown } from "@tabler/icons-react";
import classNames from "classnames";

export default function SplashScreen() {
    const [appVersion, setAppVersion] = useState<string>();
    const [updateStatus, setUpdateStatus] = useState<UpdateStatusResult>(null);
    const [updateResult, setUpdateResult] = useState<UpdateResult>(null);


    const checkUpdate = async () => {
        const result = await updater.checkUpdate();

        console.log("[TAURI UPDATER] result: ", result);

        setUpdateResult(result);
    }

    const updateLauncher = async () => {
        console.log("updateLauncher()");

        updater.installUpdate().then(() => {
            console.log("A");
        }).catch((err) => {
            console.log("B", err);
        });
    }

    const subscribeEvents = async () => {
        const splash = tauriWindow.getCurrent();

        splash.once("tauri://update", (e) => {
            console.log('[TAURI EVENT] update: ', e);
        });

        splash.once("tauri://update-download-progress", (e) => {
            console.log('[TAURI EVENT] update-download-progress: ', e);
        });

        splash.once("tauri://update-install", (e) => {
            console.log('[TAURI EVENT] update-install: ', e);
        });

        splash.once<UpdateStatusResult>("tauri://update-status", (e) => {
            setUpdateStatus(e.payload);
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
        initVersion();
        
        setTimeout(() => {
            subscribeEvents();
            checkUpdate();
        }, 1000);

        document.addEventListener("DOMContentLoaded", () => {
            tauriWindow.getCurrent().setFocus();
        });
    }, []);

    const onUpToDate = async () => {
        const main = tauriWindow.getAll().find((w) => w.label === "main");
        main.show()
        main.setFocus();
        tauriWindow.getCurrent().close();
    }

    useEffect(() => {
        if (updateStatus && updateStatus.status === "UPTODATE") {
            onUpToDate();
        }
    }, [updateStatus]);

    return (
        <div
            data-tauri-drag-region
            className={
                classNames("flex flex-col items-center rounded-xl w-full min-h-screen select-none nier-automata transition-all relative",
                    updateResult && updateResult.shouldUpdate ? "gap-2 justify-start pt-4" : "gap-8 justify-center pt-0"
                )
            }
            style={{
                backgroundColor: "#4E4B42"
            }}>

            <Image
                className='w-[300px]'
                classNames={{
                    wrapper: classNames("select-none transition-all", updateResult && updateResult.shouldUpdate ? "w-[200px] absolute" : "w-[300px]")
                }}
                radius='none' src={logoNAO}
                data-tauri-drag-region
            />

            {
                (!updateResult || updateStatus && updateStatus.status === "PENDING") ? <Spinner classNames={{ wrapper: "text-light select-none pointer-events-none" }} size="lg" color="current" data-tauri-drag-region /> : null
            }

            {
                !updateResult ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        Checking updates
                    </span>
                ) : null
            }

            {
                updateStatus && updateStatus.status === "UPTODATE" ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        App up to date, launching now...
                    </span>
                ) : null
            }

            {
                updateStatus && updateStatus.status === "PENDING" ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        Downloading update...
                    </span>
                ) : null
            }

            {
                updateStatus && updateStatus.status === "DONE" ? (
                    <span className="flex flex-col justify-center items-center gap-4 text-light">
                        Ready to update

                        <Button color="primary" className="tab-button">
                            Update Launcher
                        </Button>
                    </span>
                ) : null
            }

            {
                updateResult && updateResult.shouldUpdate ? (
                    <div className="flex flex-col flex-1 justify-center items-center gap-4" data-tauri-drag-region>
                        <span className="flex items-center gap-2 h-6 font-bold text-light" data-tauri-drag-region>
                            <IconCircleArrowDown data-tauri-drag-region />
                            Update Available - {appVersion} {"->"} {updateResult.manifest.version}
                        </span>

                        <div className="flex flex-col gap-1 bg-light p-2 rounded-md max-w-[300px] text-dark text-small" data-tauri-drag-region>
                            <p><b data-tauri-drag-region>Notes:</b></p>
                            <p data-tauri-drag-region dangerouslySetInnerHTML={{ __html: updateResult.manifest.body }}></p>
                        </div>

                        <Button color="primary" size="sm" className="tab-button" onClick={updateLauncher}>
                            Update Launcher
                        </Button>
                    </div>
                ) : null
            }


        </div>
    )
}
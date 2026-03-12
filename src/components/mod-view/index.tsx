import { IconArrowDown, IconCpu, IconGitBranch, IconHome, IconInfoCircleFilled, IconInfoSmall, IconMenu2, IconPlayerPlayFilled, IconSettingsFilled, IconTrashFilled, IconVideo } from "@tabler/icons-react";
import { Manifest, ManifestRelease, ModManifest, ModManifestVariation } from "../../interfaces";
import { ReactNode, useCallback, useContext, useEffect, useMemo, useState } from "react";
import { Button, Chip, CircularProgress, Divider, Dropdown, DropdownItem, DropdownMenu, DropdownSection, DropdownTrigger, Spinner } from "@nextui-org/react";
import classNames from "classnames";
import { AppContext } from "../../context";
import { OnProgressFn } from "../../hooks/use-app-data";
import { AppConfig } from "../../config";
import { fetchRelease } from "../../hooks/use-manifests";
import ModViewNavigation from "./navigation";
import ModViewManifestLinks from "./navigation/manifest-links";
import ModViewManage from "./manage";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";

export interface ModViewNavigationItem {
    id: string;
    icon: ReactNode;
    name: string;
}

export interface DownloadProgress {
    percent: number;
    downloaded: string;
    total: string
}

interface IModView {
    manifest: ModManifest;
    isGameInitializing: boolean;
    isGameOpened: boolean;
    isLoading: boolean;
    setLoading: (loading: boolean) => void;
    openSettings: () => void;
    runGame: (modLoader: string) => void;
}

export default function ModView({ manifest, isGameInitializing, isGameOpened, isLoading, setLoading, openSettings, runGame }: IModView) {
    const { ref, focusKey } = useFocusable({
        preferredChildFocusKey: "manage",
        saveLastFocusedChild: false
    });

    const [activeTab, setActiveTab] = useState("mod");

    const { appConfig, gamePath, getModLoaderById, installMod, updateMod, uninstallMod } = useContext(AppContext);

    const [isDownloading, setIsDownloading] = useState(false);
    const [isUninstalling, setIsUninstalling] = useState(false);
    // const [isVerifying] = useState(false);
    const [downloadProgress, setDownloadProgress] = useState<DownloadProgress>(null);

    const [release, setRelease] = useState<ManifestRelease>(null);
    const [modLoaderRelease, setModLoaderRelease] = useState<ManifestRelease>(null);

    const installedMod = useMemo(() => {
        if (!appConfig || !manifest) {
            return null;
        }

        const mod = appConfig.installed.mods.find((m) => m.id === manifest.id);

        return mod ? mod : null
    }, [manifest, appConfig, appConfig?.installed]);

    const variation = useMemo(() => {
        if (!installedMod) {
            return null;
        }

        return manifest.variations.find((v) => v.id === installedMod.variation)
    }, [installedMod, manifest]);

    const installedModLoader = useMemo(() => {
        if (!appConfig || !manifest || !variation) {
            return null;
        }

        return appConfig.installed.modLoaders.find((m) => m.id === variation.modLoader)
    }, [manifest, variation, appConfig, appConfig?.installed]);

    const isInstalled = useMemo(() => appConfig && manifest ? !!appConfig.installed.mods.find((m) => m.id === manifest.id) : false, [manifest, appConfig]);

    const hasModLoaderUpdate = useMemo(() => {
        const modLoader = installedModLoader ? getModLoaderById(installedModLoader.id) : null;

        if (!modLoader || !modLoaderRelease) {
            return false;
        }

        return installedModLoader ? installedModLoader.version !== modLoaderRelease.version : false
    }, [installedMod, manifest, modLoaderRelease]);

    const isReleased = useMemo(() => manifest ? manifest.variations && manifest.variations.length !== null : false, [manifest]);
    const hasUpdate = useMemo(() => {
        if (!installedMod || !variation || !release) {
            return false;
        }

        return installedMod.version !== release.version
    }, [installedMod, manifest, variation, release]);

    const canRunGame = useMemo(() => !isLoading && !isGameInitializing && !isDownloading && !isUninstalling && !isGameOpened && !!gamePath, [isLoading, isGameInitializing, isDownloading, isUninstalling, isGameOpened, gamePath]);

    // const osType = useOsType();

    const modLoader = useMemo(() => {
        if (!manifest || !appConfig || !variation) {
            return null;
        }

        return getModLoaderById(variation.modLoader);
    }, [manifest, variation, appConfig, appConfig?.installed]);

    const onDownloadProgress: OnProgressFn = (percent, downloaded, total) => {
        if (percent === null) {
            setDownloadProgress(() => null);
            return;
        }

        setDownloadProgress(() => ({
            percent,
            downloaded,
            total
        }));
    }

    const onAction = useCallback(async (action: 'install' | 'uninstall' | 'update', manifest: Manifest, variation: ModManifestVariation, appConfig: AppConfig) => {
        try {
            setLoading(true);
            switch (action) {
                case "install":
                    setIsDownloading(() => true);
                    await installMod(manifest, variation, appConfig, onDownloadProgress);
                    setIsDownloading(() => false);

                    // setIsVerifying(true);
                    // await checkChecksumMod(manifest);
                    // setIsVerifying(false);
                    break;
                case "uninstall":
                    setIsUninstalling(() => true);
                    await uninstallMod(manifest, variation, appConfig);
                    setIsUninstalling(() => false);
                    break;
                case "update":
                    setIsDownloading(() => true);
                    await updateMod(manifest, variation, hasModLoaderUpdate, onDownloadProgress);
                    setIsDownloading(() => false);
                    break;
            }
            setLoading(false);
        } catch (error) {
            console.log('error', error, manifest);
            setLoading(false);
            setIsDownloading(() => false);
            setIsUninstalling(() => false);
        }
    }, [manifest, hasModLoaderUpdate, appConfig]);

    const menu = useMemo((): ModViewNavigationItem[] => {
        const list = [
            {
                id: "mod",
                icon: <IconHome size={20} />,
                name: "Mod"
            }
        ];

        // if (manifest) {
        //     list.push({
        //         id: "news",
        //         icon: <IconNews size={20} />,
        //         name: `News`
        //     });
        // }

        // if (manifest) {
        //     list.push({
        //         id: "updates",
        //         icon: <IconCircleArrowDown size={20} />,
        //         name: `Updates`
        //     });
        // }

        if (manifest && manifest.assets.videos.length) {
            list.push({
                id: "videos",
                icon: <IconVideo size={20} />,
                name: `Videos`
            });
        }

        return list;
    }, [manifest]);

    const fetchModRelease = async () => {
        try {
            const release = await fetchRelease(variation.release);
            setRelease(() => release);
        } catch (error) { }
    }

    const fetchModLoaderRelease = async () => {
        try {
            const release = await fetchRelease(modLoader.release);
            setModLoaderRelease(() => release);
        } catch (error) { }
    }

    useEffect(() => {
        if (!variation) {
            setRelease(() => null);
            setModLoaderRelease(() => null);
            return;
        }

        fetchModRelease();
    }, [manifest, variation]);

    useEffect(() => {
        if (!variation) {
            return;
        }

        fetchModLoaderRelease();
    }, [manifest, modLoader]);

    useEffect(() => {
        setActiveTab("mod");

        if (!manifest) {
            return;
        }

        // fetchNews();
        // fetchUpdates();

        setIsDownloading(() => false);
        setIsUninstalling(() => false);
    }, [manifest?.id])

    // useEffect(() => {
    //     if (activeTab === "news") {
    //         fetchNews();
    //     }

    //     if (activeTab === "updates") {
    //         fetchUpdates();
    //     }
    // }, [activeTab]);



    const imageBackground = manifest?.assets.backgroundImage;
    // const imageVideo = manifest.images.find((i) => i.type === "background-video");

    return (
        <FocusContext.Provider value={focusKey}>
            <section className='mod-view'
                style={{
                    // @ts-ignore
                    "--mod-bg": imageBackground ? `url(${imageBackground})` : null
                }}
                ref={ref}
            >
                <ModViewNavigation
                    activeTab={activeTab}
                    items={menu}
                    setActiveTab={setActiveTab}
                />

                {
                    activeTab === "mod" ? (
                        <div className="flex-1 items-start gap-4 grid grid-rows-[1fr_57px] w-full">
                            <div className="relative rounded-xl w-full h-full overflow-hidden select-none'">
                                <h1 className="text-light mod-name">
                                    {manifest.name}
                                </h1>

                                <p className="w-full max-w-[800px] text-light text-md text-left mod-description">{manifest?.description}</p>

                                {manifest && !!manifest.links?.length ? (
                                    <ModViewManifestLinks manifest={manifest} />
                                ) : null}

                                {import.meta.env.MODE !== "production" ? (
                                    <>
                                        {
                                            isInstalled ? (
                                                <>
                                                    <div className='flex flex-row gap-2 mt-4 w-full'>
                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                ID: {manifest?.id} <br />
                                                                FILE: {manifest?.file} <br />
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Variation</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                ID: {variation?.id} <br />
                                                                NAME: {variation?.name} <br />
                                                                MOD LOADER: {variation?.modLoader}<br />
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod Loader</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                ID: {modLoader?.id} <br />
                                                                RELEASE: {modLoader?.release} <br />
                                                                FILE: {modLoader?.file}<br />
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Releases</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                MOD VERSION: {release?.version} <br />
                                                                MOD LOADER VERSION: {modLoaderRelease?.version} <br />
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Installed</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                MOD VERSION: {installedMod?.version} - {installedMod?.variation} <br />
                                                                MOD LOADER VERSION: {installedModLoader?.version} - {installedModLoader?.id} <br />
                                                            </pre>
                                                        </div>
                                                    </div>
                                                </>
                                            ) : (
                                                <>
                                                    <div className='flex flex-col bg-light mt-4 p-1 rounded-lg h-auto max-h-[80px] overflow-auto text-dark'>
                                                        <span className='font-bold text-center' style={{ fontSize: "8px" }}>Manifest</span>
                                                        <pre style={{ fontSize: "8px", textWrap: "wrap" }}>{JSON.stringify(manifest, null, 4)}</pre>
                                                    </div>
                                                </>
                                            )
                                        }


                                        <div className="flex gap-2 mt-4">
                                            <Chip
                                                color={isInstalled ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Mod installed
                                            </Chip>

                                            <Chip
                                                color={installedModLoader ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Mod loader installed
                                            </Chip>

                                            <Chip
                                                color={hasUpdate ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Mod update
                                            </Chip>

                                            <Chip
                                                color={hasModLoaderUpdate ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Mod loader update
                                            </Chip>

                                            <Chip
                                                color={isDownloading ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Downloading
                                            </Chip>
                                        </div>
                                    </>

                                ) : null}
                            </div>

                            <ModViewManage
                                manifest={manifest}
                                variation={variation}
                                appConfig={appConfig}
                                gamePath={gamePath}
                                isInstalled={isInstalled}
                                hasUpdate={hasUpdate}
                                hasModLoaderUpdate={hasModLoaderUpdate}
                                installedMod={installedMod}
                                installedModLoader={installedModLoader}
                                isReleased={isReleased}
                                isUninstalling={isUninstalling}
                                isDownloading={isDownloading}
                                downloadProgress={downloadProgress}
                                canRunGame={canRunGame}
                                isGameOpened={isGameOpened}
                                getModLoaderById={getModLoaderById}
                                onAction={onAction}
                                runGame={runGame}
                                openSettings={openSettings}
                            />
                        </div>
                    ) : null
                }

                {
                    activeTab === "videos" ? (
                        <div className="flex-col flex-1 items-start w-full overflow-auto select-none">
                            {
                                manifest.assets.videos.map((video, index) => (
                                    <div className="relative mb-4 rounded-xl w-full h-auto" key={"asset-video-" + index}>
                                        <h1 className="text-light asset-name">
                                            {video.name}
                                        </h1>

                                        {
                                            video.description ? (
                                                <p className="w-full max-w-[800px] text-light text-md text-left asset-description">
                                                    {video.description}
                                                </p>
                                            ) : null
                                        }

                                        {
                                            video.type === "youtube" ? (
                                                <iframe
                                                    className="rounded-xl"
                                                    width="560"
                                                    height="300"
                                                    src="https://www.youtube.com/embed/kFfPiH2uyf8?si=pD0QTxnkRFJZMDYO"
                                                    title="YouTube video player"
                                                    frameBorder="0"
                                                    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                                                    referrerPolicy="strict-origin-when-cross-origin"
                                                    sandbox="allow-forms allow-scripts allow-pointer-lock allow-same-origin allow-popups allow-popups-to-escape-sandbox"
                                                    allowFullScreen></iframe>
                                            ) : null
                                        }
                                    </div>
                                ))
                            }
                        </div>
                    ) : null
                }
            </section>
        </FocusContext.Provider>
    )
}
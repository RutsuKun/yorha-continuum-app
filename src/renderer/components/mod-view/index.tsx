import { IconHome, IconVideo } from "@tabler/icons-react";
import { LauncherManifest, Manifest, ManifestRelease, ModManifestVariation, PlayableModManifest } from "@renderer/interfaces";
import { CSSProperties, ReactNode, useCallback, useEffect, useMemo, useState } from "react";
import { Chip } from "@nextui-org/react";
import { useAppContext } from "@renderer/context";
import { OnProgressFn } from "@hooks/use-app-data";
import { AppConfig } from "@renderer/config";
import { fetchRelease, getManifestLauncherId, isClassicModManifest, isNamsModManifest } from "@hooks/use-manifests";
import ModViewNavigation from "./navigation";
import ModViewManifestLinks from "./navigation/manifest-links";
import ModViewManage, { RequiredModStatus } from "./manage";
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

const waitForNextFrame = () => new Promise<void>((resolve) => {
    window.requestAnimationFrame(() => resolve());
});

interface IModView {
    manifest: PlayableModManifest;
    isGameInitializing: boolean;
    isGameOpened: boolean;
    isLoading: boolean;
    setLoading: (loading: boolean) => void;
    openSettings: () => void;
    runGame: (launcher: string, extraLauncherArgs?: string[]) => void;
}

export default function ModView({ manifest, isGameInitializing, isGameOpened, isLoading, setLoading, openSettings, runGame }: IModView) {
    const { ref, focusKey } = useFocusable({
        focusKey: `mod-view-${manifest.id}`,
        preferredChildFocusKey: `mod-manage-${manifest.id}`,
        saveLastFocusedChild: true
    });

    const [activeTab, setActiveTab] = useState("mod");

    const { appConfig, gamePath, manifests, getLauncherById, installMod, updateMod, uninstallMod } = useAppContext();

    const [isDownloading, setIsDownloading] = useState(false);
    const [isUninstalling, setIsUninstalling] = useState(false);
    // const [isVerifying] = useState(false);
    const [downloadProgress, setDownloadProgress] = useState<DownloadProgress>(null);

    const [release, setRelease] = useState<ManifestRelease>(null);
    const [launcherRelease, setLauncherRelease] = useState<ManifestRelease>(null);

    const installedMod = useMemo(() => {
        if (!appConfig || !manifest) {
            return null;
        }

        const mod = appConfig.installed.mods.find((m) => m.id === manifest.id);

        return mod ?? null
    }, [manifest, appConfig, appConfig?.installed]);

    const variation = useMemo(() => {
        if (!installedMod) {
            return null;
        }

        if (!isClassicModManifest(manifest)) {
            return null;
        }

        return manifest.variations.find((v) => v.id === installedMod.variation) ?? null
    }, [installedMod, manifest]);

    const installedLauncher = useMemo(() => {
        if (!appConfig || !manifest) {
            return null;
        }

        const launcherId = getManifestLauncherId(manifest, variation);

        return launcherId
            ? appConfig.installed.launchers.find((m) => m.id === launcherId) ?? null
            : null;
    }, [manifest, variation, appConfig, appConfig?.installed]);

    const hasLauncherUpdate = useMemo(() => {
        const launcher = installedLauncher ? getLauncherById(installedLauncher.id) : null;

        if (!launcher || !launcherRelease) {
            return false;
        }

        return installedLauncher ? installedLauncher.version !== launcherRelease.version : false
    }, [getLauncherById, installedLauncher, launcherRelease]);

    const hasUpdate = useMemo(() => {
        if (!installedMod || !release) {
            return false;
        }

        return installedMod.version !== release.version
    }, [installedMod, release]);

    const requiredMods = useMemo<RequiredModStatus[]>(() => {
        if (!isNamsModManifest(manifest)) {
            return [];
        }

        return (manifest.required_mods ?? []).map((requiredModId) => {
            const requiredManifest = manifests.find((item) => item.id === requiredModId);
            const installed = appConfig?.installed.mods.some((installedMod) => installedMod.id === requiredModId) ?? false;

            return {
                id: requiredModId,
                name: requiredManifest?.name ?? requiredModId,
                installed
            };
        });
    }, [appConfig?.installed.mods, manifest, manifests]);

    const canRunGame = useMemo(() => !isLoading && !isGameInitializing && !isDownloading && !isUninstalling && !isGameOpened && !!gamePath, [isLoading, isGameInitializing, isDownloading, isUninstalling, isGameOpened, gamePath]);

    // const osType = useOsType();

    const launcher = useMemo(() => {
        if (!manifest || !appConfig) {
            return null;
        }

        const launcherId = getManifestLauncherId(manifest, variation);

        return launcherId ? getLauncherById(launcherId) : null;
    }, [appConfig, getLauncherById, manifest, variation]);

    const onDownloadProgress = useCallback<OnProgressFn>((percent, downloaded, total) => {
        if (percent === null) {
            setDownloadProgress(null);
            return;
        }

        setDownloadProgress({
            percent,
            downloaded,
            total
        });
    }, []);

    const onAction = useCallback(async (action: 'install' | 'uninstall' | 'update', manifest: Manifest, variation: ModManifestVariation | null, appConfig: AppConfig) => {
        try {
            setLoading(true);

            if (action === "uninstall") {
                setIsUninstalling(true);
            } else {
                setIsDownloading(true);
            }

            await waitForNextFrame();

            switch (action) {
                case "install":
                    await installMod(manifest, variation, appConfig, onDownloadProgress);

                    // setIsVerifying(true);
                    // await checkChecksumMod(manifest);
                    // setIsVerifying(false);
                    break;
                case "uninstall":
                    await uninstallMod(manifest, variation, appConfig);
                    break;
                case "update":
                    await updateMod(manifest, variation, hasLauncherUpdate, onDownloadProgress);
                    break;
            }
        } catch (error) {
            console.log('error', error, manifest);
        } finally {
            setLoading(false);
            setIsDownloading(false);
            setIsUninstalling(false);
        }
    }, [hasLauncherUpdate, installMod, onDownloadProgress, setLoading, uninstallMod, updateMod]);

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
    }, []);

    const fetchModRelease = useCallback(async (selectedVariation: ModManifestVariation) => {
        try {
            const nextRelease = await fetchRelease(selectedVariation.release);
            setRelease(nextRelease);
        } catch (error) {
            console.error("[MOD VIEW] fetchModRelease error", error);
            setRelease(null);
        }
    }, []);

    const fetchLauncherRelease = useCallback(async (selectedLauncher: LauncherManifest) => {
        try {
            const nextRelease = await fetchRelease(selectedLauncher.release);
            setLauncherRelease(nextRelease);
        } catch (error) {
            console.error("[MOD VIEW] fetchLauncherRelease error", error);
            setLauncherRelease(null);
        }
    }, []);

    useEffect(() => {
        if (!manifest) {
            setRelease(null);
            setLauncherRelease(null);
            return;
        }

        if (isClassicModManifest(manifest)) {
            if (!variation) {
                setRelease(null);
                setLauncherRelease(null);
                return;
            }

            void fetchModRelease(variation);
            return;
        }

        void fetchRelease(manifest.release).then(setRelease).catch((error) => {
            console.error("[MOD VIEW] fetchModRelease error", error);
            setRelease(null);
        });
    }, [fetchModRelease, manifest, variation]);

    useEffect(() => {
        if (!launcher) {
            setLauncherRelease(null);
            return;
        }

        void fetchLauncherRelease(launcher);
    }, [fetchLauncherRelease, launcher]);

    useEffect(() => {
        setActiveTab("mod");

        if (!manifest) {
            return;
        }

        // fetchNews();
        // fetchUpdates();

        setIsDownloading(false);
        setIsUninstalling(false);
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
    const style = {
        "--mod-bg": imageBackground ? `url(${imageBackground})` : undefined
    } as CSSProperties;
    // const imageVideo = manifest.images.find((i) => i.type === "background-video");

    return (
        <FocusContext.Provider value={focusKey}>
            <section className='mod-view'
                style={style}
                ref={ref}
            >
                <ModViewNavigation
                    activeTab={activeTab}
                    items={menu}
                    setActiveTab={setActiveTab}
                />

                {
                    activeTab === "mod" ? (
                        <div className="flex-1 items-start gap-4 grid grid-rows-[1fr_auto] w-full">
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
                                            installedMod ? (
                                                <>
                                                    <div className='flex flex-row gap-2 mt-4 w-full'>
                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Mod</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                ID: {manifest?.id} <br />
                                                                {isClassicModManifest(manifest) ? <>FILE: {manifest.file} <br /></> : <>FOLDER: {manifest.folder} <br /></>}
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Variation</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                ID: {variation?.id ?? "n/a"} <br />
                                                                NAME: {variation?.name ?? "n/a"} <br />
                                                                LAUNCHER: {getManifestLauncherId(manifest, variation)}<br />
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Launcher</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                ID: {launcher?.id} <br />
                                                                RELEASE: {launcher?.release} <br />
                                                                FILE: {launcher?.file}<br />
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Releases</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                MOD VERSION: {release?.version} <br />
                                                                LAUNCHER VERSION: {launcherRelease?.version} <br />
                                                            </pre>
                                                        </div>

                                                        <div className='flex flex-col flex-1 bg-light p-1 rounded-lg overflow-auto text-dark'>
                                                            <span className='font-bold text-center' style={{ fontSize: "8px" }}>Installed</span>
                                                            <pre style={{ fontSize: "8px" }}>
                                                                MOD VERSION: {installedMod?.version} - {installedMod?.variation} <br />
                                                                LAUNCHER VERSION: {installedLauncher?.version} - {installedLauncher?.id} <br />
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
                                                color={installedMod ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Mod installed
                                            </Chip>

                                            <Chip
                                                color={installedLauncher ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Launcher installed
                                            </Chip>

                                            <Chip
                                                color={hasUpdate ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Mod update
                                            </Chip>

                                            <Chip
                                                color={hasLauncherUpdate ? "success" : "danger"}
                                                variant="solid"
                                                size="md"
                                            >
                                                Launcher update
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
                                manifests={manifests}
                                variation={variation}
                                appConfig={appConfig}
                                gamePath={gamePath}
                                hasUpdate={hasUpdate}
                                hasLauncherUpdate={hasLauncherUpdate}
                                installedMod={installedMod}
                                installedLauncher={installedLauncher}
                                requiredMods={requiredMods}
                                isUninstalling={isUninstalling}
                                isDownloading={isDownloading}
                                downloadProgress={downloadProgress}
                                canRunGame={canRunGame}
                                isGameOpened={isGameOpened}
                                getLauncherById={getLauncherById}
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
                                        <h3 className="text-light asset-name">
                                            {video.name}
                                        </h3>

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
                                                    className="mt-2 rounded-xl aspect-[16/9]"
                                                    width="560"
                                                    src={video.url}
                                                    title="YouTube video player"
                                                    frameBorder="0"
                                                    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                                                    referrerPolicy="strict-origin-when-cross-origin"
                                                    sandbox="allow-forms allow-scripts allow-pointer-lock allow-same-origin allow-popups allow-popups-to-escape-sandbox"
                                                    allowFullScreen
                                                />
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

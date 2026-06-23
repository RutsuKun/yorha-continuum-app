import { Card, CardBody, CardFooter, Chip, Image, Spinner } from "@nextui-org/react";
import { FocusContext, SpatialNavigation, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { IconAlertTriangle, IconArrowRight, IconGitBranch, IconPackage, IconTrashFilled } from "@tabler/icons-react";
import { useAppContext } from "@renderer/context";
import { InstalledMod } from "@renderer/config";
import { PlayableModManifest } from "@renderer/interfaces";
import { isClassicModManifest } from "@hooks/use-manifests";
import { invoke } from "@electron/core";
import { useCallback, useMemo, useState } from "react";
import SpatialButton from "./spatial-button";

interface LibraryItem {
    installedMod: InstalledMod;
    manifest: PlayableModManifest | null;
}

interface Props {
    setLoading: (loading: boolean) => void;
}

interface LibraryCardProps {
    item: LibraryItem;
    uninstallingModId: string | null;
    onOpenMod: (manifest: PlayableModManifest) => void;
    onUninstall: (item: LibraryItem) => void;
}

function LibraryCard({ item, uninstallingModId, onOpenMod, onUninstall }: LibraryCardProps) {
    const { installedMod, manifest } = item;
    const variation = manifest && isClassicModManifest(manifest)
        ? manifest.variations.find((manifestVariation) => manifestVariation.id === installedMod.variation) ?? null
        : null;
    const isUninstalling = uninstallingModId === installedMod.id;

    const openMod = useCallback(() => {
        if (manifest && !uninstallingModId) {
            onOpenMod(manifest);
        }
    }, [manifest, onOpenMod, uninstallingModId]);

    return (
        <Card className="library-card">
            {manifest?.assets.backgroundImage ? (
                <Image
                    removeWrapper
                    alt={`${manifest.name} background`}
                    className="library-card-image"
                    src={manifest.assets.backgroundImage}
                />
            ) : (
                <div className="library-card-image library-card-image-empty">
                    <IconPackage size={42} />
                </div>
            )}

            <CardBody className="library-card-body">
                <div className="library-card-heading">
                    <div className="min-w-0">
                        <h3 className="library-card-title">
                            {manifest?.name ?? installedMod.id}
                        </h3>
                        <p className="library-card-description">
                            {manifest?.description ?? "This installed mod is not available in the current manifest list."}
                        </p>
                    </div>

                    <Chip
                        className="library-card-version"
                        size="sm"
                        variant="solid"
                    >
                        v{installedMod.version}
                    </Chip>
                </div>

                <div className="library-card-meta">
                    {variation ? (
                        <Chip
                            startContent={<IconGitBranch size={14} />}
                            size="sm"
                            variant="bordered"
                            className="border-dark text-dark"
                        >
                            {variation.name}
                        </Chip>
                    ) : null}

                    {!manifest ? (
                        <Chip
                            color="warning"
                            startContent={<IconAlertTriangle size={14} />}
                            size="sm"
                            variant="solid"
                        >
                            Manifest unavailable
                        </Chip>
                    ) : null}
                </div>
            </CardBody>

            <CardFooter className="library-card-actions">
                <SpatialButton
                    className="tab-button-dark"
                    // controllerButton="a"
                    focusKey={`mod-library-${installedMod.id}-view`}
                    isDisabled={!manifest || !!uninstallingModId}
                    radius="full"
                    size="sm"
                    startContent={<IconArrowRight size={16} />}
                    onPress={openMod}
                >
                    View
                </SpatialButton>

                <SpatialButton
                    className="tab-button-dark"
                    color="danger"
                    // controllerButton="a"
                    focusKey={`mod-library-${installedMod.id}-uninstall`}
                    isDisabled={!manifest || (!!uninstallingModId && !isUninstalling)}
                    isLoading={isUninstalling}
                    radius="full"
                    size="sm"
                    startContent={isUninstalling ? <Spinner color="current" size="sm" /> : <IconTrashFilled size={16} />}
                    onPress={() => onUninstall(item)}
                >
                    {isUninstalling ? "Uninstalling" : "Uninstall"}
                </SpatialButton>
            </CardFooter>
        </Card>
    );
}

export default function Library({ setLoading }: Props) {
    const { ref, focusKey } = useFocusable({
        focusKey: "mod-library"
    });

    const {
        appConfig,
        gamepad,
        manifests,
        setCurrentTab,
        uninstallMod
    } = useAppContext();

    const [uninstallingModId, setUninstallingModId] = useState<string | null>(null);

    const installedMods = useMemo<LibraryItem[]>(() => (
        appConfig?.installed.mods.map((installedMod) => ({
            installedMod,
            manifest: manifests.find((manifest) => manifest.id === installedMod.id) ?? null
        })) ?? []
    ), [appConfig?.installed.mods, manifests]);

    const openMod = useCallback(async (manifest: PlayableModManifest) => {
        await setCurrentTab(`mod-${manifest.id}`);
        if (gamepad.active) {
            SpatialNavigation.setCurrentFocusedKey(`nav-mod-${manifest.id}`, {});
            SpatialNavigation.updateParentsLastFocusedChild(`nav-mod-${manifest.id}`);
            SpatialNavigation.setCurrentFocusedKey(`mod-view-${manifest.id}`, {});
        }
    }, [gamepad.active, setCurrentTab]);

    const handleUninstall = useCallback(async (item: LibraryItem) => {
        if (!appConfig || !item.manifest || uninstallingModId) {
            return;
        }

        const variation = isClassicModManifest(item.manifest)
            ? item.manifest.variations.find((manifestVariation) => manifestVariation.id === item.installedMod.variation) ?? null
            : null;

        try {
            setLoading(true);
            setUninstallingModId(item.installedMod.id);

            try {
                await invoke("delete_desktop_shortcut", {
                    modId: item.manifest.id,
                    shortcutName: item.manifest.name
                });
            } catch (error) {
                console.error("[LIBRARY] delete desktop shortcut error", error);
            }

            await uninstallMod(item.manifest, variation, appConfig);
        } finally {
            setUninstallingModId(null);
            setLoading(false);
        }
    }, [appConfig, setLoading, uninstallMod, uninstallingModId]);

    return (
        <FocusContext.Provider value={focusKey}>
            <section className="library-page" ref={ref}>
                {installedMods.length ? installedMods.map((item) => {
                    return (
                        <LibraryCard
                            item={item}
                            key={`library-${item.installedMod.id}`}
                            uninstallingModId={uninstallingModId}
                            onOpenMod={(manifest) => void openMod(manifest)}
                            onUninstall={(item) => void handleUninstall(item)}
                        />
                    );
                }) : (
                    <div className="library-empty">
                        <IconPackage size={48} />
                        <h3>No installed mods</h3>
                        <p>Installed mods will appear here.</p>
                        <SpatialButton
                            className="tab-button-dark"
                            controllerButton="a"
                            focusKey="mod-library-browse"
                            radius="full"
                            onPress={() => void setCurrentTab("browse")}
                        >
                            Browse mods
                        </SpatialButton>
                    </div>
                )}
            </section>
        </FocusContext.Provider>
    );
}

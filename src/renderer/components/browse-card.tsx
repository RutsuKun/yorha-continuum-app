import { Button, Card, CardBody, CardFooter, Chip, Image } from "@nextui-org/react";
import { PlayableModManifest } from "../interfaces";
import { useCallback, useMemo } from "react";
import { useAppContext } from "../context";
import { SpatialNavigation, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { IconArrowRight, IconCheck, IconPackage } from "@tabler/icons-react";

interface IBrowseCard {
    manifest: PlayableModManifest;
}

export default function BrowseCard({ manifest }: IBrowseCard) {
    const { appConfig, gamepad, setCurrentTab } = useAppContext();
    const openManifest = useCallback(() => {
        void setCurrentTab(`mod-${manifest.id}`);
    }, [manifest.id, setCurrentTab]);

    const installedMod = useMemo(() => (
        appConfig?.installed.mods.find((mod) => mod.id === manifest.id) ?? null
    ), [appConfig?.installed.mods, manifest.id]);

    const { ref, focused } = useFocusable({
        focusKey: `mod-browse-card-${manifest.id}`,
        onEnterPress: () => {
            if (gamepad.active) {
                SpatialNavigation.setCurrentFocusedKey(`nav-mod-${manifest.id}`, {});
                SpatialNavigation.updateParentsLastFocusedChild(`nav-mod-${manifest.id}`);
                SpatialNavigation.setCurrentFocusedKey(`mod-view-${manifest.id}`, {});
            }
            openManifest();
            
        }
    });

    const image = manifest?.assets.backgroundImage;

    return (
        <Card
            ref={ref}
            className="browse-card"
            data-focus-visible={focused}
        >
            {image ? (
                <Image
                    removeWrapper
                    alt={`${manifest.name} background`}
                    className="browse-card-image"
                    src={image}
                />
            ) : (
                <div className="browse-card-image browse-card-image-empty">
                    <IconPackage size={42} />
                </div>
            )}

            <CardBody className="browse-card-body">
                <div className="browse-card-heading">
                    <div className="min-w-0">
                        <h3 className="browse-card-title">
                            {manifest.name}
                        </h3>
                        <p className="browse-card-description">
                            {manifest.description}
                        </p>
                    </div>

                    {installedMod ? (
                        <Chip
                            className="browse-card-status"
                            size="sm"
                            startContent={<IconCheck size={14} />}
                            variant="solid"
                        >
                            Installed
                        </Chip>
                    ) : null}
                </div>
            </CardBody>

            <CardFooter className="browse-card-actions">
                <Button
                    className="tab-button-dark"
                    color="primary"
                    radius="full"
                    size="sm"
                    startContent={<IconArrowRight size={16} />}
                    onPress={openManifest}
                >
                    {installedMod ? "Manage" : "View"}
                </Button>
            </CardFooter>
        </Card>
    );
}

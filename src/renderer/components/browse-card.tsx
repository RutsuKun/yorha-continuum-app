import { Button, Card, CardFooter, Image } from "@nextui-org/react";
import { PlayableModManifest } from "../interfaces";
import { useCallback } from "react";
import { useAppContext } from "../context";
import { SpatialNavigation, useFocusable } from "@noriginmedia/norigin-spatial-navigation";

interface IBrowseCard {
    manifest: PlayableModManifest;
}

export default function BrowseCard({ manifest }: IBrowseCard) {
    const { setCurrentTab } = useAppContext();
    const openManifest = useCallback(() => {
        void setCurrentTab(`mod-${manifest.id}`);
    }, [manifest.id, setCurrentTab]);

    const { ref, focused } = useFocusable({
        focusKey: `mod-browse-card-${manifest.id}`,
        onEnterPress: () => {
            SpatialNavigation.setCurrentFocusedKey(`nav-mod-${manifest.id}`, {});
            SpatialNavigation.updateParentsLastFocusedChild(`nav-mod-${manifest.id}`);
            SpatialNavigation.setCurrentFocusedKey(`mod-view-${manifest.id}`, {});
            openManifest();
            
        }
    });

    const image = manifest?.assets.backgroundImage;

    return (
        <Card
            ref={ref}
            isFooterBlurred
            className="w-full aspect-[16/9] browse-card"
            isPressable
            onPress={openManifest}
            data-focus-visible={focused}
        >
            <Image
                removeWrapper
                alt={`${manifest.name} background`}
                className="z-0 w-full h-full object-cover scale-125 -translate-y-6"
                src={image}
            />
            <CardFooter className="bottom-0 z-10 absolute justify-between items-center bg-white/40 border-zinc-100/20 border-t-1">
                <h4 className="font-medium text-dark text-nier text-2xl !leading-6 text-left">{manifest.name}</h4>
                <Button
                    className="tab-button-dark"
                    color="primary"
                    radius="full"
                    size="sm"
                    onPress={openManifest}
                >
                    View
                </Button>
            </CardFooter>
        </Card>
    );
}

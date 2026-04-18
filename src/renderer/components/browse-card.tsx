import { Button, Card, CardFooter, Image } from "@nextui-org/react";
import { ModManifest } from "../interfaces";
import { useContext } from "react";
import { AppContext } from "../context";
import { SpatialNavigation, useFocusable } from "@noriginmedia/norigin-spatial-navigation";

interface IBrowseCard {
    manifest: ModManifest;
}

export default function BrowseCard({ manifest }: IBrowseCard) {
    const { ref, focused } = useFocusable({
        focusKey: `"mod-browse-card-${manifest.id}`,
        onEnterPress: () => {
            SpatialNavigation.setCurrentFocusedKey(`mod-view-${manifest.id}`, {});
            setCurrentTab(`mod-${manifest.id}`);
        }
    });

    const { setCurrentTab } = useContext(AppContext);

    const image = manifest?.assets.backgroundImage;

    return (
        <Card
            ref={ref}
            isFooterBlurred
            className="w-full aspect-[16/9] browse-card"
            isPressable
            onPress={() => {
                setCurrentTab(`mod-${manifest.id}`);
            }}
            data-focus-visible={focused}
        >
            <Image
                removeWrapper
                alt="Card example background"
                className="z-0 w-full h-full object-cover scale-125 -translate-y-6"
                src={image}
            />
            <CardFooter className="bottom-0 z-10 absolute justify-between items-center bg-white/40 border-zinc-100/20 border-t-1">
                <h4 className="font-medium text-dark text-nier text-2xl !leading-6">{manifest.name}</h4>
                <Button
                    className="tab-button-dark"
                    color="primary"
                    radius="full"
                    size="sm"
                    onPress={() => {
                        setCurrentTab(`mod-${manifest.id}`);
                    }}>
                    View
                </Button>
            </CardFooter>
        </Card>
    )
}
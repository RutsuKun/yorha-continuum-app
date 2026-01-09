import { Button, Card, CardFooter, CardHeader, Image } from "@nextui-org/react";
import { ModManifest } from "../interfaces";
import { IconArrowBadgeRight, IconArrowBadgeRightFilled, IconArrowNarrowRight, IconArrowRight } from "@tabler/icons-react";
import { useContext } from "react";
import { AppContext } from "../context";

interface IBrowseCard {
    manifest: ModManifest;
}

export default function BrowseCard({ manifest }: IBrowseCard) {

    const { setCurrentTab } = useContext(AppContext);

    const image = manifest.images.find((i) => i.type === "background-image");

    return (
        <Card isFooterBlurred className="w-full aspect-[16/9]" isPressable onPress={() => {
            setCurrentTab(`mod-${manifest.id}`);
        }}>
            <Image
                removeWrapper
                alt="Card example background"
                className="z-0 w-full h-full scale-125 -translate-y-6 object-cover"
                src={image.url}
            />
            <CardFooter className="absolute bg-white/40 bottom-0 border-t-1 border-zinc-100/20 z-10 justify-between items-center">
                <h4 className="text-dark font-medium text-2xl text-nier !leading-6">{manifest.name}</h4>
                <Button
                    className="tab-button-dark"
                    color="primary"
                    radius="full"
                    size="sm"
                    onPress={() => {
                        setCurrentTab(`mod-${manifest.id}`);
                    }}>
                    View <IconArrowBadgeRightFilled />
                </Button>
            </CardFooter>
        </Card>
    )
}
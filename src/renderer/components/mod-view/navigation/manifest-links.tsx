import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import classNames from "classnames";
import { Button, ModalBody, ModalContent, useDisclosure } from "@nextui-org/react";
import { ModManifestModal, PlayableModManifest } from "@renderer/interfaces";
import { IconBook, IconBrandDiscord, IconBrandPatreon, IconBrandPaypal, IconBrandYoutube, IconCash, IconInfoCircle, IconX, ReactNode } from "@tabler/icons-react";
import * as shell from "@electron/shell"
import SpatialButton from "@components/spatial-button";
import { useContext } from "react";
import { AppContext } from "@renderer/context";
import { getButtonDPadX } from "@services/spatial-navigation";
import SpatialModal from "@components/spatial-modal";

interface Props {
    manifest: PlayableModManifest;
}

export default function ModViewManifestLinks({ manifest }: Props) {
    const { ref, hasFocusedChild, focusKey } = useFocusable({
        focusKey: `mod-manifest-links-${manifest.id}`,
        trackChildren: true
    });

    const { gamepad } = useContext(AppContext);

    const { isOpen: isInfoOpen, onOpen: onInfoOpen, onOpenChange: onInfoOpenChange } = useDisclosure();

    const openLinkInBrowser = (link: string) => {
        shell.open(link);
    }

    const getIconByName = (name: string) => {
        switch (name) {
            case "discord":
                return <IconBrandDiscord size={18} />
            case "youtube":
                return <IconBrandYoutube size={18} />
            case "cash":
                return <IconCash size={18} />
            case "paypal":
                return <IconBrandPaypal size={18} />
            case "patreon":
                return <IconBrandPatreon size={18} />
            case "book":
                return <IconBook size={18} />
            case "info-square-rounded":
                return <IconInfoCircle size={18} />
            default:
                return null
        }
    }


    return (
        <FocusContext.Provider value={focusKey}>
            <div className="flex justify-start items-center gap-2 mt-4 pl-1 w-auto" ref={ref}>
                {
                    manifest.links.map((link, index) => (
                        <ModViewManifestLink
                            icon={getIconByName(link.icon)}
                            name={link.name}
                            onPress={() => link.type === "link" ? openLinkInBrowser(link.link) : onInfoOpen()}
                            key={index}
                            focusKey={`mod-manifest-link-${index}`}
                        />
                    ))
                }

                {hasFocusedChild && gamepad.active ? getButtonDPadX(gamepad.type, "ml-4") : null}
            </div>

            {/* INFO MODAL */}
            <SpatialModal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isInfoOpen}
                onOpenChange={onInfoOpenChange}
                scrollBehavior="inside"
                closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
                size='2xl'
                focusKey={`mod-info-modal-${manifest.id}`}
            >
                <ModalContent>
                    {() => (
                        <ModalBody
                            className="gap-2 p-4 pt-2"
                            dangerouslySetInnerHTML={{
                                __html: (manifest.links.find((link) => link.type === "modal") as ModManifestModal)?.modal
                            }}
                        />
                    )}
                </ModalContent>
            </SpatialModal>
        </FocusContext.Provider>
    )
}

interface ManifestLinkProps {
    focusKey: string;
    icon: ReactNode;
    name: string;
    onPress: () => void;
}

function ModViewManifestLink({ focusKey, icon, name, onPress }: ManifestLinkProps) {
    return (
        <SpatialButton
            className={classNames("tab-button drop-shadow-lg")}
            variant="solid"
            radius='full'
            size='sm'
            onPress={onPress}
            isIconOnly={!name}
            focusKey={focusKey}
        >
            {icon}
            {name}
        </SpatialButton>
    )
}

import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { ModViewNavigationItem } from "..";
import classNames from "classnames";
import { Button, Modal, ModalBody, ModalContent, useDisclosure } from "@nextui-org/react";
import ModViewNavigationButton from "./button";
import { ModManifest, ModManifestLinkType, ModManifestModal } from "../../../interfaces";
import { IconBrandDiscord, IconBrandPatreon, IconBrandPaypal, IconBrandYoutube, IconCash, IconInfoCircle, IconX, ReactNode } from "@tabler/icons-react";
import * as shell from "@tauri-apps/plugin-shell"
import SpatialButton from "../../spatial-button";

interface Props {
    manifest: ModManifest;
}

export default function ModViewManifestLinks({ manifest }: Props) {
    const { ref, focusKey } = useFocusable();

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
            case "info-square-rounded":
                return <IconInfoCircle size={18} />
            default:
                return null
        }
    }

    const getManifestLink = (link: ModManifestLinkType, index: number) => {
        return (
            <ModViewManifestLink
                icon={getIconByName(link.icon)}
                name={link.name}
                onPress={() => link.type === "link" ? openLinkInBrowser(link.link) : onInfoOpen()}
                key={index}
            />
        )
    }

    return (
        <FocusContext.Provider value={focusKey}>
            <div className="flex justify-start gap-2 mt-4 w-auto" ref={ref}>
                {
                    manifest.links.map((link, index) => getManifestLink(link, index))
                }
            </div>

            {/* INFO MODAL */}
            <Modal
                className="nier-automata"
                classNames={{ base: "modal" }}
                isOpen={isInfoOpen}
                onOpenChange={onInfoOpenChange}
                scrollBehavior="inside"
                closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
                size='2xl'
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
            </Modal>
        </FocusContext.Provider>
    )
}

interface ManifestLinkProps {
    icon: ReactNode;
    name: string;
    onPress: () => void;
}

function ModViewManifestLink({ icon, name, onPress }: ManifestLinkProps) {
    return (
        <SpatialButton
            className={classNames("tab-button drop-shadow-lg")}
            variant="solid"
            radius='full'
            size='sm'
            onPress={onPress}
            isIconOnly={!name}
        >
            {icon}
            {name}
        </SpatialButton>
    )
}
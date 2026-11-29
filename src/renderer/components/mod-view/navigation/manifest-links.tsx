import SpatialButton from "@components/spatial-button";
import SpatialModal from "@components/spatial-modal";
import * as shell from "@electron/shell";
import { Button, ModalBody, ModalContent, useDisclosure } from "@nextui-org/react";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { useAppContext } from "@renderer/hooks/use-context";
import { PlayableModManifest } from "@renderer/interfaces";
import { getButtonDPadX } from "@services/spatial-navigation";
import {
  IconBook,
  IconBrandDiscord,
  IconBrandPatreon,
  IconBrandPaypal,
  IconBrandYoutube,
  IconCash,
  IconInfoCircle,
  IconX,
} from "@tabler/icons-react";
import classNames from "classnames";
import type { ReactNode } from "react";

interface Props {
  manifest: PlayableModManifest;
}

export default function ModViewManifestLinks({ manifest }: Props) {
  const { ref, hasFocusedChild, focusKey } = useFocusable({
    focusKey: `mod-manifest-links-${manifest.id}`,
    trackChildren: true,
  });

  const { gamepad } = useAppContext();

  const {
    isOpen: isInfoOpen,
    onOpen: onInfoOpen,
    onOpenChange: onInfoOpenChange,
  } = useDisclosure();

  const openLinkInBrowser = (link: string) => {
    shell.open(link);
  };

  const getIconByName = (name: string) => {
    switch (name) {
      case "discord":
        return <IconBrandDiscord size={18} />;
      case "youtube":
        return <IconBrandYoutube size={18} />;
      case "cash":
        return <IconCash size={18} />;
      case "paypal":
        return <IconBrandPaypal size={18} />;
      case "patreon":
        return <IconBrandPatreon size={18} />;
      case "book":
        return <IconBook size={18} />;
      case "info-square-rounded":
        return <IconInfoCircle size={18} />;
      default:
        return null;
    }
  };

  return (
    <FocusContext value={focusKey}>
      <div className="flex justify-start items-center gap-2 mt-4 pl-1 w-auto" ref={ref}>
        {manifest.links.map((link, index) => (
          <ModViewManifestLink
            icon={getIconByName(link.icon)}
            name={link.name}
            onPress={() => (link.type === "link" ? openLinkInBrowser(link.link) : onInfoOpen())}
            key={
              link.name || (link.type === "link" ? link.link : link.modal) || link.icon || link.type
            }
            focusKey={`mod-manifest-link-${index}`}
          />
        ))}

        {hasFocusedChild && gamepad.active ? getButtonDPadX(gamepad.type, "ml-4") : null}
      </div>

      {/* INFO MODAL */}
      <SpatialModal
        className="nier-automata"
        classNames={{ base: "modal" }}
        isOpen={isInfoOpen}
        onOpenChange={onInfoOpenChange}
        scrollBehavior="inside"
        closeButton={
          <Button variant="bordered" size="sm" isIconOnly>
            <IconX />
          </Button>
        }
        size="2xl"
        focusKey={`mod-info-modal-${manifest.id}`}
      >
        <ModalContent>
          {() => (
            <ModalBody
              className="gap-2 p-4 pt-2"
              // eslint-disable-next-line @eslint-react/dom-no-dangerously-set-innerhtml
              dangerouslySetInnerHTML={{
                __html: manifest.links.find((link) => link.type === "modal")?.modal,
              }}
            />
          )}
        </ModalContent>
      </SpatialModal>
    </FocusContext>
  );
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
      radius="full"
      size="sm"
      onPress={onPress}
      isIconOnly={!name}
      focusKey={focusKey}
    >
      {icon}
      {name}
    </SpatialButton>
  );
}

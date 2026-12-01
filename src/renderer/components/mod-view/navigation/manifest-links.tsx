import SpatialButton from "@components/spatial-button";
import SpatialModal from "@components/spatial-modal";
import * as shell from "@electron/shell";
import { Button, Modal, useOverlayState } from "@heroui/react";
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

  const infoModal = useOverlayState();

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
            onPress={() => (link.type === "link" ? openLinkInBrowser(link.link) : infoModal.open())}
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
        className="max-w-2xl nier-automata modal"
        isOpen={infoModal.isOpen}
        onOpenChange={infoModal.setOpen}
        scroll="inside"
        size="lg"
        focusKey={`mod-info-modal-${manifest.id}`}
      >
        <Button
          variant="outline"
          size="sm"
          isIconOnly
          slot="close"
          className="top-2 right-4 z-50 absolute rounded-full border-dark border-2 text-dark hover:bg-dark hover:text-light"
        >
          <IconX size={16} />
        </Button>
        <Modal.Body
          className="p-4 pt-2 text-dark flex flex-col gap-2 text-sm"
          // eslint-disable-next-line @eslint-react/dom-no-dangerously-set-innerhtml
          dangerouslySetInnerHTML={{
            __html: manifest.links.find((link) => link.type === "modal")?.modal ?? "",
          }}
        />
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
      className={classNames("rounded-full tab-button text-xs drop-shadow-lg")}
      variant="primary"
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

import { Button, Card, Chip } from "@heroui/react";
import { SpatialNavigation, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { IconArrowRight, IconCheck, IconPackage } from "@tabler/icons-react";
import { useCallback, useMemo } from "react";

import { useAppContext } from "../hooks/use-context";
import { PlayableModManifest } from "../interfaces";

interface IBrowseCard {
  manifest: PlayableModManifest;
}

export default function BrowseCard({ manifest }: IBrowseCard) {
  const { appConfig, setCurrentTab } = useAppContext();
  const openManifest = useCallback(() => {
    void setCurrentTab(`mod-${manifest.id}`);
  }, [manifest.id, setCurrentTab]);

  const installedMod = useMemo(
    () => appConfig?.installed.mods.find((mod) => mod.id === manifest.id) ?? null,
    [appConfig?.installed.mods, manifest.id]
  );

  const { ref, focused } = useFocusable({
    focusKey: `mod-browse-card-${manifest.id}`,
    onEnterPress: () => {
      void Promise.resolve(setCurrentTab(`mod-${manifest.id}`)).then(() => {
        window.requestAnimationFrame(() => {
          if (SpatialNavigation.doesFocusableExist(`mod-view-${manifest.id}`)) {
            SpatialNavigation.updateParentsLastFocusedChild(`nav-mod-${manifest.id}`);
            SpatialNavigation.setCurrentFocusedKey(`mod-view-${manifest.id}`, {});
            SpatialNavigation.setFocus(`mod-view-${manifest.id}`);
          }
        });
      });
    },
    onFocus: () => {
      (ref.current as HTMLDivElement | null)?.scrollIntoView({
        block: "nearest",
        inline: "nearest",
      });
    },
  });

  const image = manifest?.assets.backgroundImage;

  return (
    <Card ref={ref} className="browse-card" data-focus-visible={focused} tabIndex={-1}>
      {image ? (
        <img alt={`${manifest.name} background`} className="browse-card-image" src={image} />
      ) : (
        <div className="browse-card-image browse-card-image-empty">
          <IconPackage size={42} />
        </div>
      )}

      <Card.Content className="browse-card-body">
        <div className="browse-card-heading">
          <div className="min-w-0">
            <h3 className="browse-card-title">{manifest.name}</h3>
            <p className="browse-card-description">{manifest.description}</p>
          </div>

          {installedMod ? (
            <Chip className="browse-card-status" size="sm" variant="primary">
              <IconCheck size={14} />
              <Chip.Label>Installed</Chip.Label>
            </Chip>
          ) : null}
        </div>
      </Card.Content>

      <Card.Footer className="browse-card-actions">
        <Button
          className="rounded-full tab-button-dark"
          size="sm"
          variant="primary"
          onPress={openManifest}
        >
          <IconArrowRight size={16} />
          {installedMod ? "Manage" : "View"}
        </Button>
      </Card.Footer>
    </Card>
  );
}

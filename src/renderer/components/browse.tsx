import { isNamsModManifest } from "@hooks/use-manifests";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { isNexusModsBuild } from "@renderer/release-profiles";
import { useMemo } from "react";

import { useAppContext } from "../hooks/use-context";
import { PlayableModManifest } from "../interfaces";
import BrowseCard from "./browse-card";

interface IBrowsePage {
  manifests: PlayableModManifest[];
  isEasterEggActive: boolean;
}

export default function Browse({ manifests, isEasterEggActive }: IBrowsePage) {
  const { appConfig } = useAppContext();
  const { ref, focusKey } = useFocusable({
    focusKey: "mod-browse",
  });

  const installedModIds = useMemo(
    () => new Set(appConfig?.installed.mods.map((mod) => mod.id) ?? []),
    [appConfig?.installed.mods]
  );

  const visibleManifests = useMemo(
    () =>
      manifests.filter((manifest) => {
        if (isNexusModsBuild && isNamsModManifest(manifest)) {
          return installedModIds.has(manifest.id);
        }

        return !manifest.hidden || isEasterEggActive;
      }),
    [installedModIds, isEasterEggActive, manifests]
  );

  return (
    <FocusContext value={focusKey}>
      <section className="browse-page" ref={ref}>
        {visibleManifests.map((manifest) => (
          <BrowseCard manifest={manifest} key={`manifest-${manifest.id}`} />
        ))}
      </section>
    </FocusContext>
  );
}

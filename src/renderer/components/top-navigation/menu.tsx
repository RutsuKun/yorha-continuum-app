import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { getButtonDPadX } from "@services/spatial-navigation";
import {
  IconBooks,
  IconChartBar,
  IconChevronLeft,
  IconHome,
  IconLayoutGridFilled,
  IconSettingsFilled,
  IconSwords,
  IconTrophy,
  IconVideo,
} from "@tabler/icons-react";
import { useMemo } from "react";

import { useAppContext } from "@/renderer/hooks/use-context";
import { PlayableModManifest } from "@/renderer/interfaces";

import { ModViewNavigationItem } from "../mod-view";
import TopNavigationMenuButton from "./button";

interface IBrowsePage {
  currentManifest: PlayableModManifest;
  isLoading: boolean;
}

export default function SideNavigationMenu({ isLoading, currentManifest }: IBrowsePage) {
  const { ref, hasFocusedChild, focusKey } = useFocusable({
    focusKey: "app-navigation",
    forceFocus: true,
    trackChildren: true,
  });

  const { currentTab, currentSubTab, setCurrentTab, setCurrentSubTab, appConfig, gamepad } =
    useAppContext();

  const isManifestTab = currentTab.includes("mod-");
  const isNaoPvp = currentManifest?.id === "nao-pvp";
  const isRankedSubTab =
    isNaoPvp &&
    (currentSubTab === "leaderboard" ||
      currentSubTab === "matches" ||
      currentSubTab === "stats");

  const rankedMenu = useMemo(
    (): ModViewNavigationItem[] => [
      {
        id: "leaderboard",
        icon: <IconTrophy size={20} />,
        name: "Leaderboard",
      },
      {
        id: "matches",
        icon: <IconSwords size={20} />,
        name: "Matches",
      },
      {
        id: "stats",
        icon: <IconChartBar size={20} />,
        name: "Stats",
      },
    ],
    []
  );

  const manifestMenu = useMemo((): ModViewNavigationItem[] => {
    const list: ModViewNavigationItem[] = [
      {
        id: "mod",
        icon: <IconHome size={20} />,
        name: "Mod",
      },
    ];

    if (isNaoPvp) {
      list.push({
        id: "leaderboard",
        icon: <IconTrophy size={20} />,
        name: "Ranked",
      });
    }

    if (currentManifest && currentManifest.assets.videos.length) {
      list.push({
        id: "videos",
        icon: <IconVideo size={20} />,
        name: `Videos`,
      });
    }

    return list;
  }, [currentManifest, isNaoPvp]);

  const installedManifestIds = useMemo(
    () => new Set(appConfig?.installed.mods.map((installedMod) => installedMod.id) ?? []),
    [appConfig?.installed.mods]
  );

  return (
    <FocusContext value={focusKey}>
      <div className="wrapper" ref={ref}>
        {isManifestTab && isRankedSubTab ? (
          <>
            <TopNavigationMenuButton
              icon={<IconChevronLeft />}
              title="Back"
              isActive={false}
              isDisabled={isLoading}
              onPress={() => setCurrentSubTab("mod")}
              key="nav-ranked-back"
              focusKey="nav-ranked-back"
              className="border-light border-2! aspect-square w-10 h-10 p-0!"
              isIconOnly
              pressOnSpatialFocus={false}
            />

            {rankedMenu.map((menu) => (
              <TopNavigationMenuButton
                icon={menu.icon}
                title={menu.name}
                name={menu.name}
                isActive={currentSubTab === menu.id}
                isDisabled={isLoading}
                onPress={() => setCurrentSubTab(menu.id)}
                key={menu.id}
                focusKey={`mod-manifest-nav-${menu.id}`}
                className="h-10"
                pressOnSpatialFocus
              />
            ))}
          </>
        ) : isManifestTab ? (
          <>
            <TopNavigationMenuButton
              icon={<IconChevronLeft />}
              title="Back"
              isActive={false}
              isDisabled={isLoading}
              onPress={() => {
                setCurrentTab(installedManifestIds.size ? "library" : "browse");
                setCurrentSubTab("mod");
              }}
              key="nav-browse"
              focusKey="nav-browse"
              className="border-light border-2! aspect-square w-10 h-10 p-0!"
              isIconOnly
              pressOnSpatialFocus={false}
            />

            {manifestMenu.map((menu) => (
              <TopNavigationMenuButton
                icon={menu.icon}
                title={menu.name}
                name={menu.name}
                isActive={currentSubTab === menu.id}
                isDisabled={isLoading}
                onPress={() => setCurrentSubTab(menu.id)}
                key={menu.id}
                focusKey={`mod-manifest-nav-${menu.id}`}
                className="h-10"
                pressOnSpatialFocus={menu.id !== "leaderboard"}
              />
            ))}

            <TopNavigationMenuButton
              icon={<IconSettingsFilled />}
              name="Settings"
              title="Settings"
              isActive={currentSubTab === "settings"}
              isDisabled={isLoading}
              onPress={() => setCurrentSubTab("settings")}
              key="nav-settings"
              focusKey="nav-settings"
              className="h-10"
              pressOnSpatialFocus
            />
          </>
        ) : (
          <>
            <TopNavigationMenuButton
              icon={<IconLayoutGridFilled />}
              name="Browse"
              title="Browse mods"
              isActive={currentTab === "browse"}
              isDisabled={isLoading}
              onPress={() => setCurrentTab("browse")}
              key="nav-browse"
              focusKey="nav-browse"
              pressOnSpatialFocus
            />

            <TopNavigationMenuButton
              icon={<IconBooks />}
              name="Library"
              title="Library"
              isActive={currentTab === "library"}
              isDisabled={isLoading}
              onPress={() => setCurrentTab("library")}
              key="nav-library"
              focusKey="nav-library"
              pressOnSpatialFocus
            />

            <TopNavigationMenuButton
              icon={<IconSettingsFilled />}
              name="Settings"
              title="Settings"
              isActive={currentTab === "settings"}
              isDisabled={isLoading}
              onPress={() => setCurrentTab("settings")}
              key="nav-settings"
              focusKey="nav-settings"
              pressOnSpatialFocus
            />
          </>
        )}

        {/* {
                    installedManifests.length ? installedManifests.map((manifest) => (
                        <TopNavigationMenuButton
                            icon={getIcon(manifest.icon)}
                            title={manifest.name}
                            isActive={currentTab === `mod-${manifest.id}`}
                            isDisabled={isLoading}
                            onPress={() => setCurrentTab(`mod-${manifest.id}`)}
                            key={manifest.id}
                            focusKey={`nav-mod-${manifest.id}`}
                        />
                    )) : manifestsState === "loading" ? Array.from({ length: 3 }).map((_, index) => <Skeleton
                        className='rounded-lg w-full h-10 skeleton' key={"skeleton-" + index} />) : null
                } */}
      </div>

      {hasFocusedChild && gamepad.active ? getButtonDPadX(gamepad.type, "top-nav") : null}
    </FocusContext>
  );
}

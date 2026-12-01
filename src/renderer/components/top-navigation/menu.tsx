import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { getButtonDPadX } from "@services/spatial-navigation";
import {
  IconBooks,
  IconChevronLeft,
  IconHome,
  IconLayoutGridFilled,
  IconSettingsFilled,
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

  const manifestMenu = useMemo((): ModViewNavigationItem[] => {
    const list = [
      {
        id: "mod",
        icon: <IconHome size={20} />,
        name: "Mod",
      },
    ];

    // if (manifest) {
    //     list.push({
    //         id: "news",
    //         icon: <IconNews size={20} />,
    //         name: `News`
    //     });
    // }

    // if (manifest) {
    //     list.push({
    //         id: "updates",
    //         icon: <IconCircleArrowDown size={20} />,
    //         name: `Updates`
    //     });
    // }

    if (currentManifest && currentManifest.assets.videos.length) {
      list.push({
        id: "videos",
        icon: <IconVideo size={20} />,
        name: `Videos`,
      });
    }

    return list;
  }, [currentManifest]);

  const installedManifestIds = useMemo(
    () => new Set(appConfig?.installed.mods.map((installedMod) => installedMod.id) ?? []),
    [appConfig?.installed.mods]
  );

  return (
    <FocusContext value={focusKey}>
      <div className="wrapper" ref={ref}>
        {isManifestTab ? (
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
                pressOnSpatialFocus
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

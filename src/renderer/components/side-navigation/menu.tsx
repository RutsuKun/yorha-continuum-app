import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Skeleton } from "@nextui-org/react";
import { useContext, useMemo } from "react";
import { AppContext } from "@renderer/context";
import { IconCodeDots, IconError404, IconHanger, IconLayoutGridFilled, IconMapRoute, IconSettingsFilled, IconSword, IconSwords } from "@tabler/icons-react";
import SideNavigationMenuButton from "./button";
import { getButtonDPadY } from "@services/spatial-navigation";
import { ModIcon } from "@/renderer/interfaces";

interface IBrowsePage {
    isLoading: boolean;
}

export default function SideNavigationMenu({ isLoading }: IBrowsePage) {
    const { ref, hasFocusedChild, focusKey } = useFocusable({
        focusKey: "app-navigation",
        forceFocus: true,
        trackChildren: true
    });

    const {
        currentTab,
        setCurrentTab,
        appConfig,
        manifests,
        manifestsState,
        gamepad
    } = useContext(AppContext);

    const installedManifestIds = useMemo(() => new Set(
        appConfig?.installed.mods.map((installedMod) => installedMod.id) ?? []
    ), [appConfig?.installed.mods]);

    const installedManifests = useMemo(() => (
        manifests.filter((manifest) => installedManifestIds.has(manifest.id))
    ), [installedManifestIds, manifests]);

    const getIcon = (icon: ModIcon) => {
        switch (icon) {
            case "swords":
                return <IconSwords />
            case "code-dots":
                return <IconCodeDots />
            case "sword":
                return <IconSword />
            case "hanger":
                return <IconHanger />
            case "map-route":
                return <IconMapRoute />
            default:
                return <IconError404 />;
        }
    }

    return (
        <FocusContext.Provider value={focusKey}>
            <div className="wrapper" ref={ref}>
                <SideNavigationMenuButton
                    icon={<IconLayoutGridFilled />}
                    title="Browse mods"
                    isActive={currentTab === "browse"}
                    isDisabled={isLoading}
                    onPress={() => setCurrentTab("browse")}
                    key="nav-browse"
                    focusKey="nav-browse"
                />

                {
                    installedManifests.length ? installedManifests.map((manifest) => (
                        <SideNavigationMenuButton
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
                }

                <SideNavigationMenuButton
                    icon={<IconSettingsFilled />}
                    title="Settings"
                    isActive={currentTab === "settings"}
                    isDisabled={isLoading}
                    onPress={() => setCurrentTab("settings")}
                    key="nav-settings"
                    focusKey="nav-settings"
                />
            </div>

            {hasFocusedChild && gamepad.active ? getButtonDPadY(gamepad.type, "side-nav mt-2") : null}
        </FocusContext.Provider>
    )
}

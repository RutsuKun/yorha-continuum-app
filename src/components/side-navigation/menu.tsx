import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { ModManifest } from "../../interfaces";
import BrowseCard from "../browse-card";
import { Button, Chip, Skeleton } from "@nextui-org/react";
import classNames from "classnames";
import { useContext } from "react";
import { AppContext } from "../../context";
import { IconCodeDots, IconLayoutGridFilled, IconSettingsFilled, IconSwords } from "@tabler/icons-react";
import SideNavigationMenuButton from "./button";
import { getButtonDPadY } from "../../services/gamepads";

interface IBrowsePage {
    isLoading: boolean;
}

export default function SideNavigationMenu({ isLoading }: IBrowsePage) {
    const { ref, hasFocusedChild, focusKey } = useFocusable({
        forceFocus: true,
        trackChildren: true
    });

    const {
        currentTab,
        setCurrentTab,
        manifests,
        manifestsState,
        gamepad
    } = useContext(AppContext);

    return (
        <FocusContext.Provider value={focusKey}>
            <div className="wrapper" ref={ref}>

                {/* <Button
    className={classNames("nav-button", {
        active: currentTab === "home" ? "active" : null
    })}
    variant="solid"
    isDisabled={isLoading}
    onPress={() => setCurrentTab("home")}
    key="nav-home"
    radius='sm'
    title="Home"
>
    <IconHomeFilled />
</Button> */}

                <SideNavigationMenuButton
                    icon={<IconLayoutGridFilled />}
                    title="Browse mods"
                    isActive={currentTab === "browse"}
                    isDisabled={isLoading}
                    onPress={() => setCurrentTab("browse")}
                    key="nav-browse"
                />

                {
                    manifests.length ? manifests.map((manifest) => (
                        <SideNavigationMenuButton
                            icon={manifest.id === "nao-pvp" ? <IconSwords /> : <IconCodeDots />}
                            title={manifest.name}
                            isActive={currentTab === `mod-${manifest.id}`}
                            isDisabled={isLoading}
                            onPress={() => setCurrentTab(`mod-${manifest.id}`)}
                            key={manifest.id}
                        />
                    )) : manifestsState === "loading" ? Array.from({ length: 3 }).map((_, index) => <Skeleton
                        className='rounded-lg w-full h-10 skeleton' key={"skeleton-" + index} />) : (
                        <div className='text-center'>No mods</div>
                    )
                }

                <SideNavigationMenuButton
                    icon={<IconSettingsFilled />}
                    title="Settings"
                    isActive={currentTab === "settings"}
                    isDisabled={isLoading}
                    onPress={() => setCurrentTab("settings")}
                    key="nav-settings"
                />
            </div>

            {hasFocusedChild && gamepad.active ? getButtonDPadY(gamepad.type, "side-nav mt-2") : null}
        </FocusContext.Provider>
    )
}
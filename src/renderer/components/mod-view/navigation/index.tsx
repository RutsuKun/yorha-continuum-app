import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { ModViewNavigationItem } from "..";
import ModViewNavigationButton from "./button";
import { useContext } from "react";
import { AppContext } from "../../../context";
import { getButtonDPadX } from "../../../services/spatial-navigation";

interface Props {
    activeTab: string;
    items: ModViewNavigationItem[];
    setActiveTab: (tab: string) => void;
}

export default function ModViewNavigation({ activeTab, items, setActiveTab }: Props) {
    const { ref, hasFocusedChild, focusKey } = useFocusable({
        focusKey: "mod-navigation",
        trackChildren: true,
        isFocusBoundary: true,
        focusBoundaryDirections: ["left"]
    });

    const { gamepad } = useContext(AppContext);

    return (
        <FocusContext.Provider value={focusKey}>
            <div className="flex gap-3 w-full" ref={ref}>
                {
                    items.map((item) => (
                        <ModViewNavigationButton
                            icon={item.icon}
                            name={item.name}
                            isActive={item.id === activeTab}
                            onPress={() => setActiveTab(item.id)}
                            key={item.id}
                            focusKey={`mod-manifest-nav-${item.id}`}
                        />
                    ))
                }

                {hasFocusedChild && gamepad.active ? getButtonDPadX(gamepad.type, "ml-4") : null}
            </div>
        </FocusContext.Provider>
    )
}
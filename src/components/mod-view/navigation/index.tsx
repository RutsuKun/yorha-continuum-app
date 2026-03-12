import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { ModViewNavigationItem } from "..";
import ModViewNavigationButton from "./button";

interface Props {
    activeTab: string;
    items: ModViewNavigationItem[];
    setActiveTab: (tab: string) => void;
}

export default function ModViewNavigation({ activeTab, items, setActiveTab }: Props) {
    const { ref, focusKey } = useFocusable();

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
                        />
                    ))
                }
            </div>
        </FocusContext.Provider>
    )
}
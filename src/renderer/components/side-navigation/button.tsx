import { ReactNode } from "react";
import classNames from "classnames";
import SpatialButton from "@components/spatial-button";

interface Props {
    focusKey: string;
    title: string;
    isActive: boolean;
    isDisabled: boolean;
    icon: ReactNode;
    onPress: () => void;
}

export default function SideNavigationMenuButton({ focusKey, title, isActive, isDisabled, icon, onPress }: Props) {
    return (
        <SpatialButton
            className={classNames("nav-button", {
                active: isActive
            })}
            variant="solid"
            isDisabled={isDisabled}
            onPress={onPress}
            key="nav-browse"
            radius='sm'
            title={title}
            focusKey={focusKey}
            onSpatialFocus={onPress}
        >
            {icon}
        </SpatialButton>
    )
}

import classNames from "classnames";
import { ReactNode } from "react";
import SpatialButton from "../../spatial-button";

interface Props {
    focusKey: string;
    icon: ReactNode;
    name: string;
    isActive: boolean;
    onPress: () => void;
}

export default function ModViewNavigationButton({ focusKey, icon, name, isActive, onPress }: Props) {
    return (
        <SpatialButton
            className={classNames("tab-button drop-shadow-lg", {
                active: isActive
            })}
            variant="solid"
            radius='full'
            size='sm'
            onPress={onPress}
            focusKey={focusKey}
            onSpatialFocus={onPress}
        >
            {icon}
            {name}
        </SpatialButton>
    )
}
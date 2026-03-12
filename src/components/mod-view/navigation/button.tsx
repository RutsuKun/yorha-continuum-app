import classNames from "classnames";
import { ReactNode } from "react";
import SpatialButton from "../../spatial-button";

interface Props {
    icon: ReactNode;
    name: string;
    isActive: boolean;
    onPress: () => void;
}

export default function ModViewNavigationButton({ icon, name, isActive, onPress }: Props) {
    return (
        <SpatialButton
            className={classNames("tab-button drop-shadow-lg", {
                active: isActive
            })}
            variant="solid"
            radius='full'
            size='sm'
            onPress={onPress}
        >
            {icon}
            {name}
        </SpatialButton>
    )
}
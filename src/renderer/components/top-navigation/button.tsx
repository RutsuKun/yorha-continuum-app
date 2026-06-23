import { ReactNode } from "react";
import classNames from "classnames";
import SpatialButton from "@components/spatial-button";
import { ButtonProps } from "@nextui-org/react";

interface Props extends ButtonProps {
    focusKey: string;
    title: string;
    isActive: boolean;
    isDisabled: boolean;
    icon: ReactNode;
    name?: string;
    onPress: () => void;
    pressOnSpatialFocus: boolean;
}

export default function TopNavigationMenuButton({ focusKey, title, isActive, isDisabled, icon, name, pressOnSpatialFocus, onPress, ...props }: Props) {
    return (
        <SpatialButton
            {...props}
            className={classNames("nav-button", props.className, {
                active: isActive
            })}
            variant="solid"
            isDisabled={isDisabled}
            onPress={onPress}
            key="nav-browse"
            radius='sm'
            title={title}
            focusKey={focusKey}
            onSpatialFocus={pressOnSpatialFocus ? onPress : null}
        >
            {icon}
            {name}
        </SpatialButton>
    )
}

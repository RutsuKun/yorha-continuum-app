import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Button, ButtonProps } from "@nextui-org/react";
import { useContext } from "react";
import { getButtonA } from "../services/spatial-navigation";
import { AppContext } from "../context";

interface Props extends ButtonProps {
    focusKey?: string;
    controllerButton?: "a" | "b" | "x" | "y";
    controllerButtonClassName?: string;
    onSpatialFocus?: () => void;
}

export default function SpatialButton(props: Props) {
    const { ref, focused } = useFocusable({
        focusKey: props.focusKey ? props.focusKey : "spatial-button",
        onEnterPress: () => {
            props.onPress(null);
        },
        onFocus: () => {
            if(props.onSpatialFocus) {
                props.onSpatialFocus();
            }
        },
        onBlur: () => {

        },
        focusable: props.isDisabled ? false : true
    });

    const { gamepad } = useContext(AppContext);

    return (
        <Button
            {...props}
            data-focus-visible={focused}
            ref={ref}
        >
            {props.children}

            {focused && gamepad.active && props.controllerButton && props.controllerButton === "a" ? getButtonA(gamepad.type, props.controllerButtonClassName) : null}
        </Button>
    )
}
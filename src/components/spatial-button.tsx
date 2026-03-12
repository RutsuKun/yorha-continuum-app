import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Button, ButtonProps } from "@nextui-org/react";
import { ReactNode } from "react";

interface Props extends ButtonProps {
    focusKey?: string;
}

export default function SpatialButton({ onPress, ...props }: Props) {
    const { ref, focused } = useFocusable({
        onEnterPress: () => {
            onPress(null);
        },
        focusable: props.isDisabled ? false : true
    });

    return (
        <Button
            {...props}
            data-focus-visible={focused}
            data-hover={focused}
            ref={ref}
        >
            {props.children}
        </Button>
    )
}
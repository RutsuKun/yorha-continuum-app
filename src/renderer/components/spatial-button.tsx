import { Button, ButtonProps } from "@nextui-org/react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import type { PressEvent } from "@react-types/shared";

import { useAppContext } from "../hooks/use-context";
import { getButtonA } from "../services/spatial-navigation";

interface Props extends ButtonProps {
  focusKey?: string;
  controllerButton?: "a" | "b" | "x" | "y" | undefined | null;
  controllerButtonClassName?: string;
  onSpatialFocus?: () => void;
}

export default function SpatialButton(props: Props) {
  const { ref, focused } = useFocusable({
    focusKey: props.focusKey ? props.focusKey : "spatial-button",
    onEnterPress: () => {
      props.onPress?.({
        type: "press",
        pointerType: "keyboard",
        target: ref.current ?? document.body,
        shiftKey: false,
        ctrlKey: false,
        metaKey: false,
        altKey: false,
        x: 0,
        y: 0,
        continuePropagation: () => {},
      } satisfies PressEvent);
    },
    onFocus: () => {
      if (props.onSpatialFocus) {
        props.onSpatialFocus();
      }
    },
    onBlur: () => {},
    focusable: props.isDisabled ? false : true,
  });

  const { gamepad } = useAppContext();

  return (
    <Button {...props} data-focus-visible={focused} ref={ref}>
      {props.children}

      {focused && gamepad.active && props.controllerButton && props.controllerButton === "a"
        ? getButtonA(gamepad.type, props.controllerButtonClassName)
        : null}
    </Button>
  );
}

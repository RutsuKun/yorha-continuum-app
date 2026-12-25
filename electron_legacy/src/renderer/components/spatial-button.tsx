import { Button, type ButtonProps, type PressEvent } from "@heroui/react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";

import { useAppContext } from "../hooks/use-context";
import { getButtonA } from "../services/spatial-navigation";

export interface SpatialButtonProps extends ButtonProps {
  focusKey?: string;
  title?: string;
  controllerButton?: "a" | "b" | "x" | "y" | undefined | null;
  controllerButtonClassName?: string;
  onSpatialFocus?: () => void;
}

export default function SpatialButton({
  focusKey,
  title,
  controllerButton,
  controllerButtonClassName,
  onSpatialFocus,
  children,
  render,
  ...buttonProps
}: SpatialButtonProps) {
  const { ref, focused } = useFocusable({
    focusKey: focusKey ? focusKey : "spatial-button",
    onEnterPress: () => {
      buttonProps.onPress?.({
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
      if (onSpatialFocus) {
        onSpatialFocus();
      }
    },
    onBlur: () => {},
    focusable: buttonProps.isDisabled ? false : true,
  });

  const { gamepad } = useAppContext();

  return (
    <Button
      {...buttonProps}
      data-focus-visible={focused}
      ref={ref}
      render={title ? (domProps) => <button {...domProps} title={title} /> : render}
    >
      {(renderProps) => (
        <>
          {typeof children === "function" ? children(renderProps) : children}

          {focused && gamepad.active && controllerButton === "a"
            ? getButtonA(gamepad.type, controllerButtonClassName)
            : null}
        </>
      )}
    </Button>
  );
}

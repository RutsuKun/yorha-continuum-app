import SpatialButton from "@components/spatial-button";
import { type ButtonProps } from "@heroui/react";
import classNames from "classnames";
import { ReactNode } from "react";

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

export default function TopNavigationMenuButton({
  focusKey,
  title,
  isActive,
  isDisabled,
  icon,
  name,
  pressOnSpatialFocus,
  onPress,
  ...props
}: Props) {
  return (
    <SpatialButton
      key="nav-browse"
      {...props}
      className={classNames("nav-button", props.className, {
        active: isActive,
      })}
      variant="primary"
      isDisabled={isDisabled}
      onPress={onPress}
      title={title}
      focusKey={focusKey}
      onSpatialFocus={pressOnSpatialFocus ? onPress : undefined}
    >
      {icon}
      {name}
    </SpatialButton>
  );
}

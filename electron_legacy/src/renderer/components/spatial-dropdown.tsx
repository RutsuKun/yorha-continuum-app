import {
  Dropdown,
  type DropdownMenuProps,
  type DropdownPopoverProps,
  type DropdownProps,
} from "@heroui/react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import {
  Children,
  cloneElement,
  createContext,
  type ReactElement,
  type ReactNode,
  type Ref,
  type RefCallback,
  use,
  useCallback,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";

const MENU_ITEM_SELECTOR = [
  '[role="menuitem"]',
  '[role="menuitemcheckbox"]',
  '[role="menuitemradio"]',
].join(",");

function mergeRefs<T>(...refs: Array<Ref<T> | undefined>): RefCallback<T> {
  return (value: T | null) => {
    for (const ref of refs) {
      if (typeof ref === "function") {
        ref(value);
      } else if (ref && typeof ref === "object") {
        ref.current = value;
      }
    }
  };
}

interface SpatialDropdownContextValue {
  menuId: string;
  isOpen: boolean;
  setOpen: (isOpen: boolean) => void;
  placement?: DropdownPopoverProps["placement"];
  popoverClassName?: string;
}

const SpatialDropdownContext = createContext<SpatialDropdownContextValue | null>(null);

const useSpatialDropdownContext = () => {
  const context = use(SpatialDropdownContext);

  if (!context) {
    throw new Error("SpatialDropdown components must be rendered inside <SpatialDropdown />");
  }

  return context;
};

const isFocusableMenuItem = (element: HTMLElement) => {
  if (element.getAttribute("aria-disabled") === "true" || element.dataset.disabled === "true") {
    return false;
  }

  return element.offsetParent !== null;
};

const getMenuItems = (menu: HTMLElement | null) => {
  if (!menu) {
    return [];
  }

  return Array.from(menu.querySelectorAll<HTMLElement>(MENU_ITEM_SELECTOR)).filter(
    isFocusableMenuItem
  );
};

type SpatialDropdownProps = Omit<DropdownProps, "children"> & {
  children: ReactNode;
  placement?: DropdownPopoverProps["placement"];
  popoverClassName?: string;
};

export function SpatialDropdown({
  children,
  isOpen: controlledOpen,
  defaultOpen,
  onOpenChange,
  placement,
  popoverClassName,
  ...props
}: SpatialDropdownProps) {
  const reactId = useId();
  const menuId = useMemo(
    () => `spatial-dropdown-${reactId.replace(/[^a-zA-Z0-9_-]/g, "")}`,
    [reactId]
  );
  const [uncontrolledOpen, setUncontrolledOpen] = useState(Boolean(defaultOpen));
  const isControlled = controlledOpen !== undefined;
  const isOpen = isControlled ? controlledOpen : uncontrolledOpen;
  const restoreFocusRef = useRef<HTMLElement | null>(null);

  const setOpen = useCallback(
    (nextOpen: boolean) => {
      if (!isControlled) {
        setUncontrolledOpen(nextOpen);
      }

      onOpenChange?.(nextOpen);
    },
    [isControlled, onOpenChange]
  );

  const focusMenuItem = useCallback(
    (direction: "first" | "next" | "previous") => {
      const menu = document.querySelector<HTMLElement>(`[data-spatial-dropdown-menu="${menuId}"]`);
      const items = getMenuItems(menu);

      if (!items.length) {
        return;
      }

      const activeIndex = items.findIndex(
        (item) => item === document.activeElement || item.contains(document.activeElement)
      );
      let nextIndex = 0;

      if (direction === "next") {
        nextIndex = activeIndex >= 0 ? (activeIndex + 1) % items.length : 0;
      } else if (direction === "previous") {
        nextIndex =
          activeIndex >= 0 ? (activeIndex - 1 + items.length) % items.length : items.length - 1;
      }

      items[nextIndex].focus({ preventScroll: true });
      items[nextIndex].scrollIntoView({ block: "nearest" });
    },
    [menuId]
  );

  useEffect(() => {
    if (!isOpen) {
      restoreFocusRef.current = null;
      return;
    }

    restoreFocusRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;

    const animationFrame = requestAnimationFrame(() => {
      focusMenuItem("first");
    });

    return () => {
      cancelAnimationFrame(animationFrame);
    };
  }, [focusMenuItem, isOpen]);

  useEffect(() => {
    if (!isOpen) {
      return;
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (
        !["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Enter", " ", "Escape"].includes(
          event.key
        )
      ) {
        return;
      }

      event.preventDefault();
      event.stopPropagation();
      event.stopImmediatePropagation();

      if (event.key === "ArrowDown") {
        focusMenuItem("next");
        return;
      }

      if (event.key === "ArrowUp") {
        focusMenuItem("previous");
        return;
      }

      if (event.key === "Enter" || event.key === " ") {
        const activeElement = document.activeElement;

        if (activeElement instanceof HTMLElement) {
          activeElement.click();
        }

        return;
      }

      if (event.key === "Escape") {
        setOpen(false);
        restoreFocusRef.current?.focus({ preventScroll: true });
      }
    };

    document.addEventListener("keydown", onKeyDown, true);

    return () => {
      document.removeEventListener("keydown", onKeyDown, true);
    };
  }, [focusMenuItem, isOpen, setOpen]);

  const context = useMemo<SpatialDropdownContextValue>(
    () => ({
      menuId,
      isOpen,
      setOpen,
      placement,
      popoverClassName,
    }),
    [isOpen, menuId, placement, popoverClassName, setOpen]
  );

  return (
    <SpatialDropdownContext value={context}>
      <Dropdown {...props} isOpen={isOpen} onOpenChange={setOpen}>
        {children}
      </Dropdown>
    </SpatialDropdownContext>
  );
}

interface SpatialDropdownTriggerProps {
  children: ReactElement<SpatialDropdownTriggerChildProps>;
  focusKey: string;
}

interface SpatialDropdownTriggerChildProps {
  "data-focus-visible"?: boolean;
  isDisabled?: boolean;
  ref?: Ref<HTMLElement>;
  tabIndex?: number;
}

export function SpatialDropdownTrigger({ children, focusKey }: SpatialDropdownTriggerProps) {
  const { isOpen, setOpen } = useSpatialDropdownContext();
  const child = Children.only(children) as ReactElement<SpatialDropdownTriggerChildProps> & {
    ref?: Ref<HTMLElement>;
  };
  const childProps = child.props;
  const { focused, ref } = useFocusable({
    focusKey,
    onEnterPress: () => setOpen(!isOpen),
    focusable: !childProps.isDisabled,
  });

  return cloneElement(child, {
    ref: mergeRefs(ref, childProps.ref ?? child.ref),
    tabIndex: childProps.tabIndex ?? 0,
    "data-focus-visible": focused || childProps["data-focus-visible"],
  });
}

export function SpatialDropdownMenu<T extends object>(props: DropdownMenuProps<T>) {
  const { menuId, placement, popoverClassName } = useSpatialDropdownContext();

  return (
    <Dropdown.Popover className={popoverClassName} placement={placement}>
      <Dropdown.Menu {...props} data-spatial-dropdown-menu={menuId} />
    </Dropdown.Popover>
  );
}

import {
    Dropdown,
    DropdownMenu,
    DropdownTrigger,
    type DropdownMenuProps,
    type DropdownProps,
    type DropdownTriggerProps
} from "@nextui-org/react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { mergeRefs } from "@nextui-org/react-utils";
import { Children, cloneElement, createContext, type Ref, ReactElement, ReactNode, useCallback, useContext, useEffect, useId, useMemo, useRef, useState } from "react";

const MENU_ITEM_SELECTOR = [
    '[role="menuitem"]',
    '[role="menuitemcheckbox"]',
    '[role="menuitemradio"]'
].join(",");

interface SpatialDropdownContextValue {
    menuId: string;
    isOpen: boolean;
    setOpen: (isOpen: boolean) => void;
}

const SpatialDropdownContext = createContext<SpatialDropdownContextValue | null>(null);

const useSpatialDropdownContext = () => {
    const context = useContext(SpatialDropdownContext);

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

    return Array.from(menu.querySelectorAll<HTMLElement>(MENU_ITEM_SELECTOR)).filter(isFocusableMenuItem);
};

type SpatialDropdownProps = Omit<DropdownProps, "children"> & {
    children: ReactNode[];
};

export function SpatialDropdown({ children, isOpen: controlledOpen, defaultOpen, onOpenChange, ...props }: SpatialDropdownProps) {
    const reactId = useId();
    const menuId = useMemo(() => `spatial-dropdown-${reactId.replace(/[^a-zA-Z0-9_-]/g, "")}`, [reactId]);
    const [uncontrolledOpen, setUncontrolledOpen] = useState(Boolean(defaultOpen));
    const isControlled = controlledOpen !== undefined;
    const isOpen = isControlled ? controlledOpen : uncontrolledOpen;
    const restoreFocusRef = useRef<HTMLElement | null>(null);

    const setOpen = useCallback((nextOpen: boolean) => {
        if (!isControlled) {
            setUncontrolledOpen(nextOpen);
        }

        onOpenChange?.(nextOpen);
    }, [isControlled, onOpenChange]);

    const focusMenuItem = useCallback((direction: "first" | "next" | "previous") => {
        const menu = document.querySelector<HTMLElement>(`[data-spatial-dropdown-menu="${menuId}"]`);
        const items = getMenuItems(menu);

        if (!items.length) {
            return;
        }

        const activeIndex = items.findIndex((item) => item === document.activeElement || item.contains(document.activeElement));
        let nextIndex = 0;

        if (direction === "next") {
            nextIndex = activeIndex >= 0 ? (activeIndex + 1) % items.length : 0;
        } else if (direction === "previous") {
            nextIndex = activeIndex >= 0 ? (activeIndex - 1 + items.length) % items.length : items.length - 1;
        }

        items[nextIndex].focus({ preventScroll: true });
        items[nextIndex].scrollIntoView({ block: "nearest" });
    }, [menuId]);

    useEffect(() => {
        if (!isOpen) {
            restoreFocusRef.current = null;
            return;
        }

        restoreFocusRef.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;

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
            if (!["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Enter", " ", "Escape"].includes(event.key)) {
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

    const context = useMemo<SpatialDropdownContextValue>(() => ({
        menuId,
        isOpen,
        setOpen
    }), [isOpen, menuId, setOpen]);

    return (
        <SpatialDropdownContext.Provider value={context}>
            <Dropdown
                {...props}
                isOpen={isOpen}
                onOpenChange={setOpen}
            >
                {children}
            </Dropdown>
        </SpatialDropdownContext.Provider>
    );
}

interface SpatialDropdownTriggerProps extends DropdownTriggerProps {
    children: ReactElement;
    focusKey: string;
}

export function SpatialDropdownTrigger({ children, focusKey, ...props }: SpatialDropdownTriggerProps) {
    const { isOpen, setOpen } = useSpatialDropdownContext();
    const child = Children.only(children) as ReactElement<Record<string, any>> & { ref?: Ref<HTMLElement> };
    const childProps = child.props;
    const { focused, ref } = useFocusable({
        focusKey,
        onEnterPress: () => setOpen(!isOpen),
        focusable: !childProps.isDisabled
    });

    return (
        <DropdownTrigger {...props}>
            {cloneElement(child, {
                ref: mergeRefs(ref, childProps.ref ?? child.ref),
                tabIndex: childProps.tabIndex ?? 0,
                "data-focus-visible": focused || childProps["data-focus-visible"]
            })}
        </DropdownTrigger>
    );
}

export function SpatialDropdownMenu<T extends object>(props: DropdownMenuProps<T>) {
    const { menuId } = useSpatialDropdownContext();

    return (
        <DropdownMenu
            {...props}
            data-spatial-dropdown-menu={menuId}
        />
    );
}

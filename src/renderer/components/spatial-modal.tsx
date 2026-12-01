import {
  Modal,
  type ModalBackdropProps,
  type ModalContainerProps,
  type ModalDialogProps,
} from "@heroui/react";
import {
  FocusContext,
  SpatialNavigation,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import classNames from "classnames";
import {
  type KeyboardEvent as ReactKeyboardEvent,
  type Ref,
  type RefCallback,
  useCallback,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";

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

const FOCUSABLE_SELECTOR = [
  "a[href]",
  "button:not([disabled])",
  "input:not([disabled]):not([type='hidden'])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  "[contenteditable='true']",
  "[role='button']",
  "[tabindex]:not([tabindex='-1'])",
].join(",");

const DIRECTION_KEYS = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"];
const HANDLED_KEYS = [...DIRECTION_KEYS, "Enter", " ", "Escape"];

type Direction = "up" | "down" | "left" | "right";

export interface SpatialModalProps {
  backdropClassName?: ModalBackdropProps["className"];
  backdropVariant?: ModalBackdropProps["variant"];
  children: ModalDialogProps["children"];
  className?: string;
  containerClassName?: ModalContainerProps["className"];
  defaultOpen?: boolean;
  dialogClassName?: string;
  focusKey?: string;
  isDismissable?: boolean;
  isKeyboardDismissDisabled?: boolean;
  isOpen?: boolean;
  onClose?: () => void;
  onKeyDown?: (event: ReactKeyboardEvent<HTMLElement>) => void;
  onOpenChange?: (isOpen: boolean) => void;
  placement?: ModalContainerProps["placement"];
  restoreFocus?: boolean;
  scroll?: ModalContainerProps["scroll"];
  size?: ModalContainerProps["size"];
}

const isVisibleFocusable = (element: HTMLElement) => {
  if (
    element.hidden ||
    element.getAttribute("aria-hidden") === "true" ||
    element.getAttribute("aria-disabled") === "true" ||
    element.dataset.disabled === "true"
  ) {
    return false;
  }

  const style = window.getComputedStyle(element);
  const rect = element.getBoundingClientRect();

  return (
    style.display !== "none" && style.visibility !== "hidden" && rect.width > 0 && rect.height > 0
  );
};

const isTextInput = (element: EventTarget | null) => {
  if (!(element instanceof HTMLElement)) {
    return false;
  }

  return (
    element instanceof HTMLInputElement ||
    element instanceof HTMLTextAreaElement ||
    element.isContentEditable
  );
};

const getFocusableElements = (modal: HTMLElement | null) => {
  if (!modal) {
    return [];
  }

  return Array.from(modal.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
    isVisibleFocusable
  );
};

const directionFromKey = (key: string): Direction | null => {
  switch (key) {
    case "ArrowUp":
      return "up";
    case "ArrowDown":
      return "down";
    case "ArrowLeft":
      return "left";
    case "ArrowRight":
      return "right";
    default:
      return null;
  }
};

const isCandidateInDirection = (direction: Direction, current: DOMRect, candidate: DOMRect) => {
  switch (direction) {
    case "up":
      return candidate.bottom <= current.top;
    case "down":
      return candidate.top >= current.bottom;
    case "left":
      return candidate.right <= current.left;
    case "right":
      return candidate.left >= current.right;
  }
};

const getAxisDistance = (direction: Direction, current: DOMRect, candidate: DOMRect) => {
  switch (direction) {
    case "up":
      return current.top - candidate.bottom;
    case "down":
      return candidate.top - current.bottom;
    case "left":
      return current.left - candidate.right;
    case "right":
      return candidate.left - current.right;
  }
};

const getCrossAxisDistance = (direction: Direction, current: DOMRect, candidate: DOMRect) => {
  const currentCenterX = current.left + current.width / 2;
  const currentCenterY = current.top + current.height / 2;
  const candidateCenterX = candidate.left + candidate.width / 2;
  const candidateCenterY = candidate.top + candidate.height / 2;

  return direction === "up" || direction === "down"
    ? Math.abs(currentCenterX - candidateCenterX)
    : Math.abs(currentCenterY - candidateCenterY);
};

const getNextElement = (elements: HTMLElement[], direction: Direction) => {
  const activeElement =
    document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const activeIndex = elements.findIndex(
    (element) => element === activeElement || element.contains(activeElement)
  );

  if (activeIndex < 0) {
    return elements[0] ?? null;
  }

  const currentRect = elements[activeIndex].getBoundingClientRect();
  const candidates = elements
    .map((element, index) => ({
      element,
      index,
      rect: element.getBoundingClientRect(),
    }))
    .filter(
      (candidate) =>
        candidate.index !== activeIndex &&
        isCandidateInDirection(direction, currentRect, candidate.rect)
    )
    .sort((a, b) => {
      const axisDistance =
        getAxisDistance(direction, currentRect, a.rect) -
        getAxisDistance(direction, currentRect, b.rect);

      if (axisDistance !== 0) {
        return axisDistance;
      }

      return (
        getCrossAxisDistance(direction, currentRect, a.rect) -
        getCrossAxisDistance(direction, currentRect, b.rect)
      );
    });

  if (candidates[0]) {
    return candidates[0].element;
  }

  const offset = direction === "up" || direction === "left" ? -1 : 1;
  const nextIndex = (activeIndex + offset + elements.length) % elements.length;

  return elements[nextIndex] ?? null;
};

export default function SpatialModal({
  backdropClassName,
  backdropVariant,
  children,
  className,
  containerClassName,
  defaultOpen,
  dialogClassName,
  focusKey: providedFocusKey,
  isDismissable,
  isOpen: controlledOpen,
  isKeyboardDismissDisabled,
  onClose,
  onKeyDown: onModalKeyDown,
  onOpenChange,
  placement,
  restoreFocus = true,
  scroll = "inside",
  size,
}: SpatialModalProps) {
  const reactId = useId();
  const generatedFocusKey = useMemo(
    () => `spatial-modal-${reactId.replace(/[^a-zA-Z0-9_-]/g, "")}`,
    [reactId]
  );
  const modalFocusKey = providedFocusKey ?? generatedFocusKey;
  const [uncontrolledOpen, setUncontrolledOpen] = useState(Boolean(defaultOpen));
  const isControlled = controlledOpen !== undefined;
  const isOpen = isControlled ? controlledOpen : uncontrolledOpen;
  const previousFocusKeyRef = useRef<string | null>(null);
  const previousActiveElementRef = useRef<HTMLElement | null>(null);

  const { ref, focusKey, focusSelf } = useFocusable({
    focusKey: modalFocusKey,
    focusable: isOpen,
    isFocusBoundary: true,
    focusBoundaryDirections: ["up", "down", "left", "right"],
    saveLastFocusedChild: true,
    trackChildren: true,
  });

  const setOpen = useCallback(
    (nextOpen: boolean) => {
      if (!isControlled) {
        setUncontrolledOpen(nextOpen);
      }

      onOpenChange?.(nextOpen);

      if (!nextOpen) {
        onClose?.();
      }
    },
    [isControlled, onClose, onOpenChange]
  );

  const getModalElement = useCallback(() => {
    return document.querySelector<HTMLElement>(`[data-spatial-modal="${focusKey}"]`);
  }, [focusKey]);

  const focusElement = useCallback(
    (element: HTMLElement | null) => {
      if (!element) {
        focusSelf();
        return;
      }

      element.focus({ preventScroll: true });
      element.scrollIntoView({ block: "nearest", inline: "nearest" });
    },
    [focusSelf]
  );

  const focusFirstElement = useCallback(() => {
    const elements = getFocusableElements(getModalElement());
    focusElement(elements[0] ?? null);
  }, [focusElement, getModalElement]);

  useEffect(() => {
    if (!isOpen) {
      return;
    }

    previousFocusKeyRef.current = SpatialNavigation.getCurrentFocusKey();
    previousActiveElementRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;

    const animationFrame = requestAnimationFrame(() => {
      focusSelf();

      const modal = getModalElement();

      if (!modal || !modal.contains(document.activeElement)) {
        focusFirstElement();
      }
    });

    return () => {
      cancelAnimationFrame(animationFrame);
    };
  }, [focusFirstElement, focusSelf, getModalElement, isOpen]);

  useEffect(() => {
    if (isOpen || !restoreFocus) {
      return;
    }

    const previousFocusKey = previousFocusKeyRef.current;
    const previousActiveElement = previousActiveElementRef.current;

    previousFocusKeyRef.current = null;
    previousActiveElementRef.current = null;

    const animationFrame = requestAnimationFrame(() => {
      if (previousFocusKey && SpatialNavigation.doesFocusableExist(previousFocusKey)) {
        SpatialNavigation.setFocus(previousFocusKey);
        return;
      }

      if (previousActiveElement?.isConnected) {
        previousActiveElement.focus({ preventScroll: true });
      }
    });

    return () => {
      cancelAnimationFrame(animationFrame);
    };
  }, [isOpen, restoreFocus]);

  useEffect(() => {
    if (!isOpen) {
      return;
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (!HANDLED_KEYS.includes(event.key)) {
        return;
      }

      const modal = getModalElement();

      if (!modal) {
        return;
      }

      if (event.isTrusted && isTextInput(event.target) && event.key !== "Escape") {
        return;
      }

      event.preventDefault();
      event.stopPropagation();
      event.stopImmediatePropagation();

      const direction = directionFromKey(event.key);

      if (direction) {
        const elements = getFocusableElements(modal);
        focusElement(getNextElement(elements, direction));
        return;
      }

      if (event.key === "Enter" || event.key === " ") {
        const activeElement = document.activeElement;

        if (
          activeElement instanceof HTMLElement &&
          modal.contains(activeElement) &&
          !isTextInput(activeElement)
        ) {
          activeElement.click();
        }

        return;
      }

      if (event.key === "Escape" && !isKeyboardDismissDisabled) {
        setOpen(false);
      }
    };

    document.addEventListener("keydown", onKeyDown, true);

    return () => {
      document.removeEventListener("keydown", onKeyDown, true);
    };
  }, [focusElement, getModalElement, isKeyboardDismissDisabled, isOpen, setOpen]);

  const onKeyDown = useCallback(
    (event: ReactKeyboardEvent<HTMLElement>) => {
      if (HANDLED_KEYS.includes(event.key)) {
        event.stopPropagation();
      }

      onModalKeyDown?.(event);
    },
    [onModalKeyDown]
  );

  return (
    <FocusContext value={focusKey}>
      <Modal.Backdrop
        className={backdropClassName}
        isDismissable={isDismissable}
        isKeyboardDismissDisabled={isKeyboardDismissDisabled}
        isOpen={isOpen}
        onOpenChange={setOpen}
        variant={backdropVariant}
      >
        <Modal.Container
          className={containerClassName}
          placement={placement}
          scroll={scroll}
          size={size}
        >
          <Modal.Dialog
            className={classNames("p-0 rounded-2xl", className, dialogClassName)}
            data-spatial-modal={focusKey}
            render={(domProps) => (
              <section
                {...domProps}
                onKeyDown={(event) => {
                  domProps.onKeyDown?.(event);
                  onKeyDown(event);
                }}
                ref={mergeRefs(ref, domProps.ref)}
              />
            )}
          >
            {children}
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </FocusContext>
  );
}

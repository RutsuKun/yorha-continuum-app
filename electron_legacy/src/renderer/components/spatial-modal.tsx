import {
  Button,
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
import { IconX } from "@tabler/icons-react";
import classNames from "classnames";
import {
  type KeyboardEvent as ReactKeyboardEvent,
  type ReactNode,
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
type ExtendedModalSize = "xl" | "2xl" | "3xl" | "4xl" | "5xl";
type SpatialModalSize = ModalContainerProps["size"] | ExtendedModalSize;

const EXTENDED_MODAL_SIZE_CLASSES: Record<ExtendedModalSize, string> = {
  xl: "w-full max-w-xl!",
  "2xl": "w-full max-w-2xl!",
  "3xl": "w-full max-w-3xl!",
  "4xl": "w-full max-w-4xl!",
  "5xl": "w-full max-w-5xl!",
};

function isExtendedModalSize(size: SpatialModalSize): size is ExtendedModalSize {
  return typeof size === "string" && size in EXTENDED_MODAL_SIZE_CLASSES;
}

export interface SpatialModalProps {
  backdropClassName?: ModalBackdropProps["className"];
  backdropVariant?: ModalBackdropProps["variant"];
  children: ModalDialogProps["children"];
  className?: string;
  containerClassName?: ModalContainerProps["className"];
  defaultOpen?: boolean;
  dialogClassName?: string;
  focusKey?: string;
  headerClassName?: string;
  icon?: ReactNode;
  isCloseDisabled?: boolean;
  isDismissable?: boolean;
  isKeyboardDismissDisabled?: boolean;
  isOpen?: boolean;
  onClose?: () => void;
  onKeyDown?: (event: ReactKeyboardEvent<HTMLElement>) => void;
  onOpenChange?: (isOpen: boolean) => void;
  placement?: ModalContainerProps["placement"];
  restoreFocus?: boolean;
  scroll?: ModalContainerProps["scroll"];
  showCloseButton?: boolean;
  size?: SpatialModalSize;
  subtitle?: ReactNode;
  title?: ReactNode;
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
  headerClassName,
  icon,
  isCloseDisabled = false,
  isDismissable,
  isOpen: controlledOpen,
  isKeyboardDismissDisabled,
  onClose,
  onKeyDown: onModalKeyDown,
  onOpenChange,
  placement,
  restoreFocus = true,
  scroll = "inside",
  showCloseButton,
  size,
  subtitle,
  title,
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

  const hasHeader = Boolean(title || subtitle);
  const shouldShowCloseButton = showCloseButton ?? (hasHeader && isDismissable !== false);
  const extendedSizeClass = isExtendedModalSize(size)
    ? EXTENDED_MODAL_SIZE_CLASSES[size]
    : undefined;
  const heroUiSize: ModalContainerProps["size"] = isExtendedModalSize(size) ? undefined : size;

  const modalChrome = (
    <>
      {shouldShowCloseButton ? (
        <Button
          variant="outline"
          size="sm"
          isIconOnly
          slot="close"
          isDisabled={isCloseDisabled}
          className="top-3.5! right-3 z-50 absolute hover:bg-dark hover:text-light rounded-lg"
          style={{ zIndex: "16" }}
          onPress={() => setOpen(false)}
        >
          <IconX size={16} className="text-current" />
        </Button>
      ) : null}

      {hasHeader ? (
        <Modal.Header
          className={classNames(
            "flex flex-col gap-1 p-5 pb-3 border-b border-dark/15 text-left shrink-0",
            { "pr-12": shouldShowCloseButton },
            headerClassName
          )}
        >
          {title ? (
            <div className="flex items-center gap-2">
              {icon ? <span className="text-dark shrink-0">{icon}</span> : null}
              <span className="font-bold text-base text-dark tracking-wider uppercase">
                {title}
              </span>
            </div>
          ) : null}
          {subtitle ? <span className="font-normal text-dark/70 text-xs">{subtitle}</span> : null}
        </Modal.Header>
      ) : null}
    </>
  );

  return (
    <FocusContext value={focusKey}>
      <Modal.Backdrop
        className={classNames("p-2!", backdropClassName)}
        isDismissable={isDismissable}
        isKeyboardDismissDisabled={isKeyboardDismissDisabled}
        isOpen={isOpen}
        onOpenChange={setOpen}
        variant={backdropVariant}
      >
        <Modal.Container
          className={classNames(
            "w-full max-w-[94vw]! max-h-[calc(100vh-16px)]! p-0!",
            extendedSizeClass,
            containerClassName
          )}
          placement={placement}
          scroll={scroll}
          size={heroUiSize}
        >
          <Modal.Dialog
            className={classNames(
              "nier-automata modal flex flex-col p-0 rounded-2xl max-h-[calc(100vh-24px)]! overflow-hidden",
              extendedSizeClass,
              className,
              dialogClassName
            )}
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
            {typeof children === "function" ? (
              (dialogOpts) => (
                <>
                  {modalChrome}
                  <div className="flex flex-col flex-1 min-h-0 overflow-x-hidden overflow-y-auto">
                    {children(dialogOpts)}
                  </div>
                </>
              )
            ) : (
              <>
                {modalChrome}
                <div className="flex flex-col flex-1 min-h-0 overflow-x-hidden overflow-y-auto">
                  {children}
                </div>
              </>
            )}
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </FocusContext>
  );
}

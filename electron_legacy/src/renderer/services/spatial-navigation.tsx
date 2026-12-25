import {
  pause,
  resume,
  ROOT_FOCUS_KEY,
  SpatialNavigation,
} from "@noriginmedia/norigin-spatial-navigation";
import classNames from "classnames";
import { useCallback, useEffect, useLayoutEffect, useRef } from "react";

import { useAppContext } from "../hooks/use-context";
import { ControllerType } from "../interfaces";

const DEADZONE = 0.5;
const MOVE_REPEAT_DELAY = 180;
const SPATIAL_KEYS = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Enter"];

const isWindowActiveAndFocused = () =>
  typeof document !== "undefined" && document.visibilityState === "visible" && document.hasFocus();

export const getButtonA = (controller: ControllerType, className?: string) => {
  switch (controller) {
    case "generic":
    case "xbox":
      return (
        <img
          src="/gamepads/xbox/a.png"
          className={classNames("gamepad-controller-button", className)}
          alt="A"
        />
      );
    case "dualsense":
      return (
        <img
          src="/gamepads/dualsense/cross.png"
          className={classNames("gamepad-controller-button", className)}
          alt="Cross"
        />
      );
    case "dualshock":
      return (
        <img
          src="/gamepads/dualshock/cross.png"
          className={classNames("gamepad-controller-button", className)}
          alt="Cross"
        />
      );
    case "nintendo":
      return (
        <img
          src="/gamepads/nintendo/b.png"
          className={classNames("gamepad-controller-button", className)}
          alt="B"
        />
      );
    default:
      break;
  }
};

export const getButtonDPadX = (controller: ControllerType, className?: string) => {
  switch (controller) {
    case "generic":
    case "xbox":
      return (
        <img
          src="/gamepads/xbox/dpad-x.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad horizontal"
        />
      );
    case "dualsense":
      return (
        <img
          src="/gamepads/dualsense/dpad-x.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad horizontal"
        />
      );
    case "dualshock":
      return (
        <img
          src="/gamepads/dualshock/dpad-x.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad horizontal"
        />
      );
    case "nintendo":
      return (
        <img
          src="/gamepads/nintendo/dpad-x.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad horizontal"
        />
      );
    default:
      break;
  }
};

export const getButtonDPadY = (controller: ControllerType, className?: string) => {
  switch (controller) {
    case "generic":
    case "xbox":
      return (
        <img
          src="/gamepads/xbox/dpad-y.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad vertical"
        />
      );
    case "dualsense":
      return (
        <img
          src="/gamepads/dualsense/dpad-y.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad vertical"
        />
      );
    case "dualshock":
      return (
        <img
          src="/gamepads/dualshock/dpad-y.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad vertical"
        />
      );
    case "nintendo":
      return (
        <img
          src="/gamepads/nintendo/dpad-y.png"
          className={classNames("gamepad-controller-button", className)}
          alt="D-pad vertical"
        />
      );
    default:
      break;
  }
};

type InputMode = "pointer" | "spatial";

export function useSpatialNavigation() {
  const modeRef = useRef<InputMode>(null);
  const frameRef = useRef<number | undefined>(undefined);
  const lastMoveRef = useRef(0);
  const prevButtonsByIndexRef = useRef<Map<number, boolean[]>>(new Map());
  const activeGamepadIndexRef = useRef<number | null>(null);
  const isWindowActiveRef = useRef(isWindowActiveAndFocused());

  const { gamepad, setGamepad } = useAppContext();
  const gamepadRef = useRef(gamepad);

  useEffect(() => {
    gamepadRef.current = gamepad;
  }, [gamepad]);

  const detectControllerType = useCallback((gamepad: Gamepad): ControllerType => {
    const id = gamepad.id.toLowerCase();

    if (id.includes("xbox") || id.includes("045e")) return "xbox";

    if (id.includes("dualshock") || (id.includes("054c") && id.includes("ds4"))) {
      return "dualshock";
    }

    if (id.includes("dualsense") || (id.includes("054c") && id.includes("ps5"))) {
      return "dualsense";
    }

    if (id.includes("nintendo") || id.includes("switch") || id.includes("057e")) return "nintendo";

    return "generic";
  }, []);

  const setGamepadActive = useCallback(
    (nextGamepad: Gamepad | null) => {
      if (nextGamepad) {
        setGamepad({
          active: true,
          type: detectControllerType(nextGamepad),
        });
      } else {
        setGamepad({
          active: false,
          type: null,
        });
      }
    },
    [detectControllerType, setGamepad]
  );

  const setPointerMode = useCallback(() => {
    if (modeRef.current === "pointer") return;

    console.log("MODE: Pointer");

    modeRef.current = "pointer";

    if (gamepadRef.current.active) {
      SpatialNavigation.setCurrentFocusedKey(ROOT_FOCUS_KEY, {});
    }
    pause();
  }, []);

  const setSpatialMode = useCallback(() => {
    if (!isWindowActiveRef.current) {
      pause();
      return;
    }

    if (modeRef.current === "spatial") return;

    console.log("MODE: Spatial");

    modeRef.current = "spatial";

    resume();
  }, []);

  const dispatchKey = useCallback(
    (gp: Gamepad, key: string) => {
      if (SPATIAL_KEYS.includes(key)) {
        setSpatialMode();
      }

      const down = new KeyboardEvent("keydown", {
        key,
        code: key,
        bubbles: true,
      });

      const up = new KeyboardEvent("keyup", {
        key,
        code: key,
        bubbles: true,
      });

      document.dispatchEvent(down);
      document.dispatchEvent(up);

      activeGamepadIndexRef.current = gp.index;

      const currentGamepad = gamepadRef.current;

      if (
        !currentGamepad.active ||
        (currentGamepad.active && detectControllerType(gp) !== currentGamepad.type)
      ) {
        setGamepadActive(gp);
      }
    },
    [detectControllerType, setGamepadActive, setSpatialMode]
  );

  useEffect(() => {
    const syncSpatialNavigationState = () => {
      isWindowActiveRef.current = isWindowActiveAndFocused();

      if (!isWindowActiveRef.current) {
        pause();
        return;
      }

      if (modeRef.current === "spatial") {
        resume();
      }
    };

    syncSpatialNavigationState();

    window.addEventListener("focus", syncSpatialNavigationState);
    window.addEventListener("blur", syncSpatialNavigationState);
    document.addEventListener("visibilitychange", syncSpatialNavigationState);

    return () => {
      window.removeEventListener("focus", syncSpatialNavigationState);
      window.removeEventListener("blur", syncSpatialNavigationState);
      document.removeEventListener("visibilitychange", syncSpatialNavigationState);
    };
  }, []);

  useEffect(() => {
    if (!gamepad.active) {
      return;
    }

    const handleMouseMove = () => {
      setGamepadActive(null);
    };

    window.addEventListener("mousemove", handleMouseMove);

    return () => {
      window.removeEventListener("mousemove", handleMouseMove);
    };
  }, [gamepad.active, setGamepadActive]);

  useEffect(() => {
    const onMouseMove = () => {
      if (!isWindowActiveRef.current) return;

      setPointerMode();
    };

    const onKeyDown = (e: KeyboardEvent) => {
      if (!isWindowActiveRef.current) return;

      if (SPATIAL_KEYS.includes(e.key)) {
        setSpatialMode();
      }
    };

    window.addEventListener("mousemove", onMouseMove);
    window.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener("mousemove", onMouseMove);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [setPointerMode, setSpatialMode]);

  useEffect(() => {
    const onGamepadConnected = (e: GamepadEvent) => {
      prevButtonsByIndexRef.current.delete(e.gamepad.index);
      activeGamepadIndexRef.current = e.gamepad.index;

      if (isWindowActiveRef.current) {
        setGamepadActive(e.gamepad);
      }
    };

    const onGamepadDisconnected = (e: GamepadEvent) => {
      prevButtonsByIndexRef.current.delete(e.gamepad.index);

      if (activeGamepadIndexRef.current !== e.gamepad.index) {
        return;
      }

      const fallbackGamepad =
        Array.from(navigator.getGamepads?.() ?? []).find((gp): gp is Gamepad =>
          Boolean(gp && gp.connected && gp.index !== e.gamepad.index)
        ) ?? null;

      activeGamepadIndexRef.current = fallbackGamepad?.index ?? null;
      setGamepadActive(fallbackGamepad);
    };

    window.addEventListener("gamepadconnected", onGamepadConnected);
    window.addEventListener("gamepaddisconnected", onGamepadDisconnected);

    return () => {
      window.removeEventListener("gamepadconnected", onGamepadConnected);
      window.removeEventListener("gamepaddisconnected", onGamepadDisconnected);
    };
  }, [setGamepadActive]);

  useLayoutEffect(() => {
    const loop = () => {
      if (!isWindowActiveRef.current) {
        prevButtonsByIndexRef.current.clear();
        frameRef.current = requestAnimationFrame(loop);
        return;
      }

      const gamepads = navigator.getGamepads();

      if (!gamepads) {
        frameRef.current = requestAnimationFrame(loop);
        return;
      }

      const connectedGamepads = Array.from(gamepads).filter((gp): gp is Gamepad =>
        Boolean(gp && gp.connected)
      );

      if (connectedGamepads.length === 0) {
        prevButtonsByIndexRef.current.clear();
        activeGamepadIndexRef.current = null;
        if (gamepadRef.current.active) {
          setGamepadActive(null);
        }
        frameRef.current = requestAnimationFrame(loop);
        return;
      }

      const connectedIndices = new Set(connectedGamepads.map((gp) => gp.index));
      for (const index of prevButtonsByIndexRef.current.keys()) {
        if (!connectedIndices.has(index)) {
          prevButtonsByIndexRef.current.delete(index);
        }
      }

      const now = Date.now();

      for (const gp of connectedGamepads) {
        const axisX = gp.axes[0] ?? 0;
        const axisY = gp.axes[1] ?? 0;

        const dpadUp = gp.buttons[12]?.pressed;
        const dpadDown = gp.buttons[13]?.pressed;
        const dpadLeft = gp.buttons[14]?.pressed;
        const dpadRight = gp.buttons[15]?.pressed;

        if (now - lastMoveRef.current > MOVE_REPEAT_DELAY) {
          if (axisX > DEADZONE || dpadRight) {
            dispatchKey(gp, "ArrowRight");
            lastMoveRef.current = now;
          } else if (axisX < -DEADZONE || dpadLeft) {
            dispatchKey(gp, "ArrowLeft");
            lastMoveRef.current = now;
          } else if (axisY > DEADZONE || dpadDown) {
            dispatchKey(gp, "ArrowDown");
            lastMoveRef.current = now;
          } else if (axisY < -DEADZONE || dpadUp) {
            dispatchKey(gp, "ArrowUp");
            lastMoveRef.current = now;
          }
        }

        const prevButtons = prevButtonsByIndexRef.current.get(gp.index) ?? [];
        const buttons = gp.buttons.map((b) => b.pressed);

        buttons.forEach((pressed, index) => {
          const wasPressed = prevButtons[index];

          if (pressed && !wasPressed) {
            console.log("pressed", index);
            switch (index) {
              case 0:
                dispatchKey(gp, "Enter"); // A / Cross
                break;
              case 1:
                dispatchKey(gp, "Escape"); // B / Circle
                break;
              case 2:
                dispatchKey(gp, " "); // X / Square
                break;
              case 3:
                dispatchKey(gp, "Tab"); // Y / Triangle
                break;
              case 9:
                dispatchKey(gp, "Enter"); // Start
                break;
            }
          }
        });

        prevButtonsByIndexRef.current.set(gp.index, buttons);
      }

      frameRef.current = requestAnimationFrame(loop);
    };

    frameRef.current = requestAnimationFrame(loop);

    return () => {
      if (frameRef.current) cancelAnimationFrame(frameRef.current);
    };
  }, [dispatchKey, setGamepadActive]);
}

import { useCallback, useEffect, useLayoutEffect, useRef } from "react"
import { ControllerType } from "../interfaces"
import { useAppContext } from "../context"
import classNames from "classnames";
import { ROOT_FOCUS_KEY, SpatialNavigation, pause, resume } from "@noriginmedia/norigin-spatial-navigation";

const DEADZONE = 0.5
const MOVE_REPEAT_DELAY = 180

const isWindowActiveAndFocused = () => (
    typeof document !== "undefined" &&
    document.visibilityState === "visible" &&
    document.hasFocus()
);

export const getButtonA = (controller: ControllerType, className?: string) => {
    switch (controller) {
        case "generic":
        case "xbox":
            return <img src="/gamepads/xbox/a.png" className={classNames("gamepad-controller-button", className)} alt="A" />
        case "dualsense":
            return <img src="/gamepads/dualsense/cross.png" className={classNames("gamepad-controller-button", className)} alt="Cross" />
        case "dualshock":
            return <img src="/gamepads/dualshock/cross.png" className={classNames("gamepad-controller-button", className)} alt="Cross" />
        case "nintendo":
            return <img src="/gamepads/nintendo/b.png" className={classNames("gamepad-controller-button", className)} alt="B" />
        default:
            break;
    }
}

export const getButtonDPadX = (controller: ControllerType, className?: string) => {
    switch (controller) {
        case "generic":
        case "xbox":
            return <img src="/gamepads/xbox/dpad-x.png" className={classNames("gamepad-controller-button", className)} alt="D-pad horizontal" />
        case "dualsense":
            return <img src="/gamepads/dualsense/dpad-x.png" className={classNames("gamepad-controller-button", className)} alt="D-pad horizontal" />
        case "dualshock":
            return <img src="/gamepads/dualshock/dpad-x.png" className={classNames("gamepad-controller-button", className)} alt="D-pad horizontal" />
        case "nintendo":
            return <img src="/gamepads/nintendo/dpad-x.png" className={classNames("gamepad-controller-button", className)} alt="D-pad horizontal" />
        default:
            break;
    }
}

export const getButtonDPadY = (controller: ControllerType, className?: string) => {
    switch (controller) {
        case "generic":
        case "xbox":
            return <img src="/gamepads/xbox/dpad-y.png" className={classNames("gamepad-controller-button", className)} alt="D-pad vertical" />
        case "dualsense":
            return <img src="/gamepads/dualsense/dpad-y.png" className={classNames("gamepad-controller-button", className)} alt="D-pad vertical" />
        case "dualshock":
            return <img src="/gamepads/dualshock/dpad-y.png" className={classNames("gamepad-controller-button", className)} alt="D-pad vertical" />
        case "nintendo":
            return <img src="/gamepads/nintendo/dpad-y.png" className={classNames("gamepad-controller-button", className)} alt="D-pad vertical" />
        default:
            break;
    }
}

type InputMode = "pointer" | "spatial";

export function useSpatialNavigation() {
    const modeRef = useRef<InputMode>(null);
    const frame = useRef<number>()
    const lastMove = useRef(0)
    const prevButtons = useRef<boolean[]>([])
    const isWindowActiveRef = useRef(isWindowActiveAndFocused())

    const { gamepad, setGamepad } = useAppContext();
    const gamepadRef = useRef(gamepad);

    useEffect(() => {
        gamepadRef.current = gamepad;
    }, [gamepad]);

    const detectControllerType = useCallback((gamepad: Gamepad): ControllerType => {
        const id = gamepad.id.toLowerCase();

        if (id.includes("xbox") || id.includes("045e")) return "xbox"

        if (id.includes("dualshock") || id.includes("054c") && id.includes("ds4")) {
            return "dualshock"
        }

        if (id.includes("dualsense") || id.includes("054c") && id.includes("ps5")) {
            return "dualsense"
        }

        if (id.includes("nintendo") || id.includes("switch") || id.includes("057e"))
            return "nintendo"

        return "generic"
    }, []);

    const setGamepadActive = useCallback((nextGamepad: Gamepad | null) => {
        if (nextGamepad) {
            setGamepad({
                active: true,
                type: detectControllerType(nextGamepad),
            })
        } else {
            setGamepad({
                active: false,
                type: null,
            })
        }
    }, [detectControllerType, setGamepad]);

    const dispatchKey = useCallback((gp: Gamepad, key: string) => {
        const down = new KeyboardEvent("keydown", {
            key,
            code: key,
            bubbles: true
        });

        const up = new KeyboardEvent("keyup", {
            key,
            code: key,
            bubbles: true
        });

        document.dispatchEvent(down);
        document.dispatchEvent(up);

        const currentGamepad = gamepadRef.current;

        if (!currentGamepad.active || (currentGamepad.active && detectControllerType(gp) !== currentGamepad.type)) {
            setGamepadActive(gp);
        }
    }, [detectControllerType, setGamepadActive]);

    const setPointerMode = () => {
        if (modeRef.current === "pointer") return;

        console.log("MODE: Pointer");

        modeRef.current = "pointer";

        if (gamepadRef.current.active) {
            SpatialNavigation.setCurrentFocusedKey(ROOT_FOCUS_KEY, {});
        }
        pause();
    };

    const setSpatialMode = () => {
        if (!isWindowActiveRef.current) {
            pause();
            return;
        }

        if (modeRef.current === "spatial") return;

        console.log("MODE: Spatial");

        modeRef.current = "spatial";

        resume();
    };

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
        }

        window.addEventListener("mousemove", handleMouseMove)

        return () => {
            window.removeEventListener("mousemove", handleMouseMove)
        }
    }, [gamepad.active]);

    useEffect(() => {
        const onMouseMove = () => {
            if (!isWindowActiveRef.current) return;

            setPointerMode();
        };

        const onKeyDown = (e: KeyboardEvent) => {
            if (!isWindowActiveRef.current) return;

            const spatialKeys = [
                "ArrowUp",
                "ArrowDown",
                "ArrowLeft",
                "ArrowRight",
                "Enter"
            ];

            if (spatialKeys.includes(e.key)) {
                setSpatialMode();
            }
        };

        window.addEventListener("mousemove", onMouseMove);
        window.addEventListener("keydown", onKeyDown);

        return () => {
            window.removeEventListener("mousemove", onMouseMove);
            window.removeEventListener("keydown", onKeyDown);
        };
    }, []);

    useLayoutEffect(() => {
        const loop = () => {
            if (!isWindowActiveRef.current) {
                prevButtons.current = [];
                frame.current = requestAnimationFrame(loop)
                return
            }

            const gamepads = navigator.getGamepads()

            if (!gamepads) {
                frame.current = requestAnimationFrame(loop)
                return
            }

            const gp = gamepads[0]

            if (!gp) {
                frame.current = requestAnimationFrame(loop)
                return
            }

            const now = Date.now()

            const axisX = gp.axes[0] ?? 0
            const axisY = gp.axes[1] ?? 0

            const dpadUp = gp.buttons[12]?.pressed
            const dpadDown = gp.buttons[13]?.pressed
            const dpadLeft = gp.buttons[14]?.pressed
            const dpadRight = gp.buttons[15]?.pressed

            if (now - lastMove.current > MOVE_REPEAT_DELAY) {
                if (axisX > DEADZONE || dpadRight) {
                    dispatchKey(gp, "ArrowRight")
                    lastMove.current = now
                } else if (axisX < -DEADZONE || dpadLeft) {
                    dispatchKey(gp, "ArrowLeft")
                    lastMove.current = now
                } else if (axisY > DEADZONE || dpadDown) {
                    dispatchKey(gp, "ArrowDown")
                    lastMove.current = now
                } else if (axisY < -DEADZONE || dpadUp) {
                    dispatchKey(gp, "ArrowUp")
                    lastMove.current = now
                }
            }

            const buttons = gp.buttons.map(b => b.pressed)

            buttons.forEach((pressed, index) => {
                const wasPressed = prevButtons.current[index]

                if (pressed && !wasPressed) {
                    console.log("pressed", index);
                    switch (index) {
                        case 0:
                            dispatchKey(gp, "Enter") // A / Cross
                            break
                        case 1:
                            dispatchKey(gp, "Escape") // B / Circle
                            break
                        case 2:
                            dispatchKey(gp, " ") // X / Square
                            break
                        case 3:
                            dispatchKey(gp, "Tab") // Y / Triangle
                            break
                        case 9:
                            dispatchKey(gp, "Enter") // Start
                            break
                    }
                }
            })

            prevButtons.current = buttons

            frame.current = requestAnimationFrame(loop)
        }

        frame.current = requestAnimationFrame(loop)

        return () => {
            if (frame.current) cancelAnimationFrame(frame.current)
        }
    }, [])
}

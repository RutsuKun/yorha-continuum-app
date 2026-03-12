import { useEffect, useRef } from "react"

const DEADZONE = 0.5
const MOVE_REPEAT_DELAY = 180

function dispatchKey(key: string) {
    const down = new KeyboardEvent("keydown", {
        key,
        code: key,
        bubbles: true
    })

    const up = new KeyboardEvent("keyup", {
        key,
        code: key,
        bubbles: true
    })

    document.dispatchEvent(down)
    document.dispatchEvent(up)
}

export function useGamepadSpatialNavigation() {
    const frame = useRef<number>()
    const lastMove = useRef(0)
    const prevButtons = useRef<boolean[]>([])

    useEffect(() => {
        const loop = () => {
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
                    dispatchKey("ArrowRight")
                    lastMove.current = now
                } else if (axisX < -DEADZONE || dpadLeft) {
                    dispatchKey("ArrowLeft")
                    lastMove.current = now
                } else if (axisY > DEADZONE || dpadDown) {
                    dispatchKey("ArrowDown")
                    lastMove.current = now
                } else if (axisY < -DEADZONE || dpadUp) {
                    dispatchKey("ArrowUp")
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
                            dispatchKey("Enter") // A / Cross
                            break
                        case 1:
                            dispatchKey("Escape") // B / Circle
                            break
                        case 2:
                            dispatchKey(" ") // X / Square
                            break
                        case 3:
                            dispatchKey("Tab") // Y / Triangle
                            break
                        case 9:
                            dispatchKey("Enter") // Start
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
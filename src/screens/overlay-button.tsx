import icon from './../assets/overlay-icon.png';
import { PhysicalPosition, PhysicalSize } from '@tauri-apps/api/window';
import { useEffect } from 'react';
import { window as tauriWindow } from '@tauri-apps/api';

export default function ScreenOverlayButton() {
    const showOverlay = async () => {
        console.log('showOverlay', tauriWindow.getAll());
        const overlay = tauriWindow.getAll().find((w) => w.label === "overlay");
        const currentButton = tauriWindow.getAll().find((w) => w.label === "overlay-button");

        await currentButton.minimize();

        await overlay.setSize(new PhysicalSize(window.screen.width, window.screen.height));
        await overlay.setPosition(new PhysicalPosition(0, 0));

        setTimeout(() => {
            overlay.show();
        }, 300);
    }

    useEffect(() => {
        const onContextMenu = (event: MouseEvent) => {
            event.preventDefault()
        }

        if (import.meta.env.PROD) {
            document.addEventListener('contextmenu', onContextMenu);
        }

        return () => {
            if (!import.meta.env.PROD) {
                return;
            }

            document.removeEventListener('contextmenu', onContextMenu);
        }
    }, []);


    return (
        <div className="flex flex-col justify-between items-center w-[55px] h-[75px] overflow-hidden">
            <button
                data-tauri-drag-region
                style={{
                    background: `url(${icon})`,
                    backgroundSize: "cover"
                }}
                className='rounded-lg min-w-[55px] min-h-[55px] cursor-pointer outline-none'
                onClick={showOverlay}
            >

            </button>

            <span className="flex justify-center items-center bg-dark rounded-md w-full h-[16px] font-bold text-[0.65rem] text-center text-nier-light pointer-events-none">SHIFT + O</span>
        </div>
    )
}
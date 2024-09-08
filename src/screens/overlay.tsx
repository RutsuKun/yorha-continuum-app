import ScreenMain from './main';
import { Button } from '@nextui-org/react';
import { IconX } from '@tabler/icons-react';
import { window as tauriWindow } from '@tauri-apps/api';
import { useEffect } from 'react';

export default function ScreenOverlay() {

    const hideOverlay = async () => {
        console.log('showOverlay');
        const overlayButton = tauriWindow.getAll().find((w) => w.label === "overlay-button");
        const overlay = tauriWindow.getAll().find((w) => w.label === "overlay");

        await overlay.hide();
        await overlayButton.unminimize();
    }

    const onKeyUp = (event: KeyboardEvent) => {
        if(event.key === "Escape") {
            hideOverlay();
        }
    }

    useEffect(() => {
        const onContextMenu = (event: MouseEvent) => {
            event.preventDefault()
        }

        if (import.meta.env.PROD) {
            document.addEventListener('contextmenu', onContextMenu);
        }

        window.addEventListener('keyup', onKeyUp);

        return () => {
            if (import.meta.env.PROD) {
                document.removeEventListener('contextmenu', onContextMenu);
            }

            window.removeEventListener('keyup', onKeyUp);
        }
    }, []);

    return (
        <div className="relative w-screen h-screen overlay-background">
            <div className="flex items-center gap-2">
                <Button
                    variant="bordered"
                    radius="full"
                    className="border-white shadow-black shadow-sm text-white"
                    isIconOnly
                    onClick={hideOverlay}
                >
                    <IconX />
                </Button>

                <div className="flex flex-col">
                    <span className="font-bold text-md">Back to game</span>
                    <span className="text-xs">SHIFT + O / ESC</span>
                </div>
            </div>

            <div className="top-[50%] left-[50%] fixed bg-white rounded-lg w-[900px] h-[500px] overflow-hidden" style={{ 'transform': 'translate(-50%, -50%)' }}>
                <ScreenMain isOverlay />
            </div>

        </div>
    )
}
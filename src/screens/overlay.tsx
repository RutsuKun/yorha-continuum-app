import ScreenMain from './main';
import { Button } from '@nextui-org/react';
import { IconX } from '@tabler/icons-react';
import { window as tauriWindow } from '@tauri-apps/api';

export default function ScreenOverlay() {

    const hideOverlay = () => {
        console.log('showOverlay');
        const overlayButtonWindow = tauriWindow.getAll().find((w) => w.label === "overlay-button");
        const currentWindow = tauriWindow.getCurrent();

        // currentWindow.minimize();
        currentWindow.hide();

        overlayButtonWindow.unminimize();
    }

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
                    <span className="text-xs">SHIFT + O</span>
                </div>
            </div>

            <div className="top-[50%] left-[50%] fixed bg-white rounded-lg w-[900px] h-[500px] overflow-hidden" style={{ 'transform': 'translate(-50%, -50%)' }}>
                <ScreenMain isOverlay />
            </div>

        </div>
    )
}
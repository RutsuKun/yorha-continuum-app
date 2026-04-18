import { useEffect } from 'react';
import classNames from 'classnames';

export default function OverlayButtonScreen() {
    // const [activeGame, setActiveGame] = useState<GameType>(null);

    // const showOverlay = async () => {

    //     const overlay = tauriWindow.getAll().find((w) => w.label === "overlay");
    //     const currentButton = tauriWindow.getAll().find((w) => w.label === "overlay-button");

    //     const monitor = await currentMonitor();

    //     await currentButton.minimize();

    //     await overlay.setSize(new PhysicalSize(monitor.size.width, monitor.size.height));
    //     await overlay.setPosition(new PhysicalPosition(0, 0));

    //     setTimeout(async () => {
    //         await overlay.show();
    //         await overlay.setFocus();
    //     }, 100);
    // }

    // const init = async () => {
    //     const currentButton = webviewWindow.getCurrentWebviewWindow();
    //     const title = await currentButton.title();

    //     // const game = title.replace(" ", "").split("|")[1];

    //     // setActiveGame(game.trim() as any);
    // }


    useEffect(() => {

        // init();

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
        <div className={classNames("flex flex-col justify-between items-center w-[55px] h-[75px] overflow-hidden")}>
            {
                import.meta.env.DEV ? (
                    <button
                        data-tauri-drag-region
                        // style={activeGame ? {
                        //     background: `url(${logo[activeGame]})`,
                        //     backgroundSize: "cover"
                        // } : {}}
                        className='rounded-lg min-w-[55px] min-h-[55px] cursor-pointer outline-none'
                    // onClick={showOverlay}
                    >

                    </button>
                ) : (
                    <button
                        // style={activeGame ? {
                        //     background: `url(${logo[activeGame]})`,
                        //     backgroundSize: "cover"
                        // } : {}}
                        className='rounded-lg min-w-[55px] min-h-[55px] cursor-pointer outline-none'
                    // onClick={showOverlay}
                    >

                    </button>
                )
            }

            <span className="flex justify-center items-center bg-dark rounded-md w-full h-[16px] font-bold text-[0.65rem] text-center text-nier-light pointer-events-none">Insert</span>
        </div>
    )
}
import ScreenMain from './main';
import { Button, Select, SelectItem, Table, TableBody, TableCell, TableColumn, TableHeader, TableRow } from '@nextui-org/react';
import { IconArrowRight, IconArrowRightCircle, IconCircleArrowRightFilled, IconCirclePlusFilled, IconX } from '@tabler/icons-react';
import { window as tauriWindow } from '@tauri-apps/api';
import { useEffect, useState } from 'react';
import { GameType } from '../interfaces';
import classNames from 'classnames';

export default function ScreenOverlay() {
    const [activeGame, setActiveGame] = useState<GameType>(null);

    const hideOverlay = async () => {
        console.log('showOverlay');
        const overlayButton = tauriWindow.getAll().find((w) => w.label === "overlay-button");
        const overlay = tauriWindow.getAll().find((w) => w.label === "overlay");

        await overlay.hide();
        await overlayButton.unminimize();
    }

    const onKeyUp = (event: KeyboardEvent) => {
        if (event.key === "Escape") {
            hideOverlay();
        }
    }

    const init = async () => {
        const currentButton = tauriWindow.getAll().find((w) => w.label === "overlay-button");
        const title = await currentButton.title();

        const game = title.replace(" ", "").split("|")[1];

        setActiveGame(game.trim() as any);
    }

    useEffect(() => {

        init();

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
        <div className={classNames("relative w-screen h-screen overlay-background", activeGame)}>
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

            <div
                className="top-[50%] left-[50%] fixed flex gap-3 rounded-lg w-[900px] h-[500px] overflow-hidden"
                style={{
                    transform: 'translate(-50%, -50%)'
                }}
            >
                <div className='flex flex-col rounded-lg w-[250px] overflow-hidden' style={{ background: 'rgb(78, 75, 66)', }}>
                    <div className='flex justify-center items-center p-2 font-bold text-[#4E4B42]' style={{ background: 'rgb(205, 200, 176)' }}>
                        Equipment
                    </div>

                    <div className='flex flex-col gap-2 p-2'>
                        <Select
                            label="Character"
                            className="max-w-xs"
                            size='sm'
                        >
                            <SelectItem key={'2B'}>
                                2B
                            </SelectItem>
                            <SelectItem key={'A2'}>
                                A2
                            </SelectItem>
                            <SelectItem key={'9S'}>
                                9S
                            </SelectItem>
                        </Select>

                        <Select
                            label="Weapon No. 1"
                            className="max-w-xs"
                            size='sm'
                        >
                            <SelectItem key={'Beastlord'}>
                                Beastlord
                            </SelectItem>
                        </Select>

                        <Select
                            label="Weapon No. 2"
                            className="max-w-xs"
                            size='sm'
                        >
                            <SelectItem key={'Iron Pipe'}>
                                Iron Pipe
                            </SelectItem>
                        </Select>

                        <Select
                            label="Weapon No. 3"
                            className="max-w-xs"
                            size='sm'
                        >
                            <SelectItem key={'Type 40 Lance'}>
                                Type 40 Lance
                            </SelectItem>
                        </Select>

                        <Select
                            label="Weapon No. 4"
                            className="max-w-xs"
                            size='sm'
                        >
                            <SelectItem key={'Machine Axe'}>
                                Machine Axe
                            </SelectItem>
                        </Select>

                        <Select
                            label="Pod program"
                            className="max-w-xs"
                            size='sm'
                        >
                            <SelectItem key={'Hammer'}>
                                Hammer
                            </SelectItem>
                        </Select>
                    </div>
                </div>

                <div className='flex flex-col rounded-lg w-[500px] overflow-hidden' style={{ background: 'rgb(78, 75, 66)', }}>
                    <div className='flex justify-between items-center p-2 font-bold text-[#4E4B42]' style={{ background: 'rgb(205, 200, 176)' }}>
                        Lobbies

                        <Button
                            size='sm'
                            className="!py-0 h-5 active tab-button"
                            radius="sm"
                        >
                            Create
                            <IconCirclePlusFilled size={16} />
                        </Button>
                    </div>

                    <Table aria-label="Example static collection table" classNames={{ base: "p-2", th: "bg-light text-dark" }} removeWrapper>
                        <TableHeader>
                            <TableColumn>Lobby</TableColumn>
                            <TableColumn>Players</TableColumn>
                            <TableColumn>Ping</TableColumn>
                            <TableColumn>&nbsp;</TableColumn>
                        </TableHeader>
                        <TableBody>
                            <TableRow key="1">
                                <TableCell>Lobby 1</TableCell>
                                <TableCell>0/4</TableCell>
                                <TableCell>15ms</TableCell>
                                <TableCell className='flex justify-end'>
                                    <Button
                                        size='sm'
                                        className="tab-button"
                                        radius="sm"
                                    >
                                        Join
                                        <IconCircleArrowRightFilled size={16} />
                                    </Button>
                                </TableCell>
                            </TableRow>
                            <TableRow key="2">
                                <TableCell>Lobby 2</TableCell>
                                <TableCell>1/4</TableCell>
                                <TableCell>20ms</TableCell>
                                <TableCell className='flex justify-end'>
                                    <Button
                                        size='sm'
                                        className="tab-button"
                                        radius="sm"
                                        variant='solid'
                                    >
                                        Join
                                        <IconCircleArrowRightFilled size={16} />
                                    </Button>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </div>
            </div>

        </div>
    )
}
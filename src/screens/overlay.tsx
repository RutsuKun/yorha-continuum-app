// import { gamepadsPolyfill } from "./../services/gamepads";
import { Avatar, Button, Card, Checkbox, Input, Modal, ModalBody, ModalContent, Select, SelectItem, Table, TableBody, TableCell, TableColumn, TableHeader, TableRow, useDisclosure } from '@nextui-org/react';
import { IconCircleArrowRightFilled, IconCirclePlusFilled, IconCoffin, IconDeviceGamepad2, IconLogout, IconPlayerPlay, IconRefresh, IconTrophy, IconX } from '@tabler/icons-react';
import { invoke, window as tauriWindow } from '@tauri-apps/api';
import { useEffect, useLayoutEffect, useMemo, useState } from 'react';
import { Character, GameType, Loadout, LobbiesState, Lobby, LobbySettings, Player, PlayerInfo, PodProgram, SessionState, Weapon } from '../interfaces';
import classNames from 'classnames';
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import { IdTokenClaims, useLogto } from '@logto/react';
import { useForm, Controller } from "react-hook-form";

// gamepadsPolyfill();

export default function OverlayScreen() {
    const [activeGame, setActiveGame] = useState<GameType>(null);

    const { isAuthenticated, getIdTokenClaims } = useLogto();
    const [, setUser] = useState<IdTokenClaims>();


    const [sessionState, setSessionState] = useState<SessionState>();
    const [players, setPlayers] = useState<Player[]>([]);
    const [lobbies, setLobbies] = useState<Lobby[]>([]);
    const [localPlayer, setLocalPlayer] = useState<Player>(null);
    const [currentLobby, setCurrentLobby] = useState<Lobby>(null);
    const [winnerState, setWinnerState] = useState<{ winner_id: number }>(null);

    const [UnlistenShowOverlay, setUnlistenShowOverlay] = useState<UnlistenFn>();
    const [UnlistenGetPlayerInfo, setUnlistenGetPlayerInfo] = useState<UnlistenFn>();
    const [UnlistenSetLobbiesState, setUnlistenSetLobbiesState] = useState<UnlistenFn>();
    const [UnlistenControllerAction, setUnlistenControllerAction] = useState<UnlistenFn>();

    const { isOpen, onOpen, onOpenChange, onClose } = useDisclosure();

    const {
        control: loadoutControl,
        reset: loadoutReset,
        setValue: setLoadoutValue,
        watch: loadoutWatch,
        formState: {
            dirtyFields: loadoutDirtyFields,
            isDirty: loadoutIsDirty
        }
    } = useForm<Loadout>();

    const {
        control: settingsControl,
        reset: settingsReset,
        setValue: setSettingsValue,
        watch: settingsWatch,
        formState: {
            dirtyFields: settingsDirtyFields,
            isDirty: settingsIsDirty
        }
    } = useForm<LobbySettings>();

    const hideOverlay = async () => {
        console.log('hideOverlay');
        const overlayButton = tauriWindow.getAll().find((w) => w.label === "overlay-button");
        const overlay = tauriWindow.getAll().find((w) => w.label === "overlay");

        await overlay.hide();
        await overlayButton.unminimize();
    }

    const showOverlay = async () => {
        console.log('showOverlay');
        const overlayButton = tauriWindow.getAll().find((w) => w.label === "overlay-button");
        const overlay = tauriWindow.getAll().find((w) => w.label === "overlay");

        await overlay.show();
        await overlayButton.minimize();
    }

    const getSessionState = useMemo(() => {
        if (!sessionState) {
            return null
        }

        if (typeof sessionState === "object") {
            // @ts-ignore
            const countdown: number = sessionState["Countdown"];

            return `Countdown: ${countdown}`
        }

        return sessionState;
    }, [sessionState]);

    useLayoutEffect(() => {
        if (sessionState && (sessionState === SessionState.Load || sessionState === SessionState.WaitReady || sessionState === SessionState.Ready || sessionState === SessionState.Playing)) {
            hideOverlay();
        }
    }, [sessionState]);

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

    const sendPlayerInfo = (user: IdTokenClaims) => {
        invoke("ipc_send_command", {
            command: {
                UpdatePlayerInfo: {
                    id: user ? user.sub : null,
                    name: user ? user.name ? user.name : user.username : null,
                    avatar: user ? user.picture : null,
                    country: null
                } as PlayerInfo
            }
        })
    }

    const updateLoadout = (loadout: Loadout) => {
        invoke("ipc_send_command", {
            command: {
                UpdateLoadout: loadout
            }
        })
    }

    const updateLobbySettings = (settings: LobbySettings) => {
        invoke("ipc_send_command", {
            command: {
                UpdateLobbySettings: settings
            }
        })
    }

    const createLobby = () => {
        invoke("ipc_send_command", {
            command: "CreateLobby"
        })
    }

    const joinLobby = (uid: number) => {
        invoke("ipc_send_command", {
            command: {
                JoinLobby: uid
            }
        })
    }

    const startGame = () => {
        invoke("ipc_send_command", {
            command: "StartGame"
        })
    }

    const startPracticeMode = () => {
        invoke("ipc_send_command", {
            command: "StartPracticeMode"
        })
    }

    const leaveLobby = () => {
        invoke("ipc_send_command", {
            command: "LeaveLobby"
        })
    }

    const subscribeControllerAction = async () => {
        const unlisten = await listen<{ button: "A" | "B" | "X" | "Y" | "DOWN" | "UP" | "LEFT" | "RIGHT" }>("controller-action", (event) => {
            const button = event.payload.button;
            console.log("[CONTROLLER ACTION] button: ", button);

            if (button === "UP") {
                showOverlay();
            }

            if (button === "DOWN") {
                window.dispatchEvent(new KeyboardEvent("keyup", {
                    key: "Escape"
                }));
            }

        });

        // window.addEventListener("keydown", (event) => console.log(event.type));

        setUnlistenControllerAction(() => unlisten);
    }

    const subscribeGetPlayerInfo = async (user: IdTokenClaims) => {
        const unlisten = await listen("GetPlayerInfo", () => {
            sendPlayerInfo(user);
        });

        setUnlistenGetPlayerInfo(() => unlisten);
    }

    const subscribeShowOverlay = async () => {
        const unlisten = await listen<{ winner_id: number }>("ShowOverlay", (event) => {

            console.log("ShowOverlay", event);


            showOverlay();

            if (event.payload.winner_id !== null) {
                setWinnerState({
                    winner_id: event.payload.winner_id
                });

                onOpen();

                setTimeout(() => {
                    onClose();
                }, 2500);
            }

        });

        setUnlistenShowOverlay(() => unlisten);
    }

    const subscribeSetLobbiesState = async () => {
        const unlisten = await listen<LobbiesState>("SetLobbiesState", (event) => {
            console.log("SetLobbiesState event: ", event.payload);
            const loadout = event.payload.loadout;
            const session_state = event.payload.session_state;
            const players = event.payload.players;
            const lobbies = event.payload.lobbies;
            const local_player = event.payload.local_player;
            const current_lobby = event.payload.current_lobby;

            if (current_lobby) {
                const { settings: {
                    input_delay,
                    arena,
                    allow_podprograms,
                    allow_shooting,
                    pods_enabled,
                    pvp,
                    health,
                    timescale,
                    xp,
                    iframe_cap_in_frames,
                    target_fps
                } } = current_lobby;
                settingsReset();
                setSettingsValue("input_delay", input_delay, { shouldDirty: false });
                setSettingsValue("arena", arena, { shouldDirty: false });
                setSettingsValue("allow_podprograms", allow_podprograms, { shouldDirty: false });
                setSettingsValue("allow_shooting", allow_shooting, { shouldDirty: false });
                setSettingsValue("pods_enabled", pods_enabled, { shouldDirty: false });
                setSettingsValue("pvp", pvp, { shouldDirty: false });
                setSettingsValue("health", health, { shouldDirty: false });
                setSettingsValue("timescale", timescale, { shouldDirty: false });
                setSettingsValue("xp", xp, { shouldDirty: false });
                setSettingsValue("iframe_cap_in_frames", iframe_cap_in_frames, { shouldDirty: false });
                setSettingsValue("target_fps", target_fps, { shouldDirty: false });
            }

            if (loadout) {
                loadoutReset();
                setLoadoutValue("plobj_id", loadout.plobj_id, { shouldDirty: false });
                setLoadoutValue("podprogram", loadout.podprogram, { shouldDirty: false });
                setLoadoutValue("wp1", loadout.wp1, { shouldDirty: false });
                setLoadoutValue("wp2", loadout.wp2, { shouldDirty: false });
                setLoadoutValue("wp3", loadout.wp3, { shouldDirty: false });
                setLoadoutValue("wp4", loadout.wp4, { shouldDirty: false });
            }

            setSessionState(() => session_state);
            setPlayers(() => players);
            setLobbies(() => lobbies);
            setLocalPlayer((localPlayer) => localPlayer && import.meta.env.DEV ? localPlayer : local_player);
            setCurrentLobby(() => current_lobby);
        });

        setUnlistenSetLobbiesState(() => unlisten);
    }

    useEffect(() => {

        init();

        subscribeControllerAction()
        subscribeShowOverlay();
        subscribeSetLobbiesState();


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

            if (UnlistenControllerAction) {
                UnlistenControllerAction();
            }

            if (UnlistenShowOverlay) {
                UnlistenShowOverlay();
            }

            if (UnlistenSetLobbiesState) {
                UnlistenSetLobbiesState();
            }
        }
    }, []);

    useEffect(() => {

        (async () => {
            if (isAuthenticated) {
                const claims = await getIdTokenClaims();
                setUser(claims);
                subscribeGetPlayerInfo(claims);
                sendPlayerInfo(claims);
            }
        })();

        return () => {
            if (UnlistenGetPlayerInfo) {
                UnlistenGetPlayerInfo();
            }
        }
    }, [getIdTokenClaims, isAuthenticated]);

    useEffect(() => {
        if (loadoutIsDirty && Object.keys(loadoutDirtyFields).length) {
            updateLoadout(loadoutWatch());
        }
    }, [loadoutWatch()]);

    useEffect(() => {
        if (settingsIsDirty && Object.keys(settingsDirtyFields).length) {
            updateLobbySettings(settingsWatch());
        }
    }, [settingsWatch()]);

    const pings = Array.from({ length: 30 }).map((_, index) => ({
        key: index,
        value: index === 0 ? "<0ms" : `<${index * 33}ms`
    }))

    const getPlayerSuffix = (player: Player) => {
        if (player.port_open && player.supports_p2p) {
            return "(OM)";
        }

        if (player.port_open) {
            return "(O)"
        }

        if (player.supports_p2p) {
            return "(M)"
        }

        return "(S)";
    }

    const currentLobbyHasEnoughPlayers = useMemo(() => {
        if (import.meta.env.DEV) {
            return true
        }

        if (sessionState === SessionState.Init) {
            return currentLobby.players.length > 1
        }

        return true;

    }, [currentLobby]);

    let isProd = import.meta.env.PROD;

    return (
        <div className={classNames("w-screen h-screen overlay-background overflow-hidden fixed top-0 left-0", activeGame)}>

            <Modal
                className={"nier-automata"}
                classNames={{ base: "modal" }}
                isOpen={isOpen}
                onOpenChange={onOpenChange}
                scrollBehavior="inside"
                hideCloseButton
                isDismissable={false}
            >
                <ModalContent>
                    {() => (
                        <>
                            <ModalBody className="p-4 pt-2">
                                <div className="flex flex-col justify-center items-center gap-5 min-h-[150px] text-center">
                                    {winnerState && winnerState.winner_id === localPlayer.session_id ? <IconTrophy size={40} /> : <IconCoffin size={40} />}
                                    {winnerState && winnerState.winner_id === localPlayer.session_id ? "You won the match, congratulations" : "You lost the match, maybe next time"}
                                </div>
                            </ModalBody>
                        </>
                    )}
                </ModalContent>
            </Modal>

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
                    <span className="text-xs">Insert / ESC</span>
                </div>
            </div>

            <div
                className="top-[50%] left-[50%] fixed flex gap-3 rounded-lg w-auto h-auto overflow-hidden"
                style={{
                    transform: 'translate(-50%, -50%)'
                }}
            >
                <div className='flex flex-col rounded-lg w-[250px] overflow-hidden' style={{ background: 'rgb(78, 75, 66)', }}>
                    <div className='flex justify-center items-center p-2 font-bold text-[#4E4B42]' style={{ background: 'rgb(205, 200, 176)' }}>
                        Equipment
                    </div>

                    <div className='flex flex-col gap-2 p-2'>

                        <Controller
                            control={loadoutControl}
                            name='plobj_id'
                            render={({ field }) => (
                                <Select
                                    label="Character"
                                    className="max-w-xs"
                                    size='sm'
                                    selectedKeys={field.value ? [String(field.value)] : []}
                                    onChange={(e) => setLoadoutValue("plobj_id", e.target.value as keyof typeof Character, { shouldDirty: true })}
                                >
                                    {
                                        Object.keys(Character).map((p) => (
                                            <SelectItem key={p} value={p}>
                                                { /** @ts-ignore */}
                                                {Character[p]}
                                            </SelectItem>
                                        ))
                                    }
                                </Select>
                            )}
                        />

                        <Controller
                            control={loadoutControl}
                            name='wp1'
                            render={({ field }) => (
                                <Select
                                    label="Weapon No. 1"
                                    className="max-w-xs"
                                    size='sm'
                                    selectedKeys={field.value ? [String(field.value)] : []}
                                    onChange={(e) => setLoadoutValue("wp1", e.target.value as keyof typeof Weapon, { shouldDirty: true })}
                                >
                                    {
                                        Object.keys(Weapon).map((p) => (
                                            <SelectItem key={p} value={p}>
                                                { /** @ts-ignore */}
                                                {Weapon[p]}
                                            </SelectItem>
                                        ))
                                    }
                                </Select>
                            )}
                        />

                        <Controller
                            control={loadoutControl}
                            name='wp2'
                            render={({ field }) => (
                                <Select
                                    label="Weapon No. 2"
                                    className="max-w-xs"
                                    size='sm'
                                    selectedKeys={field.value ? [String(field.value)] : []}
                                    onChange={(e) => setLoadoutValue("wp2", e.target.value as keyof typeof Weapon, { shouldDirty: true })}
                                >
                                    {
                                        Object.keys(Weapon).map((p) => (
                                            <SelectItem key={p} value={p}>
                                                { /** @ts-ignore */}
                                                {Weapon[p]}
                                            </SelectItem>
                                        ))
                                    }
                                </Select>
                            )}
                        />

                        <Controller
                            control={loadoutControl}
                            name='wp3'
                            render={({ field }) => (
                                <Select
                                    label="Weapon No. 3"
                                    className="max-w-xs"
                                    size='sm'
                                    selectedKeys={field.value ? [String(field.value)] : []}
                                    onChange={(e) => setLoadoutValue("wp3", e.target.value as keyof typeof Weapon, { shouldDirty: true })}
                                >
                                    {
                                        Object.keys(Weapon).map((p) => (
                                            <SelectItem key={p} value={p}>
                                                { /** @ts-ignore */}
                                                {Weapon[p]}
                                            </SelectItem>
                                        ))
                                    }
                                </Select>
                            )}
                        />

                        <Controller
                            control={loadoutControl}
                            name='wp4'
                            render={({ field }) => (
                                <Select
                                    label="Weapon No. 4"
                                    className="max-w-xs"
                                    size='sm'
                                    selectedKeys={field.value ? [String(field.value)] : []}
                                    onChange={(e) => setLoadoutValue("wp4", e.target.value as keyof typeof Weapon, { shouldDirty: true })}
                                >
                                    {
                                        Object.keys(Weapon).map((p) => (
                                            <SelectItem key={p} value={p}>
                                                { /** @ts-ignore */}
                                                {Weapon[p]}
                                            </SelectItem>
                                        ))
                                    }
                                </Select>
                            )}
                        />

                        <Controller
                            control={loadoutControl}
                            name='podprogram'
                            render={({ field }) => (
                                <Select
                                    label="Pod Program"
                                    className="max-w-xs"
                                    size='sm'
                                    selectedKeys={field.value ? [String(field.value)] : []}
                                    onChange={(e) => setLoadoutValue("podprogram", e.target.value as keyof typeof PodProgram, { shouldDirty: true })}
                                >
                                    {
                                        Object.keys(PodProgram).map((p) => (
                                            <SelectItem key={p} value={p}>
                                                { /** @ts-ignore */}
                                                {PodProgram[p]}
                                            </SelectItem>
                                        ))
                                    }
                                </Select>
                            )}
                        />
                    </div>
                </div>

                {
                    !currentLobby ? (
                        <div className='flex flex-col rounded-lg w-[250px] overflow-hidden' style={{ background: 'rgb(78, 75, 66)', }}>
                            <div className='flex justify-center items-center p-2 font-bold text-[#4E4B42]' style={{ background: 'rgb(205, 200, 176)' }}>
                                Players
                            </div>

                            <div className='flex flex-col gap-1 p-2'>
                                {
                                    players.map((player) => (
                                        <Card className='p-2 flex flex-row items-center gap-2 font-bold' radius='sm'>
                                            <Avatar showFallback size='sm' src={player.player_info.avatar} />
                                            {player.player_info.name} {getPlayerSuffix(player)}
                                            {player.session_id === localPlayer.session_id ? <span className='text-xs'>(you)</span> : null}
                                        </Card>
                                    ))
                                }
                            </div>
                        </div>
                    ) : null
                }

                {
                    !currentLobby ? (
                        <div className='flex flex-col rounded-lg w-[500px] overflow-hidden' style={{ background: 'rgb(78, 75, 66)', }}>
                            <div className='flex justify-between items-center p-2 font-bold text-[#4E4B42]' style={{ background: 'rgb(205, 200, 176)' }}>
                                Lobbies

                                {
                                    localPlayer ? (
                                        <Button
                                            size='sm'
                                            className="!py-0 h-5 active tab-button"
                                            radius="sm"
                                            onClick={() => createLobby()}
                                        >
                                            Create
                                            <IconCirclePlusFilled size={16} />
                                        </Button>
                                    ) : null
                                }
                            </div>

                            {
                                lobbies.length > 0 ? (
                                    <Table aria-label="Example static collection table" classNames={{ base: "p-2", th: "bg-light text-dark" }} removeWrapper>
                                        <TableHeader>
                                            <TableColumn>Lobby</TableColumn>
                                            <TableColumn>Players</TableColumn>
                                            <TableColumn>Ping</TableColumn>
                                            <TableColumn>&nbsp;</TableColumn>
                                        </TableHeader>
                                        <TableBody>
                                            {
                                                lobbies.map((lobby) => (
                                                    <TableRow key={lobby.uid}>
                                                        <TableCell>
                                                            Lobby {lobby.uid}
                                                        </TableCell>
                                                        <TableCell>
                                                            {lobby.players.length}/4
                                                        </TableCell>
                                                        <TableCell>todo</TableCell>
                                                        <TableCell className='flex justify-end'>
                                                            <Button
                                                                size='sm'
                                                                className="tab-button"
                                                                radius="sm"
                                                                isDisabled={!!lobby.players.find((p) => p.session_id === localPlayer.session_id)}
                                                                onClick={() => joinLobby(lobby.uid)}
                                                            >
                                                                Join
                                                                <IconCircleArrowRightFilled size={16} />
                                                            </Button>
                                                        </TableCell>
                                                    </TableRow>
                                                ))
                                            }
                                        </TableBody>
                                    </Table>
                                ) : (
                                    <div className='flex flex-col justify-center items-center h-full gap-5'>
                                        <IconX className='text-light' size={50} />
                                        <span className='text-xl font-semibold text-light'>
                                            There is no lobbies, create one
                                        </span>
                                    </div>
                                )
                            }
                        </div>
                    ) : null
                }

                {
                    currentLobby ? (
                        <div className='flex flex-col rounded-lg w-[250px] overflow-hidden' style={{ background: 'rgb(78, 75, 66)', }}>
                            <div className='flex justify-center items-center p-2 font-bold text-[#4E4B42]' style={{ background: 'rgb(205, 200, 176)' }}>
                                Lobby Players
                            </div>

                            <div className='flex flex-col gap-1 p-2'>
                                {
                                    currentLobby.players.map((player) => (
                                        <Card className='p-2 flex flex-row items-center gap-2 font-bold' radius='sm'>
                                            <Avatar showFallback size='sm' src={player.player_info.avatar} />
                                            {player.player_info.name} {getPlayerSuffix(player)}
                                            {player.session_id === localPlayer.session_id ? <span className='text-xs'>(you)</span> : null}
                                        </Card>
                                    ))
                                }
                            </div>
                        </div>
                    ) : null
                }

                {
                    currentLobby && currentLobby.players.find((p) => p.session_id === localPlayer.session_id) ? (
                        <div className='flex flex-col rounded-lg w-[250px] overflow-hidden' style={{ background: 'rgb(78, 75, 66)', }}>
                            <div className='flex justify-between items-center p-2 font-bold text-[#4E4B42]' style={{ background: 'rgb(205, 200, 176)' }}>
                                <span>Lobby {currentLobby.uid}</span> <span>({getSessionState})</span>
                            </div>

                            <div className='flex flex-col gap-2 p-2 h-full'>

                                <Controller
                                    control={settingsControl}
                                    name='input_delay'
                                    render={({ field }) => (
                                        <Select
                                            label="Ping to partner"
                                            className="max-w-xs"
                                            size='sm'
                                            selectedKeys={field.value !== undefined ? [String(field.value)] : []}
                                            onChange={(e) => setSettingsValue("input_delay", Number(e.target.value), { shouldDirty: true })}
                                        >
                                            {
                                                pings.map((ping) => (
                                                    <SelectItem key={String(ping.key)} value={String(ping.key)}>
                                                        {ping.value}
                                                    </SelectItem>
                                                ))
                                            }
                                        </Select>
                                    )}
                                />

                                {/* <Controller
                                    control={settingsControl}
                                    name='arena'
                                    render={({ field }) => (
                                        <Select
                                            label="Arena"
                                            className="max-w-xs"
                                            size='sm'
                                            selectedKeys={field.value ? [String(field.value)] : []}
                                            onChange={(e) => setSettingsValue("arena", e.target.value as keyof typeof Arena, { shouldDirty: true })}
                                        >
                                            {
                                                Object.keys(Arena).map((p) => (
                                                    <SelectItem key={p} value={p}>
                                                        {Arena[p]}
                                                    </SelectItem>
                                                ))
                                            }
                                        </Select>
                                    )}
                                /> */}

                                <Controller
                                    control={settingsControl}
                                    name='allow_podprograms'
                                    render={({ field }) => (
                                        <Checkbox
                                            color='primary'
                                            classNames={{
                                                wrapper: "bg-dark before:border-light",
                                            }}
                                            size='sm'
                                            radius='sm'
                                            isSelected={field.value}
                                            isDisabled={isProd}
                                            {...field as any}
                                        >
                                            Allow pod programs
                                        </Checkbox>
                                    )}
                                />


                                <Controller
                                    control={settingsControl}
                                    name='allow_shooting'
                                    render={({ field }) => (
                                        <Checkbox
                                            color='primary'
                                            classNames={{
                                                wrapper: "bg-dark before:border-light",
                                            }}
                                            size='sm'
                                            radius='sm'
                                            isSelected={field.value}
                                            isDisabled={isProd}
                                            {...field as any}
                                        >
                                            Allow shottings
                                        </Checkbox>
                                    )}
                                />

                                <Controller
                                    control={settingsControl}
                                    name='pods_enabled'
                                    render={({ field }) => (
                                        <Checkbox
                                            color='primary'
                                            classNames={{
                                                wrapper: "bg-dark before:border-light",
                                            }}
                                            size='sm'
                                            radius='sm'
                                            isSelected={field.value}
                                            isDisabled={isProd}
                                            {...field as any}
                                        >
                                            Pod
                                        </Checkbox>
                                    )}
                                />

                                <Controller
                                    control={settingsControl}
                                    name='pvp'
                                    render={({ field }) => (
                                        <Checkbox
                                            color='primary'
                                            classNames={{
                                                wrapper: "bg-dark before:border-light",
                                            }}
                                            size='sm'
                                            radius='sm'
                                            isSelected={field.value}
                                            isDisabled={isProd}
                                            {...field as any}
                                        >
                                            PVP
                                        </Checkbox>
                                    )}
                                />

                                <Controller
                                    control={settingsControl}
                                    name='health'
                                    render={({ field }) => (
                                        <Input
                                            label="Health"
                                            size='sm'
                                            type='number'
                                            min={1}
                                            value={String(field.value)}
                                            isDisabled={isProd}
                                            onChange={(e) => setSettingsValue("health", Number(e.target.value), { shouldDirty: true, shouldValidate: true })}
                                        />
                                    )}
                                />

                                <Controller
                                    control={settingsControl}
                                    name='timescale'
                                    render={({ field }) => (
                                        <Input
                                            label="Timescale in percent"
                                            size='sm'
                                            type='number'
                                            value={String(field.value)}
                                            isDisabled={isProd}
                                            onChange={(e) => setSettingsValue("timescale", Number(e.target.value), { shouldDirty: true, shouldValidate: true })}
                                        />
                                    )}
                                />

                                <Controller
                                    control={settingsControl}
                                    name='xp'
                                    render={({ field }) => (
                                        <Input
                                            label="Exp"
                                            size='sm'
                                            type='number'
                                            value={String(field.value)}
                                            isDisabled={isProd}
                                            onChange={(e) => setSettingsValue("xp", Number(e.target.value), { shouldDirty: true, shouldValidate: true })}
                                        />
                                    )}
                                />

                                <Controller
                                    control={settingsControl}
                                    name='iframe_cap_in_frames'
                                    render={({ field }) => (
                                        <Input
                                            label="Iframe cap"
                                            size='sm'
                                            type='number'
                                            value={String(field.value)}
                                            isDisabled={isProd}
                                            onChange={(e) => setSettingsValue("iframe_cap_in_frames", Number(e.target.value), { shouldDirty: true, shouldValidate: true })}
                                        />
                                    )}
                                />

                                <Controller
                                    control={settingsControl}
                                    name='target_fps'
                                    render={({ field }) => (
                                        <Input
                                            label="Target FPS"
                                            size='sm'
                                            type='number'
                                            value={String(field.value)}
                                            isDisabled={isProd}
                                            onChange={(e) => setSettingsValue("target_fps", Number(e.target.value), { shouldDirty: true, shouldValidate: true })}
                                        />
                                    )}
                                />


                                <div className='flex gap-1 mt-auto flex-wrap'>

                                    {
                                        sessionState === SessionState.Init ? (
                                            <Button
                                                className='tab-button w-full'
                                                size='sm'
                                                isDisabled={(currentLobby.players.length !== 1) && !import.meta.env.DEV}
                                                onClick={() => startPracticeMode()}
                                            >

                                                <IconDeviceGamepad2 size={14} />
                                                Practice Mode
                                            </Button>
                                        ) : null
                                    }

                                    <Button
                                        className='flex-1 tab-button'
                                        size='sm'
                                        isDisabled={!currentLobbyHasEnoughPlayers}
                                        onClick={() => startGame()}
                                    >

                                        {sessionState === SessionState.Init ? <IconPlayerPlay size={14} /> : <IconRefresh size={14} />}
                                        {sessionState === SessionState.Init ? "Start Game" : "Restart Match"}
                                    </Button>

                                    <Button
                                        className=''
                                        size='sm'
                                        color='danger'
                                        onClick={() => leaveLobby()}
                                        isDisabled={
                                            sessionState !== SessionState.Playing
                                            //  && sessionState !== SessionState.Init
                                        }
                                    >
                                        <IconLogout size={14} />
                                        Leave
                                    </Button>
                                </div>
                            </div>
                        </div>
                    ) : null
                }
            </div>

        </div>
    )
}
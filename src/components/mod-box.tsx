import { useMemo } from "react";
import { ModInfo } from "../interfaces"
import useAppData from "../hooks/use-app-data";
import { Button } from "@nextui-org/react";
import { IconDownload, IconPlayerPlayFilled, IconTrashFilled } from "@tabler/icons-react";

interface Props {
    mod: ModInfo;
    allMods: ModInfo[];
    runGame: () => void;
}

export default function ModBox({ mod, allMods, runGame }: Props) {
    const { appConfig } = useAppData();

    const appData = useMemo(() => appConfig ? appConfig.installedMods.find((m) => m.id === mod.id) : null, [mod, appConfig]);

    const isInstalled = useMemo(() => appConfig ? !!appConfig.installedMods.find((m) => m.id === mod.id) : false, [mod, appConfig]);

    const isReleased = useMemo(() => allMods.find((m) => m.id === mod.id).version !== null, [mod]);
    const hasUpdate = useMemo(() => appData ? appData.version !== mod.version : false, [appData, mod]);

    const download = () => {

    }

    const update = () => {

    }

    return (
        <div
            className="mod-box"
        >
            <div className="mod-bg" style={{ background: `url(${mod.image})` }}></div>
            <div className="flex flex-col justify-end items-start gap-5 p-4 h-full cursor-default">
                <div className="font-extrabold text-4xl text-white">
                    NieR Automata: {mod.name}
                </div>

                <p className="w-full max-w-[800px] text-left">{mod.description}</p>

                {!isInstalled ?
                    !isReleased ? (
                        <Button className="tab-button" size="md" radius="full" isDisabled>
                            Coming soon
                        </Button>) : (
                        <Button className="tab-button" size="md" radius="full" onClick={download}>
                            <IconDownload size={18} />
                            Download
                        </Button>)
                    : (
                        <div className="flex flex-col items-start gap-2">
                            Installed version: {appData.version}
                            {hasUpdate ? <span>Available version: {mod.version}</span> : null}

                            <div className="flex gap-3 mt-4">
                                {hasUpdate ? <Button className="tab-button" size="md" radius="full" onClick={update}>
                                    <IconDownload size={18} />
                                    Update
                                </Button> :
                                    <Button className="tab-button" radius="full" size="md" onClick={runGame}>
                                        <IconPlayerPlayFilled size={18} />
                                        Play
                                    </Button>}
                                <Button className="tab-button" size="md" radius="full">
                                    <IconTrashFilled size={18} />
                                    Uninstall
                                </Button>
                            </div>
                        </div>
                    )
                }
            </div>
        </div>
    )
}
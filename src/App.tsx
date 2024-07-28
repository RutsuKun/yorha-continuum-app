import { useEffect, useMemo, useState } from "react";
import logo from "./assets/logo.png";
import bg from "./assets/bg.png";
import bg2 from "./assets/bg2.jpg";
import bg3 from "./assets/bg3.jpg";
import "./App.css";
import { Button, Input, Modal, ModalBody, ModalContent, ModalHeader, NextUIProvider, useDisclosure } from "@nextui-org/react";
import classNames from "classnames";
import { IconDownload, IconFileFilled, IconPlayerPlayFilled, IconSettingsFilled, IconTrashFilled, IconX } from "@tabler/icons-react";
// import { TrayIcon } from "@tauri-apps/api/tray";
import useOsType from "./hooks/use-os-type";
import useAppData from "./hooks/use-app-data";
import { dialog, invoke } from "@tauri-apps/api";
// import { Store } from '@tauri-apps/plugin-store';
// import { AppConfig } from "./config";

// const store = new Store('store.bin');

function App() {
  const [activeTab, setActiveTab] = useState("battle-royale");
  const { appDataPath, appConfig, modLoaderPath, gamePath, setGamePath } = useAppData();
  // const [appConfig, setAppConfig] = useState<AppConfig>();
  const { isOpen, onOpen, onOpenChange } = useDisclosure();

  // async function greet() {
  //   // Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
  //   setGreetMsg(await invoke("greet", { name }));
  // }

  const osType = useOsType();

  const getTitleVarHeightByOsType = () => {
    switch (osType) {
      case "linux":
      case "macos":
        return "28px"
      case "windows":
        return "32px";
      default:
        return "32px";
    }
  }

  const mods = [
    {
      id: "battle-royale",
      name: "Battle Royale",
      description: "In this exciting mod for NieR: Automata, players can now experience intense and dynamic battles in a battle royale mode. The mod transforms the classic NieR world into an arena where up to 100 players fight to the death until only one victor remains.",
      image: bg,
      version: "1.0.1"
    },
    {
      id: "pair-play",
      name: "Pair Play",
      description: "TODO",
      image: bg2,
      version: "1.0.0"
    },
    {
      id: "test-mod",
      name: "Test Mod",
      description: "TODO",
      image: bg3,
      version: "1.0.0"
    }
  ]

  const currentMod = useMemo(() => mods.find((mod) => mod.id === activeTab), [activeTab]);
  const currentModIsInstalled = useMemo(() => appConfig ? !!appConfig.installedMods.find((m) => m.id === currentMod.id) : false, [currentMod, appConfig]);
  const currentModAppData = useMemo(() => appConfig ? appConfig.installedMods.find((m) => m.id === currentMod.id) : null, [currentMod, appConfig]);

  const currentModHasUpdate = useMemo(() => currentModAppData ? currentModAppData.version !== currentMod.version : false, [currentModAppData, currentMod]);

  const changeTab = (tab: string) => {
    setActiveTab(tab);
  }

  // const fetchConfig = (appDir: string) => {
  //   // readTextFile()
  // }

  const openFileDialog = async () => {
    // invoke("open_file_dialog_for_game_path");
    const selected = await dialog.open({
      directory: false,
      multiple: false,
      title: "Select game executable",
      filters: [
        {
          name: "File",
          extensions: ["png", "exe"]
        }
      ]
    })

    console.log('selected', selected);

    if (selected) {
      setGamePath(selected as string);
    }
  }

  const runGame = () => {
    invoke('run_game', {
      os: osType,
      gameExePath: gamePath,
      modLoaderPath
    })
  }

  useEffect(() => {
    // invoke("open_devtools");
    // invoke("set_window_fullscreen");
    // appWindow.getCurrent().maximize();
  }, [])

  return (
    <NextUIProvider>
      <div data-tauri-drag-region style={{ width: '100%', height: getTitleVarHeightByOsType() }}></div>
      <div className="gap-4 app" style={{ height: `calc(100vh - ${getTitleVarHeightByOsType()})` }}>
        <div className="app-bg">
          <img src={bg} />
        </div>
        <img src={logo} className="logo" />

        <div className="flex gap-4 h-full">
          <div className="flex flex-col justify-between gap-3 w-[200px]">
            <div className="flex flex-col gap-3 lex">
              {
                mods.map((mod) => <Button className={classNames("tab-button", mod.id === activeTab ? "active" : null)} variant="solid" onClick={() => changeTab(mod.id)} key={mod.id}>{mod.name}</Button>)
              }
            </div>

            <div className="flex gap-2">
              <Button className="w-full text-lg uppercase tab-button" radius="full" size="lg" onClick={runGame}>
                <IconPlayerPlayFilled size={20} />
                Play
              </Button>
              <Button isIconOnly className="tab-button" radius="full" onClick={onOpen} size="lg">
                <IconSettingsFilled />
              </Button>
            </div>
          </div>

          <div
            className="mod-box"
          >
            <div className="mod-bg" style={{ background: `url(${currentMod?.image})` }}></div>
            <div className="flex flex-col justify-end items-start gap-5 p-4 h-full cursor-default">
              <div className="font-extrabold text-4xl text-white">
                NieR Automata: {currentMod?.name}
              </div>

              <p className="w-full max-w-[800px] text-left">{currentMod?.description}</p>

              {!currentModIsInstalled ? <Button className="tab-button" size="md" radius="full">
                <IconDownload size={18} />
                Download
              </Button> : (
                <div className="flex flex-col items-start gap-2">
                  Installed version: {currentModAppData.version}
                  {currentModHasUpdate ? <span>Available version: {currentMod.version}</span> : null}

                  <div className="flex gap-3 mt-4">
                    {currentModHasUpdate ? <Button className="tab-button" size="md" radius="full">
                      <IconDownload size={18} />
                      Update
                    </Button> : null}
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
        </div>
      </div>
      <Modal isOpen={isOpen} onOpenChange={onOpenChange} scrollBehavior="inside" classNames={{  base: "modal"}} closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}>
        <ModalContent>
          {() => (
            <>
              <ModalHeader className="flex flex-col justify-center items-center gap-1 p-2 h-12">
                <span className="h-6">Settings</span>
              </ModalHeader>
              <ModalBody className="p-4 pt-2">
                <Input
                  label="App Data Path"
                  defaultValue={appDataPath}
                  isDisabled
                  size="sm"
                />
                <Input
                  label="Mod Loader Path"
                  defaultValue={modLoaderPath}
                  isDisabled
                  size="sm"
                />
                <div className="flex gap-2">
                  <Input
                    label="Nier Automata Path"
                    value={gamePath}
                    isDisabled
                    size="sm"
                    title={gamePath}
                  />
                  <Button className="!bg-default !opacity-1 !text-white !pointer-events-auto" size="lg" isIconOnly radius="sm" onClick={openFileDialog}><IconFileFilled size={16} /></Button>
                </div>
              </ModalBody>
              {/* <ModalFooter>
                <Button color="danger" variant="light" onPress={onClose}>
                  Close
                </Button>
                <Button color="primary" onPress={onClose}>
                  Action
                </Button>
              </ModalFooter> */}
            </>
          )}
        </ModalContent>
      </Modal>
    </NextUIProvider>
  );
}

export default App;

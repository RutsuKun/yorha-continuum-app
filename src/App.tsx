import { useEffect, useMemo, useState } from "react";
import logo from "./assets/logo.png";
import bg from "./assets/bg.png";
import "./App.css";
import { Button, Input, Modal, ModalBody, ModalContent, ModalFooter, ModalHeader, NextUIProvider, useDisclosure } from "@nextui-org/react";
import classNames from "classnames";
import { IconDownload, IconPlayerPlayFilled, IconSettingsFilled } from "@tabler/icons-react";
import { homeDir } from "@tauri-apps/api/path";
// import { TrayIcon } from "@tauri-apps/api/tray";
import { path } from "@tauri-apps/api";
// import { Store } from '@tauri-apps/plugin-store';
// import { AppConfig } from "./config";

// const store = new Store('store.bin');

function App() {
  const [activeTab, setActiveTab] = useState("battle-royale");
  const [appDataPath, setAppDataPath] = useState<string>();
  const [appConfigPath, setAppConfigPath] = useState<string>();
  // const [appConfig, setAppConfig] = useState<AppConfig>();
  const { isOpen, onOpen, onOpenChange } = useDisclosure();

  // async function greet() {
  //   // Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
  //   setGreetMsg(await invoke("greet", { name }));
  // }

  const osType = (window as any).__TAURI_OS_PLUGIN_INTERNALS__.os_type;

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
      image: bg
    },
    {
      id: "pair-play",
      name: "Pair Play",
      description: "TODO",
      image: bg
    },
    {
      id: "test-mod",
      name: "Test Mod",
      description: "TODO",
      image: bg
    }
  ]

  const currentMod = useMemo(() => mods.find((mod) => mod.id === activeTab), [activeTab]);

  const changeTab = (tab: string) => {
    setActiveTab(tab);
  }

  // const fetchConfig = (appDir: string) => {
  //   // readTextFile()
  // }

  const init = async () => {
    const dir = await homeDir();
    const appDir = await path.resolve(dir, "NAO-APP");
    const appConfig = await path.resolve(dir, "NAO-APP", "config.json");
    setAppDataPath(appDir);
    setAppConfigPath(appConfig);
    console.log(appConfigPath);

    // const tray = await TrayIcon.new({ tooltip: 'awesome tray tooltip' });
    // tray.setTooltip('new tooltip');

  }

  useEffect(() => {
    init();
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
          <div className="flex flex-col justify-between gap-3 w-[150px]">
            <div className="flex flex-col gap-3 lex">
              {
                mods.map((mod) => <Button className={classNames("tab-button", mod.id === activeTab ? "active" : null)} variant="solid" onClick={() => changeTab(mod.id)} key={mod.id}>{mod.name}</Button>)
              }
            </div>

            <div className="flex gap-2">
              <Button className="uppercase tab-button" radius="full">
                <IconPlayerPlayFilled size={14} />
                Play
              </Button>
              <Button isIconOnly className="tab-button" radius="full" onClick={onOpen}>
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

              <Button className="tab-button" size="sm">
                <IconDownload size={16} />
                Download
              </Button>
            </div>
          </div>
        </div>
      </div>
      <Modal isOpen={isOpen} onOpenChange={onOpenChange} scrollBehavior="inside">
        <ModalContent>
          {(onClose) => (
            <>
              <ModalHeader className="flex flex-col gap-1">Modal Title</ModalHeader>
              <ModalBody>
                <Input label="App Data Path" defaultValue={appDataPath} isDisabled size="sm" />
                <p>
                  Lorem ipsum dolor sit amet, consectetur adipiscing elit.
                  Nullam pulvinar risus non risus hendrerit venenatis.
                  Pellentesque sit amet hendrerit risus, sed porttitor quam.
                </p>
                <p>
                  Magna exercitation reprehenderit magna aute tempor cupidatat consequat elit
                  dolor adipisicing. Mollit dolor eiusmod sunt ex incididunt cillum quis.
                  Velit duis sit officia eiusmod Lorem aliqua enim laboris do dolor eiusmod.
                  Et mollit incididunt nisi consectetur esse laborum eiusmod pariatur
                  proident Lorem eiusmod et. Culpa deserunt nostrud ad veniam.
                </p>
              </ModalBody>
              <ModalFooter>
                <Button color="danger" variant="light" onPress={onClose}>
                  Close
                </Button>
                <Button color="primary" onPress={onClose}>
                  Action
                </Button>
              </ModalFooter>
            </>
          )}
        </ModalContent>
      </Modal>
    </NextUIProvider>
  );
}

export default App;

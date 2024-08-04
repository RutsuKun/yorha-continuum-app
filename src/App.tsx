import bg from './assets/bg.png';
import bg2 from './assets/bg2.jpg';
import bg3 from './assets/bg3.jpg';
import classNames from 'classnames';
import logo from './assets/logo.png';
import ModBox from './components/mod-box';
import useAppData from './hooks/use-app-data';
import useOsType from './hooks/use-os-type';
import {
  app,
  dialog,
  invoke,
  shell,
  updater
} from '@tauri-apps/api';
import {
  Button,
  Chip,
  Input,
  Modal,
  ModalBody,
  ModalContent,
  ModalFooter,
  ModalHeader,
  NextUIProvider,
  Spinner,
  useDisclosure
} from '@nextui-org/react';
import { fetch } from '@tauri-apps/api/http';
import {
  IconBrandDiscord,
  IconBrandYoutube,
  IconCash,
  IconCircleArrowDown,
  IconFileFilled,
  IconInfoSquareRoundedFilled,
  IconPlayerPlayFilled,
  IconSettingsFilled,
  IconX
} from '@tabler/icons-react';
import { ModInfo, ModManifest } from './interfaces';
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import { UpdateResult } from '@tauri-apps/api/updater';
import { useEffect, useMemo, useState } from 'react';
import './App.css';

function App() {
  const [appVersion, setAppVersion] = useState<string>();

  const [activeTab, setActiveTab] = useState("pvp");
  const {
    appConfig,
    appDataPath,
    modLoaderPath,
    gamePath,
    initialization,
    manifests,
    installMod,
    updateMod,
    uninstallMod,
    checkChecksumMod,
    setManifests,
    setGamePath
  } = useAppData({ init: true });

  const [mods, setMods] = useState<ModInfo[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [isGameOpened, setIsGameOpened] = useState(false);

  // const [appConfig, setAppConfig] = useState<AppConfig>();
  const { isOpen, onOpen, onOpenChange } = useDisclosure();
  const { isOpen: isUpdaterOpen, onOpen: onUpdaterOpen, onOpenChange: onUpdaterChange, onClose: onUpdaterClose } = useDisclosure();
  const { isOpen: isInitializationOpen, onOpen: onInitializationOpen, onOpenChange: onInitializationChange, onClose: onInitializationClose } = useDisclosure();
  const [updaterManifest, setUpdaterManifest] = useState<UpdateResult["manifest"]>(null);
  const [updaterUnlistenFn, setUpdaterUnlistenFn] = useState<UnlistenFn>();
  const [gameStatusUnlistenFn, setGameStatusUnlistenFn] = useState<UnlistenFn>();

  // async function greet() {
  //   // Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
  //   setGreetMsg(await invoke("greet", { name }));
  // }

  const osType = useOsType();

  const getTitleVarHeightByOsType = () => {
    switch (osType) {
      case "macos":
        return "28px"
      case "linux":
      case "windows":
        return "0px";
      default:
        return "32px";
    }
  }

  useEffect(() => {
    let newMods: ModInfo[] = [];
    if (import.meta.env.DEV) {
      newMods.push({
        id: "dev-tools",
        name: "Dev Tools",
        description: "Only for development",
        image: bg
      })
    }

    newMods.push(...[
      {
        id: "pvp",
        name: "PVP",
        description: "Fight your friends in a competietive 3D fighting mode. 2B vs 2B.",
        image: bg
      },
      {
        id: "battle-royale",
        name: "Battle Royale",
        description: "In this exciting mod for NieR: Automata, players can now experience intense and dynamic battles in a battle royale mode. The mod transforms the classic NieR world into an arena where up to 100 players fight to the death until only one victor remains.",
        image: bg2
      },
      {
        id: "pair-play",
        name: "Co-op Story",
        description: "Take on the role of 2B and play with a friend who will be 9S in Co-op Story gameplay.",
        image: bg3
      },
    ]);

    setMods(newMods);

  }, []);

  const changeTab = (tab: string) => {
    setActiveTab(tab);
  }

  const fetchMods = async () => {
    const { data } = await fetch<ModManifest[]>('https://git.yasupa.de/RutsuKun/nams-releases/raw/branch/master/mods.json', { method: "GET" });
    setManifests(data);
  }

  // const fetchConfig = (appDir: string) => {
  //   // readTextFile()
  // }

  const openFileDialog = async () => {
    const selected = await dialog.open({
      directory: false,
      multiple: false,
      title: "Select game executable",
      filters: [
        {
          name: "File",
          extensions: ["exe"]
        }
      ]
    })

    if (selected) {
      setGamePath(selected as string);
    }
  }

  const openLinkInBrowser = (link: string) => {
    shell.open(link);
  }

  const runGame = async () => {

    const startCheckingGameIsOpened = () => {
      const interval = setInterval(async () => {
        await invoke<boolean>('is_game_opened');
      }, 1000);

      return interval;
    }

    const checkGameStatus = async (intervalId: number) => {
      if (gameStatusUnlistenFn && typeof gameStatusUnlistenFn === "function") {
        return
      }

      const unlisten = await listen("game-status", (event) => {
        console.log('[GAME STATUS] ', event.payload);
        if (event.payload === "opened") {
          setIsGameOpened(() => true);
        }

        if (event.payload === "closed") {
          setIsGameOpened(() => false);
          clearInterval(intervalId);
        }
      });

      setGameStatusUnlistenFn(() => unlisten);
    }

    try {
      await invoke('run_game', {
        os: osType,
        gameExePath: gamePath,
        modLoaderPath
      });

      setIsGameOpened(true);

      setTimeout(() => {
        const intervalId = startCheckingGameIsOpened();
        checkGameStatus(intervalId);
      }, 6000);
    } catch (error) { }
  }

  const checkUpdate = async () => {
    const result = await updater.checkUpdate();

    console.log('[updater] result', result);
    if (result.shouldUpdate) {
      setUpdaterManifest(result.manifest);
      onUpdaterOpen();
    } else {
      setUpdaterManifest(null);
      onUpdaterClose();
    }
  }

  const init = async () => {
    const version = await app.getVersion();
    setAppVersion(version);

    fetchMods();

    checkUpdate();

    const unlisten = await updater.onUpdaterEvent((result) => {
      console.log('[updater] event', result);
    });

    setUpdaterUnlistenFn(unlisten);
  }

  const updateLauncher = async () => {
    await updater.installUpdate();
    checkUpdate();
  }

  const getModManifest = (id: string) => manifests.find((m) => m.id === id);

  useEffect(() => {
    // invoke("open_devtools");
    // invoke("set_window_fullscreen");
    // appWindow.getCurrent().maximize(); 

    init();

    return () => {
      if (!!updaterUnlistenFn && typeof updaterUnlistenFn === "function") {
        updaterUnlistenFn();
      }
    }
  }, [])

  useEffect(() => {
    if (initialization.inProgress) {
      onInitializationOpen();
    } else {
      onInitializationClose();
    }
  }, [initialization])

  useEffect(() => {
    if (document.visibilityState === "visible") {
      fetchMods();
      checkUpdate();
    }
  }, [document.visibilityState])

  const currentMod = useMemo(() => mods.find((m) => m.id === activeTab), [activeTab, mods]);

  return (
    <NextUIProvider>
      <div data-tauri-drag-region style={{ width: '100%', height: getTitleVarHeightByOsType() }}></div>
      <div className="gap-4 app" style={{ height: `calc(100vh - ${getTitleVarHeightByOsType()})` }}>
        <div className="app-bg">
          <img src={bg} />
        </div>

        <div className="flex justify-between items-center">
          <div className="flex items-end gap-2">
            <img src={logo} className="logo" />
            {appVersion ? <div className="flex items-center border-[var(--nier-bg-light)] border-2 px-[8px] py-[0.5px] border-solid rounded-full text-[var(--nier-bg-light)]" style={{ lineHeight: '20px' }}>
              v{appVersion}
            </div> : null}
          </div>

          <div className="flex gap-2">
            <Button className="tab-button" size="sm" radius="full" onClick={() => openLinkInBrowser("https://discord.com/invite/ybrNMCRT5G")}>
              <IconBrandDiscord size={18} />
              Discord
            </Button>
            <Button className="tab-button" size="sm" radius="full" onClick={() => openLinkInBrowser("https://www.youtube.com/@nieronline")}>
              <IconBrandYoutube size={18} />
              You Tube
            </Button>
            <Button className="tab-button" size="sm" radius="full" onClick={() => openLinkInBrowser("https://www.paypal.com/donate?campaign_id=FALH4FANVWGYU")}>
              <IconCash size={18} />
              Donate
            </Button>
          </div>
        </div>

        <div className="flex gap-4 h-full">
          <div className="flex flex-col justify-between gap-3 w-[200px]">
            <div className="flex flex-col gap-3 lex">
              {
                mods.map((mod) => (
                  <Button
                    className={classNames("tab-button justify-between", mod.id === activeTab ? "active" : null)}
                    variant="solid"
                    isDisabled={isLoading}
                    onClick={() => changeTab(mod.id)}
                    key={mod.id}
                  >
                    {mod.name}

                    <Chip
                      className={classNames("tab-button", mod.id !== activeTab ? "active" : null)}
                      size='sm'
                      radius='sm'
                    >
                      {!!getModManifest(mod.id)?.version ? `v${getModManifest(mod.id)?.version}` : 'Soon'}
                    </Chip>
                  </Button>
                ))
              }
            </div>

            <div className="flex flex-wrap justify-between gap-2">
              {appConfig && !gamePath ? <div className='flex justify-center gap-1 w-full text-xs'>
                <IconInfoSquareRoundedFilled size={14} />
                Set game path in settings
              </div> : null}
              <Button className="flex-1 tab-button" radius="full" size="lg" onClick={runGame} isDisabled={isLoading || isGameOpened || !gamePath}>
                PLAY
                <IconPlayerPlayFilled />
              </Button>
              <Button isIconOnly className="tab-button" radius="full" onClick={onOpen} size="lg">
                <IconSettingsFilled />
              </Button>
            </div>
          </div>

          {currentMod ? <ModBox
            appConfig={appConfig}
            mod={currentMod}
            manifests={manifests}
            isGameOpened={isGameOpened}
            installMod={installMod}
            updateMod={updateMod}
            uninstallMod={uninstallMod}
            checkChecksumMod={checkChecksumMod}
            setLoading={setIsLoading}
            runGame={runGame}
          /> : null}
        </div>
      </div>
      <Modal
        isOpen={isInitializationOpen}
        onOpenChange={onInitializationChange}
        scrollBehavior="inside"
        classNames={{ base: "modal" }}
        hideCloseButton
        isDismissable={false}
      >
        <ModalContent>
          {() => (
            <>
              <ModalBody className="p-4 pt-2">
                <div className="flex flex-col justify-center items-center gap-5 min-h-[150px] text-center">
                  <Spinner color="current" />
                  {initialization.message}
                </div>
              </ModalBody>
            </>
          )}
        </ModalContent>
      </Modal>
      <Modal
        isOpen={isUpdaterOpen}
        onOpenChange={onUpdaterChange}
        scrollBehavior="inside"
        classNames={{ base: "modal" }}
        closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
        hideCloseButton
        isDismissable={false}
      >
        <ModalContent>
          {() => (
            <>
              <ModalHeader className="flex flex-col justify-center items-center gap-1 p-2 h-12">
                <span className="flex items-center gap-2 h-6">
                  <IconCircleArrowDown />
                  Update Available</span>
              </ModalHeader>
              <ModalBody className="p-4 pt-2">
                <p>The new update is available for download</p>

                <div className="flex flex-col gap-1">
                  <p><b>Version:</b> {appVersion} {'->'} {updaterManifest.version}</p>
                  <p><b>Notes:</b></p>
                  <p dangerouslySetInnerHTML={{ __html: updaterManifest.body }}></p>
                </div>
              </ModalBody>
              <ModalFooter className="justify-center">
                <Button color="primary" className="active tab-button" onClick={updateLauncher}>
                  Update Launcher
                </Button>
              </ModalFooter>
            </>
          )}
        </ModalContent>
      </Modal>
      <Modal
        isOpen={isOpen}
        onOpenChange={onOpenChange}
        scrollBehavior="inside"
        classNames={{ base: "modal" }}
        closeButton={<Button variant="bordered" size="sm" isIconOnly><IconX /></Button>}
      >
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
                  <Button className="!opacity-1 !text-white !pointer-events-auto active tab-button" size="lg" isIconOnly radius="sm" onClick={openFileDialog}><IconFileFilled size={16} /></Button>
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

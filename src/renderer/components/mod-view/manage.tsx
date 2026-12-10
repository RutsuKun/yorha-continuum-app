import SpatialButton from "@components/spatial-button";
import {
  SpatialDropdown,
  SpatialDropdownMenu,
  SpatialDropdownTrigger,
} from "@components/spatial-dropdown";
import { invoke } from "@electron/core";
import {
  Button,
  ButtonGroup,
  Chip,
  Dropdown,
  Header,
  Label,
  ProgressCircle,
  Separator,
  Spinner,
} from "@heroui/react";
import { getManifestLauncherId, isClassicModManifest } from "@hooks/use-manifests";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { AppConfig, InstalledMod } from "@renderer/config";
import {
  LauncherManifest,
  Manifest,
  ModManifestVariation,
  PlayableModManifest,
  PlayerInfo,
} from "@renderer/interfaces";
import {
  IconAlertSquareRounded,
  IconArrowDown,
  IconCpu,
  IconDeviceDesktopPlus,
  IconGitBranch,
  IconInfoCircleFilled,
  IconInfoSmall,
  IconMenu2,
  IconPlayerPlayFilled,
  IconSettingsFilled,
  IconTrashFilled,
} from "@tabler/icons-react";
import { buildModLauncherArgs } from "@utils/launcher-args";
import classNames from "classnames";
import { ReactNode, useCallback, useMemo, useState } from "react";
import { toast } from "sonner";

import { DownloadProgress, ModActionError } from ".";

export interface RequiredModStatus {
  id: string;
  name: string;
  installed: boolean;
}

const DownloadProgressIndicator = ({ progress }: { progress: DownloadProgress | null }) => {
  if (!progress) {
    return <Spinner size="sm" color="current" />;
  }

  return (
    <ProgressCircle
      aria-label="Download progress"
      className="relative inline-flex justify-center items-center size-8 text-current"
      formatOptions={{
        style: "decimal",
      }}
      value={Math.round(progress.percent)}
    >
      {({ valueText }) => (
        <>
          <ProgressCircle.Track className="drop-shadow-md size-8" strokeWidth={2}>
            <ProgressCircle.TrackCircle className="stroke-white/20" strokeWidth={2} />
            <ProgressCircle.FillCircle className="stroke-current" strokeWidth={2} />
          </ProgressCircle.Track>
          <span className="absolute font-bold text-current text-xs">{valueText}</span>
        </>
      )}
    </ProgressCircle>
  );
};

interface Props {
  manifest: PlayableModManifest;
  manifests: PlayableModManifest[];
  variation: ModManifestVariation | null;
  appConfig: AppConfig;
  gamePath: string | null;
  hasUpdate: boolean;
  hasLauncherUpdate: boolean;
  installedMod: InstalledMod | null;
  installedLauncher: InstalledMod | null;
  requiredMods: RequiredModStatus[];
  isUninstalling: boolean;
  isDownloading: boolean;
  downloadProgress: DownloadProgress | null;
  actionError: ModActionError | null;
  onRetry: () => void;
  onDismissError: () => void;
  canRunGame: boolean;
  isGameOpened: boolean;
  getLauncherById: (id: string) => LauncherManifest;
  onAction: (
    action: "install" | "uninstall" | "update",
    manifest: Manifest,
    variation: ModManifestVariation | null,
    appConfig: AppConfig
  ) => Promise<void>;
  runGame: (launcher: string, extraLauncherArgs?: string[]) => void;
  openSettings: () => void;
  playerInfo?: PlayerInfo;
  isEasterEggActive: boolean;
  isRestrictedCosmeticMod?: boolean;
}

const hasInstallableManifest = (manifest: PlayableModManifest) =>
  isClassicModManifest(manifest) ? manifest.variations.length > 0 : true;

export default function ModViewManage({
  manifest,
  manifests,
  variation,
  appConfig,
  gamePath,
  hasUpdate,
  hasLauncherUpdate,
  installedMod,
  installedLauncher,
  requiredMods,
  isUninstalling,
  isDownloading,
  downloadProgress,
  actionError,
  onRetry,
  onDismissError,
  canRunGame,
  isGameOpened,
  getLauncherById,
  onAction,
  runGame,
  openSettings,
  playerInfo,
  isEasterEggActive,
  isRestrictedCosmeticMod = false,
}: Props) {
  const [isCreatingShortcut, setIsCreatingShortcut] = useState(false);
  const { ref, focusKey } = useFocusable({
    focusKey: `mod-manage-${manifest.id}`,
    preferredChildFocusKey: "run-game",
  });

  const createDesktopShortcut = useCallback(async () => {
    const launcherId = manifest ? getManifestLauncherId(manifest, variation) : null;
    const launcher = launcherId ? getLauncherById(launcherId) : null;

    if (!launcher || !manifest?.id || !gamePath) {
      toast.error("Install the mod and set the game path first");
      return;
    }

    try {
      setIsCreatingShortcut(true);
      await invoke("create_desktop_shortcut", {
        modId: manifest.id,
        shortcutName: manifest.name,
      });
      toast.success("Desktop shortcut created");
    } catch (error) {
      console.error("[CREATE DESKTOP SHORTCUT] error", error);
      toast.error("Could not create desktop shortcut");
    } finally {
      setIsCreatingShortcut(false);
    }
  }, [gamePath, getLauncherById, manifest, variation]);

  const uninstallMod = useCallback(async () => {
    try {
      await invoke("delete_desktop_shortcut", {
        modId: manifest.id,
        shortcutName: manifest.name,
      });
    } catch (error) {
      console.error("[DELETE DESKTOP SHORTCUT] error", error);
    }

    await onAction("uninstall", manifest, variation, appConfig);
  }, [appConfig, manifest, onAction, variation]);

  const hasMissingRequiredMods = useMemo(
    () => requiredMods.some((requiredMod) => !requiredMod.installed),
    [requiredMods]
  );

  const manageModButtonIcon = useMemo<ReactNode>(() => {
    if (!manifest) {
      return null;
    }

    if (!hasInstallableManifest(manifest)) {
      return <IconInfoSmall className="transition-all" size={36} />;
    }

    if (isDownloading || isUninstalling) {
      return <DownloadProgressIndicator progress={downloadProgress} />;
    }

    if (
      (installedMod &&
        installedLauncher &&
        (hasUpdate || hasLauncherUpdate || hasMissingRequiredMods)) ||
      !installedMod ||
      !installedLauncher
    ) {
      return <IconArrowDown className="transition-all" size={24} />;
    }

    return <IconPlayerPlayFilled className="transition-all" size={24} />;
  }, [
    downloadProgress,
    hasLauncherUpdate,
    hasMissingRequiredMods,
    hasUpdate,
    installedLauncher,
    installedMod,
    isDownloading,
    isUninstalling,
    manifest,
  ]);

  const manageModButtonText = useMemo(() => {
    if (!manifest) {
      return null;
    }

    if (hasInstallableManifest(manifest)) {
      if (installedMod && installedLauncher) {
        if (hasMissingRequiredMods) {
          return isDownloading ? "Installing" : "Install required mods";
        }

        if (hasUpdate || hasLauncherUpdate) {
          return isDownloading ? "Updating" : "Update";
        }

        return isDownloading
          ? "Installing"
          : isGameOpened && !isEasterEggActive
            ? "Game Started"
            : `Play Game`;
      } else {
        return isDownloading ? "Installing" : `Install`;
      }
    }

    return "Coming soon";
  }, [
    manifest,
    installedMod,
    installedLauncher,
    hasMissingRequiredMods,
    isDownloading,
    isGameOpened,
    hasUpdate,
    hasLauncherUpdate,
    isEasterEggActive,
  ]);

  const onPrimaryAction = useCallback(() => {
    if (isDownloading || isUninstalling || !appConfig || !manifest) {
      return;
    }

    const launcherId = getManifestLauncherId(manifest, variation);

    if (installedMod && installedLauncher && launcherId) {
      if (hasMissingRequiredMods) {
        void onAction("install", manifest, variation, appConfig);
        return;
      }

      if (hasUpdate) {
        void onAction("update", manifest, variation, appConfig);
        return;
      }

      if (hasLauncherUpdate) {
        void onAction("update", getLauncherById(installedLauncher.id), variation, appConfig);
        return;
      }

      if (canRunGame || isEasterEggActive) {
        const launcherArgs = buildModLauncherArgs(manifest, manifests, {
          includeSelectedClassicMod: !appConfig.run_all_mods,
          playerInfo,
          multinier: !canRunGame && isEasterEggActive,
        });
        runGame(launcherId, launcherArgs);
      }

      return;
    }

    if (isClassicModManifest(manifest) && manifest.variations[0]) {
      void onAction("install", manifest, manifest.variations[0], appConfig);
      return;
    }

    if (!isClassicModManifest(manifest)) {
      void onAction("install", manifest, null, appConfig);
    }
  }, [
    appConfig,
    canRunGame,
    getLauncherById,
    hasLauncherUpdate,
    hasMissingRequiredMods,
    hasUpdate,
    installedLauncher,
    installedMod,
    isDownloading,
    isUninstalling,
    manifest,
    manifests,
    onAction,
    playerInfo,
    runGame,
    variation,
    isEasterEggActive,
  ]);

  const onRunMultipleInstances = useCallback(() => {
    if (isDownloading || isUninstalling || !appConfig || !manifest) {
      return;
    }

    const launcherId = getManifestLauncherId(manifest, variation);

    if (installedMod && installedLauncher && launcherId) {
      if (hasMissingRequiredMods) {
        void onAction("install", manifest, variation, appConfig);
        return;
      }

      if (hasUpdate) {
        void onAction("update", manifest, variation, appConfig);
        return;
      }

      if (hasLauncherUpdate) {
        void onAction("update", getLauncherById(installedLauncher.id), variation, appConfig);
        return;
      }

      if (canRunGame) {
        for (let index = 0; index < appConfig.gameInstancesCount; index++) {
          setTimeout(
            () => {
              const launcherArgs = buildModLauncherArgs(manifest, manifests, {
                includeSelectedClassicMod: !appConfig.run_all_mods,
                playerInfo: {
                  ...playerInfo,
                  name: `${playerInfo.name} ${index + 1}`,
                },
                multinier: true,
              });
              runGame(launcherId, launcherArgs);
            },
            !index ? 0 : index * 5000
          );
        }
      }
    }
  }, [
    appConfig,
    canRunGame,
    getLauncherById,
    hasLauncherUpdate,
    hasMissingRequiredMods,
    hasUpdate,
    installedLauncher,
    installedMod,
    isDownloading,
    isUninstalling,
    manifest,
    manifests,
    onAction,
    playerInfo,
    runGame,
    variation,
  ]);

  const manageModButton = useMemo(() => {
    if (!manifest) {
      return null;
    }

    return (
      <SpatialButton
        size="lg"
        className="px-2.5 rounded-l-lg rounded-r-none w-62.5 lg tab-button"
        isDisabled={(isGameOpened && !isEasterEggActive) || isUninstalling || !gamePath}
        focusKey="run-game"
        controllerButton={
          !isDownloading && !isUninstalling && !isGameOpened && gamePath ? "a" : null
        }
        controllerButtonClassName="absolute right-4"
        onPress={onPrimaryAction}
      >
        <div className="flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box">
          {manageModButtonIcon}
        </div>

        <div className="flex flex-col flex-1">
          {manageModButtonText}

          {downloadProgress && downloadProgress.downloaded ? (
            <div className="text-xs">
              {downloadProgress.downloaded} / {downloadProgress.total}
            </div>
          ) : null}
        </div>
      </SpatialButton>
    );
  }, [
    downloadProgress,
    gamePath,
    isDownloading,
    isEasterEggActive,
    isGameOpened,
    isUninstalling,
    manageModButtonIcon,
    manageModButtonText,
    manifest,
    onPrimaryAction,
  ]);

  return (
    <FocusContext value={focusKey}>
      <div className="flex flex-1 justify-between items-end gap-2 w-full" ref={ref}>
        {manifest ? (
          <div className="flex flex-wrap items-end gap-2">
            {appConfig && (installedMod || installedLauncher) ? (
              <div className="flex flex-col justify-end items-start gap-1 bg-light px-2 py-1 rounded-lg min-w-0 select-none">
                {appConfig && installedLauncher ? (
                  <div className="flex justify-start items-center gap-1 rounded-full min-w-0 font-semibold text-base text-dark">
                    <IconCpu size={20} />
                    <div className="overflow-hidden text-sm text-ellipsis whitespace-nowrap">
                      Launcher: {installedLauncher.version}
                    </div>
                  </div>
                ) : isDownloading ? (
                  <Spinner size="sm" color="current" className="text-dark" />
                ) : null}

                {appConfig && manifest && isClassicModManifest(manifest) && variation ? (
                  <>
                    {installedLauncher ? <Separator className="bg-dark opacity-30" /> : null}
                    <div
                      className="flex justify-start items-center gap-1 rounded-full min-w-0 font-semibold text-base text-dark"
                      title={variation.name}
                    >
                      <IconGitBranch size={20} style={{ flexShrink: "0" }} />
                      <div className="overflow-hidden text-sm text-ellipsis whitespace-nowrap">
                        Variation: {variation.name} {installedMod?.version}
                      </div>
                    </div>
                  </>
                ) : appConfig && manifest && !isClassicModManifest(manifest) && installedMod ? (
                  <>
                    {installedLauncher ? <Separator className="bg-dark opacity-30" /> : null}
                    <div className="flex justify-start items-center gap-1 rounded-full min-w-0 font-semibold text-base text-dark">
                      <IconGitBranch size={20} style={{ flexShrink: "0" }} />
                      <div className="overflow-hidden text-sm text-ellipsis whitespace-nowrap">
                        Mod: {installedMod.version}
                      </div>
                    </div>
                  </>
                ) : null}
              </div>
            ) : null}

            {appConfig && !gamePath ? (
              <div className="flex justify-start items-center gap-1 bg-light px-2 py-1 rounded-lg min-w-0 font-semibold text-base text-dark">
                <IconInfoCircleFilled size={20} />
                <div className="flex items-center text-sm">
                  Set game path in
                  <SpatialButton
                    className="ml-2 rounded-full h-4.5 active tab-button"
                    size="sm"
                    onPress={openSettings}
                  >
                    Settings
                  </SpatialButton>
                </div>
              </div>
            ) : null}
          </div>
        ) : null}

        {manifest ? (
          <div className="flex flex-col items-end gap-2">
            {!isRestrictedCosmeticMod && requiredMods.length ? (
              <div className="flex flex-col items-start gap-1 bg-light px-2 py-1 rounded-lg min-w-0 text-dark select-none">
                <div className="flex items-center gap-1 font-semibold text-sm">
                  <IconAlertSquareRounded size={18} />
                  Required mods
                </div>

                <div className="flex flex-col gap-1 w-full">
                  {requiredMods.map((requiredMod) => (
                    <div
                      key={requiredMod.id}
                      className="flex justify-between items-center gap-4 w-full text-xs"
                      title={requiredMod.id}
                    >
                      <span className="overflow-hidden text-ellipsis whitespace-nowrap">
                        {requiredMod.name}
                      </span>

                      <Chip
                        color={requiredMod.installed ? "success" : "warning"}
                        variant="primary"
                        size="sm"
                      >
                        {requiredMod.installed ? "Installed" : "Will install"}
                      </Chip>
                    </div>
                  ))}
                </div>
              </div>
            ) : null}

            {actionError && !isDownloading && !isUninstalling ? (
              <div className="flex flex-col items-start gap-1 bg-danger-soft p-4 rounded-lg max-w-100 text-danger-soft-foreground select-none">
                <div className="flex items-center gap-1 font-semibold text-sm">
                  <IconAlertSquareRounded size={18} />
                  {actionError.action === "install"
                    ? "Installation failed"
                    : actionError.action === "update"
                      ? "Update failed"
                      : "Uninstall failed"}
                </div>
                <div className="w-full text-xs wrap-break-word">{actionError.message}</div>
                <div className="flex gap-2 mt-1">
                  <Button size="sm" variant="danger" onPress={onRetry}>
                    Retry
                  </Button>
                  <Button size="sm" variant="secondary" onPress={onDismissError}>
                    Dismiss
                  </Button>
                </div>
              </div>
            ) : null}

            {isRestrictedCosmeticMod ? (
              installedMod ? (
                <SpatialButton
                  size="lg"
                  className="px-4 rounded-lg lg tab-button"
                  isDisabled={isDownloading || isUninstalling}
                  isPending={isUninstalling}
                  focusKey="run-game"
                  onPress={() => void uninstallMod()}
                >
                  <div className="flex justify-center items-center rounded-full w-9 h-9 transition-all icon-box">
                    {isUninstalling ? (
                      <Spinner size="sm" color="current" />
                    ) : (
                      <IconTrashFilled size={22} />
                    )}
                  </div>
                  <div className="flex flex-col flex-1">
                    {isUninstalling ? "Uninstalling" : "Uninstall"}
                  </div>
                </SpatialButton>
              ) : null
            ) : (
              <ButtonGroup size="lg">
                {manageModButton}
                <SpatialDropdown
                  popoverClassName={classNames("bg-light p-0 max-w-[400px] rounded-xl")}
                  placement="top start"
                >
                  <SpatialDropdownTrigger focusKey="mod-manage-actions">
                    <Button
                      size="lg"
                      className="z-5 rounded-l-none rounded-r-lg active lg tab-button"
                      isDisabled={isGameOpened || isDownloading || isUninstalling}
                      isIconOnly
                    >
                      <IconMenu2 size={26} />
                    </Button>
                  </SpatialDropdownTrigger>
                  <SpatialDropdownMenu aria-label="Dropdown menu with description">
                    {isClassicModManifest(manifest) && manifest.variations.length > 1 && variation ? (
                      <Dropdown.Section className="flex flex-col gap-1 bg-dark p-1 rounded-lg text-center">
                        <Header className="py-1 font-bold text-center text-light text-xs">
                          Switch to
                        </Header>
                        {manifest.variations
                          .filter((v) => v.id !== variation.id)
                          .map((targetVariation) => (
                            <Dropdown.Item
                              id={targetVariation.id}
                              key={targetVariation.id}
                              className="justify-center outline-hidden text-center outlined tab-button-dark rounded-md!"
                              isDisabled={isDownloading}
                              onAction={() =>
                                void onAction("install", manifest, targetVariation, appConfig)
                              }
                              textValue={targetVariation.name}
                            >
                              <Label className="font-bold text-center">{targetVariation.name}</Label>
                            </Dropdown.Item>
                          ))}
                      </Dropdown.Section>
                    ) : null}

                    {installedMod && installedLauncher && (appConfig?.gameInstancesCount ?? 1) > 1 ? (
                      <Dropdown.Item
                        id="run-multiple-instances"
                        key="run-multiple-instances"
                        className="outline-hidden text-left tab-button rounded-md!"
                        onAction={onRunMultipleInstances}
                        isDisabled={
                          !canRunGame ||
                          isGameOpened ||
                          isDownloading ||
                          isUninstalling ||
                          hasMissingRequiredMods ||
                          hasUpdate ||
                          hasLauncherUpdate
                        }
                        textValue="Run multiple instances"
                      >
                        <IconPlayerPlayFilled size={16} />
                        <Label className="font-bold whitespace-nowrap">Run multiple instances</Label>
                      </Dropdown.Item>
                    ) : null}

                    {installedMod ? (
                      <Dropdown.Item
                        id="uninstall"
                        key="uninstall"
                        className="outline-hidden text-left tab-button rounded-md!"
                        onAction={() => void uninstallMod()}
                        isDisabled={isDownloading || isUninstalling}
                        textValue="Uninstall"
                      >
                        <IconTrashFilled size={16} />
                        <Label className="font-bold">Uninstall</Label>
                      </Dropdown.Item>
                    ) : null}

                    {installedMod && installedLauncher ? (
                      <Dropdown.Item
                        id="create-desktop-shortcut"
                        key="create-desktop-shortcut"
                        className="outline-hidden text-left tab-button rounded-md!"
                        onAction={() => void createDesktopShortcut()}
                        isDisabled={isCreatingShortcut || isDownloading || !gamePath}
                        textValue="Create desktop shortcut"
                      >
                        <IconDeviceDesktopPlus size={16} />
                        <Label className="font-bold">
                          {isCreatingShortcut ? "Creating shortcut" : "Shortcut"}
                        </Label>
                      </Dropdown.Item>
                    ) : null}

                    <Dropdown.Item
                      id="settings"
                      key="settings"
                      className="outline-hidden text-left tab-button rounded-md!"
                      onAction={openSettings}
                      textValue="Settings"
                    >
                      <IconSettingsFilled size={16} />
                      <Label className="font-bold">Settings</Label>
                    </Dropdown.Item>
                  </SpatialDropdownMenu>
                </SpatialDropdown>
              </ButtonGroup>
            )}
          </div>
        ) : null}
      </div>
    </FocusContext>
  );
}

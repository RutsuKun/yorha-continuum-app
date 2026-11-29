import { Button, Card, CardBody, CardHeader } from "@nextui-org/react";
import type { EnvironmentInfo } from "@shared/environment";
import {
  IconAppWindow,
  IconBrandApple,
  IconBrandWindows,
  IconCode,
  IconCopy,
  IconDeviceGamepad2,
  IconEyeFilled,
  IconFolderOpen,
  IconGitBranch,
  IconGitMerge,
  IconLink,
  IconMinus,
  IconPackage,
  IconPencil,
  IconPlus,
  IconPuzzle,
  IconRocket,
  IconSearch,
  IconTerminal2,
  IconToggleLeft,
  IconToggleRightFilled,
} from "@tabler/icons-react";
import { ReactNode, useCallback, useEffect, useState } from "react";
import { toast } from "sonner";

import { InstalledMod } from "../config";
import { app as electronApp } from "../electron/api";
import { invoke } from "../electron/core";
import * as dialog from "../electron/dialog";
import { useAppContext } from "../hooks/use-context";
import { isClassicModManifest } from "../hooks/use-manifests";

interface ISettings {
  isEasterEggActive: boolean;
}

interface SettingsSectionProps {
  title: string;
  icon: ReactNode;
  children: ReactNode;
}

interface SettingsInfoRowProps {
  label: string;
  value: ReactNode;
  icon: ReactNode;
  actions?: ReactNode;
  title?: string;
}

function SettingsSection({ title, icon, children }: SettingsSectionProps) {
  return (
    <Card className="bg-light/95 rounded-lg max-w-[760px] !text-dark/80 nier-card">
      <CardHeader className="flex items-center gap-2 px-3 py-2 font-bold text-xs uppercase tracking-[0.08em]">
        {icon}
        <span>{title}</span>
      </CardHeader>
      <CardBody className="flex flex-col gap-2 px-2 pt-0 pb-2">{children}</CardBody>
    </Card>
  );
}

function SettingsInfoRow({ label, value, icon, actions, title }: SettingsInfoRowProps) {
  return (
    <div className="flex items-stretch gap-2 min-w-0">
      <div className="flex flex-1 items-center gap-3 bg-light border-2 border-dark/50 px-3 py-3 rounded-md min-w-0 text-dark">
        <div className="flex justify-center items-center bg-dark/10 rounded-full w-9 h-9 shrink-0">
          {icon}
        </div>
        <div className="flex flex-col min-w-0">
          <span className="font-bold text-[11px] uppercase tracking-[0.08em] opacity-70">
            {label}
          </span>
          <div
            className="mt-0.5 min-w-0 overflow-hidden font-semibold text-sm text-ellipsis whitespace-nowrap"
            title={title}
          >
            {value}
          </div>
        </div>
      </div>
      {actions ? <div className="flex gap-2 shrink-0">{actions}</div> : null}
    </div>
  );
}

function EmptyValue({ children }: { children: ReactNode }) {
  return <span className="!text-dark/90 italic">{children}</span>;
}

function formatBytes(bytes?: number | null): string {
  if (typeof bytes !== "number" || !Number.isFinite(bytes)) {
    return "Not available";
  }

  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unitIndex = 0;

  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }

  const fractionDigits = value >= 10 || unitIndex === 0 ? 0 : 1;
  return `${value.toFixed(fractionDigits)} ${units[unitIndex]}`;
}

const platformLabels: Record<string, string> = {
  aix: "AIX",
  darwin: "macOS",
  freebsd: "FreeBSD",
  linux: "Linux",
  openbsd: "OpenBSD",
  sunos: "SunOS",
  win32: "Windows",
};

const architectureLabels: Record<string, string> = {
  arm: "ARM",
  arm64: "ARM64",
  ia32: "x86",
  x64: "x64",
};

function getPlatformLabel(environmentInfo: EnvironmentInfo): string {
  const platform = platformLabels[environmentInfo.platform] ?? environmentInfo.platform;
  const arch = architectureLabels[environmentInfo.arch] ?? environmentInfo.arch;
  const machine =
    environmentInfo.machine && environmentInfo.machine !== environmentInfo.arch
      ? ` (${environmentInfo.machine})`
      : "";

  return `${platform} ${arch}${machine}`;
}

function getRuntimeVersions(environmentInfo?: EnvironmentInfo | null): string {
  if (environmentInfo === undefined) {
    return "Loading...";
  }

  if (!environmentInfo) {
    return "Not available";
  }

  const { versions } = environmentInfo;
  const entries = [
    versions.electron ? `Electron ${versions.electron}` : null,
    versions.chrome ? `Chrome ${versions.chrome}` : null,
    versions.node ? `Node ${versions.node}` : null,
    versions.v8 ? `V8 ${versions.v8}` : null,
  ].filter(Boolean);

  return entries.length ? entries.join(" / ") : "Not available";
}

function getLocaleInfo(): string {
  const timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;

  return [navigator.language, timeZone].filter(Boolean).join(" / ");
}

function InstalledItemList({
  emptyLabel,
  icon,
  items,
}: {
  emptyLabel: string;
  icon: ReactNode;
  items: Array<InstalledMod & { name: string; variationName?: string | null }>;
}) {
  if (!items.length) {
    return (
      <div className="bg-light border-2 border-dark/50 px-3 py-4 rounded-md text-dark">
        <EmptyValue>{emptyLabel}</EmptyValue>
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-2">
      {items.map((item) => (
        <div
          className="flex items-center gap-3 bg-light border-2 border-dark/50 px-3 py-3 rounded-md min-w-0 text-dark"
          key={`${item.id}-${item.variation ?? "default"}`}
          title={`${item.name} ${item.version}`}
        >
          <div className="flex justify-center items-center bg-dark/10 rounded-full w-9 h-9 shrink-0">
            {icon}
          </div>
          <div className="flex flex-col min-w-0">
            <div className="flex items-center gap-2 min-w-0">
              <span className="overflow-hidden font-bold text-sm text-ellipsis whitespace-nowrap">
                {item.name}
              </span>
              <span className="bg-dark/10 px-2 py-0.5 rounded-full font-bold text-[11px] leading-none uppercase shrink-0">
                v{item.version}
              </span>
            </div>
            {item.variationName ? (
              <span className="overflow-hidden text-xs text-dark/80 text-ellipsis whitespace-nowrap">
                Variation: {item.variationName}
              </span>
            ) : null}
          </div>
        </div>
      ))}
    </div>
  );
}

const iconButtonClassName =
  "!h-full aspect-square !min-w-0 !w-auto !opacity-1 !text-white !pointer-events-auto active tab-button";

export default function Settings({ isEasterEggActive }: ISettings) {
  const {
    appConfig,
    appDataPath,
    gamePath,
    manifests,
    winePath,
    wineAppDataPath,
    wineRuntime,
    setGamePath,
    setWinePath,
    refreshWineAppDataPath,
    detectWinePath,
    setRunAllMods,
    setGameInstancesCount,
    detectGamePath,
  } = useAppContext();

  const gameInstancesCount = appConfig?.gameInstancesCount ?? 1;

  const [isDetectingGamePath, setIsDetectingGamePath] = useState(false);
  const [isDetectingWinePath, setIsDetectingWinePath] = useState(false);
  const [environmentInfo, setEnvironmentInfo] = useState<EnvironmentInfo | null | undefined>(
    undefined
  );

  useEffect(() => {
    void refreshWineAppDataPath();
  }, [winePath, gamePath, refreshWineAppDataPath]);
  const wineRuntimePath = winePath ?? null;
  const hasWineConfiguration = wineRuntime.source !== "native";
  const wineRuntimeLabel =
    wineRuntimePath && wineRuntime.label && wineRuntime.label !== "Windows"
      ? `${wineRuntime.label} Path`
      : "Wine Path";
  const wineRuntimeAppDataLabel =
    wineRuntime.label && wineRuntime.source !== "native"
      ? `${wineRuntime.label} App Data Path`
      : "Wine App Data Path";
  const environmentInfoFallback = (
    <EmptyValue>{environmentInfo === undefined ? "Loading..." : "Not available"}</EmptyValue>
  );
  const memoryLabel = environmentInfo
    ? `${formatBytes(environmentInfo.totalMemoryBytes)} total / ${formatBytes(environmentInfo.freeMemoryBytes)} free`
    : environmentInfo === undefined
      ? "Loading..."
      : "Not available";
  const cpuLabel = environmentInfo
    ? [
        environmentInfo.cpuModel ?? "Unknown processor",
        environmentInfo.cpuCount ? `${environmentInfo.cpuCount} logical cores` : null,
      ]
        .filter(Boolean)
        .join(" / ")
    : environmentInfo === undefined
      ? "Loading..."
      : "Not available";
  const osLabel = environmentInfo
    ? `${environmentInfo.osName} ${environmentInfo.osVersion || environmentInfo.osRelease}`
    : environmentInfo === undefined
      ? "Loading..."
      : "Not available";
  const platformLabel = environmentInfo
    ? getPlatformLabel(environmentInfo)
    : environmentInfo === undefined
      ? "Loading..."
      : "Not available";
  const runtimeVersions = getRuntimeVersions(environmentInfo);
  const localeInfo = getLocaleInfo();
  const installedMods = (appConfig?.installed.mods ?? []).map((installedMod) => {
    const manifest = manifests.find((manifest) => manifest.id === installedMod.id);
    const variation = isClassicModManifest(manifest)
      ? manifest.variations.find((variation) => variation.id === installedMod.variation)
      : null;

    return {
      ...installedMod,
      name: manifest?.name ?? installedMod.id,
      variationName:
        variation?.name ?? (isClassicModManifest(manifest) ? installedMod.variation : null),
    };
  });
  const installedLaunchers = (appConfig?.installed.launchers ?? []).map((installedLauncher) => {
    return {
      ...installedLauncher,
      name: installedLauncher.id,
      variationName: installedLauncher.variation,
    };
  });

  useEffect(() => {
    if (!isEasterEggActive) {
      return;
    }

    let isMounted = true;

    electronApp
      .getEnvironmentInfo()
      .then((info) => {
        if (isMounted) {
          setEnvironmentInfo(info);
        }
      })
      .catch((error) => {
        console.error(error);

        if (isMounted) {
          setEnvironmentInfo(null);
        }
      });

    return () => {
      isMounted = false;
    };
  }, [isEasterEggActive]);

  const openFileDialog = useCallback(async () => {
    const selected = (await dialog.open({
      directory: false,
      multiple: false,
      title: "Select game executable",
      filters: [
        {
          name: "File",
          extensions: ["exe"],
        },
      ],
    })) as string;

    if (selected) {
      await setGamePath(selected);
    }
  }, [setGamePath]);

  const autoDetectGamePath = useCallback(async () => {
    setIsDetectingGamePath(true);

    try {
      const detectedGamePath = await detectGamePath();

      if (detectedGamePath) {
        toast.success("Game executable detected");
      } else {
        toast.error("Could not auto-detect game executable");
      }
    } catch (error) {
      console.error(error);
      toast.error("Could not auto-detect game executable");
    } finally {
      setIsDetectingGamePath(false);
    }
  }, [detectGamePath]);

  const openWineFileDialog = useCallback(async () => {
    const selected = (await dialog.open({
      title: "Select Wine executable",
      directory: false,
      multiple: false,
    })) as string | null;

    if (selected) {
      await setWinePath(selected);
    }
  }, [setWinePath]);

  const autoDetectWinePath = useCallback(async () => {
    setIsDetectingWinePath(true);

    try {
      const candidates = await detectWinePath({ ignoreGamePath: true });

      if (candidates.length === 1) {
        toast.success(`Wine runtime detected: ${candidates[0].label ?? candidates[0].path}`);
      } else if (candidates.length === 0) {
        toast.info("No Wine runtime detected");
      }
    } catch (error) {
      console.error(error);
      toast.error(error instanceof Error ? error.message : "Could not auto-detect Wine runtime");
    } finally {
      setIsDetectingWinePath(false);
    }
  }, [detectWinePath]);

  return (
    <div className="flex flex-col gap-4 w-full max-w-[760px]">
      {isEasterEggActive ? (
        <SettingsSection title="Environment" icon={<IconCode size={18} />}>
          <SettingsInfoRow
            label="Application"
            value={environmentInfo?.appVersion ?? environmentInfoFallback}
            icon={<IconPackage size={20} />}
            title={
              environmentInfo
                ? `${environmentInfo.appName} ${environmentInfo.appVersion}`
                : undefined
            }
          />
          <SettingsInfoRow
            label="Distribution"
            value={
              environmentInfo
                ? environmentInfo.isPackaged
                  ? "Packaged"
                  : "Development"
                : environmentInfoFallback
            }
            icon={<IconCode size={20} />}
            title={environmentInfo ? `Packaged: ${String(environmentInfo.isPackaged)}` : undefined}
          />
          <SettingsInfoRow
            label="Platform"
            value={environmentInfo ? platformLabel : environmentInfoFallback}
            icon={<IconTerminal2 size={20} />}
            title={
              environmentInfo
                ? `platform=${environmentInfo.platform}, arch=${environmentInfo.arch}, machine=${environmentInfo.machine}, osType=${environmentInfo.osType}, endianness=${environmentInfo.endianness}`
                : undefined
            }
          />
          <SettingsInfoRow
            label="OS version"
            value={environmentInfo ? osLabel : environmentInfoFallback}
            icon={<IconTerminal2 size={20} />}
            title={environmentInfo ? `release=${environmentInfo.osRelease}` : undefined}
          />
          <SettingsInfoRow
            label="Processor"
            value={environmentInfo ? cpuLabel : environmentInfoFallback}
            icon={<IconCode size={20} />}
            title={environmentInfo ? cpuLabel : undefined}
          />
          <SettingsInfoRow
            label="Memory"
            value={environmentInfo ? memoryLabel : environmentInfoFallback}
            icon={<IconPackage size={20} />}
            title={
              environmentInfo
                ? `${environmentInfo.totalMemoryBytes} total bytes / ${environmentInfo.freeMemoryBytes} free bytes`
                : undefined
            }
          />
          <SettingsInfoRow
            label="Runtime"
            value={environmentInfo ? runtimeVersions : environmentInfoFallback}
            icon={<IconTerminal2 size={20} />}
            title={environmentInfo ? runtimeVersions : undefined}
          />
          <SettingsInfoRow
            label="Locale"
            value={localeInfo || <EmptyValue>Not available</EmptyValue>}
            icon={<IconLink size={20} />}
            title={localeInfo}
          />
          <SettingsInfoRow
            label="Build mode"
            value={import.meta.env.MODE}
            icon={<IconTerminal2 size={20} />}
            title={import.meta.env.MODE}
            actions={
              <Button
                className="h-auto active tab-button"
                radius="sm"
                onPress={() => invoke("open_devtools")}
              >
                Open DevTools
              </Button>
            }
          />
          <SettingsInfoRow
            label="Release channel"
            value={APP_RELEASE_CHANNEL}
            icon={<IconTerminal2 size={20} />}
            title={APP_RELEASE_CHANNEL}
          />
          <SettingsInfoRow
            label="Location"
            value={window.location.href}
            icon={<IconLink size={20} />}
            title={window.location.href}
          />
        </SettingsSection>
      ) : null}

      <SettingsSection title="Storage" icon={<IconFolderOpen size={18} />}>
        <SettingsInfoRow
          label="App data path"
          value={appDataPath || <EmptyValue>Not available</EmptyValue>}
          icon={<IconFolderOpen size={20} />}
          title={appDataPath}
          actions={
            <Button
              className={iconButtonClassName}
              size="lg"
              isIconOnly
              radius="sm"
              title="Open app data folder"
              aria-label="Open app data folder"
              isDisabled={!appDataPath}
              onPress={() => invoke("open_folder", { path: appDataPath })}
            >
              <IconEyeFilled size={24} />
            </Button>
          }
        />
        {hasWineConfiguration ? (
          <SettingsInfoRow
            label={wineRuntimeAppDataLabel}
            value={wineAppDataPath || <EmptyValue>Not available</EmptyValue>}
            icon={<IconFolderOpen size={20} />}
            title={wineAppDataPath ?? undefined}
            actions={
              <>
                <Button
                  className={iconButtonClassName}
                  size="lg"
                  isIconOnly
                  radius="sm"
                  title="Open Wine app data folder"
                  aria-label="Open Wine app data folder"
                  isDisabled={!wineAppDataPath}
                  onPress={() => invoke("open_folder", { path: wineAppDataPath })}
                >
                  <IconEyeFilled size={24} />
                </Button>
              </>
            }
          />
        ) : null}
      </SettingsSection>

      <SettingsSection title="Game" icon={<IconDeviceGamepad2 size={18} />}>
        <SettingsInfoRow
          label="NieR:Automata executable"
          value={gamePath || <EmptyValue>Not configured</EmptyValue>}
          icon={<IconDeviceGamepad2 size={20} />}
          title={gamePath}
          actions={
            <>
              <Button
                className={iconButtonClassName}
                size="lg"
                isIconOnly
                radius="sm"
                title="Auto-detect game executable"
                aria-label="Auto-detect game executable"
                isLoading={isDetectingGamePath}
                isDisabled={isDetectingGamePath}
                onPress={autoDetectGamePath}
              >
                <IconSearch size={24} />
              </Button>
              <Button
                className={iconButtonClassName}
                size="lg"
                isIconOnly
                radius="sm"
                title="Select game executable"
                aria-label="Select game executable"
                onPress={openFileDialog}
              >
                <IconPencil size={24} />
              </Button>
            </>
          }
        />

        {hasWineConfiguration ? (
          <SettingsInfoRow
            label={wineRuntimeLabel}
            value={
              <div className="flex items-center gap-2 min-w-0">
                <span className="overflow-hidden text-ellipsis whitespace-nowrap">
                  {wineRuntimePath ?? <EmptyValue>Not detected</EmptyValue>}
                </span>
                {wineRuntimePath && wineRuntime.source ? (
                  <span className="bg-dark/10 px-2 py-0.5 rounded-full font-bold text-[11px] leading-none uppercase shrink-0">
                    {wineRuntime.source}
                  </span>
                ) : null}
              </div>
            }
            icon={<IconTerminal2 size={20} />}
            title={
              wineRuntimePath
                ? wineRuntime.source
                  ? `${wineRuntimePath} (${wineRuntime.source})`
                  : wineRuntimePath
                : undefined
            }
            actions={
              <>
                <Button
                  className={iconButtonClassName}
                  size="lg"
                  isIconOnly
                  radius="sm"
                  title="Auto-detect Wine runtime"
                  aria-label="Auto-detect Wine runtime"
                  isLoading={isDetectingWinePath}
                  isDisabled={isDetectingWinePath}
                  onPress={autoDetectWinePath}
                >
                  <IconSearch size={24} />
                </Button>
                <Button
                  className={iconButtonClassName}
                  size="lg"
                  isIconOnly
                  radius="sm"
                  title="Select Wine executable"
                  aria-label="Select Wine executable"
                  onPress={openWineFileDialog}
                >
                  <IconPencil size={24} />
                </Button>
              </>
            }
          />
        ) : null}

        <SettingsInfoRow
          label="Run all mods"
          value={appConfig?.run_all_mods ? "Enabled" : "Disabled"}
          icon={<IconPuzzle size={20} />}
          title="Run every installed mod when pressing Play"
          actions={
            <Button
              className={iconButtonClassName}
              size="lg"
              isIconOnly
              radius="sm"
              title="Toggle run all mods"
              aria-label="Toggle run all mods"
              onPress={() => setRunAllMods(!appConfig?.run_all_mods)}
            >
              {appConfig?.run_all_mods ? (
                <IconToggleRightFilled size={24} />
              ) : (
                <IconToggleLeft size={24} />
              )}
            </Button>
          }
        />

        <SettingsInfoRow
          label="Game instances count"
          value={gameInstancesCount}
          icon={<IconCopy size={20} />}
          title="Number of game instances to run (1-5)"
          actions={
            <>
              <Button
                className={iconButtonClassName}
                size="lg"
                isIconOnly
                radius="sm"
                title="Decrease instances count"
                aria-label="Decrease instances count"
                isDisabled={gameInstancesCount <= 1}
                onPress={() => setGameInstancesCount(gameInstancesCount - 1)}
              >
                <IconMinus size={20} />
              </Button>
              <Button
                className={iconButtonClassName}
                size="lg"
                isIconOnly
                radius="sm"
                title="Increase instances count"
                aria-label="Increase instances count"
                isDisabled={gameInstancesCount >= 5}
                onPress={() => setGameInstancesCount(gameInstancesCount + 1)}
              >
                <IconPlus size={20} />
              </Button>
            </>
          }
        />
      </SettingsSection>

      <SettingsSection title="Installed" icon={<IconPackage size={18} />}>
        <InstalledItemList
          emptyLabel="No installed mods"
          icon={<IconPuzzle size={20} />}
          items={installedMods}
        />
        <InstalledItemList
          emptyLabel="No installed launchers"
          icon={<IconRocket size={20} />}
          items={installedLaunchers}
        />
      </SettingsSection>

      <SettingsSection title="App" icon={<IconAppWindow size={18} />}>
        <SettingsInfoRow
          icon={<IconGitBranch size={20} />}
          label="Channel"
          value={APP_RELEASE_CHANNEL}
          title={APP_RELEASE_CHANNEL}
        />
        <SettingsInfoRow
          icon={
            APP_RELEASE_PLATFORM === "win" ? (
              <IconBrandWindows size={20} />
            ) : APP_RELEASE_PLATFORM === "mac" ? (
              <IconBrandApple size={20} />
            ) : (
              <IconTerminal2 size={20} />
            )
          }
          label="Platform"
          value={APP_RELEASE_PLATFORM}
          title={APP_RELEASE_PLATFORM}
        />
        <SettingsInfoRow
          icon={<IconGitMerge size={20} />}
          label="Version"
          value={APP_VERSION}
          title={APP_VERSION}
        />
      </SettingsSection>

      {isEasterEggActive ? (
        <SettingsSection title="Configuration" icon={<IconCode size={18} />}>
          <code className="block bg-light border-2 border-dark/50 p-3 rounded-md max-h-[300px] overflow-auto text-dark text-xs">
            <pre className="whitespace-pre-wrap">{JSON.stringify(appConfig, null, 4)}</pre>
          </code>
        </SettingsSection>
      ) : null}
    </div>
  );
}

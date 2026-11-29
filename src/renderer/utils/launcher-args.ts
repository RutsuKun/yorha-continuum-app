import {
  Manifest,
  ModManifest,
  NamsModManifest,
  PlayableModManifest,
  PlayerInfo,
} from "@renderer/interfaces";

function getFileName(filePath: string): string {
  return filePath.split(/[\\/]/).filter(Boolean).pop() ?? filePath;
}

function isClassicModManifest(manifest: Manifest): manifest is ModManifest {
  return manifest.type === "mod";
}

function isNamsModManifest(manifest: Manifest): manifest is NamsModManifest {
  return manifest.type === "nams-mod";
}

function addOnlyArg(args: string[], filePath: string) {
  args.push("--only", getFileName(filePath));
}

export function encodePlayerInfoToBase64(playerInfo: PlayerInfo): string {
  const json = JSON.stringify(playerInfo);
  const bytes = new TextEncoder().encode(json);
  let binary = "";
  for (let i = 0; i < bytes.length; i++) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary);
}

export function buildPlayerInfoLauncherArgs(playerInfo: PlayerInfo): string[] {
  const base64 = encodePlayerInfoToBase64(playerInfo);
  return ["--plugin-arg", `mp-player-info="${base64}"`];
}

export function buildModLauncherArgs(
  manifest: PlayableModManifest,
  manifests: PlayableModManifest[],
  options: {
    includeSelectedClassicMod: boolean;
    count?: number;
    playerInfo?: PlayerInfo;
    multinier?: boolean;
  }
): string[] {
  const args: string[] = [];

  if (isClassicModManifest(manifest) && options.includeSelectedClassicMod) {
    addOnlyArg(args, manifest.file);
  }

  if (isNamsModManifest(manifest)) {
    for (const requiredModId of manifest.required_mods ?? []) {
      const requiredManifest = manifests.find((item) => item.id === requiredModId);

      if (requiredManifest && isClassicModManifest(requiredManifest)) {
        addOnlyArg(args, requiredManifest.file);
      }
    }
  }

  if (typeof options.count === "number" && options.count > 1) {
    args.push("--count", String(options.count));
  }

  if (options.playerInfo) {
    args.push(...buildPlayerInfoLauncherArgs(options.playerInfo));
  }

  if (options.multinier) {
    args.push("--multinier");
  }

  return args;
}

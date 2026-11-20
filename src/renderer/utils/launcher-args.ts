import { Manifest, ModManifest, NamsModManifest, PlayableModManifest } from "@renderer/interfaces";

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

export function buildModLauncherArgs(
  manifest: PlayableModManifest,
  manifests: PlayableModManifest[],
  options: { includeSelectedClassicMod: boolean; count?: number }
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

  return args;
}

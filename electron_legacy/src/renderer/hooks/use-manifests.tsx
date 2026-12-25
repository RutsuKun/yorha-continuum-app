import type { NexusBundledManifest } from "@shared/nexusBundle";
import { useCallback, useEffect, useMemo, useState } from "react";

import { core } from "../electron/api";
import { fetch as electronFetch } from "../electron/http";
import {
  LauncherManifest,
  Manifest,
  ManifestRelease,
  ModManifest,
  ModManifestVariation,
  NamsModManifest,
  PlayableModManifest,
} from "../interfaces";
import { isNexusModsBuild } from "../release-profiles";
import { withFreshReleaseRequest } from "../utils/release-fetch";

const fetch = core.isElectron() ? electronFetch : window.fetch;

let cachedBundledManifestPromise: Promise<NexusBundledManifest | null> | null = null;

export const getBundledManifest = async (): Promise<NexusBundledManifest | null> => {
  if (!isNexusModsBuild || !core.isElectron()) {
    return null;
  }

  if (!cachedBundledManifestPromise) {
    cachedBundledManifestPromise = window.electronAPI.nexusGetBundledManifest().catch((error) => {
      cachedBundledManifestPromise = null;
      throw error;
    });
  }

  return cachedBundledManifestPromise;
};

export const fetchBundledRelease = async (manifestId: string): Promise<ManifestRelease> => {
  const bundledManifest = await getBundledManifest();
  const bundledItem = bundledManifest?.items?.[manifestId];

  if (!bundledItem) {
    throw new Error(`Bundled release metadata is unavailable for "${manifestId}".`);
  }

  return bundledItem.release;
};

export const fetchRelease = async (url: string): Promise<ManifestRelease> => {
  console.log("[FETCH RELEASE] url: ", url);
  const [requestUrl, requestInit] = withFreshReleaseRequest(url, { method: "GET" });
  const response = await fetch(requestUrl, requestInit);

  if (!response.ok) {
    throw new Error(`Release request failed: ${response.status} ${response.statusText}`);
  }

  return response.json() as Promise<ManifestRelease>;
};

export const isClassicModManifest = (manifest: Manifest): manifest is ModManifest =>
  manifest.type === "mod";
export const isNamsModManifest = (manifest: Manifest): manifest is NamsModManifest =>
  manifest.type === "nams-mod";
export const isLauncherManifest = (manifest: Manifest): manifest is LauncherManifest =>
  manifest.type === "launcher";
export const getManifestLauncherId = (
  manifest: PlayableModManifest,
  variation: ModManifestVariation | null
) => (isClassicModManifest(manifest) ? (variation?.launcher ?? null) : manifest.launcher);

export default function useManifests() {
  const [manifestsState, setManifestsState] = useState<"loading" | "fetched" | "error">("loading");
  const [manifests, setManifests] = useState<PlayableModManifest[]>([]);
  const [launchers, setLaunchers] = useState<LauncherManifest[]>([]);

  const fetchManifestsList = useCallback(async (): Promise<Manifest[]> => {
    const [requestUrl, requestInit] = withFreshReleaseRequest(
      `http://releases.yasupa.de/manifests.json`,
      { method: "GET" }
    );
    const response = await fetch(requestUrl, requestInit);

    if (!response.ok) {
      throw new Error(`Manifest request failed: ${response.status} ${response.statusText}`);
    }

    const data = (await response.json()) as Manifest[];

    if (!Array.isArray(data)) {
      throw new Error("Manifest response is not a list");
    }

    return data;
  }, []);

  const fetchManifests = useCallback(async () => {
    try {
      const list = await fetchManifestsList();

      setManifests(
        list.filter(
          (item): item is PlayableModManifest =>
            isClassicModManifest(item) || isNamsModManifest(item)
        )
      );
      setLaunchers(list.filter((item): item is LauncherManifest => isLauncherManifest(item)));
      setManifestsState("fetched");

      console.log("[useManifests] fetchManifests allManifests: ", list);
    } catch (err) {
      console.log("ERROR", err);
      setManifestsState("error");
    }
  }, [fetchManifestsList]);

  useEffect(() => {
    setManifests([]);
    setLaunchers([]);
    setManifestsState("loading");
    void fetchManifests();
  }, [fetchManifests]);

  return useMemo(
    () => ({
      manifests,
      manifestsState,
      launchers,
      fetchManifests,
    }),
    [manifests, manifestsState, launchers, fetchManifests]
  );
}

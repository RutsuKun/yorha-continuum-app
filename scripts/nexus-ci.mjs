import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { getChangelogForVersion } from "./changelog.mjs";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const releaseProfilesPath = path.join(rootDir, "release-profiles.json");
const packageJsonPath = path.join(rootDir, "package.json");

const NEXUS_V3_API_BASE = (
  process.env.NEXUSMODS_API_BASE?.trim() || "https://api.nexusmods.com/v3"
).replace(/\/+$/, "");
const NEXUS_V2_GRAPHQL_URL = "https://api.nexusmods.com/v2/graphql";
const MAX_DESCRIPTION_LENGTH = 255;
const UPLOAD_CONCURRENCY = 6;
const SUPPORTED_PLATFORMS = ["win", "mac-x64", "mac-arm64", "linux"];
const PLATFORM_LABELS = {
  win: "Windows",
  "mac-x64": "macOS (Intel)",
  "mac-arm64": "macOS (Apple Silicon)",
  linux: "Linux",
};
const VALID_CATEGORIES = new Set(["main", "optional", "miscellaneous"]);

function printUsage() {
  console.log(`
Nexus Mods CI Tool for YoRHa: Continuum

Usage:
  node scripts/nexus-ci.mjs <command> [options]

Commands:
  status                 Show current Nexus Mods file entries for win, mac-x64, mac-arm64, and linux
  pack                   Package the Nexus release artifact into a .zip (zips win-unpacked on win)
  init                   Create a brand-new file entry on Nexus Mods (POST /v3/mod-files)
  upload                 Upload a new version to an existing file entry (POST /v3/mod-files/{id}/versions)

Common Options:
  --platform <target>          win | mac-x64 | mac-arm64 | linux (defaults to current OS/arch)
  --version <ver>              Nexus release version (defaults to NEXUS_APP_VERSION -> release-profiles.json nexusMods.version -> package.json version)
  --file <path>                Explicit file/archive/directory to upload (auto-detected if omitted)
  --name <displayName>         Display name on Nexus Mods
  --description <text>         File description (max 255 chars)
  --category <cat>             main | optional | miscellaneous (default: main)
  --api-key <key>              Nexus Mods API key (or set NEXUSMODS_API_KEY env var)
  --dry-run                    Validate & prepare archive without uploading to Nexus Mods

init Options:
  --save                       Write the created file ID into release-profiles.json

upload Options:
  --file-id <id>               Override target file group ID from release-profiles.json
  --changelog <text>           Explicit changelog text (defaults to CHANGELOG.md entry for version)
  --no-changelog               Skip posting a changelog entry
  --no-archive                 Do not archive the previous file version
  --skip-pack                  Reuse existing .zip archive if already present (default: false)
  --update-mod-version         Also update the main mod page version (default: false)

Examples:
  npm run nexus:status
  npm run nexus:pack -- --platform win
  NEXUSMODS_API_KEY=xxx npm run nexus:init -- --platform mac-arm64 --save
  NEXUSMODS_API_KEY=xxx npm run nexus:init -- --platform mac-x64 --save
  NEXUSMODS_API_KEY=xxx npm run nexus:upload -- --platform win
`.trim());
}

function parseArgs(argv) {
  const [command, ...rest] = argv;
  const options = {};

  for (let i = 0; i < rest.length; i++) {
    const token = rest[i];
    if (!token.startsWith("--")) {
      continue;
    }

    const eqIndex = token.indexOf("=");
    if (eqIndex !== -1) {
      const key = token.slice(2, eqIndex);
      options[key] = token.slice(eqIndex + 1);
      continue;
    }

    const key = token.slice(2);
    const next = rest[i + 1];
    if (next !== undefined && !next.startsWith("--")) {
      options[key] = next;
      i++;
    } else {
      options[key] = true;
    }
  }

  return { command, options };
}

function detectPlatform() {
  if (process.platform === "win32") {
    return "win";
  }
  if (process.platform === "darwin") {
    return process.arch === "arm64" ? "mac-arm64" : "mac-x64";
  }
  return "linux";
}

function readJson(filePath) {
  return JSON.parse(readFileSync(filePath, "utf8"));
}

function getNexusProfile() {
  const profiles = readJson(releaseProfilesPath);
  const nexusProfile = profiles.find((p) => p.distribution === "nexus" || p.channel === "nexus");
  if (!nexusProfile?.nexusMods) {
    throw new Error("Could not find a Nexus Mods release profile in release-profiles.json");
  }
  return { profiles, nexusProfile };
}

function resolveNexusVersion(options, nexusProfile, packageVersion) {
  return (
    (typeof options.version === "string" ? options.version.trim() : "") ||
    process.env.NEXUS_APP_VERSION?.trim() ||
    nexusProfile.nexusMods.version?.trim() ||
    packageVersion
  );
}

function createApiClient(apiKey, appVersion) {
  return async function apiFetch(endpoint, init = {}) {
    const response = await fetch(`${NEXUS_V3_API_BASE}${endpoint}`, {
      ...init,
      headers: {
        "Content-Type": "application/json",
        apikey: apiKey,
        "User-Agent": `YoRHa-Continuum-CI/${appVersion}`,
        ...init.headers,
      },
    });
    return response;
  };
}

function requireApiKey(options) {
  const key =
    (typeof options["api-key"] === "string" ? options["api-key"].trim() : "") ||
    process.env.NEXUSMODS_API_KEY?.trim() ||
    "";

  if (!key) {
    throw new Error(
      "Missing Nexus Mods API key. Set NEXUSMODS_API_KEY environment variable or pass --api-key."
    );
  }
  return key;
}

function requirePlatform(options) {
  const platform = typeof options.platform === "string" ? options.platform.trim() : detectPlatform();
  if (!SUPPORTED_PLATFORMS.includes(platform)) {
    throw new Error(`Unsupported platform "${platform}". Expected one of: ${SUPPORTED_PLATFORMS.join(", ")}`);
  }
  return platform;
}

function requireCategory(options) {
  const category = typeof options.category === "string" ? options.category.trim().toLowerCase() : "main";
  if (!VALID_CATEGORIES.has(category)) {
    throw new Error(`Invalid category "${category}". Expected: main, optional, or miscellaneous`);
  }
  return category;
}

async function zipPathToArchive(sourcePath, outputZipPath) {
  await fs.mkdir(path.dirname(outputZipPath), { recursive: true });
  await fs.rm(outputZipPath, { force: true });

  const stats = await fs.stat(sourcePath);
  const isDirectory = stats.isDirectory();

  console.log(`[Nexus CI] Creating archive ${outputZipPath} from ${sourcePath}...`);

  if (process.platform === "win32") {
    const escapedSource = sourcePath.replace(/'/g, "''");
    const escapedOutput = outputZipPath.replace(/'/g, "''");
    const psScript = isDirectory
      ? `Add-Type -AssemblyName System.IO.Compression; Add-Type -AssemblyName System.IO.Compression.FileSystem; $root = (Get-Item -LiteralPath '${escapedSource}').FullName.TrimEnd('\\'); $zip = [System.IO.Compression.ZipFile]::Open('${escapedOutput}', [System.IO.Compression.ZipArchiveMode]::Create); try { Get-ChildItem -LiteralPath $root -Recurse -File | ForEach-Object { $rel = $_.FullName.Substring($root.Length + 1).Replace('\\', '/'); [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $_.FullName, $rel, [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null } } finally { $zip.Dispose() }`
      : `Add-Type -AssemblyName System.IO.Compression; Add-Type -AssemblyName System.IO.Compression.FileSystem; $zip = [System.IO.Compression.ZipFile]::Open('${escapedOutput}', [System.IO.Compression.ZipArchiveMode]::Create); try { [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, '${escapedSource}', '${path.basename(sourcePath).replace(/'/g, "''")}', [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null } finally { $zip.Dispose() }`;

    const result = spawnSync(
      "powershell.exe",
      ["-NoProfile", "-NonInteractive", "-Command", psScript],
      { stdio: "inherit" }
    );
    if (result.status !== 0) {
      throw new Error(`PowerShell ZipFile failed with exit code ${result.status}`);
    }
    return outputZipPath;
  }

  const zipArgs = isDirectory
    ? ["-r", "-q", outputZipPath, "."]
    : ["-q", outputZipPath, path.basename(sourcePath)];
  const cwd = isDirectory ? sourcePath : path.dirname(sourcePath);

  const result = spawnSync("zip", zipArgs, { cwd, stdio: "inherit" });
  if (result.status !== 0) {
    throw new Error(`zip failed with exit code ${result.status}`);
  }
  return outputZipPath;
}

async function resolveAndPackArtifact(
  platform,
  version,
  explicitFile,
  outZipPath,
  skipPackIfExists = false
) {
  const releaseDir = path.join(rootDir, "releases", "nexus", version);
  const defaultZipName = `yorha-network_${platform}_${version}.zip`;
  const targetZip = outZipPath ? path.resolve(outZipPath) : path.join(releaseDir, defaultZipName);

  if (explicitFile) {
    const resolved = path.resolve(explicitFile);
    if (!existsSync(resolved)) {
      throw new Error(`Specified file does not exist: ${resolved}`);
    }

    const stats = statSync(resolved);
    if (!stats.isDirectory() && /\.(zip|7z|rar)$/i.test(resolved)) {
      return resolved;
    }

    if (skipPackIfExists && existsSync(targetZip)) {
      console.log(`[Nexus CI] Reusing existing archive: ${targetZip}`);
      return targetZip;
    }

    return zipPathToArchive(resolved, targetZip);
  }

  if (!existsSync(releaseDir)) {
    throw new Error(
      `Release directory not found: ${releaseDir}. Run "npm run release:nexus" first or pass --file.`
    );
  }

  if (skipPackIfExists && existsSync(targetZip)) {
    console.log(`[Nexus CI] Reusing existing archive: ${targetZip}`);
    return targetZip;
  }

  if (platform === "win") {
    const winUnpackedDir = path.join(releaseDir, "win-unpacked");
    if (!existsSync(winUnpackedDir)) {
      throw new Error(
        `Windows unpacked directory not found: ${winUnpackedDir}. Run "npm run release:nexus" first or pass --file.`
      );
    }

    return zipPathToArchive(winUnpackedDir, targetZip);
  }

  const entries = await fs.readdir(releaseDir);

  if (platform === "mac-x64" || platform === "mac-arm64") {
    const arch = platform === "mac-arm64" ? "arm64" : "x64";
    const existingZip = entries.find(
      (e) => e.endsWith(".zip") && e.includes("mac") && e.includes(arch)
    );
    if (skipPackIfExists && existingZip) {
      const zipPath = path.join(releaseDir, existingZip);
      console.log(`[Nexus CI] Reusing existing archive: ${zipPath}`);
      return zipPath;
    }
    const dmg = entries.find((e) => e.endsWith(".dmg") && e.includes(arch));
    if (dmg) {
      return zipPathToArchive(path.join(releaseDir, dmg), targetZip);
    }
    if (existingZip) {
      return path.join(releaseDir, existingZip);
    }
    throw new Error(
      `No macOS (${arch}) .zip or .dmg artifact found in ${releaseDir}. Pass --file explicitly.`
    );
  }

  if (platform === "linux") {
    const existingZip = entries.find((e) => e.endsWith(".zip") && e.includes("linux"));
    if (skipPackIfExists && existingZip) {
      const zipPath = path.join(releaseDir, existingZip);
      console.log(`[Nexus CI] Reusing existing archive: ${zipPath}`);
      return zipPath;
    }
    const appImage = entries.find((e) => e.endsWith(".AppImage"));
    if (appImage) {
      return zipPathToArchive(path.join(releaseDir, appImage), targetZip);
    }
    if (existingZip) {
      return path.join(releaseDir, existingZip);
    }
    throw new Error(`No Linux .zip or .AppImage artifact found in ${releaseDir}. Pass --file explicitly.`);
  }

  throw new Error(`Cannot locate artifact for platform ${platform}`);
}

async function uploadPart(fileHandle, partUrl, partNumber, totalParts, partSize) {
  const buffer = Buffer.alloc(partSize);
  const offset = (partNumber - 1) * partSize;
  const { bytesRead } = await fileHandle.read(buffer, 0, partSize, offset);
  const partData = bytesRead < partSize ? buffer.subarray(0, bytesRead) : buffer;

  console.log(`[Nexus CI] Uploading part ${partNumber}/${totalParts} (${bytesRead} bytes)...`);
  const response = await fetch(partUrl, {
    method: "PUT",
    headers: {
      "Content-Type": "application/octet-stream",
      "Content-Length": String(bytesRead),
    },
    body: partData,
  });

  if (!response.ok) {
    throw new Error(`Failed to upload part ${partNumber}: ${response.status} ${await response.text()}`);
  }

  const etag = response.headers.get("ETag");
  if (!etag) {
    throw new Error(`Missing ETag header for part ${partNumber}`);
  }

  return { partNumber, etag: etag.replace(/"/g, "") };
}

async function uploadArchiveToNexus(archivePath, api) {
  const { size: fileSize } = statSync(archivePath);
  const filename = path.basename(archivePath);

  console.log(`[Nexus CI] Creating multipart upload for ${filename} (${fileSize} bytes)...`);
  const createRes = await api("/uploads/multipart", {
    method: "POST",
    body: JSON.stringify({
      filename,
      size_bytes: String(fileSize),
    }),
  });

  if (!createRes.ok) {
    throw new Error(`Failed to create multipart upload: ${createRes.status} - ${await createRes.text()}`);
  }

  const {
    data: { id: uploadId, part_presigned_urls: partUrls, part_size_bytes: partSize, complete_presigned_url: completeUrl },
  } = await createRes.json();

  console.log(
    `[Nexus CI] Upload session ${uploadId}: ${partUrls.length} part(s), ${partSize} bytes/part`
  );

  const fileHandle = await fs.open(archivePath, "r");
  const parts = [];
  try {
    for (let i = 0; i < partUrls.length; i += UPLOAD_CONCURRENCY) {
      const batch = partUrls.slice(i, i + UPLOAD_CONCURRENCY);
      const batchResults = await Promise.all(
        batch.map((url, idx) => uploadPart(fileHandle, url, i + idx + 1, partUrls.length, partSize))
      );
      parts.push(...batchResults);
    }
  } finally {
    await fileHandle.close();
  }

  const completeXml = `<CompleteMultipartUpload>\n${parts
    .map((p) => `  <Part>\n    <PartNumber>${p.partNumber}</PartNumber>\n    <ETag>${p.etag}</ETag>\n  </Part>`)
    .join("\n")}\n</CompleteMultipartUpload>`;

  console.log("[Nexus CI] Completing multipart upload...");
  const completeRes = await fetch(completeUrl, {
    method: "POST",
    headers: { "Content-Type": "application/xml" },
    body: completeXml,
  });
  if (!completeRes.ok) {
    throw new Error(
      `Failed to complete multipart upload: ${completeRes.status} ${await completeRes.text()}`
    );
  }

  console.log("[Nexus CI] Finalising upload...");
  const finaliseRes = await api(`/uploads/${uploadId}/finalise`, { method: "POST" });
  if (!finaliseRes.ok) {
    throw new Error(`Failed to finalise upload: ${finaliseRes.status} - ${await finaliseRes.text()}`);
  }

  for (let attempt = 0; attempt < 60; attempt++) {
    const pollRes = await api(`/uploads/${uploadId}`, { method: "GET" });
    if (!pollRes.ok) {
      throw new Error(`Failed to poll upload state: ${pollRes.status} - ${await pollRes.text()}`);
    }

    const { data } = await pollRes.json();
    console.log(`[Nexus CI] Upload ${uploadId} state: ${data.state}`);
    if (data.state === "available") {
      return uploadId;
    }

    const delayMs = Math.min(2000 * Math.pow(1.5, attempt), 30000);
    await new Promise((resolve) => setTimeout(resolve, delayMs));
  }

  throw new Error(`Timed out waiting for upload ${uploadId} to become available`);
}

async function handleStatus(appVersion) {
  const { nexusProfile } = getNexusProfile();
  const { gameId, modId, modUid, fileGroupId, fileGroupIds } = nexusProfile.nexusMods;

  const response = await fetch(NEXUS_V2_GRAPHQL_URL, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "User-Agent": `YoRHa-Continuum-CI/${appVersion}`,
    },
    body: JSON.stringify({
      query: `
        query($gameIdStr: ID!, $modIdStr: ID!) {
          modFiles(gameId: $gameIdStr, modId: $modIdStr) {
            fileId
            groupId
            modUid
            sqid
            name
            version
            category
            date
          }
        }
      `,
      variables: { gameIdStr: String(gameId), modIdStr: String(modId) },
    }),
  });

  if (!response.ok) {
    throw new Error(`GraphQL query failed: ${response.status} ${response.statusText}`);
  }

  const payload = await response.json();
  const files = payload?.data?.modFiles ?? [];

  console.log(`Mod: ${nexusProfile.nexusMods.gameDomain} #${modId} (modUid=${modUid})`);
  console.log(`Core package.json version : ${appVersion}`);
  console.log(
    `Configured Nexus version  : ${process.env.NEXUS_APP_VERSION?.trim() || nexusProfile.nexusMods.version?.trim() || appVersion}\n`
  );

  for (const platform of SUPPORTED_PLATFORMS) {
    const groupId = fileGroupIds?.[platform] ?? (platform === "win" ? fileGroupId : null);
    if (!groupId) {
      console.log(`  ${platform.padEnd(9)} : (not initialized)`);
      continue;
    }

    const groupFiles = files
      .filter((f) => f.groupId === Number(groupId))
      .sort((a, b) => (b.date ?? 0) - (a.date ?? 0));
    const active = groupFiles.find((f) => f.category !== "ARCHIVED" && f.category !== "OLD_VERSION");
    const latest = active ?? groupFiles[0];

    if (!latest) {
      console.log(`  ${platform.padEnd(9)} : groupId=${groupId} (no files found on Nexus Mods)`);
    } else {
      console.log(
        `  ${platform.padEnd(9)} : groupId=${groupId} | v${latest.version} | ${latest.category} | "${latest.name}" (fileId=${latest.fileId}, sqid=${latest.sqid})`
      );
    }
  }
}

async function handlePack(options, appVersion) {
  const platform = requirePlatform(options);
  const { nexusProfile } = getNexusProfile();
  const version = resolveNexusVersion(options, nexusProfile, appVersion);
  const archivePath = await resolveAndPackArtifact(
    platform,
    version,
    typeof options.file === "string" ? options.file : undefined,
    typeof options.out === "string" ? options.out : undefined
  );
  console.log(`[Nexus CI] Packed archive ready: ${archivePath}`);
}

async function lookupChangelogMarkdown(version) {
  const candidates = [version];
  const baseSemverMatch = version.match(/^(\d+\.\d+\.\d+)\.\d+$/);
  if (baseSemverMatch) {
    candidates.push(baseSemverMatch[1]);
  }

  for (const candidate of candidates) {
    try {
      const entry = await getChangelogForVersion(rootDir, candidate);
      if (entry?.markdown?.trim()) {
        return entry.markdown.trim();
      }
    } catch {
      // Try next candidate version
    }
  }

  return null;
}

function formatDescriptionFromChangelog(markdown) {
  const plain = markdown
    .replace(/\r\n/g, "\n")
    .split("\n")
    .map((line) =>
      line
        .trim()
        .replace(/^#{1,6}\s+/, "")
        .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
        .replace(/[*_`]+/g, "")
    )
    .filter(Boolean)
    .join("\n");

  if (!plain) {
    return null;
  }

  if (plain.length <= MAX_DESCRIPTION_LENGTH) {
    return plain;
  }

  return `${plain.slice(0, MAX_DESCRIPTION_LENGTH - 3).trimEnd()}...`;
}

async function resolveDescription(options, version, platformLabel) {
  if (typeof options.description === "string") {
    return options.description.trim();
  }

  const changelogMarkdown = await lookupChangelogMarkdown(version);
  if (changelogMarkdown) {
    const formatted = formatDescriptionFromChangelog(changelogMarkdown);
    if (formatted) {
      return formatted;
    }
  }

  return `YoRHa: Continuum for ${platformLabel}. Extract and run directly without modifying your NieR: Automata installation.`;
}

async function handleInit(options, appVersion) {
  const platform = requirePlatform(options);
  const category = requireCategory(options);
  const { profiles, nexusProfile } = getNexusProfile();
  const version = resolveNexusVersion(options, nexusProfile, appVersion);
  const modUid = nexusProfile.nexusMods.modUid;

  if (!modUid) {
    throw new Error("nexusMods.modUid is required in release-profiles.json for init");
  }

  const label = PLATFORM_LABELS[platform];
  const name =
    typeof options.name === "string"
      ? options.name.trim()
      : `YoRHa Network (${label}) ${version}`;
  const description = await resolveDescription(options, version, label);

  if (description.length > MAX_DESCRIPTION_LENGTH) {
    throw new Error(
      `Description is ${description.length} characters; Nexus Mods max is ${MAX_DESCRIPTION_LENGTH}.`
    );
  }

  const archivePath = await resolveAndPackArtifact(
    platform,
    version,
    typeof options.file === "string" ? options.file : undefined
  );

  if (options["dry-run"]) {
    console.log("[Nexus CI] Dry run — would create new mod file entry:");
    console.log(
      JSON.stringify(
        {
          endpoint: `${NEXUS_V3_API_BASE}/mod-files`,
          mod_id: modUid,
          platform,
          archivePath,
          name,
          version,
          description,
          file_category: category,
        },
        null,
        2
      )
    );
    return;
  }

  const apiKey = requireApiKey(options);
  const api = createApiClient(apiKey, appVersion);
  const uploadId = await uploadArchiveToNexus(archivePath, api);

  console.log("[Nexus CI] Creating new mod file entry via POST /v3/mod-files...");
  const createRes = await api("/mod-files", {
    method: "POST",
    body: JSON.stringify({
      upload_id: uploadId,
      mod_id: modUid,
      name,
      version,
      description,
      file_category: category,
      primary_mod_manager_download: false,
      allow_mod_manager_download: Boolean(options["allow-mod-manager"]),
      show_requirements_pop_up: false,
      update_mod_version: Boolean(options["update-mod-version"]),
    }),
  });

  if (!createRes.ok) {
    throw new Error(`Failed to create mod file entry: ${createRes.status} - ${await createRes.text()}`);
  }

  const { data: createdFile } = await createRes.json();
  const rawFileId = createdFile.game_scoped_id ?? createdFile.id;
  const numericFileId = Number(rawFileId);
  console.log("[Nexus CI] Created file entry:", JSON.stringify(createdFile, null, 2));

  if (options.save && !Number.isNaN(numericFileId)) {
    nexusProfile.nexusMods.fileGroupIds = {
      ...(nexusProfile.nexusMods.fileGroupIds ?? {}),
      [platform]: numericFileId,
    };
    await fs.writeFile(releaseProfilesPath, `${JSON.stringify(profiles, null, 2)}\n`, "utf8");
    console.log(
      `[Nexus CI] Saved nexusMods.fileGroupIds.${platform} = ${numericFileId} (game_scoped_id) to release-profiles.json`
    );
  } else {
    console.log(
      `[Nexus CI] Tip: Set nexusMods.fileGroupIds.${platform} = ${rawFileId} in release-profiles.json (or pass --save).`
    );
  }
}

async function resolveChangelogText(options, version) {
  if (options["no-changelog"]) {
    return null;
  }
  if (typeof options.changelog === "string") {
    return options.changelog.trim() || null;
  }

  const markdown = await lookupChangelogMarkdown(version);
  if (!markdown) {
    console.warn(`[Nexus CI] Skipping auto-changelog: no entry found for ${version} in CHANGELOG.md`);
    return null;
  }

  return markdown;
}

async function handleUpload(options, appVersion) {
  const platform = requirePlatform(options);
  const category = requireCategory(options);
  const { nexusProfile } = getNexusProfile();
  const version = resolveNexusVersion(options, nexusProfile, appVersion);
  const modUid = nexusProfile.nexusMods.modUid;

  const fileId =
    (typeof options["file-id"] === "string" ? options["file-id"].trim() : null) ||
    nexusProfile.nexusMods.fileGroupIds?.[platform] || null;

  if (!fileId) {
    throw new Error(
      `No file ID configured for platform "${platform}". Run "npm run nexus:init -- --platform ${platform} --save" first or pass --file-id.`
    );
  }

  const label = PLATFORM_LABELS[platform];
  const name =
    typeof options.name === "string"
      ? options.name.trim()
      : `YoRHa Network (${label}) ${version}`;
  const description = await resolveDescription(options, version, label);

  if (description.length > MAX_DESCRIPTION_LENGTH) {
    throw new Error(
      `Description is ${description.length} characters; Nexus Mods max is ${MAX_DESCRIPTION_LENGTH}.`
    );
  }

  const changelog = await resolveChangelogText(options, version);
  const archivePath = await resolveAndPackArtifact(
    platform,
    version,
    typeof options.file === "string" ? options.file : undefined,
    undefined,
    Boolean(options["skip-pack"])
  );

  const requestBody = {
    name,
    description,
    version,
    file_category: category,
    archive_existing_file: !options["no-archive"],
    primary_mod_manager_download: false,
    allow_mod_manager_download: Boolean(options["allow-mod-manager"]),
    show_requirements_pop_up: false,
    update_mod_version: Boolean(options["update-mod-version"]),
  };

  if (options["dry-run"]) {
    console.log("[Nexus CI] Dry run — would upload new version:");
    console.log(
      JSON.stringify(
        {
          endpoint: `${NEXUS_V3_API_BASE}/mod-files/${fileId}/versions`,
          platform,
          archivePath,
          body: requestBody,
          changelog: changelog ? { endpoint: `${NEXUS_V3_API_BASE}/mods/${modUid}/changelogs`, version, changelog } : null,
        },
        null,
        2
      )
    );
    return;
  }

  const apiKey = requireApiKey(options);
  const api = createApiClient(apiKey, appVersion);
  const uploadId = await uploadArchiveToNexus(archivePath, api);

  console.log(`[Nexus CI] Creating new file version via POST /v3/mod-files/${fileId}/versions...`);
  const versionRes = await api(`/mod-files/${fileId}/versions`, {
    method: "POST",
    body: JSON.stringify({
      upload_id: uploadId,
      ...requestBody,
    }),
  });

  if (!versionRes.ok) {
    throw new Error(
      `Failed to create mod file version: ${versionRes.status} - ${await versionRes.text()}`
    );
  }

  const versionResult = await versionRes.json();
  console.log("[Nexus CI] Created file version:", JSON.stringify(versionResult.data, null, 2));

  if (changelog && modUid) {
    console.log(`[Nexus CI] Posting changelog for v${version}...`);
    const changelogRes = await api(`/mods/${modUid}/changelogs`, {
      method: "POST",
      body: JSON.stringify({
        version,
        changelog,
      }),
    });

    if (!changelogRes.ok) {
      throw new Error(
        `File uploaded, but failed to post changelog: ${changelogRes.status} - ${await changelogRes.text()}`
      );
    }

    console.log("[Nexus CI] Changelog posted successfully.");
  }

  console.log(`[Nexus CI] Successfully uploaded ${name} (${platform}) to Nexus Mods.`);
}

async function main() {
  const { command, options } = parseArgs(process.argv.slice(2));
  const packageJson = readJson(packageJsonPath);
  const appVersion = packageJson.version;

  if (!command || command === "--help" || command === "-h" || command === "help") {
    printUsage();
    return;
  }

  switch (command) {
    case "status":
      await handleStatus(appVersion);
      break;
    case "pack":
      await handlePack(options, appVersion);
      break;
    case "init":
      await handleInit(options, appVersion);
      break;
    case "upload":
      await handleUpload(options, appVersion);
      break;
    default:
      printUsage();
      throw new Error(`Unknown command: ${command}`);
  }
}

main().catch((error) => {
  console.error("[Nexus CI] Error:", error.message);
  process.exit(1);
});

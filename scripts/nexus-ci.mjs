#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, statSync } from "node:fs";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const projectRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const parentRoot = path.resolve(projectRoot, "..");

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
const VALID_ARTIFACT_TYPES = new Set(["zip", "installer"]);

function resolveExistingPath(...relativeCandidates) {
  for (const rel of relativeCandidates) {
    const inProject = path.join(projectRoot, rel);
    if (existsSync(inProject)) return inProject;
    if (parentRoot !== projectRoot) {
      const inParent = path.join(parentRoot, rel);
      if (existsSync(inParent)) return inParent;
    }
  }
  return null;
}

function readAppVersion() {
  const cargoPath = path.join(projectRoot, "Cargo.toml");
  if (existsSync(cargoPath)) {
    const cargoToml = readFileSync(cargoPath, "utf8");
    const wsSection = cargoToml.split("[workspace.package]")[1] || "";
    const match = wsSection.match(/^\s*version\s*=\s*"([^"]+)"/m);
    if (match) return match[1];
  }
  const packageJsonPath = path.join(projectRoot, "package.json");
  if (existsSync(packageJsonPath)) {
    return readJson(packageJsonPath).version;
  }
  return "3.0.0";
}

function printUsage() {
  console.log(`
Nexus Mods CI Tool for YoRHa: Continuum (GPUI)

Usage:
  node scripts/nexus-ci.mjs <command> [options]

Commands:
  status                 Show current Nexus Mods file entries for win, mac-x64, mac-arm64, and linux
  audit                  Inspect packaged binaries (SHA-256 for VirusTotal, code signatures, PE metadata)
  init                   Create a brand-new file entry on Nexus Mods (POST /v3/mod-files)
  upload                 Upload a new version to an existing file entry (POST /v3/mod-files/{id}/versions)

Common Options:
  --platform <target>          win | mac-x64 | mac-arm64 | linux (defaults to current OS/arch)
  --version <ver>              Nexus release version (defaults to NEXUS_APP_VERSION -> release-profiles.json nexusMods.version -> Cargo.toml version)
  --artifact <type>            zip | installer (default: zip)
  --installer                  Upload the raw platform installer (shorthand for --artifact installer)
  --zip                        Upload the zip archive (shorthand for --artifact zip)
  --file <path>                Explicit file to upload (auto-detected if omitted)
  --name <displayName>         Display name on Nexus Mods
  --description <text>         File description (max 255 chars)
  --category <cat>             main | optional | miscellaneous (default: main)
  --api-key <key>              Nexus Mods API key (or set NEXUSMODS_API_KEY env var)
  --dry-run                    Validate & resolve artifact without uploading to Nexus Mods

init Options:
  --save                       Write the created file ID into release-profiles.json

upload Options:
  --file-id <id>               Override target file group ID from release-profiles.json
  --changelog <text>           Explicit changelog text (defaults to changelogs/en.md entry for version)
  --no-changelog               Skip posting a changelog entry
  --force-changelog            Post changelog even if an entry for this version already exists on Nexus Mods
  --no-archive                 Do not archive the previous file version
  --update-mod-version         Also update the main mod page version (default: false)

Examples:
  npm run nexus:status
  NEXUSMODS_API_KEY=xxx npm run nexus:init -- --platform mac-arm64 --save
  NEXUSMODS_API_KEY=xxx npm run nexus:init -- --platform mac-x64 --save
  NEXUSMODS_API_KEY=xxx npm run nexus:upload -- --platform win
  NEXUSMODS_API_KEY=xxx npm run nexus:upload -- --platform win --installer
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
  const releaseProfilesPath = resolveExistingPath("release-profiles.json");
  if (!releaseProfilesPath) {
    throw new Error(
      `release-profiles.json not found in ${projectRoot} (or ${parentRoot}).`
    );
  }
  const profiles = readJson(releaseProfilesPath);
  const nexusProfile = profiles.find((p) => p.distribution === "nexus" || p.channel === "nexus");
  if (!nexusProfile?.nexusMods) {
    throw new Error("Could not find a Nexus Mods release profile in release-profiles.json");
  }
  return { profiles, nexusProfile, releaseProfilesPath };
}

function resolveNexusVersion(options, nexusProfile, appVersion) {
  return (
    (typeof options.version === "string" ? options.version.trim() : "") ||
    process.env.NEXUS_APP_VERSION?.trim() ||
    nexusProfile.nexusMods.version?.trim() ||
    appVersion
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

function requireArtifactType(options, platform) {
  const hasInstallerFlag = options.installer === true || options.installer === "true";
  const hasZipFlag = options.zip === true || options.zip === "true";

  if (hasInstallerFlag && hasZipFlag) {
    throw new Error("Conflicting options: --installer cannot be combined with --zip");
  }

  if (hasInstallerFlag) {
    if (
      typeof options.artifact === "string" &&
      options.artifact.trim().toLowerCase() !== "installer"
    ) {
      throw new Error(
        `Conflicting options: --installer cannot be combined with --artifact ${options.artifact}`
      );
    }
    return "installer";
  }

  if (hasZipFlag) {
    if (typeof options.artifact === "string" && options.artifact.trim().toLowerCase() !== "zip") {
      throw new Error(
        `Conflicting options: --zip cannot be combined with --artifact ${options.artifact}`
      );
    }
    return "zip";
  }

  const artifactType =
    typeof options.artifact === "string" ? options.artifact.trim().toLowerCase() : "zip";
  if (!VALID_ARTIFACT_TYPES.has(artifactType)) {
    throw new Error(`Invalid artifact type "${artifactType}". Expected: zip or installer`);
  }
  return artifactType;
}

async function resolveReleaseArtifact(
  platform,
  version,
  nexusProfile,
  explicitFile,
  artifactType = "zip"
) {
  if (explicitFile) {
    const resolved = path.resolve(explicitFile);
    if (!existsSync(resolved)) {
      throw new Error(`Specified file does not exist: ${resolved}`);
    }
    if (statSync(resolved).isDirectory()) {
      throw new Error(`Expected a file to upload, but got a directory: ${resolved}`);
    }
    return resolved;
  }

  const releaseDir = path.join(projectRoot, "releases", "nexus", version);
  if (!existsSync(releaseDir)) {
    throw new Error(
      `Release directory not found: ${releaseDir}. Run "npm run release:nexus" first or pass --file.`
    );
  }

  const entries = await fs.readdir(releaseDir);

  if (artifactType === "zip") {
    if (platform === "win") {
      const expectedZip = `${nexusProfile.artifactPrefix}_win_${version}_x64.zip`;
      if (entries.includes(expectedZip)) {
        return path.join(releaseDir, expectedZip);
      }

      const winZip = entries.find(
        (e) => e.toLowerCase().endsWith(".zip") && e.toLowerCase().includes("win")
      );
      if (winZip) {
        return path.join(releaseDir, winZip);
      }

      const anyZip = entries.find((e) => e.toLowerCase().endsWith(".zip"));
      if (anyZip) {
        return path.join(releaseDir, anyZip);
      }

      throw new Error(
        `Windows portable zip (*.zip) not found in ${releaseDir}. Run "npm run release:nexus" first, pass --installer to upload the NSIS installer, or pass --file.`
      );
    }

    if (platform === "mac-x64" || platform === "mac-arm64") {
      const arch = platform === "mac-arm64" ? "arm64" : "x64";
      const expectedZip = `${nexusProfile.artifactPrefix}_macos_${version}_${arch}.zip`;
      if (entries.includes(expectedZip)) {
        return path.join(releaseDir, expectedZip);
      }

      const macZip = entries.find(
        (e) => e.toLowerCase().endsWith(".zip") && e.toLowerCase().includes(arch)
      );
      if (macZip) {
        return path.join(releaseDir, macZip);
      }

      throw new Error(
        `No macOS (${arch}) .zip archive found in ${releaseDir}. Run "npm run release:nexus" first, pass --installer to upload the raw .dmg, or pass --file.`
      );
    }

    if (platform === "linux") {
      const linuxZip = entries.find(
        (e) => e.toLowerCase().endsWith(".zip") && e.toLowerCase().includes("linux")
      );
      if (linuxZip) {
        return path.join(releaseDir, linuxZip);
      }

      const anyZip = entries.find((e) => e.toLowerCase().endsWith(".zip"));
      if (anyZip) {
        return path.join(releaseDir, anyZip);
      }

      throw new Error(
        `No Linux portable .zip found in ${releaseDir}. Run "npm run release:nexus" first, pass --installer to upload the installer, or pass --file.`
      );
    }
  }

  if (platform === "win") {
    const expectedInstaller = `${nexusProfile.artifactPrefix}_win_${version}_setup.exe`;
    if (entries.includes(expectedInstaller)) {
      return path.join(releaseDir, expectedInstaller);
    }

    const setupExe = entries.find((e) => e.toLowerCase().endsWith("_setup.exe"));
    if (setupExe) {
      return path.join(releaseDir, setupExe);
    }

    throw new Error(
      `Windows NSIS installer (*_setup.exe) not found in ${releaseDir}. Run "npm run release:nexus" first or pass --file.`
    );
  }

  if (platform === "mac-x64" || platform === "mac-arm64") {
    const arch = platform === "mac-arm64" ? "arm64" : "x64";
    const dmg = entries.find((e) => e.endsWith(".dmg") && e.includes(arch));
    if (dmg) {
      return path.join(releaseDir, dmg);
    }
    throw new Error(
      `No macOS (${arch}) .dmg installer found in ${releaseDir}. Run "npm run release:nexus" first or pass --file.`
    );
  }

  if (platform === "linux") {
    const appImage = entries.find((e) => e.endsWith(".AppImage"));
    if (appImage) {
      return path.join(releaseDir, appImage);
    }
    const deb = entries.find((e) => e.endsWith(".deb"));
    if (deb) {
      return path.join(releaseDir, deb);
    }
    const tarGz = entries.find((e) => e.endsWith(".tar.gz") && e.includes("linux"));
    if (tarGz) {
      return path.join(releaseDir, tarGz);
    }
    throw new Error(
      `No Linux .AppImage, .deb, or .tar.gz artifact found in ${releaseDir}. Run "npm run release:nexus" first or pass --file.`
    );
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

async function uploadFileToNexus(filePath, api) {
  const { size: fileSize } = statSync(filePath);
  const filename = path.basename(filePath);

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

  const fileHandle = await fs.open(filePath, "r");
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
  console.log(`Core workspace version    : ${appVersion}`);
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

async function collectFilesRecursive(dir) {
  const results = [];
  const entries = await fs.readdir(dir, { withFileTypes: true });
  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...(await collectFilesRecursive(fullPath)));
    } else if (entry.isFile()) {
      results.push(fullPath);
    }
  }
  return results;
}

async function sha256File(filePath) {
  const buffer = await fs.readFile(filePath);
  return createHash("sha256").update(buffer).digest("hex");
}

function inspectWindowsBinaries(filePaths) {
  const results = new Map();
  if (process.platform !== "win32" || filePaths.length === 0) {
    return results;
  }

  const pathsLiteral = filePaths.map((p) => `'${p.replace(/'/g, "''")}'`).join(",");
  const psScript = `@(${pathsLiteral}) | ForEach-Object { $f = Get-Item -LiteralPath $_; $s = Get-AuthenticodeSignature -LiteralPath $_; [PSCustomObject]@{ Path = $_; SigStatus = [string]$s.Status; Signer = if ($s.SignerCertificate) { $s.SignerCertificate.Subject } else { '' }; FileVersion = $f.VersionInfo.FileVersion; ProductName = $f.VersionInfo.ProductName; CompanyName = $f.VersionInfo.CompanyName } } | ConvertTo-Json -Compress`;
  const result = spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", psScript], {
    encoding: "utf8",
  });
  if (result.status !== 0 || !result.stdout?.trim()) {
    return results;
  }
  try {
    const parsed = JSON.parse(result.stdout.trim());
    const items = Array.isArray(parsed) ? parsed : [parsed];
    for (const item of items) {
      if (item?.Path) {
        results.set(item.Path, item);
      }
    }
  } catch {
    return results;
  }
  return results;
}

async function handleAudit(options, appVersion) {
  const platform = requirePlatform(options);
  const { nexusProfile } = getNexusProfile();
  const version = resolveNexusVersion(options, nexusProfile, appVersion);
  const releaseDir = path.join(projectRoot, "releases", "nexus", version);

  if (!existsSync(releaseDir)) {
    throw new Error(`Release directory not found: ${releaseDir}. Run "npm run release:nexus" first.`);
  }

  const targetDir = releaseDir;

  const allFiles = await collectFilesRecursive(targetDir);
  const binaryFiles = allFiles.filter((f) => /\.(exe|dll|node|bat|cmd|ps1|vbs|msi)$/i.test(f));
  const peFiles = binaryFiles.filter((f) => /\.(exe|dll)$/i.test(f));
  const winMetaByPath = inspectWindowsBinaries(peFiles);

  console.log(`[Nexus Audit] Platform: ${platform} | Version: ${version}`);
  console.log(`[Nexus Audit] Directory: ${targetDir}`);
  console.log(`[Nexus Audit] Found ${binaryFiles.length} binary/script file(s):\n`);

  const warnings = [];

  for (const filePath of binaryFiles) {
    const rel = path.relative(targetDir, filePath).replace(/\\/g, "/");
    const sizeMb = (statSync(filePath).size / (1024 * 1024)).toFixed(2);
    const sha256 = await sha256File(filePath);
    const winMeta = winMetaByPath.get(filePath) ?? null;

    console.log(`  ${rel} (${sizeMb} MB)`);
    console.log(`    SHA-256 : ${sha256}`);
    console.log(`    VT URL  : https://www.virustotal.com/gui/file/${sha256}`);
    if (winMeta) {
      console.log(`    Signed  : ${winMeta.SigStatus}${winMeta.Signer ? ` (${winMeta.Signer})` : ""}`);
      console.log(
        `    PE Info : Product="${winMeta.ProductName || ""}" | Company="${winMeta.CompanyName || ""}" | FileVersion="${winMeta.FileVersion || ""}"`
      );
      if (winMeta.SigStatus !== "Valid") {
        warnings.push(`${rel}: unsigned (${winMeta.SigStatus})`);
      }
      if (!winMeta.ProductName && !winMeta.CompanyName && !winMeta.FileVersion) {
        warnings.push(`${rel}: missing PE VersionInfo metadata`);
      }
    }
  }

  if (warnings.length > 0) {
    console.log("\n[Nexus Audit] Warnings:");
    for (const warning of warnings) {
      console.log(`  - ${warning}`);
    }
  } else {
    console.log("\n[Nexus Audit] No binary metadata/signing warnings found.");
  }
}

function extractChangelogForVersion(changelogText, version) {
  const normalized = changelogText.replace(/\r\n/g, "\n");
  const cleanVersion = version.trim().replace(/^v/, "");
  const escapedVersion = cleanVersion.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const headerRegex = new RegExp(`^##[ \\t]*\\[?v?${escapedVersion}\\]?(?:[ \\t]+[^\\r\\n]*)?$`, "m");
  const match = normalized.match(headerRegex);
  if (!match || match.index === undefined) return null;

  const startIndex = match.index + match[0].length;
  const remaining = normalized.slice(startIndex);
  const nextHeader = remaining.match(/^#{1,2}[ \t]+/m);
  const raw =
    nextHeader && nextHeader.index !== undefined
      ? remaining.slice(0, nextHeader.index)
      : remaining;
  return raw.trim();
}

async function lookupChangelogMarkdown(version) {
  const changelogPath =
    resolveExistingPath("changelogs/en.md") || resolveExistingPath("CHANGELOG.md");
  if (!changelogPath) return null;

  let content;
  try {
    content = await fs.readFile(changelogPath, "utf8");
  } catch {
    return null;
  }

  const candidates = [version];
  const baseSemverMatch = version.match(/^(\d+\.\d+\.\d+)\.\d+$/);
  if (baseSemverMatch) {
    candidates.push(baseSemverMatch[1]);
  }

  for (const candidate of candidates) {
    const markdown = extractChangelogForVersion(content, candidate);
    if (markdown) return markdown;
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

async function resolveDescription(options, version, platformLabel, artifactType = "zip") {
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

  if (artifactType === "installer") {
    return `YoRHa: Network installer for ${platformLabel}. Run the installer to set up without modifying your NieR: Automata installation.`;
  }

  return `YoRHa: Network portable app for ${platformLabel}. Extract and run without modifying your NieR: Automata installation.`;
}

async function handleInit(options, appVersion) {
  const platform = requirePlatform(options);
  const category = requireCategory(options);
  const artifactType = requireArtifactType(options, platform);
  const { profiles, nexusProfile, releaseProfilesPath } = getNexusProfile();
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
  const description = await resolveDescription(options, version, label, artifactType);

  if (description.length > MAX_DESCRIPTION_LENGTH) {
    throw new Error(
      `Description is ${description.length} characters; Nexus Mods max is ${MAX_DESCRIPTION_LENGTH}.`
    );
  }

  const artifactPath = await resolveReleaseArtifact(
    platform,
    version,
    nexusProfile,
    typeof options.file === "string" ? options.file : undefined,
    artifactType
  );

  if (options["dry-run"]) {
    console.log("[Nexus CI] Dry run — would create new mod file entry:");
    console.log(
      JSON.stringify(
        {
          endpoint: `${NEXUS_V3_API_BASE}/mod-files`,
          mod_id: modUid,
          platform,
          artifactType,
          artifactPath,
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
  const uploadId = await uploadFileToNexus(artifactPath, api);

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
      `[Nexus CI] Saved nexusMods.fileGroupIds.${platform} = ${numericFileId} (game_scoped_id) to ${releaseProfilesPath}`
    );
  } else {
    console.log(
      `[Nexus CI] Tip: Set nexusMods.fileGroupIds.${platform} = ${rawFileId} in release-profiles.json (or pass --save).`
    );
  }
}

async function hasExistingChangelogForVersion(api, modUid, version) {
  const targetVersion = version.trim();
  const maxPages = 5;

  for (let page = 1; page <= maxPages; page++) {
    const query = page === 1 ? "" : `?page=${page}`;
    const res = await api(`/mods/${modUid}/changelogs${query}`, { method: "GET" });
    if (!res.ok) {
      return { exists: false, checkFailed: true, status: res.status };
    }

    const payload = await res.json();
    const items = Array.isArray(payload?.data) ? payload.data : [];
    const found = items.some(
      (item) =>
        String(item?.version ?? "").trim() === targetVersion &&
        Array.isArray(item?.entries) &&
        item.entries.length > 0
    );
    if (found) {
      return { exists: true, checkFailed: false };
    }

    const meta = payload?.meta;
    if (!meta || typeof meta.total_count !== "number" || typeof meta.page_size !== "number") {
      break;
    }
    if (page * meta.page_size >= meta.total_count || items.length === 0) {
      break;
    }
  }

  return { exists: false, checkFailed: false };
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
    console.warn(`[Nexus CI] Skipping auto-changelog: no entry found for ${version} in changelogs/en.md`);
    return null;
  }

  return markdown;
}

async function handleUpload(options, appVersion) {
  const platform = requirePlatform(options);
  const category = requireCategory(options);
  const artifactType = requireArtifactType(options, platform);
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
  const description = await resolveDescription(options, version, label, artifactType);

  if (description.length > MAX_DESCRIPTION_LENGTH) {
    throw new Error(
      `Description is ${description.length} characters; Nexus Mods max is ${MAX_DESCRIPTION_LENGTH}.`
    );
  }

  const changelog = await resolveChangelogText(options, version);
  const artifactPath = await resolveReleaseArtifact(
    platform,
    version,
    nexusProfile,
    typeof options.file === "string" ? options.file : undefined,
    artifactType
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
          artifactType,
          artifactPath,
          body: requestBody,
          changelog: changelog
            ? {
                endpoint: `${NEXUS_V3_API_BASE}/mods/${modUid}/changelogs`,
                version,
                skipIfExists: !options["force-changelog"],
                changelog,
              }
            : null,
        },
        null,
        2
      )
    );
    return;
  }

  const apiKey = requireApiKey(options);
  const api = createApiClient(apiKey, appVersion);
  const uploadId = await uploadFileToNexus(artifactPath, api);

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
    const forceChangelog = Boolean(options["force-changelog"]);
    let shouldPostChangelog = true;

    if (!forceChangelog) {
      const check = await hasExistingChangelogForVersion(api, modUid, version);
      if (check.exists) {
        console.log(
          `[Nexus CI] Skipping changelog: an entry for v${version} already exists on Nexus Mods (pass --force-changelog to append anyway).`
        );
        shouldPostChangelog = false;
      } else if (check.checkFailed) {
        console.warn(
          `[Nexus CI] Skipping changelog: could not verify existing changelogs (HTTP ${check.status}) to avoid duplicates (pass --force-changelog to post anyway).`
        );
        shouldPostChangelog = false;
      }
    }

    if (shouldPostChangelog) {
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
  }

  console.log(`[Nexus CI] Successfully uploaded ${name} (${platform}) to Nexus Mods.`);
}

async function main() {
  const { command, options } = parseArgs(process.argv.slice(2));
  const appVersion = readAppVersion();

  if (!command || command === "--help" || command === "-h" || command === "help") {
    printUsage();
    return;
  }

  switch (command) {
    case "status":
      await handleStatus(appVersion);
      break;
    case "audit":
      await handleAudit(options, appVersion);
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

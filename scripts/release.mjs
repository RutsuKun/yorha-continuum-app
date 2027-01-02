#!/usr/bin/env node
/**
 * Unified, self-contained cross-platform release builder for YoRHa: Continuum (GPUI).
 *
 * Supports Windows, macOS, and Linux from a single Node.js script with zero external
 * npm dependencies and zero reliance on the legacy Electron scripts/tooling.
 *
 * All release artifacts are written to:
 *   <projectRoot>/releases/<channel>/<version>/
 *
 * Usage:
 *   node scripts/release.mjs [channel] [options]
 *
 * Channels:
 *   stable (default) | beta | dev | nexus
 *
 * Options:
 *   --arch=<arm64|x64|all>   Target architecture(s) (default: host arch)
 *   --no-electron-migration  Disable legacy Electron runtime migration feature (enabled by default)
 *   --skip-build             Reuse existing cargo release binaries instead of rebuilding
 *   --dry-run                Print resolved config and planned steps without building
 *   --help, -h               Show this help message
 */

import { execFileSync, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import fsp from "node:fs/promises";
import https from "node:https";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
// Works both while inside `gpui_rewrite/` and after moving all files to the repository root.
const projectRoot = path.resolve(__dirname, "..");
const parentRoot = path.resolve(projectRoot, "..");

const SPARKLE_COMPATIBLE_MAJOR = 2;
const SPARKLE_FALLBACK_VERSION = "2.10.1";
const SPARKLE_RELEASES_API = "https://api.github.com/repos/sparkle-project/Sparkle/releases?per_page=20";
const NEXUS_MANIFESTS_URL = "https://releases.yasupa.de/manifests.json";
const NEXUS_BUNDLED_MOD_IDS = ["nams-launcher", "nao-pvp"];

// ─── CLI Parsing ──────────────────────────────────────────────────────────────

function printHelp() {
  console.log(`Usage: node scripts/release.mjs [channel] [options]

Channels:
  stable (default) | beta | dev | nexus

Options:
  --arch=<arm64|x64|all>        Target architecture(s) (default: current host arch)
  --stage=<all|build|package|finalize>
                                Windows CI staging mode (default: all)
  --signed-exe=<path>           Path to externally signed .exe (for package/finalize)
  --signed-installer=<path>     Path to externally signed NSIS setup.exe (for finalize)
  --no-electron-migration       Disable legacy Electron runtime migration feature (enabled by default)
  --skip-build                  Reuse existing cargo release binaries
  --dry-run                     Print resolved build plan and exit
  --help, -h                    Show this help message

Output:
  All artifacts are placed in: releases/<channel>/<version>/
`);
}

function parseCliArgs(argv) {
  let channel = null;
  let archArg = null;
  let stage = "all";
  let signedExe = null;
  let signedInstaller = null;
  let enableElectronMigration = process.env.ENABLE_ELECTRON_MIGRATION !== "0";
  let skipBuild = false;
  let dryRun = false;

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--help" || arg === "-h") {
      printHelp();
      process.exit(0);
    } else if (arg === "--electron-migration") {
      enableElectronMigration = true;
    } else if (arg === "--no-electron-migration") {
      enableElectronMigration = false;
    } else if (arg === "--skip-build") {
      skipBuild = true;
    } else if (arg === "--dry-run") {
      dryRun = true;
    } else if (arg.startsWith("--arch=")) {
      archArg = arg.slice("--arch=".length).trim().toLowerCase();
    } else if (arg === "--arch" && argv[i + 1]) {
      archArg = argv[++i].trim().toLowerCase();
    } else if (arg.startsWith("--stage=")) {
      stage = arg.slice("--stage=".length).trim().toLowerCase();
    } else if (arg === "--stage" && argv[i + 1]) {
      stage = argv[++i].trim().toLowerCase();
    } else if (arg.startsWith("--signed-exe=")) {
      signedExe = arg.slice("--signed-exe=".length).trim();
    } else if (arg === "--signed-exe" && argv[i + 1]) {
      signedExe = argv[++i].trim();
    } else if (arg.startsWith("--signed-installer=")) {
      signedInstaller = arg.slice("--signed-installer=".length).trim();
    } else if (arg === "--signed-installer" && argv[i + 1]) {
      signedInstaller = argv[++i].trim();
    } else if (!arg.startsWith("-") && !channel) {
      channel = arg.trim().toLowerCase();
    } else {
      throw new Error(`Unknown argument: ${arg} (run with --help for usage)`);
    }
  }

  const validStages = new Set(["all", "build", "package", "finalize"]);
  if (!validStages.has(stage)) {
    throw new Error(`Invalid --stage "${stage}". Expected one of: all, build, package, finalize`);
  }

  return {
    channel: channel || process.env.APP_RELEASE_CHANNEL || "stable",
    archArg,
    stage,
    signedExe: signedExe ? path.resolve(signedExe) : null,
    signedInstaller: signedInstaller ? path.resolve(signedInstaller) : null,
    enableElectronMigration,
    skipBuild,
    dryRun,
  };
}

// ─── Resource Resolution (works inside gpui_rewrite/ or at repo root) ─────────

function resolveExistingPath(...relativeCandidates) {
  for (const rel of relativeCandidates) {
    const inProject = path.join(projectRoot, rel);
    if (fs.existsSync(inProject)) return inProject;
    if (parentRoot !== projectRoot) {
      const inParent = path.join(parentRoot, rel);
      if (fs.existsSync(inParent)) return inParent;
    }
  }
  return null;
}

function readWorkspaceCargoVersion() {
  const cargoToml = fs.readFileSync(path.join(projectRoot, "Cargo.toml"), "utf8");
  const wsSection = cargoToml.split("[workspace.package]")[1] || "";
  const match = wsSection.match(/^\s*version\s*=\s*"([^"]+)"/m);
  return match ? match[1] : null;
}

function loadReleaseProfile(channel) {
  const profilesPath = resolveExistingPath("release-profiles.json");
  if (!profilesPath) {
    throw new Error(
      `release-profiles.json not found in ${projectRoot} (or ${parentRoot}).`,
    );
  }
  const profiles = JSON.parse(fs.readFileSync(profilesPath, "utf8"));
  const profile = profiles.find((p) => p.channel === channel);
  if (!profile) {
    const known = profiles.map((p) => p.channel).join(", ");
    throw new Error(`Unknown release channel "${channel}". Expected one of: ${known}`);
  }
  return profile;
}

// ─── Self-Contained Changelog Extraction & Markdown -> HTML ───────────────────

function extractChangelogForExactVersion(changelogText, version) {
  const normalized = changelogText.replace(/\r\n/g, "\n");
  const cleanVersion = version.trim().replace(/^v/i, "");
  const escapedVersion = cleanVersion.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const headerRegex = new RegExp(
    `^##[ \\t]*\\[?v?${escapedVersion}\\]?(?:[ \\t]+[^\\r\\n]*)?$`,
    "m",
  );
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

function extractChangelogForVersion(changelogText, version) {
  const clean = version.trim().replace(/^v/i, "");
  const candidates = [clean];

  const fourPartMatch = clean.match(/^(\d+\.\d+\.\d+)\.\d+(.*)$/);
  if (fourPartMatch) {
    const threePart = `${fourPartMatch[1]}${fourPartMatch[2]}`;
    if (!candidates.includes(threePart)) candidates.push(threePart);
  }

  const baseMatch = clean.match(/^(\d+\.\d+\.\d+)/);
  if (baseMatch && !candidates.includes(baseMatch[1])) {
    candidates.push(baseMatch[1]);
  }

  for (const candidate of candidates) {
    const notes = extractChangelogForExactVersion(changelogText, candidate);
    if (notes) return notes;
  }
  return null;
}

function markdownToHtml(markdown) {
  const lines = markdown.replace(/\r\n/g, "\n").trim().split("\n");
  const htmlParts = [];
  let inList = false;
  let listType = null;

  const closeList = () => {
    if (inList) {
      htmlParts.push(`</${listType}>`);
      inList = false;
      listType = null;
    }
  };

  const formatInline = (text) =>
    text
      .replace(/&/g, "&amp;")
      .replace(/<(?!\/?(strong|b|em|i|code|a|span)[\s>])/gi, "&lt;")
      .replace(/(?<!(strong|b|em|i|code|a|span))>/gi, "&gt;")
      .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
      .replace(/__(.+?)__/g, "<strong>$1</strong>")
      .replace(/(?<!\*)\*(?!\*)(.+?)(?<!\*)\*(?!\*)/g, "<em>$1</em>")
      .replace(/(?<!_)_(?!_)(.+?)(?<!_)_(?!_)/g, "<em>$1</em>")
      .replace(/`([^`]+?)`/g, "<code>$1</code>")
      .replace(/\[([^\]]+?)\]\(([^)]+?)\)/g, '<a href="$2">$1</a>');

  for (const rawLine of lines) {
    const line = rawLine.trim();
    if (!line) {
      closeList();
      continue;
    }
    const heading = line.match(/^(#{1,6})\s+(.*)$/);
    if (heading) {
      closeList();
      htmlParts.push(`<h${heading[1].length}>${formatInline(heading[2])}</h${heading[1].length}>`);
      continue;
    }
    const ul = line.match(/^[-*]\s+(.*)$/);
    if (ul) {
      if (!inList || listType !== "ul") {
        closeList();
        htmlParts.push("<ul>");
        inList = true;
        listType = "ul";
      }
      htmlParts.push(`  <li>${formatInline(ul[1])}</li>`);
      continue;
    }
    const ol = line.match(/^\d+\.\s+(.*)$/);
    if (ol) {
      if (!inList || listType !== "ol") {
        closeList();
        htmlParts.push("<ol>");
        inList = true;
        listType = "ol";
      }
      htmlParts.push(`  <li>${formatInline(ol[1])}</li>`);
      continue;
    }
    closeList();
    htmlParts.push(`<p>${formatInline(line)}</p>`);
  }

  closeList();
  return htmlParts.join("\n");
}

function loadChangelog(version) {
  const changelogPath =
    resolveExistingPath("changelogs/en.md") || resolveExistingPath("CHANGELOG.md");
  if (!changelogPath) {
    console.warn("Warning: changelogs/en.md not found (continuing with empty release notes).");
    return { markdown: "", html: "" };
  }
  const text = fs.readFileSync(changelogPath, "utf8");
  const markdown = extractChangelogForVersion(text, version);
  if (!markdown) {
    console.warn(
      `Warning: No changelog entry found for v${version} in ${changelogPath} (continuing with empty release notes).`,
    );
    return { markdown: "", html: "" };
  }
  console.log(`Loaded release notes for v${version} from ${changelogPath}`);
  return { markdown, html: markdownToHtml(markdown) };
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

function runCmd(command, args, opts = {}) {
  const res = spawnSync(command, args, {
    stdio: "inherit",
    ...opts,
  });
  if (res.error) throw res.error;
  if (res.status !== 0) {
    throw new Error(`Command failed (exit ${res.status}): ${command} ${args.join(" ")}`);
  }
}

function commandExists(cmd) {
  const tool = process.platform === "win32" ? "where" : "which";
  const res = spawnSync(tool, [cmd], { stdio: "ignore" });
  return res.status === 0;
}

function createZipFromDirectory(sourceDir, outputZipPath) {
  if (fs.existsSync(outputZipPath)) {
    fs.rmSync(outputZipPath, { force: true });
  }
  fs.mkdirSync(path.dirname(outputZipPath), { recursive: true });

  if (process.platform === "win32") {
    const escapedSource = sourceDir.replace(/'/g, "''");
    const escapedOutput = outputZipPath.replace(/'/g, "''");
    const psScript = `Add-Type -AssemblyName System.IO.Compression; Add-Type -AssemblyName System.IO.Compression.FileSystem; $root = (Get-Item -LiteralPath '${escapedSource}').FullName.TrimEnd('\\'); $zip = [System.IO.Compression.ZipFile]::Open('${escapedOutput}', [System.IO.Compression.ZipArchiveMode]::Create); try { Get-ChildItem -LiteralPath $root -Recurse -File | ForEach-Object { $rel = $_.FullName.Substring($root.Length + 1).Replace('\\', '/'); [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $_.FullName, $rel, [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null } } finally { $zip.Dispose() }`;
    runCmd("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", psScript]);
    return;
  }

  if (commandExists("zip")) {
    runCmd("zip", ["-r", "-q", outputZipPath, "."], { cwd: sourceDir });
    return;
  }

  if (commandExists("python3")) {
    runCmd("python3", [
      "-c",
      `import os, sys, zipfile
src, out = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as zf:
    for root, _, files in os.walk(src):
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, src).replace(os.sep, "/")
            zf.write(full, rel)`,
      sourceDir,
      outputZipPath,
    ]);
    return;
  }

  throw new Error(
    `Unable to create zip archive ${outputZipPath}: neither "zip" nor "python3" was found in PATH.`,
  );
}

function sha256File(filePath) {
  const buf = fs.readFileSync(filePath);
  return {
    sha256: crypto.createHash("sha256").update(buf).digest("hex"),
    sha512: crypto.createHash("sha512").update(buf).digest("base64"),
    size: buf.length,
  };
}

function resolveArches(platform, archArg) {
  const hostArch = process.arch === "arm64" ? "arm64" : "x64";
  if (platform === "win32") {
    if (!archArg || archArg === "x64") return ["x64"];
    if (archArg === "arm64") return ["arm64"];
    if (archArg === "all") return ["x64"];
    throw new Error(`Unsupported Windows arch: ${archArg}`);
  }
  if (platform === "darwin") {
    if (!archArg) return [hostArch];
    if (archArg === "all") return ["arm64", "x64"];
    if (archArg === "arm64" || archArg === "x64") return [archArg];
    throw new Error(`Unsupported macOS arch: ${archArg} (expected arm64, x64, or all)`);
  }
  if (platform === "linux") {
    if (!archArg) return [hostArch];
    if (archArg === "all") return [hostArch];
    if (archArg === "x64" || archArg === "arm64") return [archArg];
    throw new Error(`Unsupported Linux arch: ${archArg} (expected x64 or arm64)`);
  }
  throw new Error(`Unsupported platform: ${platform}`);
}

function rustTargetFor(platform, arch) {
  if (platform === "win32") {
    return arch === "arm64" ? "aarch64-pc-windows-msvc" : "x86_64-pc-windows-msvc";
  }
  if (platform === "darwin") {
    return arch === "arm64" ? "aarch64-apple-darwin" : "x86_64-apple-darwin";
  }
  if (platform === "linux") {
    return arch === "arm64" ? "aarch64-unknown-linux-gnu" : "x86_64-unknown-linux-gnu";
  }
  throw new Error(`Unsupported platform: ${platform}`);
}

async function syncDefaultManifestsFile() {
  if (process.env.YORHA_DEFAULT_MANIFESTS_PATH && process.env.YORHA_DEFAULT_MANIFESTS_PATH.trim()) {
    return path.resolve(process.env.YORHA_DEFAULT_MANIFESTS_PATH.trim());
  }

  const baseUrl =
    (process.env.YORHA_MANIFESTS_URL && process.env.YORHA_MANIFESTS_URL.trim()) ||
    NEXUS_MANIFESTS_URL;
  const cachePath = path.join(projectRoot, "target", "default_manifests.json");

  const u = new URL(baseUrl);
  u.searchParams.set("_t", String(Date.now()));
  console.log(`Fetching latest manifests from ${baseUrl}...`);
  try {
    const res = await fetch(u.toString(), { cache: "no-store" });
    if (!res.ok) {
      throw new Error(`HTTP ${res.status} ${res.statusText}`);
    }
    const raw = await res.text();
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed) || parsed.length === 0 || !parsed.every((x) => x && typeof x === "object")) {
      throw new Error("invalid manifests.json payload (expected non-empty array of objects)");
    }
    const normalized = raw
      .replaceAll("http://releases.yasupa.de/", "https://releases.yasupa.de/")
      .replaceAll("http://launcher-updates.yasupa.de/", "https://launcher-updates.yasupa.de/");

    await fsp.mkdir(path.dirname(cachePath), { recursive: true });
    const existing = fs.existsSync(cachePath) ? await fsp.readFile(cachePath, "utf8") : null;
    if (existing !== normalized) {
      await fsp.writeFile(cachePath, normalized, "utf8");
      console.log(`Updated ${path.relative(projectRoot, cachePath)} (content changed).`);
    } else {
      console.log(`Manifests unchanged; keeping cached ${path.relative(projectRoot, cachePath)}.`);
    }
    return cachePath;
  } catch (err) {
    if (fs.existsSync(cachePath)) {
      console.warn(`Warning: failed to fetch manifests.json (${err.message}); reusing cached file.`);
      return cachePath;
    }
    throw new Error(`Failed to fetch default manifests.json from ${baseUrl}: ${err.message}`);
  }
}

function cargoBuild({
  channel,
  version,
  enableElectronMigration,
  rustTarget,
  skipBuild,
  manifestsPath = null,
}) {
  const binName = process.platform === "win32" ? "yorha-continuum.exe" : "yorha-continuum";
  const targetBin = path.join(projectRoot, "target", rustTarget, "release", binName);

  if (skipBuild) {
    if (!fs.existsSync(targetBin)) {
      throw new Error(`--skip-build specified, but binary not found at ${targetBin}`);
    }
    console.log(`Reusing existing binary: ${targetBin}`);
    return targetBin;
  }

  const isNexus = channel === "nexus";
  const cargoArgs = [
    "build",
    "--release",
    "-p",
    "yc-app",
    "--manifest-path",
    path.join(projectRoot, "Cargo.toml"),
    "--target",
    rustTarget,
  ];
  if (isNexus) {
    // Nexus Mods builds disable both legacy Electron migration and in-app self-updater
    // at compile time so no updater/elevation/PowerShell code or strings are linked in.
    cargoArgs.push("--no-default-features");
  } else if (!enableElectronMigration) {
    cargoArgs.push("--no-default-features", "--features", "self-updater");
  }

  // Strip local filesystem / username paths from panic & crate metadata in release binaries.
  const rustflagsParts = [];
  if (process.env.RUSTFLAGS && process.env.RUSTFLAGS.trim()) {
    rustflagsParts.push(process.env.RUSTFLAGS.trim());
  }
  const cargoHome = process.env.CARGO_HOME || path.join(os.homedir(), ".cargo");
  rustflagsParts.push(`--remap-path-prefix=${projectRoot}=/src`);
  rustflagsParts.push(`--remap-path-prefix=${cargoHome}=/cargo`);
  rustflagsParts.push(`--remap-path-prefix=${os.homedir()}=/home`);
  if (rustTarget.includes("windows-msvc")) {
    rustflagsParts.push("-C", "link-arg=/DEBUG:NONE");
  }

  console.log(
    `Building yorha-continuum for ${rustTarget} (channel=${channel}, version=${version}${isNexus ? ", features=none" : ""})...`,
  );
  const buildEnv = {
    ...process.env,
    APP_RELEASE_CHANNEL: channel,
    APP_VERSION: version,
    RUSTFLAGS: rustflagsParts.join(" "),
  };
  if (manifestsPath) {
    buildEnv.YORHA_DEFAULT_MANIFESTS_PATH = manifestsPath;
  }
  runCmd("cargo", cargoArgs, { env: buildEnv });

  if (!fs.existsSync(targetBin)) {
    throw new Error(`Expected built binary not found at ${targetBin}`);
  }
  return targetBin;
}

// ─── Windows PE VersionInfo Stamping for Bundled DLLs ─────────────────────────

function parseVersionQuadParts(versionStr) {
  const clean = String(versionStr || "0.0.0.0")
    .trim()
    .replace(/^v/i, "")
    .split(/[-+]/)[0];
  const parts = clean.split(".").map((p) => {
    const n = Number.parseInt(p, 10);
    return Number.isFinite(n) && n >= 0 ? Math.min(n, 0xffff) : 0;
  });
  while (parts.length < 4) parts.push(0);
  return parts.slice(0, 4);
}

function padTo4(buf) {
  const rem = buf.length % 4;
  return rem === 0 ? buf : Buffer.concat([buf, Buffer.alloc(4 - rem)]);
}

function encodeUtf16Z(str) {
  return Buffer.from(`${str}\0`, "utf16le");
}

function buildVersionBlock(key, wType, valueBuf, valueLengthOverride, children = []) {
  const keyBuf = encodeUtf16Z(key);
  const headerAndKey = Buffer.alloc(6 + keyBuf.length);
  headerAndKey.writeUInt16LE(0, 0); // wLength placeholder
  headerAndKey.writeUInt16LE(valueLengthOverride, 2);
  headerAndKey.writeUInt16LE(wType, 4);
  keyBuf.copy(headerAndKey, 6);

  const parts = [padTo4(headerAndKey)];
  if (valueBuf && valueBuf.length > 0) {
    parts.push(children.length > 0 ? padTo4(valueBuf) : valueBuf);
  }
  for (let i = 0; i < children.length; i++) {
    parts.push(i < children.length - 1 ? padTo4(children[i]) : children[i]);
  }
  const block = Buffer.concat(parts);
  block.writeUInt16LE(block.length, 0);
  return block;
}

function buildVsVersionInfoBuffer(meta) {
  const [v1, v2, v3, v4] = parseVersionQuadParts(meta.fileVersion);
  const fixedInfo = Buffer.alloc(52);
  fixedInfo.writeUInt32LE(0xfeef04bd, 0); // dwSignature
  fixedInfo.writeUInt32LE(0x00010000, 4); // dwStrucVersion
  fixedInfo.writeUInt32LE(((v1 << 16) | v2) >>> 0, 8); // dwFileVersionMS
  fixedInfo.writeUInt32LE(((v3 << 16) | v4) >>> 0, 12); // dwFileVersionLS
  fixedInfo.writeUInt32LE(((v1 << 16) | v2) >>> 0, 16); // dwProductVersionMS
  fixedInfo.writeUInt32LE(((v3 << 16) | v4) >>> 0, 20); // dwProductVersionLS
  fixedInfo.writeUInt32LE(0x0000003f, 24); // dwFileFlagsMask
  fixedInfo.writeUInt32LE(0x00000000, 28); // dwFileFlags
  fixedInfo.writeUInt32LE(0x00040004, 32); // dwFileOS = VOS_NT_WINDOWS32
  fixedInfo.writeUInt32LE(0x00000002, 36); // dwFileType = VFT_DLL
  fixedInfo.writeUInt32LE(0x00000000, 40); // dwFileSubtype
  fixedInfo.writeUInt32LE(0, 44); // dwFileDateMS
  fixedInfo.writeUInt32LE(0, 48); // dwFileDateLS

  const stringEntries = [
    ["CompanyName", meta.companyName],
    ["FileDescription", meta.fileDescription],
    ["FileVersion", `${v1}.${v2}.${v3}.${v4}`],
    ["InternalName", meta.internalName],
    ["LegalCopyright", meta.legalCopyright],
    ["OriginalFilename", meta.originalFilename],
    ["ProductName", meta.productName],
    ["ProductVersion", meta.productVersion],
  ].map(([k, v]) => {
    const valStr = String(v || "");
    const valBuf = encodeUtf16Z(valStr);
    // String.wValueLength is measured in WCHARs (UTF-16 code units), including NUL.
    return buildVersionBlock(k, 1, valBuf, valBuf.length / 2);
  });

  const stringTable = buildVersionBlock("040904b0", 1, null, 0, stringEntries);
  const stringFileInfo = buildVersionBlock("StringFileInfo", 1, null, 0, [stringTable]);

  const transVal = Buffer.alloc(4);
  transVal.writeUInt16LE(0x0409, 0); // US English
  transVal.writeUInt16LE(0x04b0, 2); // Unicode (1200)
  const varBlock = buildVersionBlock("Translation", 0, transVal, transVal.length);
  const varFileInfo = buildVersionBlock("VarFileInfo", 1, null, 0, [varBlock]);

  return buildVersionBlock("VS_VERSION_INFO", 0, fixedInfo, fixedInfo.length, [
    stringFileInfo,
    varFileInfo,
  ]);
}

function injectPeVersionResourceWindows(dllPath, versionInfoBuf) {
  const tmpFile = path.join(
    os.tmpdir(),
    `yorha-verinfo-${process.pid}-${Date.now()}-${Math.random().toString(16).slice(2)}.bin`,
  );
  fs.writeFileSync(tmpFile, versionInfoBuf);
  try {
    const escDll = dllPath.replace(/'/g, "''");
    const escBin = tmpFile.replace(/'/g, "''");
    const psScript = `
$code = @"
using System;
using System.Runtime.InteropServices;
public static class PeResUpdater {
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    public static extern IntPtr BeginUpdateResourceW(string pFileName, [MarshalAs(UnmanagedType.Bool)] bool bDeleteExistingResources);
    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool UpdateResourceW(IntPtr hUpdate, IntPtr lpType, IntPtr lpName, ushort wLanguage, byte[] lpData, uint cbData);
    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool EndUpdateResourceW(IntPtr hUpdate, [MarshalAs(UnmanagedType.Bool)] bool fDiscard);
}
"@
Add-Type -TypeDefinition $code -Language CSharp
$data = [System.IO.File]::ReadAllBytes('${escBin}')
$h = [PeResUpdater]::BeginUpdateResourceW('${escDll}', $false)
if ($h -eq [IntPtr]::Zero) { throw "BeginUpdateResourceW failed: $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
try {
    $ok = [PeResUpdater]::UpdateResourceW($h, [IntPtr]16, [IntPtr]1, 0x0409, $data, [uint32]$data.Length)
    if (-not $ok) { throw "UpdateResourceW failed: $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
    $ok = [PeResUpdater]::EndUpdateResourceW($h, $false)
    if (-not $ok) { throw "EndUpdateResourceW failed: $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
} catch {
    [PeResUpdater]::EndUpdateResourceW($h, $true) | Out-Null
    throw
}
`;
    runCmd("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", psScript]);
  } finally {
    fs.rmSync(tmpFile, { force: true });
  }
}

function stampBundledDllMetadata(nexusModsDir) {
  if (process.platform !== "win32") {
    return;
  }
  const manifestPath = path.join(nexusModsDir, "bundled-manifest.json");
  if (!fs.existsSync(manifestPath)) {
    return;
  }
  const bundled = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
  const items = bundled?.items || {};

  for (const [id, item] of Object.entries(items)) {
    if (!item?.file || !item.file.toLowerCase().endsWith(".dll")) {
      continue;
    }
    const dllPath = path.join(nexusModsDir, item.file);
    if (!fs.existsSync(dllPath)) {
      continue;
    }
    const version = String(item.release?.version || "1.0.0").trim();
    const productName = String(item.name || item.id || id).trim();
    const fileDescription = String(item.description || productName).trim();
    const internalName = path.parse(item.file).name;

    const verBuf = buildVsVersionInfoBuffer({
      companyName: "YoRHa: Continuum",
      fileDescription,
      fileVersion: version,
      internalName,
      legalCopyright: "Copyright (C) YoRHa: Continuum",
      originalFilename: item.file,
      productName,
      productVersion: version,
    });

    console.log(
      `[Nexus Bundle] Stamping PE VersionInfo onto ${item.file} (Product="${productName}", Version=${version})...`,
    );
    injectPeVersionResourceWindows(dllPath, verBuf);
  }
}

// ─── Self-Contained Nexus Mods Bundler ────────────────────────────────────────

async function prepareNexusMods() {
  const outputDir = path.join(projectRoot, "target", "nexus-mods");
  const cacheBusted = (rawUrl) => {
    const u = new URL(rawUrl);
    u.searchParams.set("_t", String(Date.now()));
    return u.toString();
  };

  console.log(`[Nexus Bundle] Fetching manifests from ${NEXUS_MANIFESTS_URL}...`);
  const manifestsRes = await fetch(cacheBusted(NEXUS_MANIFESTS_URL), { cache: "no-store" });
  if (!manifestsRes.ok) {
    throw new Error(`Failed to fetch manifests.json: ${manifestsRes.status} ${manifestsRes.statusText}`);
  }
  const manifests = await manifestsRes.json();
  if (!Array.isArray(manifests)) {
    throw new Error("Invalid manifests.json response: expected an array");
  }

  await fsp.rm(outputDir, { recursive: true, force: true });
  await fsp.mkdir(outputDir, { recursive: true });

  const items = {};
  for (const manifestId of NEXUS_BUNDLED_MOD_IDS) {
    const manifest = manifests.find((m) => m.id === manifestId);
    if (!manifest) {
      throw new Error(`Required manifest "${manifestId}" was not found in manifests.json`);
    }

    let releaseUrl;
    let downloadUrl;
    let variationId = null;

    if (manifest.type === "launcher") {
      releaseUrl = manifest.release;
      downloadUrl = manifest.url;
    } else if (manifest.type === "mod") {
      const variation = manifest.variations?.find((v) => v.default) ?? manifest.variations?.[0];
      if (!variation) throw new Error(`No variation found for mod "${manifestId}"`);
      variationId = variation.id;
      releaseUrl = variation.release;
      downloadUrl = variation.url;
    } else {
      throw new Error(`Unsupported bundled manifest type "${manifest.type}" for "${manifestId}"`);
    }

    const fileName = path.basename(manifest.file);
    const targetPath = path.join(outputDir, fileName);

    const relRes = await fetch(cacheBusted(releaseUrl), { cache: "no-store" });
    if (!relRes.ok) throw new Error(`Failed to fetch release metadata for ${manifestId}`);
    const release = await relRes.json();

    console.log(`[Nexus Bundle] Downloading ${fileName} (v${release.version})...`);
    const fileRes = await fetch(cacheBusted(downloadUrl), { cache: "no-store" });
    if (!fileRes.ok) throw new Error(`Failed to download ${downloadUrl}`);
    const buf = Buffer.from(await fileRes.arrayBuffer());
    if (buf.length === 0) throw new Error(`Downloaded empty file from ${downloadUrl}`);
    await fsp.writeFile(targetPath, buf);

    items[manifestId] = {
      id: manifestId,
      type: manifest.type,
      name: manifest.name ?? null,
      description: manifest.description ?? null,
      file: fileName,
      variationId,
      release,
    };
  }

  await fsp.writeFile(
    path.join(outputDir, "bundled-manifest.json"),
    `${JSON.stringify({ generatedAt: new Date().toISOString(), items }, null, 2)}\n`,
    "utf8",
  );
  stampBundledDllMetadata(outputDir);
  console.log(`[Nexus Bundle] Prepared ${Object.keys(items).length} bundled items in ${outputDir}`);
  return outputDir;
}

// ─── Self-Contained Sparkle 2 Preparation & Appcast (macOS) ───────────────────

function downloadHttps(url, targetPath) {
  return new Promise((resolve, reject) => {
    fs.mkdirSync(path.dirname(targetPath), { recursive: true });
    const req = https.get(url, (res) => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
        res.resume();
        downloadHttps(new URL(res.headers.location, url).toString(), targetPath).then(resolve, reject);
        return;
      }
      if (res.statusCode !== 200) {
        res.resume();
        reject(new Error(`HTTP ${res.statusCode} downloading ${url}`));
        return;
      }
      const out = fs.createWriteStream(targetPath);
      res.pipe(out);
      out.on("finish", () => out.close(resolve));
      out.on("error", reject);
    });
    req.on("error", reject);
  });
}

function parseSemverTuple(ver) {
  const match = String(ver || "")
    .trim()
    .replace(/^v/i, "")
    .match(/^(\d+)\.(\d+)(?:\.(\d+))?$/);
  if (!match) return null;
  return [Number(match[1]), Number(match[2]), Number(match[3] || 0)];
}

function compareSemverDesc(a, b) {
  for (let i = 0; i < 3; i++) {
    if (a[i] !== b[i]) return b[i] - a[i];
  }
  return 0;
}

async function resolveLatestCompatibleSparkle(installedVersion) {
  const override = process.env.SPARKLE_VERSION?.trim();
  if (override) {
    const clean = override.replace(/^v/i, "");
    return {
      version: clean,
      archiveUrl: `https://github.com/sparkle-project/Sparkle/releases/download/${clean}/Sparkle-${clean}.tar.xz`,
    };
  }

  try {
    const headers = {
      Accept: "application/vnd.github+json",
      "User-Agent": "yorha-continuum-release-builder",
    };
    const token = process.env.GITHUB_TOKEN?.trim() || process.env.GH_TOKEN?.trim();
    if (token) headers.Authorization = `Bearer ${token}`;

    const res = await fetch(SPARKLE_RELEASES_API, { headers });
    if (!res.ok) {
      throw new Error(`GitHub API HTTP ${res.status}`);
    }
    const releases = await res.json();
    if (!Array.isArray(releases)) {
      throw new Error("Unexpected GitHub API response");
    }

    const compatible = [];
    for (const rel of releases) {
      if (rel.draft || rel.prerelease) continue;
      const cleanTag = String(rel.tag_name || "").trim().replace(/^v/i, "");
      const tuple = parseSemverTuple(cleanTag);
      if (!tuple || tuple[0] !== SPARKLE_COMPATIBLE_MAJOR) continue;
      const asset = (rel.assets || []).find(
        (a) => a.name === `Sparkle-${cleanTag}.tar.xz` && a.browser_download_url,
      );
      if (!asset) continue;
      compatible.push({
        version: cleanTag,
        tuple,
        archiveUrl: asset.browser_download_url,
      });
    }

    compatible.sort((a, b) => compareSemverDesc(a.tuple, b.tuple));
    if (compatible.length > 0) {
      return {
        version: compatible[0].version,
        archiveUrl: compatible[0].archiveUrl,
      };
    }
  } catch (err) {
    console.warn(
      `[Sparkle] Could not query latest Sparkle ${SPARKLE_COMPATIBLE_MAJOR}.x release (${err.message}); using fallback.`,
    );
  }

  const installedTuple = parseSemverTuple(installedVersion);
  const fallbackVersion =
    installedTuple && installedTuple[0] === SPARKLE_COMPATIBLE_MAJOR
      ? installedVersion
      : SPARKLE_FALLBACK_VERSION;
  return {
    version: fallbackVersion,
    archiveUrl: `https://github.com/sparkle-project/Sparkle/releases/download/${fallbackVersion}/Sparkle-${fallbackVersion}.tar.xz`,
  };
}

async function ensureSparkleVendor() {
  // Reuse existing vendored Sparkle if present in project or parent repo, otherwise cache in projectRoot/scripts/.sparkle-vendor
  const existing = resolveExistingPath(
    "scripts/.sparkle-vendor",
    "packaging/.sparkle-vendor",
    "packaging/macos/.sparkle-vendor",
    "native/sparkle/vendor",
  );
  const vendorDir = existing || path.join(projectRoot, "scripts", ".sparkle-vendor");
  const frameworkDir = path.join(vendorDir, "Sparkle.framework");
  const generateAppcast = path.join(vendorDir, "bin", "generate_appcast");
  const generateKeys = path.join(vendorDir, "bin", "generate_keys");
  const infoPlist = path.join(frameworkDir, "Resources", "Info.plist");

  let installedVersion = null;
  if (fs.existsSync(infoPlist)) {
    const res = spawnSync(
      "/usr/libexec/PlistBuddy",
      ["-c", "Print :CFBundleShortVersionString", infoPlist],
      { encoding: "utf8" },
    );
    if (res.status === 0) installedVersion = res.stdout.trim();
  }

  const { version: targetVersion, archiveUrl } =
    await resolveLatestCompatibleSparkle(installedVersion);

  if (
    fs.existsSync(frameworkDir) &&
    fs.existsSync(generateAppcast) &&
    installedVersion === targetVersion
  ) {
    console.log(`[Sparkle] Using latest compatible Sparkle ${targetVersion} from ${vendorDir}`);
    return { vendorDir, frameworkDir, generateAppcast, generateKeys };
  }

  await fsp.mkdir(vendorDir, { recursive: true });
  const tempDir = await fsp.mkdtemp(path.join(vendorDir, ".tmp-"));
  const archivePath = path.join(tempDir, `Sparkle-${targetVersion}.tar.xz`);
  try {
    console.log(
      `[Sparkle] Downloading Sparkle ${targetVersion}${installedVersion ? ` (updating from ${installedVersion})` : ""}...`,
    );
    await downloadHttps(archiveUrl, archivePath);
    runCmd("tar", ["-xJf", archivePath, "-C", tempDir]);
    await fsp.rm(frameworkDir, { recursive: true, force: true });
    await fsp.rm(path.join(vendorDir, "bin"), { recursive: true, force: true });
    await fsp.cp(path.join(tempDir, "Sparkle.framework"), frameworkDir, {
      recursive: true,
      verbatimSymlinks: true,
    });
    await fsp.cp(path.join(tempDir, "bin"), path.join(vendorDir, "bin"), {
      recursive: true,
      verbatimSymlinks: true,
    });
    console.log(`[Sparkle] Prepared Sparkle ${targetVersion} in ${vendorDir}`);
  } finally {
    await fsp.rm(tempDir, { recursive: true, force: true });
  }

  return { vendorDir, frameworkDir, generateAppcast, generateKeys };
}

function updateAppcastXml(xmlContent, version, changelogMarkdown) {
  const itemMatches = [...xmlContent.matchAll(/<item>[\s\S]*?<\/item>/g)];
  const totalItems = itemMatches.length;
  const cleanVersion = version.trim().replace(/^v/, "");
  const escapedVersion = cleanVersion.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const trimmedMarkdown = typeof changelogMarkdown === "string" ? changelogMarkdown.trim() : "";

  return xmlContent.replace(/<item>([\s\S]*?)<\/item>/g, (_, itemInner) => {
    let updated = itemInner
      .replace(
        /[ \t]*<sparkle:criticalUpdate(?:\s[^>]*?)?(?:\/|>[^]*?<\/sparkle:criticalUpdate>)[ \t]*\r?\n?/g,
        "",
      )
      .replace(/[ \t]*<description(?:\s[^>]*?)?>[\s\S]*?<\/description>[ \t]*\r?\n?/g, "")
      .replace(
        /[ \t]*<sparkle:releaseNotesLink(?:\s[^>]*?)?>[\s\S]*?<\/sparkle:releaseNotesLink>[ \t]*\r?\n?/g,
        "",
      );

    const isCurrentVersion =
      totalItems === 1 ||
      new RegExp(`<sparkle:version>\\s*v?${escapedVersion}\\s*<\\/sparkle:version>`, "i").test(updated) ||
      new RegExp(
        `<sparkle:shortVersionString>\\s*v?${escapedVersion}\\s*<\\/sparkle:shortVersionString>`,
        "i",
      ).test(updated) ||
      new RegExp(`<title>[^<]*\\b${escapedVersion}\\b[^<]*<\\/title>`, "i").test(updated);

    let tags = "            <sparkle:criticalUpdate>true</sparkle:criticalUpdate>\n";
    if (isCurrentVersion && trimmedMarkdown) {
      const cdata = `<![CDATA[${trimmedMarkdown.replace(/\]\]>/g, "]]]]><![CDATA[>")}]]>`;
      tags += `            <description sparkle:format="markdown">${cdata}</description>\n`;
    }

    if (/<enclosure/i.test(updated)) {
      updated = updated.replace(/([ \t]*<enclosure)/i, (_, prefix) => `${tags}${prefix}`);
    } else {
      updated = `${updated.trimEnd()}\n${tags}        `;
    }
    return `<item>${updated}</item>`;
  });
}

// ─── Windows Packaging ────────────────────────────────────────────────────────

function findMakensis() {
  if (process.env.MAKENSIS_PATH && fs.existsSync(process.env.MAKENSIS_PATH)) {
    return process.env.MAKENSIS_PATH;
  }
  try {
    const out = execFileSync("where", ["makensis"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    });
    const first = out
      .split(/\r?\n/)
      .map((l) => l.trim())
      .find((l) => l.length > 0 && fs.existsSync(l));
    if (first) return first;
  } catch {}

  const candidates = [
    "C:\\Program Files (x86)\\NSIS\\makensis.exe",
    "C:\\Program Files\\NSIS\\makensis.exe",
    process.env.USERPROFILE
      ? path.join(process.env.USERPROFILE, "scoop", "shims", "makensis.exe")
      : null,
    process.env.ChocolateyInstall
      ? path.join(process.env.ChocolateyInstall, "bin", "makensis.exe")
      : null,
  ].filter(Boolean);

  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }

  if (process.env.LOCALAPPDATA) {
    const ebNsisDir = path.join(process.env.LOCALAPPDATA, "electron-builder", "Cache", "nsis");
    if (fs.existsSync(ebNsisDir)) {
      const dirs = fs
        .readdirSync(ebNsisDir, { withFileTypes: true })
        .filter((d) => d.isDirectory() && d.name.startsWith("nsis-"))
        .map((d) => path.join(ebNsisDir, d.name, "makensis.exe"))
        .filter((p) => fs.existsSync(p))
        .sort()
        .reverse();
      if (dirs.length > 0) return dirs[0];
    }
  }
  return null;
}

function findSigntool() {
  if (process.env.SIGNTOOL_PATH && fs.existsSync(process.env.SIGNTOOL_PATH)) {
    return process.env.SIGNTOOL_PATH;
  }
  try {
    const out = execFileSync("where", ["signtool"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    });
    const first = out
      .split(/\r?\n/)
      .map((l) => l.trim())
      .find((l) => l.length > 0 && fs.existsSync(l));
    if (first) return first;
  } catch {}

  for (const root of [
    "C:\\Program Files (x86)\\Windows Kits\\10\\bin",
    "C:\\Program Files\\Windows Kits\\10\\bin",
  ]) {
    if (!fs.existsSync(root)) continue;
    const versions = fs
      .readdirSync(root, { withFileTypes: true })
      .filter((d) => d.isDirectory() && /^\d+\./.test(d.name))
      .map((d) => d.name)
      .sort()
      .reverse();
    for (const ver of versions) {
      const candidate = path.join(root, ver, "x64", "signtool.exe");
      if (fs.existsSync(candidate)) return candidate;
    }
  }
  return null;
}

function signWindowsBinary(filePath, description) {
  const customCmd = process.env.WINDOWS_SIGN_COMMAND?.trim();
  if (customCmd) {
    console.log(`Signing ${path.basename(filePath)} with custom WINDOWS_SIGN_COMMAND...`);
    runCmd(process.env.ComSpec || "cmd.exe", [
      "/d",
      "/s",
      "/c",
      customCmd.replaceAll("{file}", `"${filePath}"`),
    ]);
    return true;
  }

  const certFile = process.env.WINDOWS_CERT_FILE?.trim();
  const certSha1 = process.env.WINDOWS_CERT_SHA1?.trim();
  if (!certFile && !certSha1) return false;

  const signtool = findSigntool();
  if (!signtool) {
    throw new Error(
      "Code signing configured (WINDOWS_CERT_FILE / WINDOWS_CERT_SHA1), but signtool.exe was not found.",
    );
  }

  const timestampUrl =
    process.env.WINDOWS_TIMESTAMP_URL?.trim() || "http://timestamp.digicert.com";
  const signArgs = [
    "sign",
    "/fd",
    "SHA256",
    "/td",
    "SHA256",
    "/tr",
    timestampUrl,
    "/d",
    description,
  ];
  if (certFile) {
    signArgs.push("/f", certFile);
    if (process.env.WINDOWS_CERT_PASSWORD) {
      signArgs.push("/p", process.env.WINDOWS_CERT_PASSWORD);
    }
  } else if (certSha1) {
    signArgs.push("/sha1", certSha1);
  }
  signArgs.push(filePath);

  console.log(`Signing ${path.basename(filePath)} with signtool...`);
  runCmd(signtool, signArgs);
  return true;
}

async function buildWindows({
  profile,
  channel,
  version,
  arches,
  outDir,
  enableElectronMigration,
  skipBuild,
  manifestsPath,
  changelog,
  stage = "all",
  signedExe = null,
  signedInstaller = null,
}) {
  const isNexus = profile.distribution === "nexus";
  const exeName = isNexus ? "yorha-network.exe" : "yorha-continuum.exe";
  const isStaged = stage !== "all";
  if (isStaged && arches.length > 1) {
    throw new Error(`Staged Windows builds (--stage=${stage}) support one architecture at a time.`);
  }

  const nexusModsDir =
    isNexus && (stage === "all" || stage === "package") ? await prepareNexusMods() : null;
  const manifestAssets = [];

  for (const arch of arches) {
    const rustTarget = rustTargetFor("win32", arch);
    const installerName = `${profile.artifactPrefix}_win_${version}_setup.exe`;
    const binAssetName = `${profile.artifactPrefix}_win_${version}_${arch}.exe`;
    const unsignedArchDir = path.join(outDir, "unsigned", arch);

    // ── Stage: build (compile unsigned .exe for external signing, e.g. SignPath) ──
    if (stage === "build") {
      const exeSrc = cargoBuild({
        channel,
        version,
        enableElectronMigration,
        rustTarget,
        skipBuild,
        manifestsPath,
      });
      await fsp.mkdir(unsignedArchDir, { recursive: true });
      const unsignedExeOut = path.join(unsignedArchDir, exeName);
      await fsp.copyFile(exeSrc, unsignedExeOut);
      console.log(`[stage=build] Unsigned executable written to: ${unsignedExeOut}`);
      continue;
    }

    // Resolve the executable to package/finalize
    let exeSrc;
    if (stage === "all") {
      exeSrc = cargoBuild({
        channel,
        version,
        enableElectronMigration,
        rustTarget,
        skipBuild,
        manifestsPath,
      });
      const signedApp = signWindowsBinary(exeSrc, profile.productName);
      if (!signedApp) {
        console.warn(
          "Warning: No Windows code-signing certificate configured (set WINDOWS_CERT_FILE, WINDOWS_CERT_SHA1, or WINDOWS_SIGN_COMMAND).",
        );
      }
    } else {
      if (!signedExe || !fs.existsSync(signedExe)) {
        throw new Error(
          `--stage=${stage} requires --signed-exe pointing to an existing signed executable.`,
        );
      }
      exeSrc = signedExe;
      console.log(`[stage=${stage}] Using signed executable: ${exeSrc}`);
    }

    // ── Stage: all | package (portable zip + NSIS installer) ──
    let installerOut = path.join(outDir, installerName);
    if (stage === "all" || stage === "package") {
      if (isNexus) {
        // Portable directory with bundled resources/nexus-mods/ and portable zip archive
        const stageDir = path.join(outDir, `${profile.artifactPrefix}_win_${version}_${arch}`);
        await fsp.rm(stageDir, { recursive: true, force: true });
        await fsp.mkdir(path.join(stageDir, "resources"), { recursive: true });
        await fsp.copyFile(exeSrc, path.join(stageDir, exeName));
        await fsp.cp(nexusModsDir, path.join(stageDir, "resources", "nexus-mods"), {
          recursive: true,
        });

        const portableZipPath = path.join(
          outDir,
          `${profile.artifactPrefix}_win_${version}_${arch}.zip`,
        );
        console.log(`Creating portable zip: ${portableZipPath}...`);
        createZipFromDirectory(stageDir, portableZipPath);
      }

      // 1. User-wide NSIS installer
      if (stage === "package") {
        await fsp.mkdir(unsignedArchDir, { recursive: true });
        installerOut = path.join(unsignedArchDir, installerName);
      }
      const makensis = findMakensis();
      if (!makensis) {
        if (isNexus || stage === "package") {
          throw new Error(
            "makensis.exe not found; NSIS installer is required. Install NSIS (`winget install NSIS.NSIS`) or set MAKENSIS_PATH.",
          );
        }
        console.warn(
          "Warning: makensis.exe not found; skipping NSIS installer. Install NSIS (`winget install NSIS.NSIS`) or set MAKENSIS_PATH.",
        );
      } else {
        const iconPath = resolveExistingPath(
          path.join("build", profile.iconDirectory, "win", "icon.ico"),
        );
        if (!iconPath) {
          throw new Error(`Windows icon not found for build/${profile.iconDirectory}/win/icon.ico`);
        }
        const quadParts = version
          .split(/[-+]/)[0]
          .split(".")
          .map((n) => Number.parseInt(n, 10) || 0);
        while (quadParts.length < 4) quadParts.push(0);
        const versionQuad = quadParts.slice(0, 4).join(".");

        const nsisArgs = [
          `/DPRODUCT_NAME=${profile.productName}`,
          `/DAPP_NAME=${profile.appName}`,
          `/DCHANNEL=${channel}`,
          `/DAPP_ID=${profile.appId}`,
          `/DAPP_VERSION=${version}`,
          `/DAPP_VERSION_QUAD=${versionQuad}`,
          `/DEXE_PATH=${exeSrc}`,
          `/DEXE_NAME=${exeName}`,
          `/DICON_PATH=${iconPath}`,
          `/DOUT_FILE=${installerOut}`,
          `/DOUT_FILE_NAME=${installerName}`,
        ];
        if (isNexus && nexusModsDir) {
          nsisArgs.push(`/DNEXUS_MODS_DIR=${nexusModsDir}`);
        }
        if (enableElectronMigration) {
          nsisArgs.push("/DENABLE_ELECTRON_MIGRATION");
        }
        nsisArgs.push(path.join(projectRoot, "build", "installer.nsi"));

        console.log(`Building NSIS installer with ${makensis}...`);
        runCmd(makensis, nsisArgs);

        if (stage === "all" && fs.existsSync(installerOut)) {
          signWindowsBinary(installerOut, `${profile.productName} Installer`);
        }
        if (stage === "package") {
          console.log(`[stage=package] Unsigned NSIS installer written to: ${installerOut}`);
        }
      }

      if (stage === "package") {
        continue;
      }
    }

    // ── Stage: finalize (place signed installer & emit updater manifests) ──
    if (stage === "finalize") {
      if (!signedInstaller || !fs.existsSync(signedInstaller)) {
        throw new Error(
          "--stage=finalize requires --signed-installer pointing to an existing signed NSIS installer.",
        );
      }
      installerOut = path.join(outDir, installerName);
      if (path.resolve(signedInstaller) !== path.resolve(installerOut)) {
        await fsp.copyFile(signedInstaller, installerOut);
      }
      console.log(`[stage=finalize] Signed installer placed at: ${installerOut}`);
    }

    if (isNexus) {
      continue;
    }

    // 2. electron-updater `latest.yml` bridge for existing Electron users
    if (fs.existsSync(installerOut)) {
      const { sha512, size } = sha256File(installerOut);
      const lines = [
        `version: ${version}`,
        `files:`,
        `  - url: ${installerName}`,
        `    sha512: ${sha512}`,
        `    size: ${size}`,
        `path: ${installerName}`,
        `sha512: ${sha512}`,
        `releaseDate: '${new Date().toISOString()}'`,
      ];
      if (changelog.html) {
        lines.push(`releaseNotes: |-`);
        for (const line of changelog.html.split(/\r?\n/)) {
          lines.push(`  ${line}`);
        }
      }
      fs.writeFileSync(path.join(outDir, "latest.yml"), `${lines.join("\n")}\n`, "utf8");
    }

    // 3. Standalone binary for gpui-updater-core `manifest.json`
    const binAssetPath = path.join(outDir, binAssetName);
    if (path.resolve(exeSrc) !== path.resolve(binAssetPath)) {
      fs.copyFileSync(exeSrc, binAssetPath);
    }
    const { sha256, size } = sha256File(binAssetPath);
    const baseUrl = profile.updateUrl.replace("{platform}", "win").replace(/\/$/, "");
    manifestAssets.push({
      name: binAssetName,
      url: `${baseUrl}/${binAssetName}`,
      os: "windows",
      arch: arch === "arm64" ? "aarch64" : "x86_64",
      format: "exe",
      size,
      sha256,
    });
  }

  if (stage === "finalize") {
    await fsp.rm(path.join(outDir, "unsigned"), { recursive: true, force: true });
  }

  if (!isNexus && (stage === "all" || stage === "finalize") && manifestAssets.length > 0) {
    const manifest = {
      schema_version: 1,
      app_id: profile.appId,
      version,
      channel: profile.channel,
      published_at: new Date().toISOString(),
      notes: changelog.markdown,
      assets: manifestAssets,
    };
    fs.writeFileSync(
      path.join(outDir, "manifest.json"),
      `${JSON.stringify(manifest, null, 2)}\n`,
      "utf8",
    );
  }
}

// ─── macOS Packaging ──────────────────────────────────────────────────────────

function escapeAppleScriptString(str) {
  return String(str).replace(/\\/g, "\\\\").replace(/"/g, '\\"');
}

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) {
      c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const typeBuf = Buffer.from(type, "ascii");
  const lenBuf = Buffer.alloc(4);
  lenBuf.writeUInt32BE(data.length, 0);
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
  return Buffer.concat([lenBuf, typeBuf, data, crcBuf]);
}

function drawDmgLabelPills(pngPath, pills) {
  const buf = fs.readFileSync(pngPath);
  if (buf.subarray(0, 8).toString("hex") !== "89504e470d0a1a0a") {
    return;
  }

  let pos = 8;
  let w = 0;
  let h = 0;
  let bitDepth = 0;
  let colorType = 0;
  const idatParts = [];
  let physChunk = null;

  while (pos < buf.length) {
    const len = buf.readUInt32BE(pos);
    const type = buf.toString("ascii", pos + 4, pos + 8);
    const data = buf.subarray(pos + 8, pos + 8 + len);
    if (type === "IHDR") {
      w = data.readUInt32BE(0);
      h = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
    } else if (type === "IDAT") {
      idatParts.push(data);
    } else if (type === "pHYs") {
      physChunk = Buffer.from(data);
    }
    pos += 12 + len;
  }

  const bpp = colorType === 6 ? 4 : colorType === 2 ? 3 : 0;
  if (!w || !h || bitDepth !== 8 || !bpp) {
    return;
  }

  const raw = zlib.inflateSync(Buffer.concat(idatParts));
  const stride = 1 + w * bpp;
  const px = Buffer.alloc(w * h * bpp);
  const paeth = (a, b, c) => {
    const p = a + b - c;
    const pa = Math.abs(p - a);
    const pb = Math.abs(p - b);
    const pc = Math.abs(p - c);
    return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
  };

  for (let y = 0; y < h; y++) {
    const f = raw[y * stride];
    for (let x = 0; x < w * bpp; x++) {
      const v = raw[y * stride + 1 + x];
      const a = x >= bpp ? px[y * w * bpp + x - bpp] : 0;
      const b = y > 0 ? px[(y - 1) * w * bpp + x] : 0;
      const c = x >= bpp && y > 0 ? px[(y - 1) * w * bpp + x - bpp] : 0;
      let out = v;
      if (f === 1) out = (v + a) & 255;
      else if (f === 2) out = (v + b) & 255;
      else if (f === 3) out = (v + ((a + b) >> 1)) & 255;
      else if (f === 4) out = (v + paeth(a, b, c)) & 255;
      px[y * w * bpp + x] = out;
    }
  }

  for (const pill of pills) {
    const halfW = pill.w / 2;
    const halfH = pill.h / 2;
    const r = Math.min(pill.r, halfW, halfH);
    const minX = Math.max(0, Math.floor(pill.cx - halfW - 2));
    const maxX = Math.min(w - 1, Math.ceil(pill.cx + halfW + 2));
    const minY = Math.max(0, Math.floor(pill.cy - halfH - 2));
    const maxY = Math.min(h - 1, Math.ceil(pill.cy + halfH + 2));

    for (let y = minY; y <= maxY; y++) {
      const dy = Math.abs(y + 0.5 - pill.cy) - (halfH - r);
      for (let x = minX; x <= maxX; x++) {
        const dx = Math.abs(x + 0.5 - pill.cx) - (halfW - r);
        const dist =
          Math.hypot(Math.max(dx, 0), Math.max(dy, 0)) + Math.min(Math.max(dx, dy), 0) - r;
        const cov = Math.max(0, Math.min(1, 0.5 - dist));
        if (cov <= 0) continue;

        const idx = (y * w + x) * bpp;
        // Frosted light lavender-white pill with subtle crisp border
        const isBorder = dist > -2.0;
        const fillAlpha = (isBorder ? 0.94 : 0.88) * cov;
        const fr = isBorder ? 250 : 234;
        const fg = isBorder ? 250 : 236;
        const fb = isBorder ? 255 : 248;

        px[idx] = Math.round(px[idx] * (1 - fillAlpha) + fr * fillAlpha);
        px[idx + 1] = Math.round(px[idx + 1] * (1 - fillAlpha) + fg * fillAlpha);
        px[idx + 2] = Math.round(px[idx + 2] * (1 - fillAlpha) + fb * fillAlpha);
        if (bpp === 4) {
          px[idx + 3] = 255;
        }
      }
    }
  }

  const outRaw = Buffer.alloc(h * (1 + w * bpp));
  for (let y = 0; y < h; y++) {
    outRaw[y * (1 + w * bpp)] = 0;
    px.copy(outRaw, y * (1 + w * bpp) + 1, y * w * bpp, (y + 1) * w * bpp);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = colorType;

  const chunks = [
    Buffer.from("89504e470d0a1a0a", "hex"),
    pngChunk("IHDR", ihdr),
  ];
  if (physChunk) chunks.push(pngChunk("pHYs", physChunk));
  chunks.push(pngChunk("IDAT", zlib.deflateSync(outRaw, { level: 6 })));
  chunks.push(pngChunk("IEND", Buffer.alloc(0)));
  fs.writeFileSync(pngPath, Buffer.concat(chunks));
}

function prepareDmgBackground(
  srcPath,
  workDir,
  destDir,
  width = 672,
  height = 482,
  verticalShiftPt = 27,
  labelPills = [],
) {
  const probe = spawnSync("sips", ["-g", "pixelWidth", "-g", "pixelHeight", srcPath], {
    encoding: "utf8",
  });
  if (probe.status !== 0) {
    return null;
  }

  const wMatch = probe.stdout.match(/pixelWidth:\s*(\d+)/);
  const hMatch = probe.stdout.match(/pixelHeight:\s*(\d+)/);
  const srcW = wMatch ? Number.parseInt(wMatch[1], 10) : 0;
  const srcH = hMatch ? Number.parseInt(hMatch[1], 10) : 0;
  if (!srcW || !srcH) {
    return null;
  }

  const targetRatio = width / height;
  const srcRatio = srcW / srcH;
  let cropW = srcW;
  let cropH = srcH;
  if (srcRatio > targetRatio) {
    cropW = Math.max(1, Math.round(srcH * targetRatio));
  } else if (srcRatio < targetRatio) {
    cropH = Math.max(1, Math.round(srcW / targetRatio));
  }

  const croppedPng = path.join(workDir, "bg-cropped.png");
  const bg2xRawPng = path.join(workDir, "bg-2x-raw.png");
  const bg2xPaddedPng = path.join(workDir, "bg-2x-padded.png");
  const bg2xPng = path.join(workDir, "bg-2x.png");
  const bg1xPng = path.join(workDir, "bg-1x.png");

  runCmd("sips", [
    "-s",
    "format",
    "png",
    "-c",
    String(cropH),
    String(cropW),
    srcPath,
    "--out",
    croppedPng,
  ]);
  runCmd("sips", [
    "-z",
    String(height * 2),
    String(width * 2),
    "-s",
    "dpiWidth",
    "144",
    "-s",
    "dpiHeight",
    "144",
    croppedPng,
    "--out",
    verticalShiftPt > 0 ? bg2xRawPng : bg2xPng,
  ]);

  if (verticalShiftPt > 0) {
    const shiftPx = Math.round(verticalShiftPt * 2);
    // Add 2 extra px so cropOffset + targetHeight < paddedHeight (works around a sips edge-crop no-op)
    runCmd("sips", [
      "--padToHeightWidth",
      String(height * 2 + shiftPx * 2 + 2),
      String(width * 2),
      "--padColor",
      "05020f",
      bg2xRawPng,
      "--out",
      bg2xPaddedPng,
    ]);
    runCmd("sips", [
      "--cropOffset",
      String(shiftPx * 2 + 1),
      "0",
      "--cropToHeightWidth",
      String(height * 2),
      String(width * 2),
      "-s",
      "dpiWidth",
      "144",
      "-s",
      "dpiHeight",
      "144",
      bg2xPaddedPng,
      "--out",
      bg2xPng,
    ]);
  }

  if (labelPills.length > 0) {
    drawDmgLabelPills(
      bg2xPng,
      labelPills.map((p) => ({
        cx: p.cx * 2,
        cy: p.cy * 2,
        w: p.w * 2,
        h: p.h * 2,
        r: p.r * 2,
      })),
    );
  }

  runCmd("sips", [
    "-z",
    String(height),
    String(width),
    "-s",
    "dpiWidth",
    "72",
    "-s",
    "dpiHeight",
    "72",
    bg2xPng,
    "--out",
    bg1xPng,
  ]);

  fs.mkdirSync(destDir, { recursive: true });
  if (commandExists("tiffutil")) {
    const outTiff = path.join(destDir, "background.tiff");
    runCmd("tiffutil", ["-cathidpicheck", bg1xPng, bg2xPng, "-out", outTiff]);
    return "background.tiff";
  }

  const outPng = path.join(destDir, "background.png");
  fs.copyFileSync(bg2xPng, outPng);
  return "background.png";
}

function setMacCustomIconFlag(targetPath) {
  let buf = Buffer.alloc(32, 0);
  const existing = spawnSync("xattr", ["-px", "com.apple.FinderInfo", targetPath], {
    encoding: "utf8",
  });
  if (existing.status === 0 && existing.stdout) {
    const hex = existing.stdout.replace(/\s+/g, "");
    if (hex.length >= 64) {
      buf = Buffer.from(hex.slice(0, 64), "hex");
    }
  }
  // Set kHasCustomIcon (0x0400) in Finder flags (bytes 8..9, big-endian)
  buf[8] |= 0x04;
  spawnSync("xattr", ["-wx", "com.apple.FinderInfo", buf.toString("hex"), targetPath], {
    stdio: "ignore",
  });
  spawnSync("SetFile", ["-a", "C", targetPath], { stdio: "ignore" });
}

async function createMacDmg({
  appBundle,
  appBundleName,
  volumeName,
  iconSrc,
  backgroundSrc,
  dmgPath,
}) {
  const dmgWorkDir = await fsp.mkdtemp(path.join(os.tmpdir(), "yorha-dmg-"));
  const dmgStageDir = path.join(dmgWorkDir, "stage");
  const rwDmgPath = path.join(dmgWorkDir, "temp.dmg");
  const windowWidth = 672;
  const windowHeight = 482;
  const titlebarHeight = 28;
  let bgFileName = null;
  let attachedDevice = null;

  try {
    await fsp.mkdir(dmgStageDir, { recursive: true });
    runCmd("ditto", [appBundle, path.join(dmgStageDir, appBundleName)]);
    await fsp.symlink("/Applications", path.join(dmgStageDir, "Applications"));
    if (iconSrc && fs.existsSync(iconSrc)) {
      await fsp.copyFile(iconSrc, path.join(dmgStageDir, ".VolumeIcon.icns"));
    }
    if (backgroundSrc && fs.existsSync(backgroundSrc)) {
      const bgDir = path.join(dmgStageDir, ".background");
      const leftPillWidth = Math.min(186, Math.max(124, Math.round(appBundleName.length * 7.6 + 22)));
      const labelPills = [
        { cx: 206, cy: 272, w: leftPillWidth, h: 24, r: 12 },
        { cx: 473, cy: 272, w: 108, h: 24, r: 12 },
      ];
      bgFileName = prepareDmgBackground(
        backgroundSrc,
        dmgWorkDir,
        bgDir,
        windowWidth,
        windowHeight,
        27,
        labelPills,
      );
      if (bgFileName) {
        console.log(`[DMG] Using background image: ${backgroundSrc} (${bgFileName})`);
      }
    }

    runCmd("hdiutil", [
      "create",
      "-volname",
      volumeName,
      "-srcfolder",
      dmgStageDir,
      "-fs",
      "HFS+",
      "-fsargs",
      "-c c=64,a=16,e=16",
      "-format",
      "UDRW",
      "-ov",
      rwDmgPath,
    ]);

    const attachOut = execFileSync(
      "hdiutil",
      ["attach", "-readwrite", "-noverify", "-noautoopen", rwDmgPath],
      { encoding: "utf8" },
    );

    let mountPoint = null;
    for (const line of attachOut.split(/\r?\n/)) {
      const devMatch = line.match(/^(\/dev\/disk\d+(?:s\d+)?)\s+/);
      if (devMatch && !attachedDevice) {
        attachedDevice = devMatch[1];
      }
      const volMatch = line.match(/(\/Volumes\/.+)$/);
      if (volMatch) {
        mountPoint = volMatch[1].trim();
        if (devMatch) attachedDevice = devMatch[1];
      }
    }

    if (mountPoint) {
      const mountedVolIcon = path.join(mountPoint, ".VolumeIcon.icns");
      if (iconSrc && fs.existsSync(mountedVolIcon)) {
        spawnSync("chflags", ["hidden", mountedVolIcon], { stdio: "ignore" });
        setMacCustomIconFlag(mountPoint);
      }
      const mountedBgDir = path.join(mountPoint, ".background");
      if (fs.existsSync(mountedBgDir)) {
        spawnSync("chflags", ["hidden", mountedBgDir], { stdio: "ignore" });
        spawnSync("SetFile", ["-a", "V", mountedBgDir], { stdio: "ignore" });
      }

      const mountedVolName = path.basename(mountPoint);
      const bgClause = bgFileName
        ? `    set background picture of viewOptions to file ".background:${escapeAppleScriptString(bgFileName)}"\n`
        : "";
      const appleScript = `
tell application "Finder"
  tell disk "${escapeAppleScriptString(mountedVolName)}"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {200, 120, ${200 + windowWidth}, ${120 + windowHeight + titlebarHeight}}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 92
    set text size of viewOptions to 13
    set label position of viewOptions to bottom
    set shows icon preview of viewOptions to true
    set shows item info of viewOptions to false
${bgClause}    set position of item "${escapeAppleScriptString(appBundleName)}" of container window to {206, 211}
    set position of item "Applications" of container window to {473, 211}
    close
    open
    update without registering applications
    delay 2
    close
  end tell
end tell
`;
      const osa = spawnSync("osascript", ["-e", appleScript], {
        encoding: "utf8",
        timeout: 20000,
      });
      if (osa.status !== 0) {
        console.warn(
          `[DMG] Finder layout customization skipped (${(osa.stderr || "").trim() || "non-GUI session"}); Applications symlink is still included.`,
        );
      }

      spawnSync("sync", [], { stdio: "ignore" });
    }

    if (attachedDevice) {
      let detached = false;
      for (let attempt = 0; attempt < 3; attempt++) {
        const res = spawnSync("hdiutil", ["detach", attachedDevice], { stdio: "ignore" });
        if (res.status === 0) {
          detached = true;
          break;
        }
        await new Promise((r) => setTimeout(r, 1000));
      }
      if (!detached) {
        runCmd("hdiutil", ["detach", "-force", attachedDevice]);
      }
      attachedDevice = null;
    }

    await fsp.rm(dmgPath, { force: true });
    runCmd("hdiutil", [
      "convert",
      rwDmgPath,
      "-format",
      "UDZO",
      "-imagekey",
      "zlib-level=9",
      "-o",
      dmgPath,
    ]);
  } finally {
    if (attachedDevice) {
      spawnSync("hdiutil", ["detach", "-force", attachedDevice], { stdio: "ignore" });
    }
    await fsp.rm(dmgWorkDir, { recursive: true, force: true });
  }
}

async function buildMacOS({
  profile,
  channel,
  version,
  arches,
  outDir,
  enableElectronMigration,
  skipBuild,
  manifestsPath,
  changelog,
}) {
  const isNexus = profile.distribution === "nexus";
  const unixBinName = isNexus ? "yorha-network" : "yorha-continuum";
  const nexusModsDir = isNexus ? await prepareNexusMods() : null;
  const sparkle = isNexus ? null : await ensureSparkleVendor();

  let sparklePubKey = process.env.SUPublicEDKey?.trim() || "";
  if (!isNexus && !sparklePubKey && sparkle && fs.existsSync(sparkle.generateKeys)) {
    const res = spawnSync(sparkle.generateKeys, ["-p"], { encoding: "utf8" });
    if (res.status === 0) sparklePubKey = res.stdout.trim();
  }
  if (!isNexus && !sparklePubKey) {
    throw new Error(
      "Sparkle EdDSA public key (SUPublicEDKey) not found. Set SUPublicEDKey in the environment or generate Sparkle keys in Keychain.",
    );
  }

  const iconSrc = resolveExistingPath(
    path.join("build", profile.iconDirectory, "mac", "icon.icns"),
  );
  if (!iconSrc) {
    throw new Error(`macOS icon not found: build/${profile.iconDirectory}/mac/icon.icns`);
  }

  const dmgBackgroundSrc = resolveExistingPath(
    path.join("build", profile.iconDirectory, "dmg-installer-background.png"),
    path.join("build", profile.iconDirectory, "dmg-installer-background.jpg"),
    path.join("build", profile.iconDirectory, "dmg-installer-background.jpeg"),
    path.join("build", "icons", "dmg-installer-background.png"),
    path.join("build", "icons", "dmg-installer-background.jpg"),
    path.join("build", "icons", "dmg-installer-background.jpeg"),
  );

  const signIdentity = process.env.CODESIGN_IDENTITY?.trim() || "-";
  const signArgs = ["--force", "--sign", signIdentity];
  if (signIdentity !== "-") {
    signArgs.push("--options", "runtime", "--timestamp");
  }
  const signIfExists = (target) => {
    if (fs.existsSync(target)) {
      runCmd("codesign", [...signArgs, target]);
    }
  };

  for (const arch of arches) {
    const rustTarget = rustTargetFor("darwin", arch);
    const appcastName = arch === "arm64" ? "appcast-arm64.xml" : "appcast.xml";
    const feedBase = profile.updateUrl.replace("{platform}", "mac").replace(/\/$/, "");
    const feedUrl = `${feedBase}/${appcastName}`;

    const binSrc = cargoBuild({
      channel,
      version,
      enableElectronMigration,
      rustTarget,
      skipBuild,
      manifestsPath,
    });

    const stageRoot = await fsp.mkdtemp(path.join(os.tmpdir(), `yorha-mac-${arch}-`));
    try {
      const appBundle = path.join(stageRoot, `${profile.productName}.app`);
      const macosDir = path.join(appBundle, "Contents", "MacOS");
      const frameworksDir = path.join(appBundle, "Contents", "Frameworks");
      const resourcesDir = path.join(appBundle, "Contents", "Resources");
      await fsp.mkdir(macosDir, { recursive: true });
      await fsp.mkdir(frameworksDir, { recursive: true });
      await fsp.mkdir(resourcesDir, { recursive: true });

      const binDest = path.join(macosDir, unixBinName);
      await fsp.copyFile(binSrc, binDest);
      await fsp.chmod(binDest, 0o755);
      spawnSync("install_name_tool", ["-add_rpath", "@executable_path/../Frameworks", binDest], {
        stdio: "ignore",
      });

      await fsp.copyFile(iconSrc, path.join(resourcesDir, "icon.icns"));

      if (isNexus) {
        await fsp.cp(nexusModsDir, path.join(resourcesDir, "nexus-mods"), { recursive: true });
      } else {
        runCmd("ditto", [sparkle.frameworkDir, path.join(frameworksDir, "Sparkle.framework")]);
      }

      const sparklePlist = isNexus
        ? ""
        : `  <key>SUFeedURL</key><string>${feedUrl}</string>
  <key>SUPublicEDKey</key><string>${sparklePubKey}</string>
  <key>SUEnableAutomaticChecks</key><true/>
  <key>SUAllowsAutomaticUpdates</key><false/>
  <key>SUAutomaticallyUpdate</key><false/>`;

      const plist = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>${profile.productName}</string>
  <key>CFBundleDisplayName</key><string>${profile.productName}</string>
  <key>CFBundleIdentifier</key><string>${profile.appId}</string>
  <key>CFBundleVersion</key><string>${version}</string>
  <key>CFBundleShortVersionString</key><string>${version}</string>
  <key>CFBundleExecutable</key><string>${unixBinName}</string>
  <key>CFBundleIconFile</key><string>icon.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
${sparklePlist}
</dict>
</plist>
`;
      await fsp.writeFile(path.join(appBundle, "Contents", "Info.plist"), plist, "utf8");

      // Sign nested Sparkle 2 components inside-out (avoiding deprecated --deep)
      if (!isNexus) {
        const sf = path.join(frameworksDir, "Sparkle.framework");
        signIfExists(path.join(sf, "Versions", "B", "XPCServices", "Installer.xpc"));
        signIfExists(path.join(sf, "Versions", "B", "XPCServices", "Downloader.xpc"));
        signIfExists(path.join(sf, "Versions", "B", "Autoupdate"));
        signIfExists(path.join(sf, "Versions", "B", "Updater.app"));
        signIfExists(sf);
      }

      runCmd("codesign", [...signArgs, appBundle]);
      runCmd("codesign", ["--verify", "--deep", "--strict", appBundle]);

      // Preserve portable signed .app bundle in releases/<channel>/<version>/
      const portableAppDest =
        arches.length > 1
          ? path.join(outDir, arch, `${profile.productName}.app`)
          : path.join(outDir, `${profile.productName}.app`);
      await fsp.rm(portableAppDest, { recursive: true, force: true });
      await fsp.mkdir(path.dirname(portableAppDest), { recursive: true });
      runCmd("ditto", [appBundle, portableAppDest]);
      console.log(`Portable .app written to: ${portableAppDest}`);

      const dmgName = `${profile.artifactPrefix}_macos_${version}_${arch}.dmg`;
      const dmgPath = path.join(outDir, dmgName);
      await createMacDmg({
        appBundle,
        appBundleName: `${profile.productName}.app`,
        volumeName: profile.productName,
        iconSrc,
        backgroundSrc: dmgBackgroundSrc,
        dmgPath,
      });

      if (signIdentity !== "-") {
        runCmd("codesign", ["--force", "--sign", signIdentity, "--timestamp", dmgPath]);
      }

      if (isNexus) {
        const dmgZipPath = path.join(
          outDir,
          `${profile.artifactPrefix}_macos_${version}_${arch}.zip`,
        );
        await fsp.rm(dmgZipPath, { force: true });
        if (commandExists("zip")) {
          runCmd("zip", ["-j", "-q", dmgZipPath, dmgPath]);
        } else {
          runCmd("ditto", ["-c", "-k", "--keepParent", dmgPath, dmgZipPath]);
        }
        console.log(`DMG zip written to: ${dmgZipPath}`);
      }

      // Generate Sparkle 2 appcast directly into releases/<channel>/<version>/
      if (!isNexus && sparkle && fs.existsSync(sparkle.generateAppcast)) {
        const appcastTmp = await fsp.mkdtemp(path.join(os.tmpdir(), `yorha-appcast-${arch}-`));
        const sparklePrivateKey = process.env.SPARKLE_PRIVATE_KEY?.trim() || "";
        let edKeyTmpPath = null;
        try {
          try {
            await fsp.link(dmgPath, path.join(appcastTmp, dmgName));
          } catch {
            await fsp.copyFile(dmgPath, path.join(appcastTmp, dmgName));
          }

          const appcastArgs = ["--download-url-prefix", `${feedBase}/`];
          if (sparklePrivateKey) {
            edKeyTmpPath = path.join(
              os.tmpdir(),
              `yorha-sparkle-ed-${process.pid}-${Date.now()}.key`,
            );
            await fsp.writeFile(edKeyTmpPath, `${sparklePrivateKey}\n`, {
              encoding: "utf8",
              mode: 0o600,
            });
            appcastArgs.push("--ed-key-file", edKeyTmpPath);
          }
          appcastArgs.push(appcastTmp);

          runCmd(sparkle.generateAppcast, appcastArgs);

          let generatedPath = path.join(appcastTmp, appcastName);
          if (!fs.existsSync(generatedPath)) {
            generatedPath = path.join(appcastTmp, "appcast.xml");
          }
          if (!fs.existsSync(generatedPath)) {
            const xmlFiles = (await fsp.readdir(appcastTmp)).filter((f) => f.endsWith(".xml"));
            if (xmlFiles.length === 1) {
              generatedPath = path.join(appcastTmp, xmlFiles[0]);
            } else {
              throw new Error(`Sparkle generate_appcast did not produce an .xml file in ${appcastTmp}`);
            }
          }
          const rawXml = await fsp.readFile(generatedPath, "utf8");
          const updatedXml = updateAppcastXml(rawXml, version, changelog.markdown);
          const finalAppcastPath = path.join(outDir, appcastName);
          await fsp.writeFile(finalAppcastPath, updatedXml, "utf8");
          console.log(`[Sparkle] Generated ${finalAppcastPath}`);
        } finally {
          if (edKeyTmpPath) {
            await fsp.rm(edKeyTmpPath, { force: true });
          }
          await fsp.rm(appcastTmp, { recursive: true, force: true });
        }
      }
    } finally {
      await fsp.rm(stageRoot, { recursive: true, force: true });
    }
  }
}

// ─── Linux Packaging ──────────────────────────────────────────────────────────

// Libraries that must stay host-provided (core ABI, GPU/display drivers, system daemons).
// Everything else resolved by `ldd` (e.g. libxkbcommon-x11.so.0, libxcb-xkb.so.1,
// libxkbcommon.so.0, libbz2.so.1.0) is bundled into AppImage/Snap `usr/lib/` so the binary
// runs out of the box on minimal Wayland-first desktops like Ubuntu Desktop.
const LINUX_EXCLUDED_LIB_PREFIXES = [
  "linux-vdso.so",
  "ld-linux",
  "libc.so",
  "libm.so",
  "libdl.so",
  "librt.so",
  "libpthread.so",
  "libresolv.so",
  "libutil.so",
  "libgcc_s.so",
  "libstdc++.so",
  "libanl.so",
  "libnss_",
  "libnsl.so",
  "libGL",
  "libEGL",
  "libGLES",
  "libvulkan",
  "libdrm",
  "libgbm",
  "libwayland-",
  "libX11",
  "libXext",
  "libXau",
  "libXdmcp",
  "libxcb.so.",
  "libdbus-1.so",
  "libsystemd.so",
  "libudev.so",
  "libcap.so",
  "libgpg-error.so",
  "libgcrypt.so",
  "liblz4.so",
  "liblzma.so",
  "libzstd.so",
  "libz.so",
  "libexpat.so",
  "libfontconfig.so",
  "libfreetype.so",
  "libglib-2.0.so",
  "libgobject-2.0.so",
  "libgio-2.0.so",
  "libasound.so",
  "libpulse",
];

// Core libraries provided by Snap's `core24` base (everything else from `ldd`,
// including libxcb.so.1, libXau.so.6, libXdmcp.so.6, libdbus-1.so.3, etc., must
// be bundled into the snap's `usr/lib/` because `core24` is a minimal rootfs).
const SNAP_EXCLUDED_LIB_PREFIXES = [
  "linux-vdso.so",
  "ld-linux",
  "libc.so",
  "libm.so",
  "libdl.so",
  "librt.so",
  "libpthread.so",
  "libresolv.so",
  "libutil.so",
  "libgcc_s.so",
  "libstdc++.so",
  "libanl.so",
  "libnss_",
  "libnsl.so",
  "libsystemd.so",
];

function isExcludedLib(soname, prefixes) {
  return prefixes.some((prefix) => soname.startsWith(prefix));
}

function collectLinuxBundledLibs(binPath, excludedPrefixes = LINUX_EXCLUDED_LIB_PREFIXES) {
  if (!commandExists("ldd")) {
    console.warn("Warning: ldd not found in PATH; skipping shared library bundling.");
    return [];
  }
  const res = spawnSync("ldd", [binPath], { encoding: "utf8" });
  if (res.status !== 0 || !res.stdout) {
    console.warn(`Warning: ldd failed for ${binPath}; skipping shared library bundling.`);
    return [];
  }

  const libs = new Map();
  for (const rawLine of res.stdout.split(/\r?\n/)) {
    const match = rawLine.trim().match(/^(\S+)\s+=>\s+(\/\S+)/);
    if (!match) continue;
    const [, soname, resolvedPath] = match;
    if (isExcludedLib(soname, excludedPrefixes)) continue;
    if (!fs.existsSync(resolvedPath)) continue;
    libs.set(soname, fs.realpathSync(resolvedPath));
  }
  return Array.from(libs.entries()).map(([soname, realPath]) => ({ soname, realPath }));
}

async function copyLinuxBundledLibs(bundledLibs, destLibDir) {
  if (bundledLibs.length === 0) return;
  await fsp.mkdir(destLibDir, { recursive: true });
  for (const { soname, realPath } of bundledLibs) {
    const dest = path.join(destLibDir, soname);
    await fsp.copyFile(realPath, dest);
    await fsp.chmod(dest, 0o644);
  }
}

async function resolveDebDepends(binPath, stageRoot) {
  const fallbackDepends =
    "libc6, libgcc-s1, libxcb1, libxkbcommon0, libxkbcommon-x11-0, libbz2-1.0, libdbus-1-3";

  if (!commandExists("dpkg-shlibdeps")) {
    return fallbackDepends;
  }

  const workDir = path.join(stageRoot, "shlibdeps-work");
  try {
    await fsp.mkdir(path.join(workDir, "debian"), { recursive: true });
    await fsp.writeFile(
      path.join(workDir, "debian", "control"),
      "Source: tmp\n\nPackage: tmp\nArchitecture: any\n",
      "utf8",
    );
    const res = spawnSync("dpkg-shlibdeps", ["-O", binPath], {
      cwd: workDir,
      encoding: "utf8",
    });
    if (res.status === 0 && res.stdout) {
      const match = res.stdout.match(/^shlibs:Depends=(.+)$/m);
      if (match && match[1].trim()) {
        return match[1].trim();
      }
    }
  } catch (err) {
    console.warn(`Warning: dpkg-shlibdeps failed (${err.message}); using fallback Depends.`);
  } finally {
    await fsp.rm(workDir, { recursive: true, force: true });
  }
  return fallbackDepends;
}

async function buildLinux({
  profile,
  channel,
  version,
  arches,
  outDir,
  enableElectronMigration,
  skipBuild,
  manifestsPath,
  changelog,
}) {
  const isNexus = profile.distribution === "nexus";
  const unixBinName = isNexus ? "yorha-network" : profile.artifactPrefix;
  const nexusModsDir = isNexus ? await prepareNexusMods() : null;
  const iconPng = resolveExistingPath(
    path.join("build", profile.iconDirectory, "png", "512x512.png"),
    path.join("build", profile.iconDirectory, "png", "256x256.png"),
  );
  const manifestAssets = [];
  const ymlFiles = [];

  for (const arch of arches) {
    const rustTarget = rustTargetFor("linux", arch);
    const binSrc = cargoBuild({
      channel,
      version,
      enableElectronMigration,
      rustTarget,
      skipBuild,
      manifestsPath,
    });

    const desktopId = profile.artifactPrefix;
    const bundledLibs = collectLinuxBundledLibs(binSrc);
    if (bundledLibs.length > 0) {
      console.log(
        `[Linux] Bundling shared libraries for AppImage/Snap: ${bundledLibs.map((l) => l.soname).join(", ")}`,
      );
    }
    const desktopEntry = `[Desktop Entry]
Type=Application
Name=${profile.productName}
Comment=${profile.appName}
Exec=${unixBinName} %U
Icon=${desktopId}
Categories=Game;
Terminal=false
StartupWMClass=${desktopId}
`;

    // 1. Portable .tar.gz archive (always produced)
    const stageRoot = await fsp.mkdtemp(path.join(os.tmpdir(), `yorha-linux-${arch}-`));
    let tarGzPath;
    let debPath = null;
    let appImagePath = null;
    let rpmPath = null;
    try {
      const bundleName = `${profile.artifactPrefix}_linux_${version}_${arch}`;
      const bundleDir = path.join(stageRoot, bundleName);
      await fsp.mkdir(bundleDir, { recursive: true });
      await fsp.copyFile(binSrc, path.join(bundleDir, unixBinName));
      await fsp.chmod(path.join(bundleDir, unixBinName), 0o755);
      const bundleDesktopPath = path.join(bundleDir, `${desktopId}.desktop`);
      await fsp.writeFile(bundleDesktopPath, desktopEntry, "utf8");
      await fsp.chmod(bundleDesktopPath, 0o644);
      if (iconPng) {
        const bundleIconPath = path.join(bundleDir, `${desktopId}.png`);
        await fsp.copyFile(iconPng, bundleIconPath);
        await fsp.chmod(bundleIconPath, 0o644);
      }
      if (isNexus) {
        await fsp.mkdir(path.join(bundleDir, "resources"), { recursive: true });
        await fsp.cp(nexusModsDir, path.join(bundleDir, "resources", "nexus-mods"), {
          recursive: true,
        });
      }

      tarGzPath = path.join(outDir, `${bundleName}.tar.gz`);
      await fsp.rm(tarGzPath, { force: true });
      runCmd("tar", ["-czf", tarGzPath, "-C", stageRoot, bundleName]);

      if (isNexus) {
        const portableZipPath = path.join(outDir, `${bundleName}.zip`);
        console.log(`Creating portable zip: ${portableZipPath}...`);
        createZipFromDirectory(bundleDir, portableZipPath);
      }

      // 2. Debian .deb package (when dpkg-deb is available)
      if (commandExists("dpkg-deb")) {
        const debArch = arch === "arm64" ? "arm64" : "amd64";
        const debRoot = path.join(stageRoot, "deb-pkg");
        const debBinDir = path.join(debRoot, "usr", "bin");
        const debAppsDir = path.join(debRoot, "usr", "share", "applications");
        const debIconsDir = path.join(
          debRoot,
          "usr",
          "share",
          "icons",
          "hicolor",
          "512x512",
          "apps",
        );
        await fsp.mkdir(path.join(debRoot, "DEBIAN"), { recursive: true });
        await fsp.mkdir(debBinDir, { recursive: true });
        await fsp.mkdir(debAppsDir, { recursive: true });
        await fsp.mkdir(debIconsDir, { recursive: true });

        await fsp.copyFile(binSrc, path.join(debBinDir, unixBinName));
        await fsp.chmod(path.join(debBinDir, unixBinName), 0o755);
        await fsp.writeFile(
          path.join(debAppsDir, `${desktopId}.desktop`),
          desktopEntry,
          "utf8",
        );
        if (iconPng) {
          const debIconDest = path.join(debIconsDir, `${desktopId}.png`);
          await fsp.copyFile(iconPng, debIconDest);
          await fsp.chmod(debIconDest, 0o644);
        }
        if (isNexus) {
          await fsp.cp(
            nexusModsDir,
            path.join(debRoot, "usr", "share", profile.artifactPrefix, "nexus-mods"),
            { recursive: true },
          );
        }

        const debDepends = await resolveDebDepends(
          path.join(debBinDir, unixBinName),
          stageRoot,
        );
        const control = `Package: ${profile.artifactPrefix}
Version: ${version}
Section: games
Priority: optional
Architecture: ${debArch}
Maintainer: RutsuKun
Depends: ${debDepends}
Recommends: libvulkan1, libwayland-client0
Description: ${profile.appName}
`;
        await fsp.writeFile(path.join(debRoot, "DEBIAN", "control"), control, "utf8");
        debPath = path.join(outDir, `${bundleName}.deb`);
        await fsp.rm(debPath, { force: true });
        runCmd("dpkg-deb", ["--build", "--root-owner-group", debRoot, debPath]);
      }

      // 3. AppImage (when appimagetool is available)
      if (commandExists("appimagetool")) {
        const appDir = path.join(stageRoot, "AppDir");
        await fsp.mkdir(path.join(appDir, "usr", "bin"), { recursive: true });
        await fsp.copyFile(binSrc, path.join(appDir, "usr", "bin", unixBinName));
        await fsp.chmod(path.join(appDir, "usr", "bin", unixBinName), 0o755);
        await copyLinuxBundledLibs(bundledLibs, path.join(appDir, "usr", "lib"));
        await fsp.writeFile(
          path.join(appDir, "AppRun"),
          `#!/bin/sh\nHERE="$(dirname "$(readlink -f "$0")")"\nexport LD_LIBRARY_PATH="$HERE/usr/lib\${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"\nexec "$HERE/usr/bin/${unixBinName}" "$@"\n`,
          "utf8",
        );
        await fsp.chmod(path.join(appDir, "AppRun"), 0o755);
        await fsp.writeFile(path.join(appDir, `${desktopId}.desktop`), desktopEntry, "utf8");
        if (iconPng) {
          const appDirHicolorDir = path.join(
            appDir,
            "usr",
            "share",
            "icons",
            "hicolor",
            "512x512",
            "apps",
          );
          await fsp.mkdir(appDirHicolorDir, { recursive: true });
          const appDirIcon = path.join(appDir, `${desktopId}.png`);
          const appDirDirIcon = path.join(appDir, ".DirIcon");
          const appDirHicolorIcon = path.join(appDirHicolorDir, `${desktopId}.png`);
          await fsp.copyFile(iconPng, appDirIcon);
          await fsp.copyFile(iconPng, appDirDirIcon);
          await fsp.copyFile(iconPng, appDirHicolorIcon);
          await fsp.chmod(appDirIcon, 0o644);
          await fsp.chmod(appDirDirIcon, 0o644);
          await fsp.chmod(appDirHicolorIcon, 0o644);
        }
        if (isNexus) {
          await fsp.cp(nexusModsDir, path.join(appDir, "usr", "share", "nexus-mods"), {
            recursive: true,
          });
        }

        appImagePath = path.join(outDir, `${bundleName}.AppImage`);
        await fsp.rm(appImagePath, { force: true });
        runCmd("appimagetool", [appDir, appImagePath], {
          env: {
            ...process.env,
            ARCH: arch === "arm64" ? "aarch64" : "x86_64",
            // Allows appimagetool itself to run in WSL2/containers without FUSE.
            APPIMAGE_EXTRACT_AND_RUN: "1",
          },
        });
      } else {
        console.warn("Skipping .AppImage: appimagetool not found in PATH.");
      }

      // 4. RPM package (when rpmbuild is available)
      if (commandExists("rpmbuild")) {
        const rpmArch = arch === "arm64" ? "aarch64" : "x86_64";
        const rpmVersion = version.replace(/-/g, "_");
        const rpmTopDir = path.join(stageRoot, "rpmbuild");
        for (const sub of ["BUILD", "RPMS", "SOURCES", "SPECS", "SRPMS"]) {
          await fsp.mkdir(path.join(rpmTopDir, sub), { recursive: true });
        }

        const rpmSrcDir = path.join(rpmTopDir, "SOURCES");
        await fsp.copyFile(binSrc, path.join(rpmSrcDir, unixBinName));
        await fsp.writeFile(
          path.join(rpmSrcDir, `${desktopId}.desktop`),
          desktopEntry,
          "utf8",
        );
        if (iconPng) {
          await fsp.copyFile(iconPng, path.join(rpmSrcDir, `${desktopId}.png`));
        }

        const installLines = [
          `install -Dm755 "%{_sourcedir}/${unixBinName}" "%{buildroot}/usr/bin/${unixBinName}"`,
          `install -Dm644 "%{_sourcedir}/${desktopId}.desktop" "%{buildroot}/usr/share/applications/${desktopId}.desktop"`,
        ];
        const filesLines = [
          `/usr/bin/${unixBinName}`,
          `/usr/share/applications/${desktopId}.desktop`,
        ];
        if (iconPng) {
          installLines.push(
            `install -Dm644 "%{_sourcedir}/${desktopId}.png" "%{buildroot}/usr/share/icons/hicolor/512x512/apps/${desktopId}.png"`,
          );
          filesLines.push(`/usr/share/icons/hicolor/512x512/apps/${desktopId}.png`);
        }
        if (isNexus) {
          installLines.push(
            `mkdir -p "%{buildroot}/usr/share/${profile.artifactPrefix}/nexus-mods"`,
            `cp -r "${nexusModsDir}/." "%{buildroot}/usr/share/${profile.artifactPrefix}/nexus-mods/"`,
          );
          filesLines.push(`/usr/share/${profile.artifactPrefix}/nexus-mods`);
        }

        const specContent = `%define debug_package %{nil}
%define _build_id_links none

Name:           ${profile.artifactPrefix}
Version:        ${rpmVersion}
Release:        1
Summary:        ${profile.appName}
License:        GPL-3.0-or-later
AutoReqProv:    no
Requires:       libxkbcommon-x11, libxkbcommon, libxcb

%description
${profile.appName}

%install
${installLines.join("\n")}

%files
${filesLines.join("\n")}
`;
        const specPath = path.join(rpmTopDir, "SPECS", `${profile.artifactPrefix}.spec`);
        await fsp.writeFile(specPath, specContent, "utf8");
        runCmd("rpmbuild", [
          "-bb",
          "--target",
          rpmArch,
          "--define",
          `_topdir ${rpmTopDir}`,
          specPath,
        ]);

        const rpmArchDir = path.join(rpmTopDir, "RPMS", rpmArch);
        const builtRpms = fs.existsSync(rpmArchDir)
          ? fs.readdirSync(rpmArchDir).filter((f) => f.endsWith(".rpm"))
          : [];
        if (builtRpms.length === 0) {
          throw new Error(`rpmbuild succeeded but no .rpm file was found in ${rpmArchDir}`);
        }
        rpmPath = path.join(outDir, `${bundleName}.rpm`);
        await fsp.rm(rpmPath, { force: true });
        await fsp.copyFile(path.join(rpmArchDir, builtRpms[0]), rpmPath);
      } else {
        console.warn("Skipping .rpm: rpmbuild not found in PATH.");
      }

      // 5. Snap package (when mksquashfs is available)
      if (commandExists("mksquashfs")) {
        const snapArch = arch === "arm64" ? "arm64" : "amd64";
        const gnuTriple = arch === "arm64" ? "aarch64-linux-gnu" : "x86_64-linux-gnu";
        const snapName = profile.snapStoreAppId || profile.artifactPrefix;
        const snapGrade = channel === "dev" ? "devel" : "stable";
        const snapRoot = path.join(stageRoot, "snap-pkg");
        const snapBinDir = path.join(snapRoot, "bin");
        const snapGuiDir = path.join(snapRoot, "meta", "gui");
        await fsp.mkdir(snapBinDir, { recursive: true });
        await fsp.mkdir(snapGuiDir, { recursive: true });
        await fsp.mkdir(path.join(snapRoot, "gpu-2404"), { recursive: true });

        await fsp.copyFile(binSrc, path.join(snapBinDir, unixBinName));
        await fsp.chmod(path.join(snapBinDir, unixBinName), 0o755);

        // Strict-confined snaps receive a per-snap `XDG_RUNTIME_DIR`
        // (`/run/user/<uid>/snap.<name>`), while the host Wayland socket lives
        // in its parent (`/run/user/<uid>/wayland-0`). Symlink the socket before
        // exec'ing the binary so `wayland-client` connects cleanly.
        const snapLaunchPath = path.join(snapBinDir, "snap-launch.sh");
        const snapLaunchScript = `#!/bin/sh
if [ -n "$WAYLAND_DISPLAY" ] && [ -n "$XDG_RUNTIME_DIR" ]; then
  HOST_RUNTIME_DIR="$(dirname "$XDG_RUNTIME_DIR")"
  if [ ! -e "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] && [ -e "$HOST_RUNTIME_DIR/$WAYLAND_DISPLAY" ]; then
    ln -sf "$HOST_RUNTIME_DIR/$WAYLAND_DISPLAY" "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY"
  fi
fi

# Clear host-specific Vulkan ICD overrides (e.g. /opt/wsl-mesa/...) that do not
# exist inside the snap sandbox so gpu-2404-provider-wrapper can register Mesa ICDs.
if [ -n "$VK_ICD_FILENAMES" ] && [ ! -e "$VK_ICD_FILENAMES" ]; then
  unset VK_ICD_FILENAMES
fi
if [ -n "$VK_DRIVER_FILES" ] && [ ! -e "$VK_DRIVER_FILES" ]; then
  unset VK_DRIVER_FILES
fi

# Use Canonical's mesa-2404 provider wrapper when the gpu-2404 content plug is
# connected so Vulkan ICD paths, EGL, and Mesa drivers resolve inside the snap.
if [ -x "$SNAP/gpu-2404/bin/gpu-2404-provider-wrapper" ]; then
  exec "$SNAP/gpu-2404/bin/gpu-2404-provider-wrapper" "$SNAP/bin/${unixBinName}" "$@"
elif [ -x "$SNAP/gpu-2404/bin/gpu-2404-wrapper" ]; then
  exec "$SNAP/gpu-2404/bin/gpu-2404-wrapper" "$SNAP/bin/${unixBinName}" "$@"
fi
exec "$SNAP/bin/${unixBinName}" "$@"
`;
        await fsp.writeFile(snapLaunchPath, snapLaunchScript, "utf8");
        await fsp.chmod(snapLaunchPath, 0o755);
        const snapBundledLibs = collectLinuxBundledLibs(binSrc, SNAP_EXCLUDED_LIB_PREFIXES);
        // `wgpu`/`ash` loads `libvulkan.so.1` dynamically via `dlopen`, so `ldd` does not
        // list it and neither `core24` nor `mesa-2404` ships the Vulkan loader itself.
        for (const extraSoname of ["libvulkan.so.1"]) {
          if (!snapBundledLibs.some((l) => l.soname === extraSoname)) {
            for (const candidateDir of [`/usr/lib/${gnuTriple}`, `/lib/${gnuTriple}`]) {
              const candidate = path.join(candidateDir, extraSoname);
              if (fs.existsSync(candidate)) {
                snapBundledLibs.push({
                  soname: extraSoname,
                  realPath: fs.realpathSync(candidate),
                });
                break;
              }
            }
          }
        }
        if (snapBundledLibs.length > 0) {
          console.log(
            `[Linux] Bundling shared libraries for Snap: ${snapBundledLibs.map((l) => l.soname).join(", ")}`,
          );
        }
        await copyLinuxBundledLibs(snapBundledLibs, path.join(snapRoot, "usr", "lib"));

        const snapDesktopEntry = `[Desktop Entry]
Type=Application
Name=${profile.productName}
Comment=${profile.appName}
Exec=${unixBinName} %U
Icon=\${SNAP}/meta/gui/${desktopId}.png
Categories=Game;
Terminal=false
StartupWMClass=${desktopId}
`;
        await fsp.writeFile(
          path.join(snapGuiDir, `${desktopId}.desktop`),
          snapDesktopEntry,
          "utf8",
        );
        if (iconPng) {
          const snapIconDest = path.join(snapGuiDir, `${desktopId}.png`);
          await fsp.copyFile(iconPng, snapIconDest);
          await fsp.chmod(snapIconDest, 0o644);
        }
        if (isNexus) {
          await fsp.cp(nexusModsDir, path.join(snapRoot, "usr", "share", "nexus-mods"), {
            recursive: true,
          });
        }

        const yamlSingleQuote = (val) => `'${String(val).replace(/'/g, "''")}'`;
        const snapYaml = `name: ${snapName}
version: ${yamlSingleQuote(version)}
summary: ${yamlSingleQuote(profile.appName)}
description: ${yamlSingleQuote(profile.appName)}
base: core24
grade: ${snapGrade}
confinement: strict
architectures:
  - ${snapArch}
plugs:
  gpu-2404:
    interface: content
    target: $SNAP/gpu-2404
    default-provider: mesa-2404
apps:
  ${unixBinName}:
    command: bin/snap-launch.sh
    environment:
      LD_LIBRARY_PATH: '$SNAP/usr/lib:$SNAP/gpu-2404/usr/lib/${gnuTriple}:$SNAP/gpu-2404/usr/lib/${gnuTriple}/dri:$LD_LIBRARY_PATH'
      LIBGL_DRIVERS_PATH: '$SNAP/gpu-2404/usr/lib/${gnuTriple}/dri'
      XDG_DATA_DIRS: '$SNAP/gpu-2404/usr/share:$XDG_DATA_DIRS'
    plugs:
      - gpu-2404
      - network
      - home
      - desktop
      - desktop-legacy
      - wayland
      - x11
      - browser-support
      - audio-playback
      - opengl
`;
        await fsp.writeFile(path.join(snapRoot, "meta", "snap.yaml"), snapYaml, "utf8");

        const snapPath = path.join(outDir, `${bundleName}.snap`);
        await fsp.rm(snapPath, { force: true });
        runCmd("mksquashfs", [
          snapRoot,
          snapPath,
          "-noappend",
          "-comp",
          "xz",
          "-all-root",
          "-no-xattrs",
          "-no-fragments",
        ]);
      } else {
        console.warn("Skipping .snap: mksquashfs not found in PATH.");
      }

      // 6. Flatpak (disabled for now)
      // const enableFlatpak = false;
    } finally {
      await fsp.rm(stageRoot, { recursive: true, force: true });
    }

    if (!isNexus) {
      const baseUrl = profile.updateUrl.replace("{platform}", "linux").replace(/\/$/, "");
      const rustArch = arch === "arm64" ? "aarch64" : "x86_64";
      const producedArtifacts = [
        { filePath: appImagePath, format: "appimage" },
        { filePath: tarGzPath, format: "tar.gz" },
        { filePath: debPath, format: "deb" },
        { filePath: rpmPath, format: "rpm" },
      ].filter((a) => a.filePath && fs.existsSync(a.filePath));

      for (const { filePath, format } of producedArtifacts) {
        const name = path.basename(filePath);
        const { sha256, sha512, size } = sha256File(filePath);
        manifestAssets.push({
          name,
          url: `${baseUrl}/${name}`,
          os: "linux",
          arch: rustArch,
          format,
          size,
          sha256,
        });
        ymlFiles.push({ name, sha512, size });
      }
    }
  }

  if (!isNexus && ymlFiles.length > 0) {
    const primary = ymlFiles[0];
    // Emit `latest-linux.yml` for Linux store/distro package version checks
    const ymlLines = [`version: ${version}`, `files:`];
    for (const file of ymlFiles) {
      ymlLines.push(`  - url: ${file.name}`);
      ymlLines.push(`    sha512: ${file.sha512}`);
      ymlLines.push(`    size: ${file.size}`);
    }
    ymlLines.push(
      `path: ${primary.name}`,
      `sha512: ${primary.sha512}`,
      `releaseDate: '${new Date().toISOString()}'`,
    );
    if (changelog.html) {
      ymlLines.push(`releaseNotes: |-`);
      for (const line of changelog.html.split(/\r?\n/)) {
        ymlLines.push(`  ${line}`);
      }
    }
    fs.writeFileSync(path.join(outDir, "latest-linux.yml"), `${ymlLines.join("\n")}\n`, "utf8");
  }

  if (!isNexus && manifestAssets.length > 0) {
    const manifest = {
      schema_version: 1,
      app_id: profile.appId,
      version,
      channel: profile.channel,
      published_at: new Date().toISOString(),
      notes: changelog.markdown,
      assets: manifestAssets,
    };
    fs.writeFileSync(
      path.join(outDir, "manifest.json"),
      `${JSON.stringify(manifest, null, 2)}\n`,
      "utf8",
    );
  }
}

// ─── Main Entry Point ─────────────────────────────────────────────────────────

async function main() {
  const {
    channel,
    archArg,
    stage,
    signedExe,
    signedInstaller,
    enableElectronMigration: requestedElectronMigration,
    skipBuild,
    dryRun,
  } = parseCliArgs(process.argv.slice(2));
  const profile = loadReleaseProfile(channel);
  const isNexus = profile.distribution === "nexus";
  // Nexus builds are standalone and never migrate legacy Electron installations;
  // disabling the feature strips legacy uninstaller/PowerShell/registry code and NSIS hooks.
  const enableElectronMigration = isNexus ? false : requestedElectronMigration;
  const cargoVersion = readWorkspaceCargoVersion() || "3.0.0";
  const version = isNexus
    ? process.env.NEXUS_APP_VERSION?.trim() || profile.nexusMods?.version?.trim() || cargoVersion
    : process.env.APP_VERSION?.trim() || cargoVersion;

  const arches = resolveArches(process.platform, archArg);
  const outDir = path.join(projectRoot, "releases", channel, version);

  console.log("=== YoRHa: Continuum (GPUI) Unified Release Builder ===");
  console.log(`  Platform:           ${process.platform}`);
  console.log(`  Channel:            ${channel}${isNexus ? " (nexus)" : ""}`);
  console.log(`  Version:            ${version}`);
  console.log(`  Architectures:      ${arches.join(", ")}`);
  if (process.platform === "win32") {
    console.log(`  Stage:              ${stage}`);
  }
  console.log(`  Electron migration: ${enableElectronMigration}`);
  console.log(`  Output directory:   ${outDir}`);

  if (dryRun) {
    console.log("Dry run complete; no build commands executed.");
    return;
  }

  const changelog = loadChangelog(version);
  fs.mkdirSync(outDir, { recursive: true });
  const manifestsPath = skipBuild ? null : await syncDefaultManifestsFile();

  const ctx = {
    profile,
    channel,
    version,
    arches,
    outDir,
    enableElectronMigration,
    skipBuild,
    manifestsPath,
    changelog,
    stage,
    signedExe,
    signedInstaller,
  };

  if (process.platform === "win32") {
    await buildWindows(ctx);
  } else if (process.platform === "darwin") {
    await buildMacOS(ctx);
  } else if (process.platform === "linux") {
    await buildLinux(ctx);
  } else {
    throw new Error(`Unsupported host platform: ${process.platform}`);
  }

  console.log(`\nRelease artifacts written to: ${outDir}`);
}

main().catch((err) => {
  console.error(`\nRelease build failed: ${err.message}`);
  process.exit(1);
});

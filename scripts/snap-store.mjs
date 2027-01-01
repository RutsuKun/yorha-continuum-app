#!/usr/bin/env node
/**
 * Snap Store publishing helper for YoRHa: Continuum (GPUI).
 *
 * Wraps `snapcraft` with automatic release-profile, version, channel, and
 * `.snap` artifact resolution from `releases/<channel>/<version>/`.
 *
 * Usage:
 *   node scripts/snap-store.mjs <command> [options]
 */

import { spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const projectRoot = path.resolve(__dirname, "..");

const DEFAULT_SNAP_CHANNEL_BY_PROFILE = {
  stable: "stable",
  beta: "stable",
  dev: "edge",
};

const VALID_SNAP_CHANNELS = new Set(["stable", "candidate", "beta", "edge"]);

function printUsage() {
  console.log(`
Snap Store Helper for YoRHa: Continuum (GPUI)

Usage:
  node scripts/snap-store.mjs <command> [options]

Commands:
  login                  Authenticate with the Snap Store (snapcraft login)
  whoami                 Show currently authenticated Snap Store account
  register               Register the snap name on the Snap Store (one-time)
  status                 Show published revisions & channels on the Snap Store
  upload                 Upload the built .snap and release it to a Snap channel
  release                Promote an existing revision to a Snap channel
  export-login           Export scoped Snap Store credentials for CI

Common Options:
  --channel <name>       App release channel: stable (default) | beta | dev
  --version <ver>        App version (defaults to Cargo.toml workspace version)
  --arch <arch>          x64 (default) | arm64
  --snap-name <name>     Override snapStoreAppId from release-profiles.json
  --snap-channel <ch>    Snap Store risk channel: stable | candidate | beta | edge
                         (default: stable->stable, beta->stable, dev->edge)
  --file <path>          Explicit path to .snap file (auto-detected if omitted)
  --no-release           Upload .snap without releasing to any Snap channel
  --revision <rev>       Revision number for the "release" command
  --dry-run              Print resolved metadata and snapcraft command without executing
  --help, -h             Show this help message

Examples:
  npm run snap:login
  npm run snap:status -- --channel beta
  npm run snap:upload:beta
  npm run snap:upload:stable -- --dry-run
  npm run snap:release -- --channel stable --revision 12 --snap-channel stable
`.trim());
}

function parseArgs(argv) {
  let command = null;
  const options = {};

  for (let i = 0; i < argv.length; i++) {
    const token = argv[i];
    if (token === "--help" || token === "-h") {
      options.help = true;
      continue;
    }
    if (!token.startsWith("-")) {
      if (!command) {
        command = token.trim().toLowerCase();
      }
      continue;
    }
    if (token.startsWith("--")) {
      const eqIdx = token.indexOf("=");
      if (eqIdx !== -1) {
        options[token.slice(2, eqIdx)] = token.slice(eqIdx + 1);
      } else {
        const key = token.slice(2);
        const next = argv[i + 1];
        if (next !== undefined && !next.startsWith("-")) {
          options[key] = next;
          i++;
        } else {
          options[key] = true;
        }
      }
      continue;
    }
    throw new Error(`Unknown argument: ${token}`);
  }

  return { command, options };
}

function readWorkspaceVersion() {
  const cargoPath = path.join(projectRoot, "Cargo.toml");
  if (fs.existsSync(cargoPath)) {
    const cargoToml = fs.readFileSync(cargoPath, "utf8");
    const wsSection = cargoToml.split("[workspace.package]")[1] || "";
    const match = wsSection.match(/^\s*version\s*=\s*"([^"]+)"/m);
    if (match) return match[1];
  }
  const pkg = JSON.parse(fs.readFileSync(path.join(projectRoot, "package.json"), "utf8"));
  return pkg.version;
}

function loadReleaseProfile(channel) {
  const profilesPath = path.join(projectRoot, "release-profiles.json");
  const profiles = JSON.parse(fs.readFileSync(profilesPath, "utf8"));
  const profile = profiles.find((p) => p.channel === channel);
  if (!profile) {
    const known = profiles.map((p) => p.channel).join(", ");
    throw new Error(`Unknown channel "${channel}". Expected one of: ${known}`);
  }
  if (!profile.snapStoreAppId) {
    throw new Error(
      `Release channel "${channel}" does not have a snapStoreAppId configured in release-profiles.json.`,
    );
  }
  return profile;
}

function commandExists(cmd) {
  const checker = process.platform === "win32" ? "where" : "which";
  return spawnSync(checker, [cmd], { stdio: "ignore" }).status === 0;
}

function ensureSnapcraft(dryRun) {
  if (dryRun) return;
  if (commandExists("snapcraft")) return;

  const hint =
    process.platform === "win32"
      ? "Run this command from WSL/Linux with snapcraft installed (`sudo snap install snapcraft --classic`)."
      : "Install snapcraft first: `sudo snap install snapcraft --classic`.";
  throw new Error(`"snapcraft" was not found in PATH. ${hint}`);
}

function runSnapcraft(args, dryRun) {
  const formatted = `snapcraft ${args.map((a) => (/\s/.test(a) ? `"${a}"` : a)).join(" ")}`;
  console.log(`> ${formatted}`);
  if (dryRun) {
    console.log("[dry-run] Command not executed.");
    return;
  }
  ensureSnapcraft(false);
  const res = spawnSync("snapcraft", args, { stdio: "inherit" });
  if (res.error) throw res.error;
  if (res.status !== 0) {
    throw new Error(`snapcraft exited with status ${res.status}`);
  }
}

function resolveSnapArtifact({ channel, version, arch, profile, explicitFile }) {
  if (explicitFile) {
    const resolved = path.resolve(explicitFile);
    if (!fs.existsSync(resolved)) {
      throw new Error(`Specified .snap file not found: ${resolved}`);
    }
    return resolved;
  }

  const fileName = `${profile.artifactPrefix}_linux_${version}_${arch}.snap`;
  const candidate = path.join(projectRoot, "releases", channel, version, fileName);
  if (!fs.existsSync(candidate)) {
    throw new Error(
      `Snap artifact not found at ${candidate}\nBuild it first on Linux/WSL with: node scripts/release.mjs ${channel}`,
    );
  }
  return candidate;
}

function sha256AndSize(filePath) {
  const buf = fs.readFileSync(filePath);
  return {
    sha256: crypto.createHash("sha256").update(buf).digest("hex"),
    sizeMb: (buf.length / (1024 * 1024)).toFixed(2),
  };
}

function main() {
  const { command, options } = parseArgs(process.argv.slice(2));
  if (options.help || !command) {
    printUsage();
    process.exit(options.help ? 0 : 1);
  }

  const dryRun = Boolean(options["dry-run"]);
  const channel = String(options.channel || process.env.APP_RELEASE_CHANNEL || "stable")
    .trim()
    .toLowerCase();
  const version = String(options.version || process.env.APP_VERSION || readWorkspaceVersion()).trim();
  const arch = String(options.arch || (process.arch === "arm64" ? "arm64" : "x64"))
    .trim()
    .toLowerCase();

  if (command === "login") {
    runSnapcraft(["login"], dryRun);
    return;
  }
  if (command === "whoami") {
    runSnapcraft(["whoami"], dryRun);
    return;
  }

  const profile = loadReleaseProfile(channel);
  const snapName = String(options["snap-name"] || profile.snapStoreAppId).trim();
  const defaultSnapChannel = DEFAULT_SNAP_CHANNEL_BY_PROFILE[channel] || "edge";
  const snapChannel = String(options["snap-channel"] || defaultSnapChannel)
    .trim()
    .toLowerCase();

  if (!VALID_SNAP_CHANNELS.has(snapChannel)) {
    throw new Error(
      `Invalid --snap-channel "${snapChannel}". Expected one of: ${[...VALID_SNAP_CHANNELS].join(", ")}`,
    );
  }

  switch (command) {
    case "register": {
      console.log(`Registering Snap Store name: ${snapName} (channel=${channel})`);
      runSnapcraft(["register", snapName], dryRun);
      break;
    }

    case "status": {
      console.log(`Snap Store status for: ${snapName} (channel=${channel})`);
      runSnapcraft(["status", snapName], dryRun);
      break;
    }

    case "export-login": {
      console.log(`Exporting scoped Snap Store credentials for: ${snapName}`);
      console.log(
        "Tip: Save the output to the SNAPCRAFT_STORE_CREDENTIALS secret in your CI environment.",
      );
      runSnapcraft(
        [
          "export-login",
          `--snaps=${snapName}`,
          "--acls=package_access,package_push,package_update,package_release",
          "-",
        ],
        dryRun,
      );
      break;
    }

    case "upload": {
      const snapFile = resolveSnapArtifact({
        channel,
        version,
        arch,
        profile,
        explicitFile: typeof options.file === "string" ? options.file : null,
      });
      const { sha256, sizeMb } = sha256AndSize(snapFile);
      const noRelease = Boolean(options["no-release"]);

      console.log("=== Snap Store Upload ===");
      console.log(`  App channel:   ${channel}`);
      console.log(`  Snap name:     ${snapName}`);
      console.log(`  Version:       ${version}`);
      console.log(`  Arch:          ${arch}`);
      console.log(`  Snap channel:  ${noRelease ? "(none — upload only)" : snapChannel}`);
      console.log(`  Artifact:      ${snapFile} (${sizeMb} MB)`);
      console.log(`  SHA-256:       ${sha256}`);

      const args = ["upload"];
      if (!noRelease) {
        args.push(`--release=${snapChannel}`);
      }
      args.push(snapFile);
      runSnapcraft(args, dryRun);
      break;
    }

    case "release": {
      const revision = options.revision ? String(options.revision).trim() : "";
      if (!revision || !/^\d+$/.test(revision)) {
        throw new Error(
          'The "release" command requires a numeric --revision <number> (check revisions with `npm run snap:status`).',
        );
      }
      console.log(`Releasing ${snapName} revision ${revision} -> ${snapChannel}`);
      runSnapcraft(["release", snapName, revision, snapChannel], dryRun);
      break;
    }

    default:
      throw new Error(`Unknown command "${command}". Run with --help for usage.`);
  }
}

try {
  main();
} catch (err) {
  console.error(`\nSnap Store helper failed: ${err.message}`);
  process.exit(1);
}

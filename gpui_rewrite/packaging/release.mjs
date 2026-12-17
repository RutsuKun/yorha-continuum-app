import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { getChangelogForVersion } from "../../scripts/changelog.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rewriteRoot = path.resolve(__dirname, "..");
const repoRoot = path.resolve(rewriteRoot, "..");

const args = process.argv.slice(2);
const channel = args.find((a) => !a.startsWith("--")) || "stable";
const enableElectronMigration =
  args.includes("--electron-migration") ||
  process.env.ENABLE_ELECTRON_MIGRATION === "1";
const profiles = JSON.parse(
  fs.readFileSync(path.join(repoRoot, "release-profiles.json"), "utf8"),
);
const profile = profiles.find((p) => p.channel === channel);
if (!profile) {
  console.error(`Unknown channel: ${channel}`);
  process.exit(1);
}

function readWorkspaceCargoVersion() {
  const cargoToml = fs.readFileSync(path.join(rewriteRoot, "Cargo.toml"), "utf8");
  const wsSection = cargoToml.split("[workspace.package]")[1] || "";
  const match = wsSection.match(/^\s*version\s*=\s*"([^"]+)"/m);
  return match ? match[1] : null;
}

const pkg = JSON.parse(
  fs.readFileSync(path.join(repoRoot, "package.json"), "utf8"),
);
const version =
  process.env.APP_VERSION || readWorkspaceCargoVersion() || pkg.version;

let releaseNotesMarkdown = "";
let releaseNotesHtml = "";
try {
  const entry = await getChangelogForVersion(repoRoot, version);
  releaseNotesMarkdown = entry.markdown;
  releaseNotesHtml = entry.html;
  console.log(`Loaded release notes for v${version} from CHANGELOG.md`);
} catch (err) {
  console.warn(`Warning: ${err.message} (continuing with empty release notes)`);
}

console.log(
  `Building GPUI release for channel=${channel} version=${version} electronMigration=${enableElectronMigration} (${process.platform})...`,
);

const cargoArgs = [
  "build",
  "--release",
  "--manifest-path",
  path.join(rewriteRoot, "Cargo.toml"),
];
if (enableElectronMigration) {
  cargoArgs.push("--features", "electron-migration");
}

execFileSync("cargo", cargoArgs, {
  stdio: "inherit",
  env: {
    ...process.env,
    APP_RELEASE_CHANNEL: channel,
    APP_VERSION: version,
    YORHA_MANIFESTS_BUILD_TS: String(Date.now()),
  },
});

const outDir = path.join(rewriteRoot, "dist", channel, version);
fs.mkdirSync(outDir, { recursive: true });

function findMakensis() {
  if (process.env.MAKENSIS_PATH && fs.existsSync(process.env.MAKENSIS_PATH)) {
    return process.env.MAKENSIS_PATH;
  }

  // Check PATH via `where makensis`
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
  } catch {
    // Not on PATH
  }

  // Common Windows install locations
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

  // electron-builder cached NSIS toolchain (%LOCALAPPDATA%\electron-builder\Cache\nsis\nsis-*\makensis.exe)
  if (process.env.LOCALAPPDATA) {
    const ebNsisDir = path.join(
      process.env.LOCALAPPDATA,
      "electron-builder",
      "Cache",
      "nsis",
    );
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
  } catch {
    // Not on PATH
  }

  const sdkRoots = [
    "C:\\Program Files (x86)\\Windows Kits\\10\\bin",
    "C:\\Program Files\\Windows Kits\\10\\bin",
  ];
  for (const root of sdkRoots) {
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
    execFileSync(
      process.env.ComSpec || "cmd.exe",
      ["/d", "/s", "/c", customCmd.replaceAll("{file}", `"${filePath}"`)],
      { stdio: "inherit" },
    );
    return true;
  }

  const certFile = process.env.WINDOWS_CERT_FILE?.trim();
  const certSha1 = process.env.WINDOWS_CERT_SHA1?.trim();
  if (!certFile && !certSha1) {
    return false;
  }

  const signtool = findSigntool();
  if (!signtool) {
    throw new Error(
      "Code signing configured (WINDOWS_CERT_FILE / WINDOWS_CERT_SHA1), but signtool.exe was not found. " +
        "Install the Windows 10/11 SDK or set SIGNTOOL_PATH.",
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
  execFileSync(signtool, signArgs, { stdio: "inherit" });
  return true;
}

if (process.platform === "win32") {
  const exeSrc = path.join(rewriteRoot, "target", "release", "yorha-continuum.exe");
  const installerName = `${profile.artifactPrefix}_win_${version}_setup.exe`;
  const installerOut = path.join(outDir, installerName);

  // 0. Sign the main binary before packaging into NSIS and hashing for manifest.json
  const signedApp = signWindowsBinary(exeSrc, profile.productName);
  if (!signedApp) {
    console.warn(
      "Warning: No Windows code-signing certificate configured (set WINDOWS_CERT_FILE, WINDOWS_CERT_SHA1, or WINDOWS_SIGN_COMMAND).\n" +
        "Unsigned NSIS installers are prone to Microsoft Defender ML false positives (e.g. Trojan:Win32/Wacatac.B!ml).",
    );
  }

  // 1. Build user-wide NSIS installer
  const makensis = findMakensis();
  if (!makensis) {
    console.warn(
      "makensis.exe not found on PATH, in Program Files, or in electron-builder cache.\n" +
        "Install NSIS with: winget install NSIS.NSIS (or set MAKENSIS_PATH) and re-run.",
    );
  } else {
    console.log(`Using NSIS compiler: ${makensis}`);
    const iconPath = path.join(repoRoot, "build", profile.iconDirectory, "win", "icon.ico");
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
      `/DICON_PATH=${iconPath}`,
      `/DOUT_FILE=${installerOut}`,
      `/DOUT_FILE_NAME=${installerName}`,
    ];
    if (enableElectronMigration) {
      nsisArgs.push("/DENABLE_ELECTRON_MIGRATION");
    }
    nsisArgs.push(path.join(__dirname, "windows", "installer.nsi"));

    execFileSync(makensis, nsisArgs, { stdio: "inherit" });

    if (fs.existsSync(installerOut)) {
      signWindowsBinary(installerOut, `${profile.productName} Installer`);
    }
  }

  // 2. Generate electron-updater `latest.yml` bridge for existing Electron users
  if (fs.existsSync(installerOut)) {
    const buf = fs.readFileSync(installerOut);
    const sha512 = crypto.createHash("sha512").update(buf).digest("base64");
    const latestYmlLines = [
      `version: ${version}`,
      `files:`,
      `  - url: ${installerName}`,
      `    sha512: ${sha512}`,
      `    size: ${buf.length}`,
      `path: ${installerName}`,
      `sha512: ${sha512}`,
      `releaseDate: '${new Date().toISOString()}'`,
    ];
    if (releaseNotesHtml) {
      latestYmlLines.push(`releaseNotes: |-`);
      for (const line of releaseNotesHtml.split(/\r?\n/)) {
        latestYmlLines.push(`  ${line}`);
      }
    }
    fs.writeFileSync(path.join(outDir, "latest.yml"), latestYmlLines.join("\n") + "\n");
  }

  // 3. Generate gpui-updater `manifest.json` (schema_version 1) for silent in-place GPUI updates
  const exeBuf = fs.readFileSync(exeSrc);
  const sha256 = crypto.createHash("sha256").update(exeBuf).digest("hex");
  const binAssetName = `${profile.artifactPrefix}_win_${version}_x64.exe`;
  fs.copyFileSync(exeSrc, path.join(outDir, binAssetName));
  const baseUrl = profile.updateUrl.replace("{platform}", "win").replace(/\/$/, "");
  const manifest = {
    schema_version: 1,
    app_id: profile.appId,
    version,
    channel: profile.channel,
    published_at: new Date().toISOString(),
    notes: releaseNotesMarkdown,
    assets: [
      {
        name: binAssetName,
        url: `${baseUrl}/${binAssetName}`,
        os: "windows",
        arch: "x86_64",
        format: "exe",
        size: exeBuf.length,
        sha256,
      },
    ],
  };
  fs.writeFileSync(path.join(outDir, "manifest.json"), JSON.stringify(manifest, null, 2));
  console.log(`Release artifacts written to ${outDir}`);
}

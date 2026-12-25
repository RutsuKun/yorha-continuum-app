import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const channel = process.env.APP_RELEASE_CHANNEL ?? "stable";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const packageJson = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
const appVersion = process.env.APP_VERSION ?? packageJson.version;
const appDistDir = path.join(rootDir, "releases", channel, appVersion);
const generateAppcastPath = path.join(rootDir, "native", "sparkle", "vendor", "bin", "generate_appcast");
const appcasts = [
  {
    arch: "x64",
    fileName: "appcast.xml",
    matches: (fileName) => fileName.endsWith(".dmg") && !fileName.endsWith("_arm64.dmg")
  },
  {
    arch: "arm64",
    fileName: "appcast-arm64.xml",
    matches: (fileName) => fileName.endsWith("_arm64.dmg")
  }
];

import { extractChangelogForVersion, getChangelogForVersion } from "./changelog.mjs";

export { extractChangelogForVersion };

export function updateAppcastXml(xmlContent, version, changelog) {
  const itemMatches = [...xmlContent.matchAll(/<item>[\s\S]*?<\/item>/g)];
  const totalItems = itemMatches.length;

  const itemRegex = /<item>([\s\S]*?)<\/item>/g;

  return xmlContent.replace(itemRegex, (fullItem, itemInner) => {
    let updated = itemInner;

    // Remove any existing criticalUpdate tag
    updated = updated.replace(
      /[ \t]*<sparkle:criticalUpdate(?:\s[^>]*?)?(?:\/|>[^]*?<\/sparkle:criticalUpdate>)[ \t]*\r?\n?/g,
      ""
    );

    // Determine if this item corresponds to the current version being released
    const cleanVersion = version.trim().replace(/^v/, "");
    const escapedVersion = cleanVersion.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const isCurrentVersion =
      totalItems === 1 ||
      new RegExp(`<sparkle:version>\\s*v?${escapedVersion}\\s*<\\/sparkle:version>`, "i").test(updated) ||
      new RegExp(`<sparkle:shortVersionString>\\s*v?${escapedVersion}\\s*<\\/sparkle:shortVersionString>`, "i").test(
        updated
      ) ||
      new RegExp(`<title>[^<]*\\b${escapedVersion}\\b[^<]*<\\/title>`, "i").test(updated);

    // Remove any existing description
    updated = updated.replace(/[ \t]*<description(?:\s[^>]*?)?>[\s\S]*?<\/description>[ \t]*\r?\n?/g, "");
    // Remove any existing releaseNotesLink
    updated = updated.replace(
      /[ \t]*<sparkle:releaseNotesLink(?:\s[^>]*?)?>[\s\S]*?<\/sparkle:releaseNotesLink>[ \t]*\r?\n?/g,
      ""
    );

    // Construct tags to inject
    let tagsToAdd = "            <sparkle:criticalUpdate>true</sparkle:criticalUpdate>\n";
    if (isCurrentVersion && changelog) {
      const cdata =
        changelog.startsWith("<![CDATA[") && changelog.endsWith("]]>")
          ? changelog
          : `<![CDATA[${changelog.replace(/\]\]>/g, "]]]]><![CDATA[>")}]]>`;
      tagsToAdd += `            <description sparkle:format="markdown">${cdata}</description>\n`;
    }

    if (/<enclosure/i.test(updated)) {
      updated = updated.replace(/([ \t]*<enclosure)/i, `${tagsToAdd}$1`);
    } else {
      updated = `${updated.trimEnd()}\n${tagsToAdd}        `;
    }

    return `<item>${updated}</item>`;
  });
}

async function linkOrCopy(sourcePath, targetPath) {
  try {
    await fs.link(sourcePath, targetPath);
  } catch {
    await fs.copyFile(sourcePath, targetPath);
  }
}

async function findGeneratedAppcast(tempDir) {
  const defaultPath = path.join(tempDir, "appcast.xml");

  try {
    await fs.access(defaultPath);
    return defaultPath;
  } catch {
    const entries = await fs.readdir(tempDir);
    const xmlFiles = entries.filter((entry) => entry.endsWith(".xml"));

    if (xmlFiles.length === 1) {
      return path.join(tempDir, xmlFiles[0]);
    }

    throw new Error(`Sparkle did not write an appcast in ${tempDir}.`);
  }
}

async function copyGeneratedFiles(tempDir, generatedAppcastPath, inputNames) {
  const generatedAppcastName = path.basename(generatedAppcastPath);
  const entries = await fs.readdir(tempDir, { withFileTypes: true });

  for (const entry of entries) {
    if (!entry.isFile() || entry.name === generatedAppcastName || inputNames.has(entry.name)) {
      continue;
    }

    await fs.copyFile(path.join(tempDir, entry.name), path.join(appDistDir, entry.name));
  }
}

async function generateForArch({ arch, fileName, matches }, archiveNames, changelog) {
  const matchingArchives = archiveNames.filter(matches);

  if (matchingArchives.length === 0) {
    console.log(`[Sparkle] No ${arch} DMGs found; skipping ${fileName}.`);
    return false;
  }

  const tempDir = await fs.mkdtemp(path.join(appDistDir, `.sparkle-${arch}-`));

  try {
    const inputNames = new Set();

    for (const archiveName of matchingArchives) {
      await linkOrCopy(path.join(appDistDir, archiveName), path.join(tempDir, archiveName));
      inputNames.add(archiveName);
    }

    const downloadUrlPrefix = `https://launcher-updates.yasupa.de/${channel}/mac/`;

    const result = spawnSync(
      generateAppcastPath,
      ["--download-url-prefix", downloadUrlPrefix, tempDir],
      {
        cwd: rootDir,
        stdio: "inherit"
      }
    );

    if (result.status !== 0) {
      throw new Error(`Sparkle appcast generation failed for ${arch}.`);
    }

    const generatedAppcastPath = await findGeneratedAppcast(tempDir);
    const generatedXml = await fs.readFile(generatedAppcastPath, "utf8");
    const updatedXml = updateAppcastXml(generatedXml, appVersion, changelog);

    await fs.writeFile(path.join(appDistDir, fileName), updatedXml, "utf8");
    await copyGeneratedFiles(tempDir, generatedAppcastPath, inputNames);

    console.log(`[Sparkle] Generated ${fileName} for ${arch}.`);
    return true;
  } finally {
    await fs.rm(tempDir, { recursive: true, force: true });
  }
}

async function main() {
  if (process.platform !== "darwin") {
    console.log("[Sparkle] Skipping appcast generation on non-macOS host.");
    return;
  }

  await fs.access(generateAppcastPath).catch(() => {
    throw new Error("Sparkle tools are missing. Run `npm run prepare:sparkle` first.");
  });

  await fs.access(appDistDir).catch(() => {
    throw new Error("app-dist was not found. Run `npm run dist:mac` first.");
  });

  const { markdown: changelog } = await getChangelogForVersion(rootDir, appVersion);

  const appDistEntries = await fs.readdir(appDistDir, { withFileTypes: true });
  const archiveNames = appDistEntries
    .filter((entry) => entry.isFile() && entry.name.endsWith(".dmg"))
    .map((entry) => entry.name);
  const generatedAppcasts = [];

  for (const appcast of appcasts) {
    if (await generateForArch(appcast, archiveNames, changelog)) {
      generatedAppcasts.push(appcast.fileName);
    }
  }

  if (generatedAppcasts.length === 0) {
    throw new Error("No macOS DMGs were found in app-dist. Run `npm run dist:mac` first.");
  }

  console.log(`[Sparkle] Appcast generation complete: ${generatedAppcasts.join(", ")}.`);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  main().catch((error) => {
    console.error(error);
    process.exit(1);
  });
}

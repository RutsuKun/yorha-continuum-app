import { readFileSync } from "node:fs";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

import yaml from "js-yaml";

import { getChangelogForVersion } from "./changelog.mjs";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const packageJson = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));

export function isWindowsOrLinuxLatest(fileName) {
  return (
    fileName === "latest.yml" ||
    (fileName.startsWith("latest-") && fileName.endsWith(".yml") && !fileName.startsWith("latest-mac"))
  );
}

export async function updateLatestYamlReleaseNotes(targetDir, releaseNotesHtml) {
  let entries;
  try {
    entries = await fs.readdir(targetDir, { withFileTypes: true });
  } catch (error) {
    if (error.code === "ENOENT") {
      console.log(`[Updater] Directory not found: ${targetDir}`);
      return [];
    }
    throw error;
  }

  const matchingFiles = entries
    .filter((entry) => entry.isFile() && isWindowsOrLinuxLatest(entry.name))
    .map((entry) => entry.name);

  if (matchingFiles.length === 0) {
    console.log(`[Updater] No Windows/Linux latest*.yml files found in ${targetDir}.`);
    return [];
  }

  const updatedFiles = [];

  for (const fileName of matchingFiles) {
    const filePath = path.join(targetDir, fileName);
    const content = await fs.readFile(filePath, "utf8");
    const data = yaml.load(content);

    if (data && typeof data === "object") {
      data.releaseNotes = releaseNotesHtml;
      const updatedYaml = yaml.dump(data, { lineWidth: -1 });
      await fs.writeFile(filePath, updatedYaml, "utf8");
      updatedFiles.push(fileName);
      console.log(`[Updater] Added HTML releaseNotes to ${fileName}`);
    }
  }

  return updatedFiles;
}

export async function main() {
  const channel = process.env.APP_RELEASE_CHANNEL ?? process.argv[2] ?? "stable";
  const appVersion = process.env.APP_VERSION ?? process.argv[3] ?? packageJson.version;
  const targetDir = path.join(rootDir, "releases", channel, appVersion);

  const { html } = await getChangelogForVersion(rootDir, appVersion);
  const updated = await updateLatestYamlReleaseNotes(targetDir, html);

  if (updated.length > 0) {
    console.log(`[Updater] Successfully updated releaseNotes in: ${updated.join(", ")}`);
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  main().catch((error) => {
    console.error(error);
    process.exit(1);
  });
}

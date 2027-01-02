#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";

const SIGNPATH_MARKER = "SignPath Foundation";
const SIGNPATH_NOTICE = [
  "Windows binaries in this release are code-signed via **SignPath Foundation**.",
  "Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).",
].join("\n");

function parseArgs(argv) {
  const args = {
    version: "",
    tag: "",
    out: "",
    signedWindows: false,
  };

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--version" && argv[i + 1]) {
      args.version = argv[++i];
    } else if (arg.startsWith("--version=")) {
      args.version = arg.slice("--version=".length);
    } else if (arg === "--tag" && argv[i + 1]) {
      args.tag = argv[++i];
    } else if (arg.startsWith("--tag=")) {
      args.tag = arg.slice("--tag=".length);
    } else if (arg === "--out" && argv[i + 1]) {
      args.out = argv[++i];
    } else if (arg.startsWith("--out=")) {
      args.out = arg.slice("--out=".length);
    } else if (arg === "--signed-windows") {
      args.signedWindows = true;
    } else if (arg.startsWith("--signed-windows=")) {
      args.signedWindows =
        arg.slice("--signed-windows=".length).toLowerCase() === "true";
    }
  }

  return args;
}

function extractChangelogForExactVersion(changelogText, version) {
  const normalized = changelogText.replace(/\r\n/g, "\n");
  const cleanVersion = version.trim().replace(/^v/i, "");
  const escapedVersion = cleanVersion.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const headerRegex = new RegExp(
    `^##[ \\t]*\\[?v?${escapedVersion}\\]?(?:[ \\t]+[^\\r\\n]*)?$`,
    "m",
  );
  const match = normalized.match(headerRegex);
  if (!match || match.index === undefined) return "";

  const startIndex = match.index + match[0].length;
  const remaining = normalized.slice(startIndex);
  const nextHeader = remaining.match(/^#{1,2}[ \t]+/m);
  const raw =
    nextHeader && nextHeader.index !== undefined
      ? remaining.slice(0, nextHeader.index)
      : remaining;
  return raw.trim();
}

function getVersionCandidates(version) {
  const clean = version.trim().replace(/^v/i, "");
  const candidates = [clean];

  // Treat 4-part versions (e.g. 3.6.0.0, 3.0.0.1) as 3-part SemVer (3.6.0, 3.0.0)
  const fourPartMatch = clean.match(/^(\d+\.\d+\.\d+)\.\d+(.*)$/);
  if (fourPartMatch) {
    const threePart = `${fourPartMatch[1]}${fourPartMatch[2]}`;
    if (!candidates.includes(threePart)) candidates.push(threePart);
  }

  // Fallback to base X.Y.Z if a prerelease suffix (e.g. -beta.1) has no dedicated entry
  const baseMatch = clean.match(/^(\d+\.\d+\.\d+)/);
  if (baseMatch && !candidates.includes(baseMatch[1])) {
    candidates.push(baseMatch[1]);
  }

  return candidates;
}

function extractChangelogForVersion(changelogText, version) {
  for (const candidate of getVersionCandidates(version)) {
    const notes = extractChangelogForExactVersion(changelogText, candidate);
    if (notes) return notes;
  }
  return "";
}

function loadChangelogMarkdown(version) {
  const candidates = ["changelogs/en.md", "CHANGELOG.md"];
  const changelogPath = candidates.find((p) => fs.existsSync(p));
  if (!changelogPath) {
    console.warn("Warning: changelogs/en.md not found; using empty release notes.");
    return "";
  }

  const text = fs.readFileSync(changelogPath, "utf8");
  const notes = extractChangelogForVersion(text, version);
  if (!notes) {
    console.warn(
      `Warning: No changelog entry found for v${version.replace(/^v/i, "")} in ${changelogPath}.`,
    );
  }
  return notes;
}

async function existingReleaseHasSignPathNotice(tag) {
  const token = process.env.GITHUB_TOKEN;
  const repo = process.env.GITHUB_REPOSITORY;
  if (!token || !repo || !tag) return false;

  try {
    const res = await fetch(
      `https://api.github.com/repos/${repo}/releases/tags/${encodeURIComponent(tag)}`,
      {
        headers: {
          Accept: "application/vnd.github+json",
          Authorization: `Bearer ${token}`,
          "X-GitHub-Api-Version": "2022-11-28",
        },
      },
    );
    if (!res.ok) return false;
    const data = await res.json();
    return typeof data.body === "string" && data.body.includes(SIGNPATH_MARKER);
  } catch (err) {
    console.warn(`Warning: Failed to inspect existing GitHub release: ${err.message}`);
    return false;
  }
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  if (!args.version || !args.out) {
    console.error(
      "Usage: node scripts/prepare-release-notes.mjs --version <ver> --out <path> [--tag <tag>] [--signed-windows=true|false]",
    );
    process.exit(1);
  }

  const changelog = loadChangelogMarkdown(args.version);
  const includeSignPath =
    args.signedWindows || (await existingReleaseHasSignPathNotice(args.tag));

  const sections = [];
  if (changelog) sections.push(changelog);
  if (includeSignPath) {
    if (sections.length > 0) sections.push("---");
    sections.push(SIGNPATH_NOTICE);
  }

  const content = sections.length > 0 ? `${sections.join("\n\n")}\n` : "";
  fs.mkdirSync(path.dirname(args.out), { recursive: true });
  fs.writeFileSync(args.out, content, "utf8");
  console.log(
    `Wrote release notes to ${args.out} (${content.length} bytes, signPath=${includeSignPath})`,
  );
}

main().catch((err) => {
  console.error(`Failed to prepare release notes: ${err.message}`);
  process.exit(1);
});

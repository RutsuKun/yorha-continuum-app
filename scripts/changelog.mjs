import fs from "node:fs/promises";
import path from "node:path";

export function extractChangelogForVersion(changelogText, version) {
  const normalized = changelogText.replace(/\r\n/g, "\n");
  const cleanVersion = version.trim().replace(/^v/, "");
  const escapedVersion = cleanVersion.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const headerRegex = new RegExp(`^##[ \\t]*\\[?v?${escapedVersion}\\]?(?:[ \\t]+[^\\r\\n]*)?$`, "m");
  const match = normalized.match(headerRegex);

  if (!match || match.index === undefined) {
    return null;
  }

  const startIndex = match.index + match[0].length;
  const remainingText = normalized.slice(startIndex);
  const nextHeaderMatch = remainingText.match(/^#{1,2}[ \\t]+/m);
  const rawChangelog =
    nextHeaderMatch && nextHeaderMatch.index !== undefined
      ? remainingText.slice(0, nextHeaderMatch.index)
      : remainingText;

  return rawChangelog.trim();
}

export function markdownToHtml(markdown) {
  const normalized = markdown.replace(/\r\n/g, "\n").trim();
  const lines = normalized.split("\n");
  const htmlParts = [];
  let inList = false;
  let listType = null;

  function closeList() {
    if (inList) {
      htmlParts.push(`</${listType}>`);
      inList = false;
      listType = null;
    }
  }

  function formatInline(text) {
    return text
      .replace(/&/g, "&amp;")
      .replace(/<(?!\/?(strong|b|em|i|code|a|span)[\s>])/gi, "&lt;")
      .replace(/(?<!(strong|b|em|i|code|a|span))>/gi, "&gt;")
      .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
      .replace(/__(.+?)__/g, "<strong>$1</strong>")
      .replace(/(?<!\*)\*(?!\*)(.+?)(?<!\*)\*(?!\*)/g, "<em>$1</em>")
      .replace(/(?<!_)_(?!_)(.+?)(?<!_)_(?!_)/g, "<em>$1</em>")
      .replace(/`([^`]+?)`/g, "<code>$1</code>")
      .replace(/\[([^\]]+?)\]\(([^)]+?)\)/g, '<a href="$2">$1</a>');
  }

  for (let i = 0; i < lines.length; i++) {
    const rawLine = lines[i];
    const line = rawLine.trim();

    if (!line) {
      closeList();
      continue;
    }

    const headingMatch = line.match(/^(#{1,6})\s+(.*)$/);
    if (headingMatch) {
      closeList();
      const level = headingMatch[1].length;
      htmlParts.push(`<h${level}>${formatInline(headingMatch[2])}</h${level}>`);
      continue;
    }

    const ulMatch = line.match(/^[-*]\s+(.*)$/);
    if (ulMatch) {
      if (!inList || listType !== "ul") {
        closeList();
        htmlParts.push("<ul>");
        inList = true;
        listType = "ul";
      }
      htmlParts.push(`  <li>${formatInline(ulMatch[1])}</li>`);
      continue;
    }

    const olMatch = line.match(/^\d+\.\s+(.*)$/);
    if (olMatch) {
      if (!inList || listType !== "ol") {
        closeList();
        htmlParts.push("<ol>");
        inList = true;
        listType = "ol";
      }
      htmlParts.push(`  <li>${formatInline(olMatch[1])}</li>`);
      continue;
    }

    closeList();
    htmlParts.push(`<p>${formatInline(line)}</p>`);
  }

  closeList();
  return htmlParts.join("\n");
}

export async function getChangelogForVersion(rootDir, version) {
  const changelogPath = path.join(rootDir, "CHANGELOG.md");
  let content;
  try {
    content = await fs.readFile(changelogPath, "utf8");
  } catch (error) {
    if (error.code === "ENOENT") {
      throw new Error(`CHANGELOG.md was not found at ${changelogPath}`, { cause: error });
    }
    throw error;
  }

  const rawChangelog = extractChangelogForVersion(content, version);
  if (!rawChangelog) {
    throw new Error(`Could not find changelog entry for version ${version} in ${changelogPath}`);
  }

  return {
    markdown: rawChangelog,
    html: markdownToHtml(rawChangelog)
  };
}

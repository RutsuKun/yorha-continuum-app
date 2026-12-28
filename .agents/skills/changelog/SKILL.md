---
name: changelog
description: >-
  Use this skill whenever adding, updating, or formatting release entries in
  changelogs/*.md. Enforces the multi-language changelogs/ directory layout,
  version header format (## VERSION (DD.MM.YYYY)), and categorized sections
  (Features, Performance Improvements, Bug Fixes) rendered cleanly by Sparkle
  Updater, the in-app Changelog modal, and release scripts.
---

# Changelog Conventions

Release notes live in the `changelogs/` directory at the repository root — one file per language supported by the app (`crates/frontend/src/i18n.rs`), ordered newest-first:

| File | Language | Section Headings |
| --- | --- | --- |
| `changelogs/en.md` | English (default for `appcast`, `latest.yml`, `manifest.json`, Nexus Mods) | `### Features`, `### Performance Improvements`, `### Bug Fixes` |
| `changelogs/pl.md` | Polski | `### Nowe funkcje`, `### Ulepszenia wydajności`, `### Poprawki błędów` |
| `changelogs/de.md` | Deutsch | `### Neue Funktionen`, `### Leistungsverbesserungen`, `### Fehlerbehebungen` |
| `changelogs/th.md` | ไทย | `### ฟีเจอร์ใหม่`, `### การปรับปรุงประสิทธิภาพ`, `### การแก้ไขข้อบกพร่อง` |
| `changelogs/zh-CN.md` | 简体中文 | `### 新功能`, `### 性能优化`, `### 问题修复` |
| `changelogs/ja.md` | 日本語 | `### 新機能`, `### パフォーマンス改善`, `### バグ修正` |

- **Sparkle Updater (macOS)** embeds all 6 `changelogs/*.md` files into `appcast*.xml` using `<description sparkle:format="markdown" xml:lang="...">` (`en`, `pl`, `de`, `th`, `zh-Hans`, `ja`).
- **`latest.yml`, `manifest.json`, and Nexus Mods** read `changelogs/en.md` by default; the **update splash screen** on Windows/Linux fetches the matching version section from `changelogs/<locale>.md` with automatic fallback to `manifest.json`.
- **In-app Changelog modal** fetches `changelogs/<locale>.md` matching the user's active app language (falling back to `changelogs/en.md`) and hides any version newer than the running app version.

## Entry Format (`changelogs/en.md`)

```markdown
## VERSION (DD.MM.YYYY)

### Features

- User-facing description of a new feature

### Performance Improvements

- User-facing description of a performance or resource-usage improvement

### Bug Fixes

- User-facing description of a fixed bug
```

## Rules

1. **Always update all 6 language files together:** Whenever adding or editing a release entry, update `changelogs/en.md`, `changelogs/pl.md`, `changelogs/de.md`, `changelogs/th.md`, `changelogs/zh-CN.md`, and `changelogs/ja.md` with accurate, natural translations.
2. **Version header:** Always use `## VERSION (DD.MM.YYYY)` without a leading `v` (e.g., `## 3.0.5 (28.12.2026)`). The date uses zero-padded `DD.MM.YYYY` format and must be identical across all language files.
3. **Allowed sections (in this exact order):**
   - Features
   - Performance Improvements
   - Bug Fixes
   Use the localized heading names from the table above in each language file.
4. **Omit empty sections:** Only include a section heading if there is at least one bullet point for it in that release. Never leave empty headings or placeholder text.
5. **Bullet style:**
   - Use `- ` for bullet points.
   - Write clear, concise, user-facing sentences (avoid internal commit hashes, raw function names, or low-level refactor details unless user-relevant).
   - Prefix platform-specific changes in bold when they apply to only one OS (localized per file, e.g. `- **macOS only:** ...`, `- **Tylko macOS:** ...`).
   - Use **bold** sparingly for UI tab/button names (matching the app's translations in `crates/frontend/src/i18n.rs`) or key concepts.
6. **Markdown compatibility:** Keep formatting to standard Markdown (`##`, `###`, `-`, `**bold**`, `` `code` ``, `[text](url)`) so it renders cleanly in Sparkle's built-in Markdown view, the GPUI Markdown renderer, and `scripts/release.mjs` / `scripts/nexus-ci.mjs`.
7. **Skip non-user-facing noise:** Do not list routine chores (`chore:`), CI/build tweaks, or version bump commits unless they directly affect end users.

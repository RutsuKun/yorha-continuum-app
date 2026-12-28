---
name: version-bump
description: >-
  Use this skill whenever bumping the application version, calculating the next
  SemVer version from git history, or preparing a release version commit. Maps
  Conventional Commits to MAJOR.MINOR.PATCH increments, updates all versioned
  files (Cargo.toml, Cargo.lock, package.json, changelogs/*.md), and enforces
  the dedicated version bump commit convention.
---

# Version Bump Conventions

This repository uses **Semantic Versioning** (`MAJOR.MINOR.PATCH`, e.g. `3.0.4`) driven by the commit types defined in the `conventional-commits` skill (`.agents/skills/conventional-commits/SKILL.md`).

## SemVer Mapping from Conventional Commits

Inspect all commits since the previous `chore: bump version to ...` commit (or latest release tag) and apply the **highest-precedence** bump level (`MAJOR > MINOR > PATCH`):

| Commit Type / Modifier | SemVer Bump | Example (`3.0.4` →) | Notes |
| --- | --- | --- | --- |
| Any type with `!` (e.g. `feat!:`, `fix!:`, `refactor!:`) or `BREAKING CHANGE:` footer | **MAJOR** (`X+1.0.0`) | `4.0.0` | Resets `MINOR` and `PATCH` to `0` |
| `feat:` / `feat(scope):` | **MINOR** (`X.Y+1.0`) | `3.1.0` | New user-facing functionality; resets `PATCH` to `0` |
| `fix:` / `fix(scope):` | **PATCH** (`X.Y.Z+1`) | `3.0.5` | Bug fixes |
| `perf:` / `perf(scope):` | **PATCH** (`X.Y.Z+1`) | `3.0.5` | Performance or resource-usage improvements |
| `revert:` | **PATCH** (`X.Y.Z+1`) | `3.0.5` | Or `MAJOR` if reverting introduces a breaking change |
| `chore:`, `refactor:`, `docs:`, `style:`, `test:`, `build:`, `ci:` | **None** | *(no bump)* | Do not trigger a bump on their own. If a release is explicitly requested with only non-user-facing changes (e.g. dependency/build updates), default to **PATCH** |

### Precedence & Override Rules

1. **Highest change wins:** If commits since the last bump contain both `feat:` and `fix:`, bump **MINOR** (not PATCH). If any commit has `!` or `BREAKING CHANGE:`, bump **MAJOR**.
2. **Explicit user override:** If the user explicitly asks for a specific version or bump level (e.g. "bump to 3.1.0" or "do a patch bump"), follow the user's instruction.

## Version Bump Procedure

### 1. Determine the Next Version

1. Read the current version from `[workspace.package]` in `Cargo.toml` and verify it matches `version` in `package.json`.
2. Find the last version bump commit and list all commits since then:
   ```bash
   git log --grep="bump version" -n 1 --format="%H %s"
   git log <last-bump-sha>..HEAD --oneline
   ```
3. Classify the commits using the table above to determine the target version `X.Y.Z`.

### 2. Update Versioned Files

Update all of the following files so the version stays consistent across the workspace:

1. **`Cargo.toml`**: Update `version = "X.Y.Z"` under `[workspace.package]`. All workspace crates (`yc-app`, `yc-backend`, `yc-bridge`, `yc-shared`) inherit this via `version.workspace = true`.
2. **`Cargo.lock`**: Sync the 4 workspace package versions (`yc-app`, `yc-backend`, `yc-bridge`, `yc-shared`) without upgrading external dependencies (e.g. run `cargo update --workspace --offline`, or update those 4 package entries directly).
3. **`package.json`**: Update top-level `"version": "X.Y.Z"`.
4. **`changelogs/*.md`**: Follow the `changelog` skill (`.agents/skills/changelog/SKILL.md`) to add the `## X.Y.Z (DD.MM.YYYY)` entry across all 6 language files (`en.md`, `pl.md`, `de.md`, `th.md`, `zh-CN.md`, `ja.md`), summarizing the user-facing `feat:`, `perf:`, and `fix:` commits since the last bump.

> [!NOTE]
> Do **not** modify `nexusMods.version` in `release-profiles.json` during a normal version bump unless specifically preparing a Nexus Mods release.

### 3. Verify Consistency

Before committing, confirm that `X.Y.Z` matches across all files:
- `Cargo.toml` (`[workspace.package].version`)
- `Cargo.lock` (all 4 workspace crates: `yc-app`, `yc-backend`, `yc-bridge`, `yc-shared`)
- `package.json` (`version`)
- Top heading in all 6 `changelogs/*.md` files

### 4. Commit the Version Bump

Follow the `conventional-commits` skill (`.agents/skills/conventional-commits/SKILL.md`):

1. Keep the version bump in a **dedicated commit** containing only the versioned files (`Cargo.toml`, `Cargo.lock`, `package.json`, `changelogs/*.md`):
   ```text
   chore: bump version to X.Y.Z
   ```
2. Verify a clean state and proper formatting with `git status --short` and `git log -n 3 --oneline`.

---
name: conventional-commits
description: >-
  Use this skill whenever creating git commits, drafting commit messages, or
  splitting staged changes into commits in this repository. Enforces the
  Conventional Commits format and project commit conventions.
---

# Conventional Commits

Format all commit messages in this repository using the **Conventional Commits** specification:

```text
<type>[optional scope][optional !]: <short imperative description>
```

## Commit Types

| Prefix | Meaning | When to use |
| --- | --- | --- |
| `feat:` | Feature | New user-facing functionality (SemVer minor) |
| `fix:` | Bug fix | Fixes a bug or incorrect behavior (SemVer patch) |
| `chore:` | Maintenance | Routine tasks not changing production logic (version bumps, dependency updates, tooling) |
| `refactor:` | Refactoring | Code restructuring with no behavior change (neither a feature nor a fix) |
| `docs:` | Documentation | Documentation-only changes (`README.md`, `docs/`, comments) |
| `style:` | Formatting | Code style/formatting changes only (whitespace, formatting, imports — not UI/CSS) |
| `perf:` | Performance | Code changes that improve performance or reduce resource usage |
| `test:` | Tests | Adding or updating tests |
| `build:` | Build system | Changes affecting the build system, packaging, or external dependencies |
| `ci:` | CI/CD | Changes to CI configuration files and workflows (e.g., `.github/workflows/`) |
| `revert:` | Revert | Reverts a previous commit |

## Optional Modifiers

- **Scope**: Add a parenthesized scope to clarify the affected area, e.g. `fix(macos): ...` or `feat(ui): ...`.
- **Breaking change**: Append `!` before the colon, e.g. `feat!: ...` (SemVer major).

## Repository Conventions

1. Keep the subject line concise, lowercase after the prefix, and in the imperative mood (e.g., `fix: auto-launch Steam on macOS before starting NotProton`).
2. Keep version bumps in a dedicated commit formatted as `chore: bump version to X.Y.Z` (including `Cargo.toml`, `Cargo.lock`, `package.json`, and `changelogs/*.md`).
3. Verify `git status --short` and `git log -n 3 --oneline` after committing to confirm a clean working tree and proper formatting.

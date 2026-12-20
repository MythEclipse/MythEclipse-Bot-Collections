---
name: commit-convention
description: Use when writing a commit message. Conventional Commits drive semantic-release and the version bump.
---

# Commit convention

Semantic-release reads every commit on `main` (`.releaserc.json`) and derives the
next version, the changelog and the GHCR image tag. The message is configuration.

## Format

```
<type>(<optional scope>): <summary>

<optional body: why, not what>
```

Types and their release effect:

| Type | Release |
| --- | --- |
| `feat` | minor |
| `fix`, `perf` | patch |
| `refactor`, `test`, `build`, `ci`, `docs` | patch (releaseRules) |
| `chore(deps)` | patch |
| `chore` (anything else), `chore(release)` | no release |

A breaking change is `feat!:` / `fix!:` or a `BREAKING CHANGE:` footer → major.

## Rules

- Summary in the imperative, lowercase, no trailing period: `fix: keep the anchor role out of booster claims`.
- Scope is the area when it helps: `fix(bot):`, `feat(dashboard):`, `docs(readme):`, `chore(release):`.
- The body explains the reason and any behaviour change a reviewer must know.
- One logical change per commit; do not mix a refactor with a behaviour change.
- Never commit secrets, `.env`, or generated build output (`public/build`, `target`).
- The release commit is written by semantic-release (`chore(release): x.y.z`); do not
  hand-edit the version in `Cargo.toml`, `Cargo.lock` or `package.json` — bumping is
  `scripts/bump-version.mjs`'s job during the release.

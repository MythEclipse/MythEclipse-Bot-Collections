---
name: commit-convention
description: Use when writing a commit message. Conventional Commits drive the local pre-push version bump.
---

# Commit convention

The version is decided locally by `scripts/bump-version.mjs` in the lefthook `pre-push`
hook, from the commits in the push range. The message is configuration: it decides the
bump and the `vX.Y.Z` tag, which `.github/workflows/release.yml` then validates and
publishes.

## Format

```
<type>(<optional scope>): <summary>

<optional body: why, not what>
```

Types and their release effect (conventional mapping):

| Push range contains | Bump |
| --- | --- |
| a `BREAKING CHANGE:` footer, or a `type!:` subject | major |
| any `feat(...)` / `feat:` | minor |
| anything else (`fix`, `perf`, `refactor`, `test`, `build`, `ci`, `docs`, `chore`, …) | patch |

A push range with no `feat` or breaking commit still bumps the patch number.

## Rules

- Summary in the imperative, lowercase, no trailing period: `fix: keep the anchor role out of booster claims`.
- Scope is the area when it helps: `fix(bot):`, `feat(dashboard):`, `docs(readme):`.
- The body explains the reason and any behaviour change a reviewer must know.
- One logical change per commit; do not mix a refactor with a behaviour change.
- Never commit secrets, `.env`, or generated build output (`public/build`, `target`).
- Do not hand-edit the version in `package.json`, `package-lock.json`, `Cargo.toml` or
  `Cargo.lock`: the bump script moves them together and creates the `vX.Y.Z` tag. The bump
  commit subject is `chore: adjust package.json version (bump)`; never write that subject
  by hand — the script uses it to recognise a range it has already bumped.

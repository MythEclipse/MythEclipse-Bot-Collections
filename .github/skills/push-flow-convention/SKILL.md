---
name: push-flow-convention
description: Use when committing, pushing or deploying changes. Covers the branch, verification and deploy flow for this repo.
---

# Push flow convention

## Before pushing

Run the same gates CI runs, and read the output:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
DATABASE_URL=… cargo test --locked
npm ci && npm run types:check && npm run build
npm run check
```

The lefthook `pre-commit` hook runs `cargo fmt` (staged fix) and `npm run check`; the
`pre-push` hook runs `cargo check --all-targets --locked` and the version bump. The full
test suite stays in CI because it needs `DATABASE_URL`.

A push to `main` (the merge of a PR) triggers `.github/workflows/deploy.yml`: tests →
release artifact → VPS deploy → public-site verification. Do not merge with a red gate.

## Branch and commit

- Work on a branch, push it, open a PR and merge via PR. Never push directly to `main`.
- Commit with Conventional Commit messages (see the `commit-convention` skill).
- Never commit `.env`, secrets, `target/`, `node_modules/`, `public/build/`.

## Release (hook-driven semver)

- Version: the lefthook `pre-push` hook runs `node scripts/bump-version.mjs
  --block-push-after-bump`. It reads the commits about to be pushed, bumps
  `package.json`, `package-lock.json`, `Cargo.toml` and `Cargo.lock` together, commits
  `chore: adjust package.json version (bump)` and creates an annotated `vX.Y.Z` tag —
  then stops the push once so the bump commit is included on the next push.
- The second push must carry the tag: `git push --follow-tags`. A plain second push
  lands the branch and leaves the tag local, and nothing publishes.
- A brand-new branch has no upstream range on its first push, so the bump is skipped
  there, and once the branch is pushed its upstream range is empty. Before merging a PR,
  run `npm run bump -- --base origin/main` (the range against `main`, so the PR's
  `feat`/breaking commits decide the bump; safe by hand, a no-op when HEAD already is the
  bump commit) and push with `git push --follow-tags`. Without `--base`, an empty range
  bumps nothing.
- The tag push triggers `.github/workflows/release.yml`: it validates the tag against
  `package.json` and `Cargo.toml`, then publishes `ghcr.io/mytheclipse/booster-role:<version>`
  and moves `:latest`. `workflow_dispatch` with a `tag` input republishes an existing tag.
- Tags must be pushed from a workstation, never with `GITHUB_TOKEN`: a tag pushed with the
  Actions token triggers no workflow.
- Never hand-bump versions. The bump mapping is in the `commit-convention` skill.

## Deploy

- Merging to `main` deploys automatically. The workflow scps `booster-role-release.tar.gz`
  and `scripts/deploy-direct.sh` to the VPS and runs the script; it then verifies
  `booster-role` and `dcbot-web` on the box and the public site.
- If a deploy fails, the script rolls `current` back to `current.previous` and
  restarts both units. Read `journalctl -u booster-role -n 60` and
  `journalctl -u dcbot-web -n 60` on the VPS before retrying.
- The bot unit has no inbound listener: health is `systemctl is-active` held steady
  plus the journal. `dcbot-web` is probed at `http://127.0.0.1:4025/api/health` and
  `/up`.
- Secret sets (Bitwarden Secrets Manager): `booster-role` for the bot unit,
  `dcbot-web` for the web unit. `dcbot-web` needs the legacy variables plus
  `BOOSTER_ENCRYPTION_KEY` for the role-safety eligibility check; no `APP_KEY` is needed
  (the web middleware group runs without the framework session).

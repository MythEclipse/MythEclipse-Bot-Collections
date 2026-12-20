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

A push to `main` triggers `.github/workflows/deploy.yml`: tests → release artifact →
VPS deploy → public-site verification. Do not push to `main` with a red gate.

## Branch and commit

- Work directly on `main` for this repo (the deploy workflow runs on `main`); use a
  feature branch only when the user asks for a PR.
- Commit with Conventional Commit messages (see the `commit-convention` skill).
- Never commit `.env`, secrets, `target/`, `node_modules/`, `public/build/`.

## Deploy

- `main` deploys automatically. The workflow scps `booster-role-release.tar.gz` and
  `scripts/deploy-direct.sh` to the VPS and runs the script; it then verifies
  `booster-role` and `dcbot-web` on the box and the public site.
- If a deploy fails, the script rolls `current` back to `current.previous` and
  restarts both units. Read `journalctl -u booster-role -n 60` and
  `journalctl -u dcbot-web -n 60` on the VPS before retrying.
- The bot unit has no inbound listener: health is `systemctl is-active` held steady
  plus the journal. `dcbot-web` is probed at `http://127.0.0.1:4025/api/health` and
  `/up`.
- Secret sets (Bitwarden Secrets Manager): `booster-role` for the bot unit,
  `dcbot-web` for the web unit. `dcbot-web` needs `APP_KEY` and (for the role-safety
  eligibility check) `BOOSTER_ENCRYPTION_KEY` in addition to the legacy variables.
- Release: semantic-release bumps `package.json`, `Cargo.toml` and `Cargo.lock`
  (`scripts/bump-version.mjs`), writes `CHANGELOG.md` and publishes the
  `ghcr.io/mytheclipse/booster-role` image. Do not hand-bump versions.

# Copilot instructions — MythEclipse Bot Collections

This repository is a **single Laravel for Rust crate** at the root. There is no
monorepo, no pnpm workspace and no Moon task runner. If you find yourself looking
for `apps/` or `packages/`, they do not exist — the TypeScript implementation lives
only in git history.

## Where things live

- `src/app.rs` — `Application::configure()`: routing (web + api), middleware, migrations, schema.
- `src/config/` — typed settings sections (`Discord`, `Booster`, `Web`, `DatabaseSettings`, `Cors`, `Database`).
- `src/routes/web.rs` — Inertia pages; `src/routes/api.rs` — the `/api/*` surface.
- `src/http/handlers/` — thin handlers (health, public, auth, admin, pages); `src/http/middleware/` — Inertia shared props.
- `src/domain/` — pure rules: role guards, boost eligibility, permission list, `verify_booster_role`.
- `src/services/` — field cipher, store, role service, cleanup, encryption backfill, OAuth, guild overview, managed roles, session, catalogue.
- `src/discord/` — serenity gateway, slash-command definition/registration, interaction handler, role REST repository, events.
- `src/console/` — `discord:gateway` and `booster-role:encrypt-user-ids`.
- `database/migrations/` — `booster_roles` and the framework `sessions` table.
- `resources/js/` — Inertia + React pages, layout, components, legal documents, i18n, theme.
- `deploy/` — systemd units; `scripts/deploy-direct.sh` — artifact deploy; `scripts/bump-version.mjs` — release version bump.
- `tests/` — unit tests, feature tests (`#[laravel::test]`), store/backfill tests, fixtures.

Framework docs for the pinned crate are in the cargo registry:
`~/.cargo/registry/src/*/laravel-rust-0.4.0/docs/`. Read them before using a framework API.
The starter's own skills live in `.agents/skills/` (writing-laravel-rust-apps,
database-and-models, validation-and-input, auth-and-authorization, queues-and-workflows,
testing-laravel-rust-apps, inertia-frontend, upgrading-laravel-rust).

## Commands

```bash
cargo test --locked                    # needs DATABASE_URL (Postgres)
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo run -- route:list
cargo run -- migrate --force
cargo run -- discord:gateway
cargo run -- booster-role:encrypt-user-ids
npm ci && npm run types:check && npm run build
npm run check / npm run check:fix      # Vite Plus lint + format
```

## Invariants that must not regress

- **Wire contract**: `/api/health`, `/api/public/bots`, the Discord OAuth flow
  (`/api/auth/discord`, `/api/auth/discord/callback`, `/api/auth/session`,
  `/api/auth/logout`), `/api/admin/overview`, `/api/admin/roles` — same methods,
  paths, status codes, JSON shapes and error strings. The OAuth redirect URI
  `<PUBLIC_BASE_URL>/api/auth/discord/callback` is registered in the Discord
  Developer Portal; never change it.
- **Page URLs**: `/`, `/dashboard`, `/apps/booster-role/privacy|terms`,
  `/apps/gmw/privacy|terms` must return 200; `/support`, `/privacy`, `/terms`
  redirect to `/#help`.
- **Slash command**: the `/booster-role` definition must match
  `tests/fixtures/slash-command.json`; reply strings and error mapping are part of
  the behaviour (see `src/discord/interaction.rs`).
- **Storage**: `booster_roles` schema and the AES-256-GCM `v1:` ciphertext format
  (key derivation via scrypt with the fixed salt, per-guild HMAC blind index) must
  stay byte-compatible; `tests/fixtures/ciphertext-v1.json` is the Node-produced
  fixture the Rust cipher must decrypt.
- **Two units, two secret sets**: `booster-role` (gateway, set `booster-role`) and
  `dcbot-web` (HTTP, set `dcbot-web`) run the same binary. Keep them independent.
- **No second copy of the rules**: `verify_booster_role` lives in
  `src/domain/verification.rs`; the dashboard playground calls
  `POST /api/admin/diagnostics`.
- **Env names**: legacy variable names (`DISCORD_*`, `SESSION_SECRET`,
  `PUBLIC_BASE_URL`, `PORT`, `DATABASE_URL`, `BOOSTER_*`, `BOOST_CLEANUP_INTERVAL_MS`,
  `BOOSTER_RETENTION_DAYS`) are the contract; do not rename them.
- **Privacy**: never log, store or return a plaintext Discord user id from the bot's
  store; the only exception is the admin roles endpoint, which decrypts when the web
  process has the key so it can check boost eligibility.

## Conventions

- Check sibling files before adding code and match their patterns. Keep handlers thin;
  rules in `src/domain/`, orchestration in `src/services/`.
- Use the framework's HTTP client (`laravel::http::client`) for Discord REST calls so
  they can be faked in tests; serenity is only the gateway.
- Tests: `#[laravel::test]` for HTTP/DB, `#[tokio::test]` for pure logic; fakes live
  in `tests/common/mod.rs`. Run the real suite before claiming success.
- Do not commit secrets; `.env` is local only. Never print secret values.

## Git

- Conventional commits (`feat:`, `fix:`, `docs:`, `chore:`, …) drive the local
  `pre-push` version bump (`scripts/bump-version.mjs`; `feat` → minor, breaking → major,
  anything else → patch). The bump commit and the `vX.Y.Z` tag are created by that
  script, never by hand; the tag triggers the release workflow.
- Work on a branch and merge through a PR; never push directly to `main`.

# MythEclipse Bot Collections

A small collection of carefully built Discord bots, served by one Laravel for Rust
application. The Booster Role bot is live: it gives server boosters a cosmetic role
they can name, colour and give an icon, and it enforces that the role stays
cosmetic — no permissions, always below the anchor role.

The repository is a **single crate**: one `Cargo.toml` at the root, one binary
(`booster-role`), one process image. There is no monorepo, no pnpm workspace and no
task runner. The landing page, dashboard and per-bot legal documents are an Inertia +
React frontend built with Vite and served by the same binary as the API.

## What is in the box

- **Landing page** (`/`) — what the bots do, the product cards from the API
  catalogue, and the support / privacy / terms answers on one page (`/#help`).
- **Dashboard** (`/dashboard`) — Discord sign-in, server overview, role-safety
  review of every role the bot created, and a diagnostics playground that calls the
  server's rule engine.
- **Per-bot legal documents** (`/apps/{slug}/privacy`, `/apps/{slug}/terms`) —
  the binding English documents each Discord application points at.
- **JSON API** (`/api/*`) — health, the bot catalogue, the Discord OAuth flow and
  the session-protected admin endpoints.
- **Booster Role bot** (`discord:gateway`) — the `/booster-role` slash command
  (`claim`, `rename`, `recolor`, `icon`, `delete`, `admin-delete`, `privacy`,
  `mydata`), boost greetings, boost-loss cleanup and a periodic sweep.

## Stack

| Piece | Choice |
| --- | --- |
| Framework | `laravel-rust` 0.4 (routing, config, middleware, migrations, console, testing) |
| Discord gateway | `serenity` 0.12; role and command REST calls go through the framework HTTP client |
| Database | PostgreSQL; `booster_roles` stores the member's Discord id encrypted (AES-256-GCM, per-guild HMAC blind index) |
| Frontend | Inertia + React 19 + Tailwind CSS v4, built by Vite (`vite-plus`) |
| Deployment | Release binary + built assets in a tarball, plain systemd units, Caddy in front |

## Layout

```text
src/
  app.rs                 Application::configure(): routes, middleware, migrations
  config/                Typed settings (Discord, Booster, Web, CORS, database)
  routes/                web.rs (Inertia pages), api.rs (/api/*), catalog.rs (route inventory)
  http/handlers/         health, public, auth (OAuth + session), admin, pages
  http/middleware/       Inertia shared props
  domain/                Pure rules: role guards, boost eligibility, verification
  services/              Field cipher, store, role service, cleanup, backfill,
                         OAuth, guild overview, managed roles, session, catalogue
  discord/               Serenity gateway, slash command, interactions, role REST
  console/               `discord:gateway`, `booster-role:encrypt-user-ids`
  models/                Row types (`booster_roles` has no single-column key)
  testing.rs             Test harness defaults
database/migrations/     `booster_roles` (adopts an existing table; no-op when present)
resources/js/            Inertia app: pages, layouts, components, legal, i18n
resources/css/app.css    Tailwind v4 entry + design tokens
resources/views/app.html Inertia root view (pre-paint theme/locale script)
deploy/                  booster-role.service, dcbot-web.service
scripts/                 deploy-direct.sh (artifact deploy), bump-version.mjs (pre-push semver bump)
tests/                   Unit, feature (Inertia + API), store/backfill, route-inventory and legal-text tests; fixtures
```

## Requirements

- Rust (stable; `rust-version = 1.99` in `Cargo.toml`)
- Node 24 and npm (frontend build only)
- PostgreSQL (14+; CI uses 18)

## Local development

```bash
cp .env.example .env
# fill DISCORD_CLIENT_ID / DISCORD_CLIENT_SECRET / DISCORD_GUILD_ID / DISCORD_TOKEN,
# SESSION_SECRET (any long random string) and BOOSTER_ENCRYPTION_KEY; DATABASE_URL
# points at a local Postgres

cargo run -- migrate --force
npm install
npm run dev        # cargo run (HTTP on :4025) + Vite dev server together
```

No `APP_KEY` is needed: the app does not use framework sessions or cookie encryption.

Other useful commands:

```bash
cargo run -- route:list                     # every HTTP route
cargo run -- discord:gateway               # run the bot (needs Discord + DB)
cargo run -- booster-role:encrypt-user-ids # idempotent encryption backfill
cargo run -- migrate --force
npm run types:check
npm run build
npm run check / npm run check:fix           # Vite Plus lint + format
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
```

Tests need a database (`DATABASE_URL`), because the store, backfill and admin
tests run against Postgres:

```bash
DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/laravel cargo test --locked
```

## Configuration

All variables are documented in `.env.example`. The important ones:

| Variable | Used by | Meaning |
| --- | --- | --- |
| `DISCORD_CLIENT_ID`, `DISCORD_CLIENT_SECRET`, `DISCORD_GUILD_ID` | web + bot | Discord application credentials; the single guild the bot serves and the dashboard authorizes for |
| `DISCORD_TOKEN` | web + bot | Bot token: command registration, guild/role/member reads, role writes |
| `SESSION_SECRET` | web | HMAC key for the stateless `dcbot_session` cookie (7 days) and the OAuth state cookie (10 minutes) |
| `PUBLIC_BASE_URL` | web | Public origin; the OAuth redirect URI is `<base>/api/auth/discord/callback` |
| `SERVER_PORT` | web | Listen port (default `4025`; legacy `PORT` is honoured when unset) |
| `DATABASE_URL` | web + bot | Postgres connection |
| `BOOSTER_ENCRYPTION_KEY` | bot; optional web | Encrypts stored Discord user ids; when the web process has it, the role-safety panel can decrypt ids to check boost eligibility |
| `BOOSTER_ELIGIBILITY_ROLE_ID` | bot | Role that marks a booster (default `1206431347925852162`) |
| `BOOSTER_ROLE_ANCHOR_ROLE_ID` | bot | Optional ceiling for created roles (default: the bot's highest role) |
| `BOOSTER_GREETING_CHANNEL_ID` | bot | Channel for the boost greeting (absent = no greeting) |
| `BOOST_CLEANUP_INTERVAL_MS` | bot | Cleanup sweep interval (default `300000`) |
| `BOOSTER_RETENTION_DAYS` | bot | Retention window, capped at 30 days (default `29`) |
| `BOOSTER_PRIVACY_URL`, `BOOSTER_TERMS_URL`, `BOOSTER_CONTACT_EMAIL` | bot | Shown by `/booster-role privacy` and `mydata` |

The legacy variable names are unchanged, so the existing Bitwarden secret sets keep
working as they are — the web process needs no new secret. The one optional addition
to `dcbot-web` is `BOOSTER_ENCRYPTION_KEY`: with it the role-safety panel decrypts
the stored user id and can report boost eligibility; without it the panel keeps the
legacy behaviour (the stored id is ciphertext, so the member lookup cannot run and
eligibility is reported as failed).

The dashboard does not use the framework session: authentication is the stateless
`dcbot_session` HMAC cookie set on `/api/auth/*`, and every web route is a GET. The
web middleware group therefore runs without `EncryptCookies`, `StartSession` and
`PreventRequestForgery` (see `src/app.rs`), which is why `APP_KEY` and a sessions
table are not needed.

## HTTP surface

| Method | Path | Auth | Notes |
| --- | --- | --- | --- |
| GET | `/api/health` | — | `{"ok":true,"service":"booster-role-api"}` |
| GET | `/api/public/bots` | — | `{"bots":[…]}` catalogue |
| GET | `/api/auth/discord` | — | 302 to Discord, sets `dcbot_oauth_state` (600 s) |
| GET | `/api/auth/discord/callback` | state cookie | 302 to `/dashboard` (or `?auth=state|denied|error`), sets `dcbot_session` |
| GET | `/api/auth/session` | cookie | 200 `{user, expiresAt}` / 401 `{"error":"Not signed in"}` |
| POST | `/api/auth/logout` | — | 204, clears the session cookie |
| GET | `/api/admin/overview` | cookie | 200 `{overview, user}` / 401 / 502 / 503 |
| GET | `/api/admin/roles` | cookie | 200 `{reviews, user}` / 401 / 502 / 503 |
| POST | `/api/admin/diagnostics` | cookie | 200 `VerificationResult` (additive; used by the dashboard playground) |
| GET | `/up` | — | framework health route |

Pages: `/`, `/dashboard`, `/apps/{slug}/privacy`, `/apps/{slug}/terms`; `/support`,
`/privacy` and `/terms` redirect to `/#help`; anything else renders the 404 page.

## The bot

`discord:gateway` (see `src/discord/`) starts with the same sequence the TypeScript
bot used:

1. encrypt any plaintext stored user ids and fill the blind index (idempotent, retried
   on transient network errors, 5 attempts with backoff);
2. register `/booster-role` in `DISCORD_GUILD_ID` (bulk overwrite of the guild's
   command list, retried);
3. connect the gateway with `Guilds` + `GuildMembers` intents, retrying a fresh client
   on transient network failures;
4. on ready: start the cleanup sweep (immediate first run, then every
   `BOOST_CLEANUP_INTERVAL_MS`), remove roles for members who lost the eligibility
   role, greet members who gained it.

A fatal boot error exits non-zero so systemd restarts the unit. An error inside an
event or command handler is logged and never tears the gateway down.

### Data the bot stores

`booster_roles` holds one row per bot-created role: the guild id, the member's
Discord id encrypted with AES-256-GCM (`v1:<iv>:<tag>:<ciphertext>`, base64, the guild
id bound as AAD), an HMAC-SHA256 blind index of `"{guild_id}:{user_id}"` used for
lookups, the role id, name, colours, icon URL, and millisecond timestamps. Rows
written by the TypeScript bot decrypt unchanged (the key derivation — scrypt with the
fixed salt `mytheclipse.booster-role.user-id`, N=16384, r=8, p=1 — and the format are
identical, and a fixture in `tests/fixtures/ciphertext-v1.json` proves it).

## Deploy

`main` deploys from GitHub Actions:

1. `test`: Postgres service, `npm ci`, `npm run types:check`, `npm run build`,
   `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
   `cargo test --locked`.
2. `build-and-deploy`: builds the release binary and the frontend, packages
   `booster-role-release.tar.gz` (binary, `public/build`, `resources/views`,
   `database/migrations`, `deploy/*.service`), copies it plus
   `scripts/deploy-direct.sh` to the VPS and runs the script.
3. `scripts/deploy-direct.sh` unpacks into `/opt/booster-role/releases/<sha>`, checks
   the tree, installs `deploy/booster-role.service` and `deploy/dcbot-web.service`, runs
   `migrate --force`, swaps `/opt/booster-role/current`, restarts both units, waits for
   the bot unit to hold steady and for `/api/health` + `/up` on `127.0.0.1:4025`, rolls
   back on failure, and prunes old releases (`KEEP_RELEASES=5`).
4. The workflow then verifies the public site: `/`, `/dashboard`, a legal page and
   `/api/public/bots`.

Two units run the same binary from the same release tree:

- `booster-role` → `booster-role discord:gateway`, reading the `booster-role` secret
  set;
- `dcbot-web` → `booster-role` (the framework HTTP server), reading the `dcbot-web`
  secret set, listening on `127.0.0.1:4025`.

Caddy (in the `asepharyana/infra` repository) proxies `dcbot.asepharyana.my.id` to
`127.0.0.1:4025` — the app serves both the pages and `/api/*`.

The `Dockerfile` packages the prebuilt static musl binary from `release.yml` into a
minimal `alpine:3.21` image for both `linux/amd64` and `linux/arm64`. Its default
command runs the framework HTTP + Inertia dashboard on `SERVER_PORT` (4025); run
`migrate --force` once before starting (`docker run --rm <image> migrate --force`),
and pass `discord:gateway` to run the Discord bot instead (that mode has no inbound
HTTP listener, so disable the image healthcheck for it).

## Release

The version is decided on the workstation, before the push, not in CI:

- `lefthook` installs `pre-commit` (`cargo fmt`, `npm run check`) and `pre-push`
  (`cargo check --all-targets --locked`, then the bump) on `npm install`.
- `scripts/bump-version.mjs` reads the commits about to be pushed: a `BREAKING CHANGE:`
  footer or `type!:` subject bumps major, any `feat:` bumps minor, anything else bumps
  patch. It rewrites `package.json`, `package-lock.json`, `Cargo.toml` and `Cargo.lock`
  together, commits `chore: adjust package.json version (bump)` and creates the annotated
  `vX.Y.Z` tag.
- The hook stops the first push once (the in-flight push cannot include the commit it
  just made). Push again with `git push --follow-tags` — a plain push leaves the tag local
  and nothing publishes.
- On a brand-new branch the first push has no upstream range, so the bump is skipped,
  and once the branch is pushed its upstream range is empty. Before merging a PR run
  `npm run bump -- --base origin/main` (the range against `main`, so the PR's `feat` or
  breaking commits decide the bump; safe to re-run, a no-op when HEAD already is the bump
  commit) and `git push --follow-tags`. Without `--base`, an empty range bumps nothing.
- The tag triggers `.github/workflows/release.yml`, which validates the tag against
  `Cargo.toml`, `Cargo.lock` and `package.json`, builds the frontend once and each
  static musl binary once per architecture, attaches `booster-role-linux-<arch>.tar.gz`
  to the GitHub Release, and publishes a multi-arch `ghcr.io/mytheclipse/booster-role`
  image (`linux/amd64` + `linux/arm64`) tagged `<version>` and `:latest` (prereleases
  do not move `:latest`). `workflow_dispatch` with a `tag` input republishes an existing tag.
- `CHANGELOG.md` is maintained by hand from the commit history; entries up to 1.9.4 were
  written by semantic-release.

## Deliberate differences from the TypeScript version

- **Session/auth**: unchanged — the same stateless HMAC `dcbot_session` cookie,
  `dcbot_oauth_state` state cookie, Discord OAuth URLs and callback path.
- **No framework session**: the web middleware group drops `EncryptCookies`,
  `StartSession` and `PreventRequestForgery`; authentication is the same stateless
  `dcbot_session` cookie as before, and no sessions table or `APP_KEY` is needed.
- **CORS preflight**: `OPTIONS /api/*` answers 200 with the same `Access-Control-*`
  headers Hono sent (Hono used 204).
- **Cleanup of unreadable rows**: the legacy sweep tried to delete such a row by the
  empty user id, whose hash matches nothing, so the row survived every sweep. The
  sweep now deletes by `role_id` (`delete_by_role_id`) after removing the Discord
  role.
- **Role-safety eligibility**: the legacy API sent the stored (encrypted) user id to
  Discord's member endpoint, so eligibility always came back false. When
  `BOOSTER_ENCRYPTION_KEY` is present the web process now decrypts the id before the
  lookup.
- **Dashboard data loading**: the pages receive their data as Inertia props instead
  of fetching it from the browser; retry is a full Inertia reload.
- **Diagnostics playground**: the rules live only in Rust (`domain/verification.rs`);
  the playground posts to `/api/admin/diagnostics` instead of running a second
  TypeScript copy.
- **Unknown `/api/*`**: answers 404 with a JSON body `{"message":"Not Found"}` (the
  framework's API fallback; the Hono app sent plain-text `404 Not Found`).

## Legal

- Booster Role privacy: `/apps/booster-role/privacy` · terms: `/apps/booster-role/terms`
- Nous (GMW) privacy: `/apps/gmw/privacy` · terms: `/apps/gmw/terms`

Questions: superaseph@gmail.com.

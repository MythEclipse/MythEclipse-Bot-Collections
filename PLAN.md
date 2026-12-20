# MythEclipse Bot Collections — Migration Plan to Laravel Rust (Single Crate, Non-Monorepo)

Status: implemented — the migration is complete in the repository; see "Implementation record" below
Reference implementations: `TeleUploader`, `GitFerrum`, `GMW` (all single-crate Laravel Rust apps)

## Implementation record

The crate was scaffolded from `laravel new example-app --rust` (laravel-rust 0.4.0) and the
TypeScript monorepo was removed (`apps/`, `packages/`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`,
`.moon/`, `moon.yml`, `data/booster-role.sqlite`). The starter's `AGENTS.md`, `CLAUDE.md`,
`.agents/skills/*`, `.cargo/config.toml`, `rustfmt.toml`, `.github/workflows/ci.yml`,
`.github/dependabot.yml` and `tests` conventions are kept.

Phase 0 decisions (all verified against the pinned crate docs and a live compile/test run):

- **Scaffold / package**: root package `mytheclipse-bot-collections`, `[lib] name = "app"`, binary
  `booster-role` (the deployed path `/opt/booster-role/current/booster-role` is unchanged);
  `laravel-rust = "0.4"` with default features (inertia + minijinja) + `database-postgres`;
  serenity 0.12 for the gateway only; Discord REST calls use `laravel::http::client` (fakeable in
  tests); `aes-gcm 0.11` + `scrypt 0.12` + `hmac 0.13` + `sha2 0.11` for the field cipher.
- **Process topology**: one binary, two units, two BWS sets — `booster-role` runs
  `discord:gateway`, `dcbot-web` runs the framework HTTP server on `SERVER_PORT=4025` (legacy `PORT` is mapped in `src/main.rs`). Not merged.
- **Session/auth**: the stateless HMAC `dcbot_session` cookie, `dcbot_oauth_state` state cookie,
  Discord OAuth URLs and `/api/auth/discord/callback` are preserved byte for byte (a small
  `services/session.rs` + raw cookies on api routes). The web middleware group runs without
  `EncryptCookies`, `StartSession` and `PreventRequestForgery` (no framework session, no
  `APP_KEY`, no sessions table): every web route is a GET and authentication is the HMAC
  cookie alone.
- **Database**: `booster_roles` is created by `database/migrations/0001_01_01_000000_...` which
  is a no-op when the table already exists (GMW baseline pattern), so the existing production
  table is adopted. The table has no single-column primary key, so it is a `db::FromRow` row
  struct (`models::BoosterRoleRow`) queried with `db::query!`, not a keyed `#[model]`.
- **Backfill**: `booster-role:encrypt-user-ids` (also run on every `discord:gateway` boot, with
  the same transient retry) ports `migrateEncryption.ts`: add column, encrypt plaintext ids, fill
  the blind index, fail loudly while any hash is missing, enforce NOT NULL, replace the old
  unique index (drops a constraint when the schema builder created one).
- **Cipher parity**: proven by `tests/fixtures/ciphertext-v1.json` (Node-produced ciphertext +
  blind index) and a derived-key check.
- **Diagnostics**: `POST /api/admin/diagnostics` (session-gated, additive) runs
  `domain::verification::verify_booster_role`; the React playground no longer has a TS copy.
- **Deliberate fixes recorded in README**: cleanup deletes unreadable rows by `role_id`; the web
  process decrypts stored user ids for the role-safety eligibility check when
  `BOOSTER_ENCRYPTION_KEY` is present (legacy compared ciphertext and always failed).
- **Deploy**: artifact tarball (`booster-role`, `public/build`, `resources/views`,
  `database/migrations`, `deploy/*.service`) built in CI; `scripts/deploy-direct.sh` rewritten;
  both systemd units shipped from `deploy/`; Caddy must proxy `dcbot.asepharyana.my.id` to
  `127.0.0.1:4025` (external `asepharyana/infra` repo — operator step at cutover).
- **Release**: hook-driven semver — lefthook `pre-push` runs `scripts/bump-version.mjs`,
  which bumps `package.json`, `package-lock.json`, `Cargo.toml` and `Cargo.lock` together,
  commits the bump and creates the `vX.Y.Z` tag; `release.yml` is tag-triggered and only
  validates the tag against the manifests and publishes the image. semantic-release and
  `.releaserc.json` are gone. `codeql.yml` kept for `resources/js`; dependabot lanes: npm,
  cargo, github-actions at `/`.
- **Legacy code**: removed from the tree (still in git history at `33c8e23`).

Verification run at the end of the migration: `cargo fmt --check`, `cargo clippy --all-targets
--locked -- -D warnings`, `cargo test --locked` (119 tests), `npm run types:check`, `npm run build`,
`cargo run -- route:list` — all green; live smoke test of `/`, `/dashboard`, legal pages, `/up`,
`/api/health`, `/api/public/bots` and the 404 page on the built binary.

## 1. Objective

Migrate MythEclipse Bot Collections from its current pnpm + Moon monorepo
(`apps/booster-role` discord.js bot + `apps/api` Hono API + `apps/web` React/Vite SPA +
`packages/contracts`, all TypeScript) to **one Laravel Rust application crate at the repository
root**, following the same conventions as TeleUploader, GitFerrum and GMW:

- one `Cargo.toml` at the repository root, `[lib] name = "app"`, one binary (`booster-role`);
- `laravel-rust` owns the application lifecycle, routing, handlers, validation, middleware,
  sessions/auth, database, migrations, config, logging/tracing, console commands and test harness;
- the `apps/` monorepo, pnpm workspace, Moon task runner and the four separate packages disappear;
- the landing page, dashboard and per-bot legal pages become an Inertia + React frontend served by
  the same Rust process, ported from the existing React UI to the Laravel Rust starter-kit
  conventions;
- the Discord bot (gateway client, slash-command registration, interaction handling, boost
  cleanup, encrypted role store) lives in the same crate and the same binary, invoked as a
  framework console command (`discord:gateway`);
- existing external contracts are preserved exactly: the `/api/*` HTTP surface and its status
  codes/JSON shapes, the Discord OAuth callback URL registered in the Developer Portal
  (`/api/auth/discord/callback`), the public page URLs including `/apps/booster-role/privacy|terms`
  and `/apps/gmw/privacy|terms`, the `/booster-role` slash command definition and reply strings,
  the `booster_roles` Postgres table and its AES-256-GCM / HMAC field encryption format, env var
  names, the two systemd services (`booster-role`, `dcbot-web`) and the deploy health checks.

### Success criteria

1. Repository root is a single Rust package with `src/main.rs` + `src/app.rs`, `laravel-rust`
   `0.4.x` (exact version pinned in Phase 0), Rust `1.99+`, edition `2024`, `[lib] name = "app"`,
   and no `[workspace]`, `apps/`, `packages/`, `pnpm-workspace.yaml`, `.moon/` or `pnpm-lock.yaml`.
2. The scaffold originates from the official starter (`laravel new example-app --rust`), copied
   into the repository and then adapted, matching TeleUploader/GitFerrum/GMW conventions.
3. Every current HTTP route remains reachable with the same method, path, status code, headers
   and response body shape: `/api/health`, `/api/public/bots`, `/api/auth/discord`,
   `/api/auth/discord/callback`, `/api/auth/session`, `/api/auth/logout`, `/api/admin/overview`,
   `/api/admin/roles`.
4. Every current web page renders through Inertia + React at the same URL: `/`, `/dashboard`,
   `/apps/booster-role/privacy`, `/apps/booster-role/terms`, `/apps/gmw/privacy`,
   `/apps/gmw/terms`, the `/#help` redirects for `/support`, `/privacy`, `/terms`, and the 404
   page; the legal pages still return 200 for the Discord app-directory reviewers.
5. The Discord bot runs from the Rust binary: slash commands register to `DISCORD_GUILD_ID`,
   `/booster-role claim|rename|recolor|icon|delete|admin-delete|privacy|mydata` behave exactly as
   today (validation messages, ephemeral replies, deferral, error mapping), boost gain/loss events
   and the periodic boost cleanup tick work, and `booster_roles` rows written by the Node code
   (AES-256-GCM `v1:` ciphertext + HMAC blind index) are read and written byte-compatibly.
6. CI gates (`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
   `cargo test --locked`, `cargo build --release --locked`, frontend `npm run build` + typecheck),
   the container build, and the artifact-based systemd deploy all pass on the migrated tree.
7. No TypeScript/Node runtime, Hono, discord.js, Drizzle, zod, TanStack Router/Query, Moon, pnpm,
   `apps/` or `packages/` remain in the final tree; the VPS no longer installs Node dependencies
   to deploy.
8. The two production services keep their names, BWS secret sets and independent failure domains:
   `booster-role` (Discord gateway mode) and `dcbot-web` (HTTP + Inertia mode), both executing the
   same single binary.

### Non-goals (do not do as part of this migration)

- Do not introduce PHP Laravel.
- Do not create a new Cargo workspace, `apps/` directory, microservice split or second binary
  crate.
- Do not change role-safety policy, retention policy, slash-command semantics, disclosure texts,
  boost greeting texts, verification rules or the product catalogue contents.
- Do not add new bots, new dashboard features, new auth providers or new intents (the bot keeps
  exactly `Guilds` + `Server Members`).
- Do not change the registered Discord OAuth redirect URL, the legal page URLs, or the
  `/booster-role` command/option names.
- Do not rewrite the role-safety domain rules; port them.
- Do not rename production environment variables or BWS secret sets.

---

## 2. Current State (Baseline)

### 2.1 Repository / build / test / release / deploy

- pnpm workspace monorepo (`pnpm-workspace.yaml` pins `pnpm@10.33.2` via root `packageManager`)
  driven by Moon (`.moon/workspace.yml`, `moon.yml`, per-package `moon.yml`). Root `package.json`
  (version `1.9.1`) scripts delegate to workspace packages: `dev`, `web:dev`, `web:build`,
  `api:dev`, `api:start`, `moon:check`, `test`, `typecheck`, `typecheck:all`, `lint`,
  `db:generate`, `db:migrate`.
- Four workspace packages (130 tracked files in total):
  - `apps/booster-role` (`@mytheclipse/booster-role`, 1.0.5) — Discord bot, TypeScript run with
    `tsx src/index.ts`; discord.js + Drizzle ORM + postgres.js + winston + zod; `drizzle-kit` for
    migrations. Tests: `tsx --test` (63 passing).
  - `apps/api` (`@mytheclipse/api`, 0.1.0) — Hono 5 on `@hono/node-server`, `postgres` (read-only
    pool), zod; served by `tsx src/server.ts` on `PORT` (default 4025). Tests: 25 passing.
  - `apps/web` (`@mytheclipse/web`, 0.1.0) — React 19 + TanStack Router + TanStack Query +
    Tailwind CSS v4 + Vite; imports `@mytheclipse/contracts` (workspace:*). No unit tests; built
    with `vite build` to `apps/web/dist`.
  - `packages/contracts` (`@mytheclipse/contracts`, 0.1.0) — shared TS types
    (`BotProduct`, `GuildOverview`, `SessionUser`, `ManagedRoleReview(s)`, `VerificationInput`,
    `VerificationResult`) and the pure `verifyBoosterRole` rule engine. Tests: 2 passing.
- Baseline test count: **90 tests, all passing** (`pnpm --filter @mytheclipse/booster-role test`
  = 63, `@mytheclipse/api` = 25, `@mytheclipse/contracts` = 2).
- CI: `.github/workflows/deploy.yml` on push to `main`:
  - `test`: Node 24, `pnpm install --frozen-lockfile`, `pnpm run typecheck:all`, `pnpm test`,
    `pnpm run web:build`;
  - `build-and-deploy`: tars the checkout (minus `.git`, `node_modules`, `.env`), scps it plus
    `scripts/deploy-direct.sh` to the VPS, runs the script, then verifies `systemctl is-active
    booster-role` / `dcbot-web`, `curl http://127.0.0.1:4025/api/health`, and the public site
    (`https://dcbot.asepharyana.my.id/`, `/dashboard`, `/api/public/bots`).
- Release: `.github/workflows/release.yml` + `.releaserc.json` (semantic-release: bumps
  `package.json`, writes `CHANGELOG.md`, commits git assets `CHANGELOG.md`, `package.json`,
  `Cargo.toml`, `Cargo.lock`, `flake.nix`), then publishes the image list in
  `.github/docker-images.json` (`booster-role`, context `.`, `Dockerfile`) to GHCR as
  `ghcr.io/mytheclipse/booster-role:<version>` and promotes `latest`.
- Other workflows: `.github/workflows/codeql.yml` (`javascript-typescript`), `.github/workflows/
  dependabot-auto-merge.yml`; `.github/dependabot.yml` lanes (npm at `/`, npm at `/apps/tauri`
  (stale), composer, cargo, maven, pip, github-actions).
- Deploy target (VPS, Caddy in front): `/opt/booster-role/releases/<sha>`, symlink
  `/opt/booster-role/current`, rollback copy `current.previous`, `KEEP_RELEASES=5`.
  `scripts/deploy-direct.sh`:
  1. unpack tarball into the release dir, copy `current/.env` if present;
  2. `pnpm install --frozen-lockfile` in the release dir;
  3. `pnpm --filter @mytheclipse/web build` in the release dir;
  4. sanity checks (tsx, drizzle-kit, `apps/web/dist/index.html`, wrapper, web unit);
  5. install `deploy/bin/booster-role` → `/opt/booster-role/bin/booster-role` and
     `deploy/dcbot-web.service` → `/etc/systemd/system/dcbot-web.service`;
  6. swap `current` → `current.previous`, release → `current`;
  7. restart both units; health = 6 consecutive seconds of `booster-role` active + HTTP 200 from
     `127.0.0.1:4025/api/health`; rollback on failure; prune old releases.
- Systemd units:
  - `booster-role` (not in the repo — lives only on the box): runs
    `/opt/booster-role/bin/booster-role`, which does `cd /opt/booster-role/current/apps/booster-role`,
    `NODE_ENV=production`, then `bws-exec booster-role sh -c "node ./node_modules/drizzle-kit/bin.cjs
    migrate && ./node_modules/.bin/tsx src/index.ts"`. Secrets set `booster-role` in BWS.
  - `deploy/dcbot-web.service` (in the repo): `WorkingDirectory=/opt/booster-role/current/apps/api`,
    `PORT=4025`, `ExecStart=/usr/local/bin/bws-exec dcbot-web /opt/booster-role/current/apps/api/
    node_modules/.bin/tsx src/server.ts`, `Restart=always`, `RestartSec=5`, `ProtectHome=true`,
    `PrivateTmp=true`, `NoNewPrivileges=true`, `MemoryMax=256M`, `TasksMax=128`. Secrets set
    `dcbot-web` in BWS.
- Caddy (in the external `asepharyana/infra` repo, `infra/caddy/Caddyfile.prod`): serves the built
  SPA from `/opt/booster-role/current/apps/web/dist` and proxies `/api/*` to
  `127.0.0.1:4025`.
- Docker: root `Dockerfile` is `node:24-slim` + pnpm install + runs only the bot
  (`db:migrate; dev`); `docker-compose.yml` uses `ghcr.io/asepharyana/booster-role:latest`
  (note: `release.yml` publishes `ghcr.io/mytheclipse/booster-role` — audit the image owner in
  Phase 6).
- Docs/config that encode the monorepo: `README.md`, `CLAUDE.md`, `.github/copilot-instructions.md`,
  `.github/skills/{booster-role-engineering,clean-code,commit-convention,push-flow-convention}/SKILL.md`,
  `apps/web/DESIGN.md`, `apps/web/PRODUCT.md`, `apps/web/.impeccable/*`, `pnpm-workspace.yaml`,
  `moon.yml`.

### 2.2 Runtime stack in `apps/booster-role` (Discord bot)

| Concern | Current implementation |
| --- | --- |
| Entry | `src/index.ts`: installs process safety net → load config → encryption migration (transient retry, 5 attempts, backoff `min(1000·2^(n-1), 15000)` ms) → register guild commands (same retry) → login with retry (5 attempts, fresh client per attempt, only transient network errors: `EAI_AGAIN`, `ENOTFOUND`, `ECONNRESET`, `ECONNREFUSED`, `ETIMEDOUT`, `EPIPE`, `UND_ERR_CONNECT_TIMEOUT`, `UND_ERR_SOCKET`, or message regex) → ready. Fatal boot error logs and `exit(1)`. |
| Discord client | discord.js `Client` with intents `Guilds` + `GuildMembers` (Server Members is privileged). `error`, `shardError`, `shardDisconnect` logged; `clientReady` starts the boost cleanup timer. |
| Safety net | `safeListener(context, fn)`: wraps every listener so a throw/rejection is logged and never re-emitted as a fatal `error`; a failing reporter is swallowed. `installProcessSafetyNet`: `unhandledRejection` logged and survived; `uncaughtException` logged then `exit(1)`. |
| Slash command | `booster-role` (description "Manage your cosmetic booster role") with subcommands `claim`, `rename`, `recolor`, `icon`, `delete`, `admin-delete`, `privacy`, `mydata`; options and descriptions as in `src/discord/commands/booster-role.ts`; registered per guild with `PUT /applications/{clientId}/guilds/{guildId}/commands` body `[command.toJSON()]`. |
| Interaction handling | `interactionHandler.ts`: ignores non-chat-input or other commands; requires guild; `claim`/`icon` defer first (`deferReply`), others reply directly; `privacy`/`mydata` ephemeral; `admin-delete` requires `Administrator` member permission. Reply strings: claim `Booster role created: <@&{roleId}>`, rename `Booster role renamed.`, recolor `Booster role color updated.`, icon `Booster role icon updated.`, delete `Booster role deleted.`, admin-delete `Booster role deleted by admin.` |
| Interaction errors | `ValidationError`/`NotFoundError`/`PermissionError` → message shown; `Error` with "Missing Permissions" → `Bot is missing permissions or role position to manage this role.`; with "Failed query"/"insert" → `Failed to save booster role. Any created role was cleaned up. Try again.`; other `Error` → its message; non-Error → `Command failed`; zod errors → joined issue messages (`; `). Delivery: deferred → `editReply`, replied → ephemeral `followUp`, else `reply`; delivery failure logged and swallowed. |
| Events | `guildMemberUpdate`: eligibility role gained → random boost greeting to `BOOSTER_GREETING_CHANNEL_ID` (5 fixed id/EN texts, send failure logged); eligibility role lost → `removeRoleForLostBoost`. `boostCleanupService`: runs immediately on ready then every `BOOST_CLEANUP_INTERVAL_MS` (default 300000): per guild fetch members, list stored records, delete role + record when the stored user id is unreadable (`""`), the member left, the member lost the eligibility role, or `now - updatedAt > retentionMs` (`BOOSTER_RETENTION_DAYS` default 29, clamped to 30). |
| Domain rules | `roleGuards.ts`: name trimmed 3–32 chars, not reserved (`@everyone`, `here`, `everyone` case-insensitive) and no `@`; hex color `#RRGGBB` uppercased; name availability case-insensitive against existing roles; ownership check (guild, user, role id); forbidden permissions list (`Administrator`, `ManageRoles`, `ManageChannels`, `BanMembers`, `KickMembers`, `MentionEveryone`, `ManageGuild`, `ManageWebhooks`); position must be `< anchorPosition`. `boostEligibility.ts`: must be boosting. |
| Role service | `boosterRoleService.ts`: claim (eligibility → duplicate check → validate name/colors → name availability → create role with 0 permissions at `anchor-1`, validate+set icon, assign role, store record; rollback on any failure: remove assignment if done, delete role, delete record, ignoring rollback errors); rename/recolor/icon/delete (ownership → Discord update → store update); `removeRoleForLostBoost` (no-op without record). Icon: `contentType` starts with `image/`, size ≤ 512000 bytes, `dataUri` = attachment URL. |
| Anchor position | `min(anchor role position if `BOOSTER_ROLE_ANCHOR_ROLE_ID` set and found, bot's highest role position)`; bot position defaults to `1`. |
| Discord role adapter | `discordRoleRepository.ts`: list roles, create role (colors `{primaryColor, secondaryColor?}`), set position `max(position, 1)`, update role (name / colors / icon), assign/remove member role, delete role (already-absent = success), update on missing role → `Discord role not found`. |
| Persistence | `drizzleBoosterRoleStore.ts` + `fieldCipher.ts`: `booster_roles` table; `user_id` is AES-256-GCM ciphertext `v1:<iv b64>:<tag b64>:<ciphertext b64>` (12-byte IV, 16-byte tag, AAD = guild id, key = `scrypt(BOOSTER_ENCRYPTION_KEY, "mytheclipse.booster-role.user-id", 32)` with Node defaults N=16384, r=8, p=1); `user_id_hash` = hex HMAC-SHA256(key = `BOOSTER_ENCRYPTION_KEY`, message = `"{guildId}:{userId}"`); lookups by `(guild_id, user_id_hash)`; decrypt failure → record with `userId = ""`. |
| Encryption backfill | `migrateEncryption.ts` runs on every bot boot: `ADD COLUMN IF NOT EXISTS user_id_hash`, per-row encrypt plaintext / fill hash / skip already-encrypted, fail loudly if any hash missing, `SET NOT NULL`, recreate unique index `booster_roles_guild_user_idx` on `(guild_id, user_id_hash)`. Idempotent, reads before writing. |
| Logging | winston JSON console logger, `LOG_LEVEL` (default `info`). |
| Config | `src/config/index.ts` (see §6). |

### 2.3 Runtime stack in `apps/api` (dashboard API)

| Concern | Current implementation |
| --- | --- |
| Server | Hono 5 + `@hono/node-server`, `PORT` default 4025; `app.use("/api/*", cors())` (Hono defaults: `origin: *`, no credentials); no request logging middleware. |
| Config | `src/config.ts`: requires `DISCORD_CLIENT_ID`, `DISCORD_CLIENT_SECRET`, `SESSION_SECRET`, `DISCORD_GUILD_ID`; `PUBLIC_BASE_URL` default `https://dcbot.asepharyana.my.id` (trailing slash stripped); optional `DATABASE_URL`, `DISCORD_TOKEN`. |
| OAuth | `oauth.ts`: authorize URL `https://discord.com/oauth2/authorize` with `client_id`, `redirect_uri`, `response_type=code`, `scope="identify guilds"`, `state`, `prompt=none`; token exchange `POST /api/v10/oauth2/token` (form-encoded); `GET /users/@me`; `GET /users/@me/guilds`; manageable guild = configured guild with `ADMINISTRATOR` (0x8) or `MANAGE_GUILD` (0x20) bit. |
| Session | `session.ts`: stateless HMAC cookie `dcbot_session` = `<base64url(json)>.<base64url(HMAC-SHA256(SESSION_SECRET, payload))>`, payload `{user:{id,name},expiresAt}`, TTL 7 days; `dcbot_oauth_state` = 24 random bytes base64url, 600 s; cookie options `httpOnly`, `sameSite=Lax`, `path=/`, `secure` when `PUBLIC_BASE_URL` is https. No session table; the login-time guild-manager decision is carried for the session lifetime and not re-checked. |
| Overview | `guildOverview.ts`: `GET https://discord.com/api/v10/guilds/{id}?with_counts=true` (`Authorization: Bot <DISCORD_TOKEN>`); `iconUrl` `https://cdn.discordapp.com/icons/{id}/{icon}.png?size=128`; `memberCount = approximate_member_count ?? 0`; `boosterCount = premium_subscription_count ?? 0`; `managedRoleCount` from `select count(*) from booster_roles where guild_id = $1` (DB failure degrades to `null`); `fetchedAt` ISO timestamp. |
| Managed roles | `managedRoles.ts`: `GET /guilds/{id}/roles`, `GET /users/@me`, `GET /guilds/{id}/members/{botId}` → `anchorPosition = max(role.position for role in bot's roles)`; for each stored row: find role in list (`roleManaged`), `GET /guilds/{id}/members/{userId}` → `premium_since` truthy = eligible (failure → false); permissions bitfield string parsed to bit-index strings `0..63` (`"unparsed"` on failure); runs `verifyBoosterRole`. |
| Contracts | `packages/contracts/src/index.ts`: `verifyBoosterRole` with five checks — "Booster eligibility" (`eligible`), "Role ownership" (guild/user/role ids equal stored), "Bot-managed role" (`roleManaged`), "Cosmetic permissions" (`rolePermissions.length === 0`), "Safe role position" (`rolePosition < anchorPosition`); `valid = every passed`; details as in source. |
| DB | `postgres` pool (max 2) — read-only `countManagedRoles`, `listStoredRoles` (`select user_id, role_id ... order by role_id`). |
| Source gating | Overview source requires `DISCORD_TOKEN`; roles source requires `DISCORD_TOKEN` and `DATABASE_URL`; otherwise the handlers answer 503. |

### 2.4 Runtime stack in `apps/web` (landing page + dashboard + legal)

| Concern | Current implementation |
| --- | --- |
| Stack | React 19, TanStack Router (`router.tsx`), TanStack Query (`queryClient.ts`, staleTime 15 s, retry false), Tailwind CSS v4 (`@tailwindcss/vite`), Vite, `@fontsource-variable/inter`, `@fontsource/instrument-serif`. |
| Routes | `/` landing, `/dashboard`, `/support` → redirect `/#help`, `/privacy` → redirect `/#help`, `/terms` → redirect `/#help`, `/apps/$slug/privacy`, `/apps/$slug/terms`, `*` NotFound. |
| Data | `api.ts`: same-origin fetch (`VITE_API_URL` override, Vite dev proxy `/api` → `127.0.0.1:8787`) with `credentials: "include"`; endpoints `/api/public/bots`, `/api/auth/session`, `/api/admin/overview`, `/api/admin/roles`, `POST /api/auth/logout`; login is a full-page navigation to `/api/auth/discord`. |
| Shell | `routes/shell.tsx`: skip link, header with brand, nav (Bots `/#products`, Support `/#help`, Sign in `/dashboard`), language switch EN/ID, theme toggle (dark `#10120f` / light `#f6f4ec`, `localStorage` `mytheclipse.theme`, pre-paint script in `index.html`), footer. |
| i18n | `i18n/{en,id}.ts` message tables (typed, `MessageKey`), `LocaleProvider` context, `localStorage` `mytheclipse.locale`, `document.documentElement.lang`; `{param}` interpolation; `formatTime` via `toLocaleString`. |
| Dashboard | `routes/dashboard.tsx`: session query → sign-in card (`/api/auth/discord`, `?auth=denied|state|error` notices) or signed-in bar with sign-out (POST logout, clear query cache, reload `/dashboard`); overview metrics (members, boosters, managed roles, fetchedAt); `RoleSafety` list of stored roles with check verdicts and fix hints; `RoleDiagnostics` playground running `verifyBoosterRole` client-side. |
| Legal | `legal/{index,types,blocks,booster-role,gmw}.tsx`: per-bot privacy + terms React documents (`booster-role` updated November 1, 2026; `gmw` updated December 12, 2026; contact `superaseph@gmail.com`); slugs `booster-role`, `gmw`; `LegalDocumentPage` renders crumb/title/updated/notice (Indonesian locale shows the "documents are English" notice). |
| Styling | `styles.css` Tailwind v4 import + design tokens mirrored in `apps/web/DESIGN.md`; `PRODUCT.md` describes the product. |

### 2.5 Public HTTP surface (`apps/api/src/app.ts`)

| Method | Path | Auth | Success | Errors |
| --- | --- | --- | --- | --- |
| GET | `/api/health` | none | 200 `{"ok":true,"service":"booster-role-api"}` | — |
| GET | `/api/public/bots` | none | 200 `{"bots":[BotProduct…]}` (2 entries: `booster-role`, `gmw`) | — |
| GET | `/api/auth/discord` | none | 302 to Discord authorize URL, `Set-Cookie dcbot_oauth_state`, `Cache-Control: no-store` | — |
| GET | `/api/auth/discord/callback` | state cookie | 302 to `/dashboard` + `Set-Cookie dcbot_session` | 302 `/dashboard?auth=state` (bad state), `?auth=denied` (cannot manage guild), `?auth=error` (exchange/API failure) |
| GET | `/api/auth/session` | session cookie | 200 `{"user":{"id","name"},"expiresAt"}` | 401 `{"error":"Not signed in"}` |
| POST | `/api/auth/logout` | none | 204, clears `dcbot_session` | — |
| GET | `/api/admin/overview` | session cookie | 200 `{"overview":GuildOverview,"user":SessionUser}` | 401 `{"error":"Sign in with Discord to open the dashboard"}`; 503 `{"error":"Dashboard data source is not configured"}`; 502 `{"error":"Could not load this server from Discord"}` |
| GET | `/api/admin/roles` | session cookie | 200 `{"reviews":ManagedRoleReviews,"user":SessionUser}` | 401 (same); 503 `{"error":"Role data source is not configured"}`; 502 `{"error":"Could not read this server's roles from Discord"}` |

All four session-authenticated responses and the auth endpoints set `Cache-Control: no-store`.
CORS is applied to `/api/*`. Unknown paths currently fall through to Hono's default 404.

### 2.6 Database schema (must be preserved)

`booster_roles` (Postgres, Drizzle migrations `0000`–`0002` + runtime `migrateEncryption`):

- `guild_id text NOT NULL`
- `user_id text NOT NULL` — AES-256-GCM ciphertext `v1:iv:tag:ciphertext` (base64 parts), AAD = `guild_id`
- `user_id_hash text NOT NULL` — hex HMAC-SHA256 of `"{guild_id}:{user_id}"`
- `role_id text NOT NULL`
- `name text NOT NULL`
- `color text NULL`
- `color2 text NULL`
- `icon text NULL` (role icon data URI / attachment URL)
- `created_at bigint NOT NULL` (ms epoch)
- `updated_at bigint NOT NULL` (ms epoch)
- unique index `booster_roles_guild_user_idx` on `(guild_id, user_id_hash)` (created on `(guild_id, user_id)` in `0000`, moved by the backfill)
- unique index `booster_roles_guild_role_idx` on `(guild_id, role_id)`

No other tables exist (the API session is a stateless cookie).

### 2.7 Dead / audit-before-deleting items

- `data/booster-role.sqlite` (tracked) — not referenced by any code; audit then delete in Phase 1.
- `apps/web/dist/` — build output present locally but untracked; do not ship.
- `.github/dependabot.yml` lane `npm` at `/apps/tauri` — stale monorepo lane; keep template sync in mind.
- `deploy/bin/booster-role` — layout-coupled wrapper (`cd apps/booster-role`, drizzle-kit migrate,
  tsx); replaced by direct binary invocation in the units.
- `apps/web/.impeccable/*` critique artifacts — keep or drop after audit; `DESIGN.md` / `PRODUCT.md`
  stay as design/product docs but must be updated to the Rust layout.
- `docker-compose.yml` image owner mismatch (`asepharyana` vs `mytheclipse`) — resolve in Phase 6.
- `pnpm-workspace.yaml` comments about pnpm 10 vs 12 and Dependabot — disappear with pnpm.
- The `apps/api` source-gating branch "data source is not configured" (503) is only reachable when
  `DISCORD_TOKEN` / `DATABASE_URL` are missing; keep the status codes, decide whether the new
  config makes them reachable or always-configured (Phase 4).
- Known defect to decide deliberately (not silently): `boostCleanupService` deletes unreadable rows
  by `store.delete(guildId, record.userId)` with `userId == ""`, which computes the blind index of
  the empty string and does not match the stored hash — the Discord role is deleted but the row
  survives and is retried every cycle. Phase 4 should add a delete-by-`role_id` path (the only
  unambiguous key for an unreadable row) and a test, documented as a deliberate fix.

---

## 3. Target State

### 3.1 Package

- Root `Cargo.toml`:

```toml
[package]
name = "mytheclipse-bot-collections"
version = "<current>"            # kept in sync with package.json by the release bump
edition = "2024"
rust-version = "1.99"
publish = false

[lib]
name = "app"

[[bin]]
name = "booster-role"            # deployed path /opt/booster-role/current/booster-role
path = "src/main.rs"

[dependencies]
laravel-rust = { version = "0.4", features = ["database-postgres", "inertia"] }
serenity = { version = "0.12", default-features = false, features = [
    "client", "gateway", "rustls_backend", "model", "cache", "http",
] }
mimalloc = "0.1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["fs", "io-util", "macros", "net", "process", "sync", "time"] }
tracing = "0.1"
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }
aes-gcm = "0.11"
scrypt = "0.11"
hmac = "0.13"
sha2 = "0.11"
hex = "0.4"
base64 = "0.23"
subtle = "2"
rand = "0.9"
```

- Phase 0 must verify the exact `laravel-rust` feature set and crate choices against the pinned
  `0.4.x` docs (`docs/` bundled in `~/.cargo/registry/src/*/laravel-rust-0.4.*/docs/`). The
  reference apps (TeleUploader/GitFerrum/GMW) are on `0.3` — read `docs/upgrade.md` for the
  0.4 breaking changes (validation arrays, `load_where`, `Ulid`, `Query<T>`, `Params`, middleware
  signature, sticky DB connections) before copying any reference-app code. `inertia` is required
  for the dashboard; `database-postgres` for `booster_roles`; `reverb` is not needed.
- Keep `mimalloc` as the global allocator in `src/main.rs`, matching the reference apps.
- One binary `booster-role`; no second binary or crate.

### 3.2 Process topology (one crate, one binary, two units)

The repo currently runs two independent systemd units with **separate BWS secret sets** — the
comment in `apps/api/src/config.ts` says explicitly that the web service reads `dcbot_web_*` so a
rotated bot token cannot silently change what the dashboard authorizes. That isolation and the
independent failure domains (a gateway outage must not take the dashboard down; a web restart must
not drop the bot's cleanup) are preserved:

- `booster-role` unit → `bws-exec booster-role /opt/booster-role/current/booster-role discord:gateway`
  (default `run()` is the framework HTTP server; `discord:gateway` is a framework console command
  that runs the bot loop, like GitFerrum's `queue:work`).
- `dcbot-web` unit → `bws-exec dcbot-web /opt/booster-role/current/booster-role` (framework HTTP
  server + Inertia on `127.0.0.1:4025`).

Both units run the same binary from the same release directory. Phase 0 records this decision;
collapsing into a single process (GMW-style: HTTP server spawns the Discord client in `.booted`)
is the documented alternative and is only taken if the operator explicitly chooses to merge the
two BWS sets — the plan does not assume that.

### 3.3 Directory layout (Laravel Rust conventions)

```text
MythEclipse-Bot-Collections/
├── Cargo.toml / Cargo.lock
├── build.rs                           # cargo::rerun-if-changed=database/migrations (GMW pattern)
├── package.json / package-lock.json   # npm root: React, Inertia, Tailwind, Vite (no pnpm/moon)
├── vite.config.ts / tsconfig.json     # laravel-vite-plugin + @inertiajs/vite + react + tailwind
├── Dockerfile / .dockerignore / docker-compose.yml
├── .env.example                       # all bot + web + framework variables (names only)
├── database/
│   ├── migrations/                    # framework migrations: booster_roles (0000..0002 equivalent)
│   └── sql/                           # plain SQL included by migrations (GMW pattern)
├── resources/
│   ├── views/app.html                 # Inertia root view (pre-paint theme/locale script moves here)
│   ├── css/app.css                    # Tailwind v4 + tokens (ported from apps/web/src/styles.css)
│   └── js/
│       ├── app.tsx                    # Inertia createInertiaApp + LocaleProvider
│       ├── layouts/Shell.tsx          # header/nav/theme/language/footer
│       ├── pages/{Landing,Dashboard,LegalDocument,NotFound}.tsx
│       ├── components/{ProductCard,RoleSafety}.tsx
│       ├── legal/{index,types,blocks,booster-role,gmw}.tsx
│       └── lib/{i18n/{en,id,index},theme,types}.ts
├── public/                            # vite build output (public/build), served by the framework
├── deploy/
│   ├── booster-role.service           # Discord gateway mode (bws-exec booster-role … discord:gateway)
│   └── dcbot-web.service              # HTTP + Inertia mode (bws-exec dcbot-web …)
├── scripts/deploy-direct.sh           # artifact unpack, unit install, migrate, swap, health, prune
├── scripts/release-notes-writer.cjs   # unchanged
├── src/
│   ├── main.rs                        # mimalloc + app::configure().run()
│   ├── lib.rs                         # pub mod app, config, routes, http, models, domain, services, discord, console, support, testing
│   ├── app.rs                         # Application::configure(): routing(web,api), middleware(trust hosts/proxies, inertia), migrations, services
│   ├── config/
│   │   ├── mod.rs
│   │   ├── app.rs                     # APP_URL / PUBLIC_BASE_URL mapping, APP_KEY/SESSION_SECRET
│   │   ├── server.rs                  # PORT/SERVER_PORT default 4025, APP_BASE_PATH
│   │   ├── cors.rs                    # /api/* CORS policy
│   │   ├── database.rs                # DATABASE_URL
│   │   └── booster.rs                 # bot + web config (DISCORD_*, BOOSTER_*, SESSION_*, LOG_LEVEL)
│   ├── routes/
│   │   ├── mod.rs
│   │   ├── web.rs                     # Inertia: /, /dashboard, /apps/{slug}/{privacy,terms}, redirects, 404
│   │   ├── api.rs                     # /api/health, /api/public/bots, /api/auth/*, /api/admin/*
│   │   └── catalog.rs                 # route metadata for the inventory parity test
│   ├── http/
│   │   ├── mod.rs
│   │   ├── handlers/                  # health.rs, public.rs, auth.rs, admin.rs, pages.rs, legal.rs, diagnostics.rs
│   │   └── middleware/                # session.rs (cookie auth), no_store.rs
│   ├── models/
│   │   ├── mod.rs
│   │   └── booster_role.rs            # #[model] BoosterRole → booster_roles (explicit column names)
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── errors.rs                  # ValidationError / NotFoundError / PermissionError
│   │   ├── permissions.rs             # forbidden permission list, cosmetic permissions
│   │   ├── boost_eligibility.rs
│   │   ├── role_guards.rs             # name/color/ownership/position/permission rules
│   │   └── verification.rs            # verifyBoosterRole (the only rule engine; used by API + tests)
│   ├── services/
│   │   ├── mod.rs
│   │   ├── field_cipher.rs            # scrypt key + AES-256-GCM v1 format + HMAC blind index
│   │   ├── booster_role_store.rs      # find_by_user / find_by_guild / create / update / delete (+ delete_by_role_id)
│   │   ├── booster_role_service.rs    # claim / rename / recolor / icon / delete / remove_for_lost_boost
│   │   ├── boost_cleanup.rs           # per-guild cleanup sweep
│   │   ├── disclosure.rs              # privacy + mydata messages
│   │   ├── oauth.rs                   # Discord authorize URL, token exchange, /users/@me, /users/@me/guilds
│   │   ├── guild_overview.rs          # Discord guild fetch + DB count
│   │   ├── managed_roles.rs           # role snapshot + isBoosting + verification
│   │   ├── discord_rest.rs            # bot-token REST helpers (roles, members, @me)
│   │   ├── session.rs                 # session payload/signing (or framework session adapter)
│   │   └── catalog.rs                 # the BotProduct list
│   ├── discord/
│   │   ├── mod.rs                     # serenity client bootstrap, intents, retry, handler
│   │   ├── commands.rs                # /booster-role definition (exact JSON) + guild registration
│   │   ├── interaction.rs             # subcommand dispatch, replies, error mapping
│   │   ├── role_repository.rs         # serenity Guild/Role adapter (list/create/update/assign/delete)
│   │   └── events/
│   │       ├── mod.rs
│   │       ├── guild_member_update.rs
│   │       └── boost_greeting.rs      # 5 greeting variants
│   ├── console/
│   │   ├── mod.rs
│   │   ├── discord_gateway.rs         # `discord:gateway` console command (bot process)
│   │   └── encrypt_user_ids.rs        # `booster-role:encrypt-user-ids` idempotent backfill
│   ├── support/
│   │   ├── mod.rs
│   │   ├── retry.rs                   # transient network error classification + backoff
│   │   └── logging.rs                 # tracing init honouring LOG_LEVEL
│   └── testing.rs                     # for_testing(CARGO_MANIFEST_DIR) + env defaults
├── tests/
│   ├── fixtures/                      # slash-command.json, ciphertext-v1.json, blind-index.json,
│   │                                  # api responses, legal text snapshot, greeting texts
│   └── *.rs                           # ported + new integration tests
└── legacy/                            # TEMPORARY during migration only: old apps/*, packages/contracts
                                       # (not built, not deployed, deleted in Phase 7)
```

Notes:

- During migration only, old TypeScript sources move to `legacy/` (outside any build/CI) so ports
  can be diffed; `apps/`, `packages/`, `pnpm-workspace.yaml`, `.moon/`, `pnpm-lock.yaml` are
  deleted in Phase 1. `legacy/` is deleted in Phase 7.
- Feature ownership stays: `src/domain/` for pure rules, `src/services/` for orchestration and
  external adapters, `src/discord/` for the Discord gateway/REST adapter, `src/http/handlers/`
  for thin HTTP adapters. Handlers extract/validate/call a service and return a response.
- `routes/web.rs` (Inertia) and `routes/api.rs` (JSON) are the single mount points;
  `routes/catalog.rs` is the one metadata source for the route-inventory parity test.

---

## 4. Mandatory Architecture Constraints

1. **One crate, one application**: root package, `[lib] name = "app"`, one binary. `apps/`,
   `packages/` and the workspace are gone; no second web app, no second bot package.
2. **Scaffold from the official starter**: run `laravel new example-app --rust` in a scratch
   directory (current CLI scaffolds laravel-rust 0.4.x), inspect it, and copy its `Cargo.toml`
   feature set, `src/app.rs`, `src/routes/`, `src/testing.rs`, `resources/`, `.env.example` and
   Vite setup into the repo. Do not hand-write a different skeleton.
3. **Laravel Rust owns the lifecycle**: `Application::configure().run()`, typed config sections,
   framework routing/handlers/middleware, database/migrations/models, logging/tracing, console
   commands, and `#[laravel::test]`.
4. **No framework reimplementation**: do not keep a parallel router, config loader, session
   store, HTTP client wrapper or shutdown manager when the framework has a supported replacement.
   Keep third-party crates where the framework is not a replacement (serenity for the Discord
   gateway, aes-gcm/scrypt/hmac for the field cipher).
5. **Wire compatibility is a hard gate**: same URLs, methods, status codes, headers, JSON field
   names/shapes, Discord OAuth redirect URL, slash-command names/descriptions/options, reply
   strings, disclosure texts, boost greeting texts, legal page URLs and content, and the
   `booster_roles` schema + ciphertext format. Differences that are unavoidable (framework
   session cookie if chosen, TanStack Router → Inertia navigation) must be listed and tested.
6. **Read the pinned crate's own `docs/` before coding** framework APIs. Do not code
   laravel-rust from memory or from `main`/`0.x` branch docs; beta APIs move between releases.
7. **No silent behavior changes**: env var renames, validation status changes, CORS scope
   changes, session format changes, retry semantics, cleanup semantics or icon validation order
   must be called out and tested; preserve legacy env names wherever production may set them.
8. **Do not delete runtime assets until audited**: `resources/views/app.html`, `public/build`
   assets, `database/migrations`, legal content, the slash-command JSON, deploy units and
   `scripts/release-notes-writer.cjs` are production behavior.

---

## 5. Stack Mapping

| Current | Target | Notes |
| --- | --- | --- |
| pnpm workspace + Moon + 4 packages under `apps/` and `packages/` | Root single package `mytheclipse-bot-collections`, `[lib] name = "app"`, binary `booster-role` | Phase 1; `apps/`, `packages/`, `.moon/`, pnpm files removed; npm + `package-lock.json` like reference repos |
| Hono 5 + `@hono/node-server` | `src/app.rs` + `Application::configure()`; `src/routes/api.rs` | Framework routing/middleware/lifecycle; register static routes (`/api/health`, `/api/public/bots`, `/api/auth/*`, `/api/admin/*`) before any Inertia/catch-all fallback |
| Hono `cors()` on `/api/*` | `src/config/cors.rs` | Keep `/api/*` cross-origin readable with the same policy (no credentials unless deliberate); preflight test |
| `node:crypto` HMAC session cookie (`dcbot_session`, `dcbot_oauth_state`) | Framework session/auth if compatible, otherwise a small `services/session.rs` + `http/middleware/session.rs` | Phase 0 decides; if the framework session cookie format differs, existing sessions are invalidated (document it) and the state cookie stays a short-lived signed cookie. The callback path `/api/auth/discord/callback` must not change (registered in the Discord Developer Portal) |
| Discord OAuth `fetch` calls | `services/oauth.rs` via framework HTTP client (or `reqwest`) | Same authorize URL params (`scope=identify guilds`, `prompt=none`), token endpoint, user/guilds endpoints, permission bits (0x8 / 0x20), redirect flags `?auth=state|denied|error` |
| postgres.js pool (read-only `countManagedRoles`, `listStoredRoles`) | Framework DB / `#[model] BoosterRole` | Same table/columns; count degrades to `null` on DB failure, list ordered by `role_id` |
| Drizzle ORM + `drizzle-kit` migrations `0000..0002` + runtime `migrateEncryption` | Framework migrations in `database/migrations/` + `booster-role:encrypt-user-ids` console command | Preserve exact table/columns/indexes; port the backfill as an idempotent command with the same read-before-write and fail-loud semantics, run before the bot connects (in `discord:gateway` bootstrap or the deploy step) |
| zod schemas (`schemas.ts`) | Rust validation in `src/domain/role_guards.rs` + `src/discord/interaction.rs` | Same messages and bounds (3–32 chars, `#RRGGBB`); interaction option strings are validated by the same functions the domain already enforces |
| discord.js `Client` + `REST` + `SlashCommandBuilder` | `serenity` 0.12 (`client`, `gateway`, `model`, `cache`, `http`) | Intents `GUILDS \| GUILD_MEMBERS`; gateway reconnect handled by serenity; login retry (5 attempts, fresh client, transient-only) preserved; command JSON fixture parity |
| discord.js event listeners + `safeListener` | serenity `EventHandler` with guarded dispatch (`tokio::spawn` per event + catch/log) | A handler failure must log and not tear down the gateway; a boot failure must exit non-zero so systemd restarts |
| `interactionHandler.ts` (defer/reply/editReply/followUp, error mapping) | `src/discord/interaction.rs` | Same deferral for `claim`/`icon`, ephemeral `privacy`/`mydata`, same reply/error strings and delivery-failure swallow |
| `BoosterRoleService` + `RoleRepository` + `BoosterRoleStore` | `services/{booster_role_service,booster_role_store}.rs` + `discord/role_repository.rs` | Same ordering, rollback-on-claim-failure, already-absent delete = success, icon limits (image/*, ≤512000), anchor = min(anchor role, bot highest) |
| `FieldCipher` (Node `scryptSync` + `createCipheriv("aes-256-gcm")`) | `services/field_cipher.rs` (`scrypt` + `aes-gcm`) | Must derive the same 32-byte key (fixed salt `mytheclipse.booster-role.user-id`, N=16384 r=8 p=1), same `v1:iv:tag:ciphertext` base64 format, AAD = guild id, 12-byte IV; fixture test decrypts a Node-produced ciphertext and reproduces the HMAC blind index |
| winston JSON logger | `tracing` / framework logging honouring `LOG_LEVEL` | JSON logs to stdout |
| `node:test` + `expect` | `#[laravel::test]` + `tests/*.rs` + `src/testing.rs` | Port every suite; keep fixtures |
| React 19 + TanStack Router + TanStack Query + Vite + Tailwind v4 SPA | Inertia + React + Vite + Tailwind v4 in `resources/js`, root view `resources/views/app.html` | Drop TanStack Router/Query; pages receive props from the server (`products`, `session`, `overview`, `roles`, `legal`, `diagnostics`); keep components, i18n, theme, CSS tokens and legal modules |
| `packages/contracts` (`verifyBoosterRole`, wire types) | `src/domain/verification.rs` + `src/models/*` (wire structs) + hand-written TS types in `resources/js/lib/types.ts` | Rust is the single source of the rules; the dashboard's diagnostics playground calls a server endpoint instead of running the rules in TS (see §10.9) |
| Static SPA served by Caddy from `apps/web/dist` + `/api/*` proxy | Inertia pages served by the app on `127.0.0.1:4025`; Caddy proxies all paths to the app (or serves `public/build` and proxies the rest) | Caddyfile is in the external `asepharyana/infra` repo — coordinate in Phase 6/7 |
| `deploy/bin/booster-role` wrapper (`cd apps/booster-role`, drizzle-kit migrate, tsx) | No wrapper; units `ExecStart` runs `/opt/booster-role/current/booster-role [discord:gateway]` under `bws-exec` | The binary reads `.env` from cwd (cwd = release dir, `APP_BASE_PATH` set); migrations run via the binary's `migrate` command |
| `scripts/deploy-direct.sh` (pnpm install + vite build on VPS) | Rewritten for a CI-built artifact: binary + `public/` + `resources/views` + `database/migrations` + `deploy/*.service` | Unpack, install units, `migrate --force` under the right env, swap `current`, restart both units, health checks, prune |
| `Dockerfile` (node:24-slim, runs bot) | Multi-stage: `rust:1-bookworm` build + `node:24-bookworm-slim` Vite build + `debian:bookworm-slim` runtime | Ship binary, `public/`, `resources/views`, `database/migrations`, `ca-certificates`; keep a working CMD (bot mode with migrate) and document `serve` mode |
| `deploy.yml` test job (Node/pnpm/typecheck/test/web build) | Rust CI: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `npm ci && npm run types:check && npm run build`, `cargo build --release --locked` | Add a Postgres service container if DB tests need one (GMW pattern) |
| `deploy.yml` deploy job (tarball → scp → deploy-direct.sh → verify) | Build job produces the artifact tarball; deploy job scps artifact + script; verify units + public site | VPS no longer needs Node/pnpm |
| `release.yml` + `.releaserc.json` (bumps `package.json`, commits `Cargo.toml`/`Cargo.lock` in assets) | Same workflow; add a version bump for `Cargo.toml` (`[package].version`) + `Cargo.lock` (e.g. `@semantic-release/exec` prepareCmd calling a small script, like TeleUploader's `scripts/bump-version.mjs`) | Keep GHCR image `booster-role` from `.github/docker-images.json`, digest verify and `latest` promotion |
| `codeql.yml` (`javascript-typescript`) | Keep for `resources/js` only, or drop per the ops template (Rust unsupported) | Decide in Phase 0; do not add a Rust CodeQL lane that cannot build |
| `dependabot.yml` (npm `/`, stale `/apps/tauri`, cargo, …) | Keep npm at `/` (resources/js) + cargo at `/`; stale lanes removed by the template sync | `dependabot-auto-merge.yml` unchanged |
| `CLAUDE.md`, `.github/copilot-instructions.md`, `.github/skills/*` (describe the pnpm monorepo) | Rewritten for the Rust single-crate layout | Phase 6; keep commit/push conventions and the booster-role safety boundaries |

---

## 6. Configuration / Environment Compatibility

Phase 0 audits the live production units (`systemctl cat booster-role`, `systemctl cat dcbot-web`,
`bws-env <set> | sed -E 's/=.*//'` — names only, never values) and records every variable here.

| Variable(s) | Current behavior | Migration rule |
| --- | --- | --- |
| `DISCORD_TOKEN` | Required by the bot; optional for the API (guild overview + roles REST) | Keep name; bot requires it; API keeps the "not configured → 503" branch reachable if unset |
| `DISCORD_CLIENT_ID` | Required by bot (command registration) and API (OAuth authorize URL) | Keep name |
| `DISCORD_CLIENT_SECRET` | Required by API (token exchange) | Keep name |
| `DISCORD_GUILD_ID` | Required by both; the only guild the bot registers commands to and the dashboard authorizes for | Keep name |
| `SESSION_SECRET` | Required by API; HMAC key for `dcbot_session` and state cookie | Keep accepted; map to framework `APP_KEY`/session secret if compatible, otherwise keep as the cookie-signing secret; never log it |
| `PUBLIC_BASE_URL` | API; default `https://dcbot.asepharyana.my.id` (trailing slash stripped); builds the OAuth redirect URI and secure-cookie flag | Keep accepted; map to `APP_URL` (TrustHosts requires the public host); redirect URI must stay `<base>/api/auth/discord/callback` |
| `PORT` | API listen port, default `4025` | Preserve default `4025`; framework reads `SERVER_PORT`, so `src/config/server.rs` maps `PORT` too (and `SERVER_PORT` wins if both set — decide and test) |
| `DATABASE_URL` | Bot default `postgresql://asephs:***@100.121.180.82:6432/boost`; API optional | Keep name; map to framework database config; migration command fails loudly if missing |
| `BOOSTER_ROLE_ANCHOR_ROLE_ID` | Optional anchor role id | Keep name; absent = bot's highest role |
| `BOOSTER_ELIGIBILITY_ROLE_ID` | Default `1206431347925852162` | Keep name and default |
| `BOOSTER_GREETING_CHANNEL_ID` | Optional; absent = no greeting | Keep name |
| `BOOST_CLEANUP_INTERVAL_MS` | Default `300000` | Keep name and default; framework tick or gateway task interval |
| `BOOSTER_ENCRYPTION_KEY` | Required; AES key derivation (scrypt) + HMAC blind-index key | Keep name, required (never defaulted); same derivation parameters |
| `BOOSTER_RETENTION_DAYS` | Default `29`; clamped to `30`; non-positive/non-finite → default | Keep exact parsing/clamping; `retentionMs = days * 86_400_000` |
| `BOOSTER_PRIVACY_URL`, `BOOSTER_TERMS_URL`, `BOOSTER_CONTACT_EMAIL` | Defaults `https://dcbot.asepharyana.my.id/apps/booster-role/privacy`, `.../terms`, `superaseph@gmail.com` | Keep names and defaults; used in `/booster-role privacy` and `/booster-role mydata` |
| `LOG_LEVEL` | winston level, default `info` | Keep name; map to tracing filter / framework log level |
| `NODE_ENV` | Set to `production` by the bot wrapper | Map to framework `APP_ENV`; accept `NODE_ENV` fallback in Phase 0/2 config |
| `APP_URL`, `APP_KEY`, `APP_BASE_PATH` (framework) | Not present today | Add via `.env.example` and units; `APP_URL=https://dcbot.asepharyana.my.id`; `APP_BASE_PATH=/opt/booster-role/current` so `resources/views` and `public/` resolve |
| `APP_ENV`, `CACHE_STORE`, `SESSION_DRIVER`, `QUEUE_CONNECTION` (framework) | Not present today | Set sensible defaults (`production`, `file`/`memory` in tests, `session` driver per Phase 0 decision); `.env.example` documents them |
| `VITE_API_URL` | Optional dev override for the SPA's API base | Drop with the SPA; Inertia is same-origin |

Rule: no production env var may silently stop working. Accept legacy spellings in typed config
sections, document the mapping in `.env.example` and README, and verify the live unit env names
without printing values.

---

## 7. Phased Roadmap

Work happens on a dedicated branch (e.g. `feat/laravel-rust-migration`) so `main` remains
deployable; merge only when the full parity suite is green. Every phase records commands run and
evidence in the PR/commit description; do not mark a gate passed without real output.

### Phase 0 — Baseline, Contract Freeze, Framework Validation

Tasks:

1. Record baseline: Node/pnpm versions, test counts (63 bot + 25 API + 2 contracts = 90),
   `pnpm run typecheck:all` and `pnpm run web:build` outputs, the exact route inventory (methods,
   paths, status/error shapes, headers) from `apps/api/src/app.ts`, and the web route table from
   `apps/web/src/router.tsx`.
2. Capture fixtures under `tests/fixtures/`:
   - `slash-command.json`: `boosterRoleCommand.toJSON()` (name, description, subcommands,
     options, option descriptions) — byte-identical target;
   - `greetings.json`: the 5 boost greeting templates;
   - `disclosure.json`: privacy + mydata messages for a known record and retention days;
   - `ciphertext-v1.json`: a Node-produced `v1:` ciphertext for a fixed key/guild/user plus the
     expected HMAC blind index and the scrypt-derived key — the Rust cipher must decrypt it and
     produce the same blind index;
   - API response fixtures for `/api/health`, `/api/public/bots`, `/api/auth/session` (401),
     `/api/admin/overview` (200 with stub sources, 401, 502, 503), `/api/admin/roles` (200, 401,
     502, 503), OAuth redirect URLs;
   - legal page text snapshot (headings, updated dates, contact email) for `/apps/{slug}/privacy`
     and `/apps/{slug}/terms`.
3. Audit live production: `systemctl cat booster-role`, `systemctl cat dcbot-web`, BWS variable
   names for both sets (names only), Caddy route in `asepharyana/infra`, `/opt/booster-role`
   layout, and the `booster_roles` row count + ciphertext format sample (no plaintext ids).
4. Scaffold the official starter in a scratch dir: `laravel new example-app --rust`; inspect its
   `Cargo.toml`, `src/app.rs`, `src/routes/`, `src/testing.rs`, `resources/`, `package.json`,
   Vite config. Inspect reference repos' `Cargo.toml` / `src/app.rs` / `src/config/` /
   `src/testing.rs` / `src/console/` / `deploy/` conventions. Note they are on laravel-rust 0.3.
5. Read the pinned `laravel-rust 0.4.x` docs from the registry `docs/` folder and verify:
   - `#[model]` / migrations conventions, explicit table/column mapping for `booster_roles`
     (`guild_id`, `user_id`, `user_id_hash`, `role_id`, `name`, `color`, `color2`, `icon`,
     `created_at`, `updated_at` — `bigint` ms epoch, not timestamps);
   - auth/session: framework session driver vs the existing stateless HMAC cookie; how a custom
     cookie middleware is registered; CSRF behavior for Inertia form posts; how to keep
     `/api/auth/discord/callback` working without CSRF blocking;
   - inertia + React/Vite build integration, asset manifest, `APP_BASE_PATH`, dev workflow;
   - routing: path params for `{slug}`, redirects (including `/#help` hash redirects), 404
     handling, route ordering vs Inertia catch-all;
   - `TrustHosts` behavior (must accept `dcbot.asepharyana.my.id`, `127.0.0.1`, `localhost`) and
     `trust_proxies` for Caddy;
   - CORS configuration for `/api/*`;
   - HTTP client + timeout API for Discord REST/OAuth;
   - console commands: argument parsing, exit codes, how `run()` selects `serve` vs command
     (single binary dispatch);
   - `with_ticks` / scheduling vs a tokio interval inside the gateway command;
   - `scrypt`/`aes-gcm`/`hmac`/`sha2` crate versions and Node `scryptSync` parameter parity;
   - serenity 0.12 API: client builder, `EventHandler`, gateway intents, slash command
     registration REST, role/member REST calls (compare with GMW's `src/discord/mod.rs`).
6. Decide and record: framework feature set, package/binary names, process topology (§3.2),
   session strategy, migration + backfill strategy, diagnostics endpoint shape, Inertia page/prop
   layout, npm/Vite tooling (plain `vite` + `tsc` vs `vite-plus`), CodeQL disposition, Docker CMD.
7. Audit dead code and external consumers: `data/booster-role.sqlite`, `.github/dependabot.yml`
   stale lane, `docker-compose.yml` image owner, `apps/web/.impeccable/*`, any scripts/tests that
   call `/api/*`.

Deliverables: baseline fixtures + route inventory, env audit, verified spike notes (in
`docs/migration-notes.md` or this plan), decisions recorded above.

Exit criteria: every capability above has a verified answer with a citation to the pinned docs or
a runnable spike; no unverified framework assumption remains before Phase 2.

### Phase 1 — Flatten the Monorepo into a Single Crate Scaffold

Goal: remove the monorepo layout and stand up the single-crate Laravel Rust tree; keep old
TypeScript code only as read-only reference under `legacy/`.

Tasks:

1. Move `apps/booster-role/src`, `apps/api/src`, `apps/web/src`, `packages/contracts/src` (+ tests,
   `apps/web/DESIGN.md`, `PRODUCT.md`, `.impeccable/`, `drizzle.config.ts`) into
   `legacy/{booster-role,api,web,contracts}` for reference; delete `apps/`, `packages/`,
   `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `.moon/`, `moon.yml`, per-package `moon.yml`, and the
   root `moon` scripts.
2. Create the root Rust package from the starter scaffold: `Cargo.toml` (`[package] name =
   "mytheclipse-bot-collections"`, `[lib] name = "app"`, `[[bin]] name = "booster-role"`,
   edition 2024, `rust-version = "1.99"`, `publish = false`), `build.rs`, `src/main.rs`,
   `src/lib.rs`, `src/app.rs`, `src/config/mod.rs`, `src/routes/{mod.rs,web.rs,api.rs}`,
   `src/http/`, `src/testing.rs`, `database/migrations/`, `database/sql/`, `resources/{views,css,js}`,
   `public/`, `.env.example`, `vite.config.ts`, `package.json` + `package-lock.json` (npm, React,
   Inertia, Tailwind, Vite, `laravel-vite-plugin`, `@inertiajs/vite`, `@vitejs/plugin-react`).
3. Move the React UI source into `resources/js` (pages, layouts, components, legal, i18n, theme)
   and the Inertia root view (including the pre-paint theme/locale script from `apps/web/index.html`)
   into `resources/views/app.html`; port `styles.css` to `resources/css/app.css`; drop TanStack
   Router/Query and `@mytheclipse/contracts` imports.
4. Keep `deploy/`, `scripts/`, `.github/`, `README.md`, `CLAUDE.md`, `CHANGELOG.md`, `data/`
   (until audited) at the root; update `.gitignore` for Cargo (`target/`), Vite (`public/build`),
   `legacy/`, and remove pnpm/Drizzle entries.
5. Update root `package.json` scripts to `dev:server` (`cargo run`), `dev:vite`, `build` (`vite
   build`), `types:check` (`tsc --noEmit`) — no `moon`, no `pnpm`; keep `scripts/release-notes-writer.cjs`.
6. Write the new root `Dockerfile` (Rust build + Vite build) and verify it builds a stub app.

Exit criteria: repository root is a single Rust package; `apps/`, `packages/`, pnpm workspace and
Moon are gone; `cargo build --locked` succeeds on the scaffold; `npm ci && npm run build` builds
the frontend shell; Docker build succeeds; `legacy/` is not referenced by Cargo/CI/deploy.

### Phase 2 — Laravel Rust Runtime Skeleton, Config, Database, Migrations

Tasks:

1. Add `laravel-rust` with the Phase 0 feature set; add domain dependencies as needed.
2. Implement `src/app.rs`: `.with_routing(web/api)`, `.with_middleware(trust_proxies,
   trust_hosts, inertia, no_store, session)`, `.with_migrations(migrations)`, `.with_services(...)`,
   logging/tracing init, graceful shutdown.
3. Implement typed config sections (`config/{app,server,cors,database,booster}.rs`) accepting all
   legacy env names from §6, including `PORT` default 4025, `PUBLIC_BASE_URL`/`APP_URL` mapping,
   `APP_BASE_PATH`, `DISCORD_*`, `BOOSTER_*`, `SESSION_SECRET`, `LOG_LEVEL`.
4. Port the schema to `database/migrations/` preserving exact table/column names/types/indexes:
   `booster_roles` with `created_at`/`updated_at bigint`, `color2`, `user_id_hash` and the unique
   indexes `booster_roles_guild_user_idx (guild_id, user_id_hash)` and
   `booster_roles_guild_role_idx (guild_id, role_id)`. Add a schema-parity test that diffs the
   migrated schema against the Drizzle baseline (information_schema query). Do not add framework
   tables unless the chosen session driver needs them (Phase 0 decision) — if it does, keep them
   clearly separate from `booster_roles`.
5. Define `#[model] BoosterRole` mapping `booster_roles` explicitly (column names, `bigint` ms
   timestamps); port repository queries (find by guild + hash, find by guild, insert, update by
   guild + hash, delete by guild + hash, and the new delete-by-`role_id` for unreadable rows).
6. Implement `services/field_cipher.rs` and prove parity against `tests/fixtures/ciphertext-v1.json`
   (decrypt Node ciphertext, encrypt → decrypt round-trip, tampered/foreign-guild rejection,
   random IV per write, blind index equality).
7. Port `/api/health` first (same JSON `{"ok":true,"service":"booster-role-api"}`) and framework
   `/up`; implement `src/testing.rs` with `for_testing(CARGO_MANIFEST_DIR)` and testing env
   defaults; port one smoke test.
8. Implement the JSON error envelope for `/api/*` (`{"error": "..."}` with the exact strings and
   status codes from §2.5), `Cache-Control: no-store` on auth/admin responses, CORS for `/api/*`,
   and `TrustHosts` for `dcbot.asepharyana.my.id`, `127.0.0.1`, `localhost`.
9. Port the standalone `migrate` console command; verify `migrate --force` works as the deploy
   step before the app starts.

Exit criteria: app boots on port 4025 with legacy env; `/api/health` matches; `/up` responds;
migrations apply to a fresh Postgres and match the Drizzle schema (column/type/index diff
reviewed); `migrate` works; field-cipher fixture passes; framework test harness runs; no legacy
runtime code runs.

### Phase 3 — Auth, Inertia Pages (Landing, Dashboard, Legal)

Tasks:

1. Implement the Discord OAuth flow in `services/oauth.rs` + `http/handlers/auth.rs` with the
   exact contracts: `GET /api/auth/discord` (state cookie `dcbot_oauth_state` 600 s, 302 to
   `https://discord.com/oauth2/authorize?...&scope=identify guilds&prompt=none`, `no-store`);
   `GET /api/auth/discord/callback` (state check, code exchange, `/users/@me`, `/users/@me/guilds`,
   `ADMINISTRATOR`/`MANAGE_GUILD` check for `DISCORD_GUILD_ID`, session cookie, redirect to
   `/dashboard` or `?auth=state|denied|error`); `GET /api/auth/session` (200 `{user, expiresAt}` or
   401 `{"error":"Not signed in"}`); `POST /api/auth/logout` (204, clear cookie).
2. Implement the session per the Phase 0 decision (framework session or preserved HMAC cookie
   `dcbot_session` with the same payload/TTL/options); add `http/middleware/session.rs` gating the
   admin handlers with the exact 401 message.
3. Port the pages to Inertia + React:
   - `resources/views/app.html` root view (pre-paint theme/locale script, title/meta, `@vite`/
     `@inertia` directives);
   - `resources/js/app.tsx` (Inertia app + `LocaleProvider`), `layouts/Shell.tsx` (skip link,
     brand, nav, language switch, theme toggle, footer);
   - `pages/Landing.tsx` (hero, products grid from prop, help/privacy/terms section with `#help`
     anchors, CTA) — keep every i18n key and the `legalApps` links;
   - `pages/Dashboard.tsx` (session prop or query; sign-in card with `?auth=` notices; signed-in
     bar with sign-out; overview metrics; `RoleSafety`; `RoleDiagnostics`);
   - `pages/LegalDocument.tsx` + `legal/{index,types,blocks,booster-role,gmw}.tsx` (content and
     updated dates unchanged; Indonesian notice; unknown slug → not-found document);
   - `pages/NotFound.tsx`;
   - `routes/web.rs`: `/`, `/dashboard`, `/apps/{slug}/privacy`, `/apps/{slug}/terms`,
     redirects `/support`, `/privacy`, `/terms` → `/#help`, 404 fallback.
4. Server props: `products` (the `BotProduct` catalogue), `session`, `overview`, `roles`,
   `legal` (slug → document metadata). `GET /api/public/bots` keeps returning the same JSON
   (shared `services/catalog.rs`).
5. Dashboard data: `services/guild_overview.rs` + `services/managed_roles.rs` + `services/
   discord_rest.rs` + `domain/verification.rs`, with the same Discord REST calls, anchor
   calculation, permission bit parsing, degradation rules (DB count failure → `null`; member
   lookup failure → not boosting), and 502/503 error strings.
6. Diagnostics playground: replace the client-side `verifyBoosterRole` call with a server
   endpoint (`POST /api/admin/diagnostics`, session-gated, JSON `VerificationInput` →
   `VerificationResult`) backed by `domain/verification.rs`, so the rules exist once. Document the
   endpoint as additive (not part of the frozen surface) and test it.
7. Keep i18n (`en`/`id` tables typed), theme (`localStorage` keys `mytheclipse.theme`,
   `mytheclipse.locale`, `document.documentElement.lang`/`data-theme`) and styles (Tailwind v4
   tokens from `apps/web/DESIGN.md`) intact.

Exit criteria: `/`, `/dashboard`, `/apps/booster-role/{privacy,terms}`,
`/apps/gmw/{privacy,terms}` return 200 through Inertia and render the same text; `/support`,
`/privacy`, `/terms` redirect to `/#help`; unknown `/apps/{slug}/...` shows the not-found
document; OAuth flow (with stubbed Discord) issues a session and enforces the guild-manager check;
session/logout work; dashboard shows overview metrics, role-safety verdicts and diagnostics via
the server; no TanStack Router/Query or `@mytheclipse/contracts` imports remain.

### Phase 4 — HTTP Contract Parity (Public Surface, Session, CORS, Catalog)

Tasks:

1. Freeze and test every route in §2.5 against the fixtures: status codes, JSON bodies, headers
   (`Cache-Control: no-store`, `Content-Type`), and error paths (401, 502, 503, OAuth redirect
   flags). Add a route-inventory test from `routes/catalog.rs` (every mounted route documented
   once; every documented route mounted).
2. Verify `/api/health` body and `/api/public/bots` body are byte-identical to the baseline
   (including the two `BotProduct` entries: `booster-role` and `gmw` with their accent colours,
   command strings and `dashboardUrl`s).
3. CORS: preflight (`OPTIONS /api/...`) and simple request tests matching the Phase 0 decision;
   ensure Inertia pages are not blocked by the API CORS config and API routes are not blocked by
   CSRF.
4. Confirm the session strategy's observable contract: cookie name/options if preserved, or the
   documented invalidation; the `?auth=` redirect flags; `GET /api/auth/session` shape.
5. Port API tests: `app.test.ts` (14), `managedRoles.test.ts` (3), `oauth.test.ts` (4),
   `session.test.ts` (6), `contracts/index.test.ts` (2) to `#[laravel::test]` with stub Discord/
   DB sources.
6. Confirm the 503 "data source is not configured" branches still exist and are tested, or
   document their removal if config now makes them unreachable.

Exit criteria: all API fixtures pass; route catalog parity passes; CORS preflight verified;
session/OAuth contract tests pass; no handler imports `legacy/`.

### Phase 5 — Discord Bot (Gateway, Slash Commands, Role Service, Cleanup)

Tasks:

1. Port the domain layer (`domain/{errors,permissions,boost_eligibility,role_guards}.rs`) with
   the exact messages and bounds; port `services/disclosure.rs` and the greeting texts as fixtures.
2. Port the role service (`services/booster_role_service.rs`), store
   (`services/booster_role_store.rs`), Discord role adapter (`discord/role_repository.rs`) and
   cleanup (`services/boost_cleanup.rs`) with the exact behavior: claim ordering, rollback,
   icon validation (`image/*`, ≤ 512000), anchor = `min(anchor role, bot highest)`, already-absent
   delete = success, update on missing role → `Discord role not found`, cleanup conditions and
   the delete-by-`role_id` fix for unreadable rows (with test), retention clamp.
3. Implement the Discord gateway in `src/discord/mod.rs` with serenity 0.12: intents
   `GUILDS | GUILD_MEMBERS`; a guarded `EventHandler` (a handler error logs, never kills the
   gateway); `guild_member_update` greeting + boost-loss removal; `interaction_create` dispatch
   to `discord/interaction.rs`.
4. Port the `/booster-role` command definition with the exact JSON from
   `tests/fixtures/slash-command.json`; register per guild with
   `PUT /applications/{clientId}/guilds/{guildId}/commands` (serenity HTTP); retry transient
   network failures (5 attempts, backoff `min(1000·2^(n-1), 15000)` ms).
5. Port interaction handling: defer `claim`/`icon`; reply strings; ephemeral `privacy`/`mydata`;
   `admin-delete` requires `Administrator`; error mapping (`Missing Permissions`, `Failed
   query`/`insert`, domain errors, zod-equivalent validation, `Command failed`); delivery rules
   (`editReply` when deferred, ephemeral `followUp` when replied, `reply` otherwise) and the
   delivery-failure swallow.
6. Port the encryption backfill as `booster-role:encrypt-user-ids` (idempotent, read-before-write,
   fails loudly if any `user_id_hash` is missing, recreates the unique index) and run it in the
   `discord:gateway` bootstrap before connecting (matching today's boot order), with transient
   retry. The deploy also runs `migrate --force` before restart.
7. Implement `console/discord_gateway.rs` (`discord:gateway`): load config, run backfill, register
   commands, login with retry (5 attempts, fresh client per attempt, transient-only errors),
   start the cleanup interval on ready (immediate run + every `BOOST_CLEANUP_INTERVAL_MS`), and
   exit non-zero on fatal boot error so systemd restarts. Logging via tracing (`LOG_LEVEL`).
8. Port bot tests: `boostGreeting` (2), `guildMemberUpdate` (2), `interactionHandler` (14),
   `registerCommands` (1), `safeListener` (11 → guarded-dispatch/retry tests),
   `boostEligibility` (2), `roleGuards` (5), `boostCleanupService` (5), `boosterRoleService` (13),
   `drizzleBoosterRoleStore` (3), `fieldCipher` (8); keep fake stores/repos and in-memory tests
   (no live Discord or production DB).

Exit criteria: `cargo run -- discord:gateway` connects with a test token, registers the exact
command JSON, answers every subcommand with the exact strings (stubbed Discord), handles boost
gain/loss and cleanup sweeps, reads/writes rows compatible with the Node cipher fixture;
`cargo run -- route:list` shows the full HTTP surface; all ported tests pass; no handler imports
`legacy/`.

### Phase 6 — Deployment, CI, Release, Documentation

Tasks:

1. New root `Dockerfile` (multi-stage Rust + Vite build; runtime `debian:bookworm-slim` with
   `ca-certificates`, binary, `public/`, `resources/views`, `database/migrations`); keep a working
   CMD (migrate + `discord:gateway` like today) and document `serve` mode; fix
   `docker-compose.yml` image owner.
2. Rewrite `.github/workflows/deploy.yml`:
   - `test`: Postgres service (if DB tests need it), `npm ci`, `npm run types:check`,
     `npm run build`, Rust toolchain 1.99, `cargo fmt --check`,
     `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`;
   - `build`: `npm ci && npm run build`, `cargo build --release --locked`, package the artifact
     (`booster-role`, `public/`, `resources/views`, `database/migrations`, `deploy/*.service`);
   - `deploy`: scp artifact + `scripts/deploy-direct.sh`; verify units (`systemctl is-active
     booster-role dcbot-web`, `NRestarts`), `curl 127.0.0.1:4025/api/health`, public site checks
     (`/`, `/dashboard`, `/api/public/bots`, one legal URL).
3. Rewrite `scripts/deploy-direct.sh`: unpack artifact into `releases/<sha>`; install
   `deploy/booster-role.service` and `deploy/dcbot-web.service`; run
   `( cd "$RELEASE" && bws-exec <set> "$RELEASE/booster-role" migrate --force )` with the right
   secret set; swap `current`/`current.previous`; restart both units; health = bot unit steady
   active for 6 s + HTTP 200 from `/api/health`; rollback on failure; prune; remove the pnpm/node
   install and Vite build steps and the `deploy/bin/booster-role` wrapper.
4. Update `deploy/dcbot-web.service` (WorkingDirectory `/opt/booster-role/current`, ExecStart
   `bws-exec dcbot-web /opt/booster-role/current/booster-role`, `APP_BASE_PATH`, `APP_URL`,
   `PORT=4025`, keep hardening and `MemoryMax`) and add `deploy/booster-role.service` (same
   WorkingDirectory/ExecStart pattern with `discord:gateway`, `bws-exec booster-role`, Restart
   always, RestartSec=5). Verify the on-box `booster-role.service` env/limits match before
   replacing it.
5. Update `.github/workflows/release.yml` + `.releaserc.json` (or add a bump script): bump
   `Cargo.toml` `[package].version` + `Cargo.lock` + `package.json` in the release commit; keep
   `CHANGELOG.md`, the `booster-role` GHCR image, digest verification and `latest` promotion.
   Update `codeql.yml` / `dependabot.yml` per the Phase 0 decisions.
6. Rewrite `.env.example`, `README.md`, `CLAUDE.md`, `.github/copilot-instructions.md`,
   `.github/skills/*`, `apps/web/DESIGN.md` → `resources` docs, `PRODUCT.md`: architecture, dev
   commands, env table, deploy, ops, legal URLs, removed files/commands and any deliberate
   behavior changes (session cookie, diagnostics endpoint, delete-by-role_id fix).
7. Coordinate the Caddy change in `asepharyana/infra` (proxy all to `127.0.0.1:4025`, or serve
   `public/build` and proxy the rest); keep the old static path serving until the flip is
   verified. Remove verified-dead files (`data/booster-role.sqlite`, stale dependabot lane,
   `apps/web/dist` leftovers).

Exit criteria: CI green from a clean checkout; Docker image builds and serves `/api/health` and
the landing page; deploy workflow passes and the box units match the repo; version bump + release
tag validation work with root `Cargo.toml`; README/.env.example truthful; Caddy change merged.

### Phase 7 — Cutover and Post-Migration Cleanup

Tasks:

1. Merge the migration branch only after Phase 3–6 gates pass; deploy via the workflow and watch
   startup/health/logs/dashboard.
2. Run production smoke checks: `/api/health` body + status, `/api/public/bots`, `/up`, legal
   URLs (both bots, privacy + terms) 200, `/support` redirect, `/dashboard` sign-in → OAuth →
   dashboard with overview + roles + diagnostics, session + logout, one signed-in `/api/admin/
   overview` and `/api/admin/roles`, bot unit online in Discord, `/booster-role claim` on a test
   account (or a stubbed dry run) creating a role + row, `/booster-role mydata`/`privacy` replies,
   a boost-loss event removing the role, one cleanup sweep log, and the `encrypt-user-ids` command
   reporting zero changes on the migrated database.
3. Confirm zero remaining references to `apps/`, `packages/`, pnpm, Moon, Hono, discord.js,
   Drizzle, zod, TanStack Router/Query, `legacy/`; delete `legacy/` and any migration scaffolding.
4. Keep the previous deploy payload/release for rollback; after a stable window remove old Node
   runtime artifacts on the VPS (`/opt/booster-role/current/apps`, `node_modules`, `tsx`,
   `drizzle-kit`), and document the final architecture in README.

Exit criteria: production confirmed healthy on Laravel Rust; rollback window passed; docs match
the tree; no dead migration scaffolding remains.

---


#### Phase 7 — status (2026-12-20)

Done: the app PRs #22 and #26 are merged to `main`; the infra Caddy PRs
(MythEclipse/infra #4 and #5) route every `dcbot.asepharyana.my.id` path to the Rust
app on `127.0.0.1:4025` and dropped the transitional static-SPA handle; the deploy
workflow ran `migrate --force`, swapped `/opt/booster-role/current`, restarted both
units and verified the services and the public site. Production evidence: bot journal
shows `Encryption migration complete encrypted=0 skipped=6 failed=0` (the six existing
rows decrypt with the bot's key), `Guild commands registered` and `Discord client
ready`; the public site answers 200 for `/`, `/dashboard`, all four legal documents,
`/api/health`, `/api/public/bots`, `/up`, 302 for `/support` → `/#help`, 401 for
`/api/auth/session` and 404 for an unknown page and an unknown `/api/*` path.

Remaining operator-side items (cannot be done from the repository): a manual
signed-in OAuth walkthrough in a browser and `/booster-role claim` with a real
boosting account; removing the old Node runtime artifacts from the VPS release
directories (`KEEP_RELEASES` prunes them automatically over the next deploys).
## 8. Endpoint / Surface Migration Checklist

Capture the canonical list in Phase 0 from `apps/api/src/app.ts` and `apps/web/src/router.tsx`.
Track each item in the PR/plan; every route must have:

- [x] route mounted in `src/routes/api.rs` or `src/routes/web.rs` with the same method/path;
- [x] handler in `src/http/handlers/` with framework input/validation;
- [x] legacy status code + body + headers verified by test/fixture;
- [x] error paths verified (401, 502, 503, OAuth `?auth=` flags, 404 page);
- [x] documented in `routes/catalog.rs` (and the parity test passes).

HTTP routes:

- [x] `GET /api/health` → `{"ok":true,"service":"booster-role-api"}`
- [x] `GET /api/public/bots` → `{"bots":[…]}` (2 entries)
- [x] `GET /api/auth/discord` → 302 authorize URL + state cookie + `no-store`
- [x] `GET /api/auth/discord/callback` → session cookie + redirect `/dashboard` (or `?auth=state|denied|error`)
- [x] `GET /api/auth/session` → 200 `{user, expiresAt}` / 401 `{"error":"Not signed in"}`
- [x] `POST /api/auth/logout` → 204 + clear cookie
- [x] `GET /api/admin/overview` → 200 `{overview, user}` / 401 / 502 / 503
- [x] `GET /api/admin/roles` → 200 `{reviews, user}` / 401 / 502 / 503
- [x] `POST /api/admin/diagnostics` (new, additive) → 200 `VerificationResult` / 401
- [x] `OPTIONS /api/*` CORS preflight + `Access-Control-*` headers
- [x] framework `/up` health route
- [x] unknown `/api/*` → 404 envelope

Web routes (Inertia):

- [x] `/` landing (hero, products, help/privacy/terms section with `#help`, CTA)
- [x] `/dashboard` (session, sign-in, sign-out, overview, role safety, diagnostics)
- [x] `/apps/booster-role/privacy` and `/apps/booster-role/terms`
- [x] `/apps/gmw/privacy` and `/apps/gmw/terms`
- [x] `/apps/{unknown}/privacy|terms` → not-found document
- [x] `/support`, `/privacy`, `/terms` → redirect `/#help`
- [x] `*` → 404 page
- [x] static assets (`public/build/*`) served with the correct content types

Discord surface:

- [x] `/booster-role` command registered with the exact fixture JSON (name, description, 8
      subcommands, option names/descriptions/required flags)
- [x] `claim` (defer, `Booster role created: <@&id>`, rollback on failure)
- [x] `rename` (`Booster role renamed.`)
- [x] `recolor` (`Booster role color updated.`)
- [x] `icon` (defer, `Booster role icon updated.`, image/* + ≤512000 bytes)
- [x] `delete` (`Booster role deleted.`)
- [x] `admin-delete` (Administrator required, `Booster role deleted by admin.`)
- [x] `privacy` (ephemeral, exact privacy message)
- [x] `mydata` (ephemeral, exact message with/without record)
- [x] `guildMemberUpdate` boost gain → greeting (5 variants) to `BOOSTER_GREETING_CHANNEL_ID`
- [x] `guildMemberUpdate` boost loss → role + record removed
- [x] periodic cleanup: unreadable record, left member, lost eligibility, retention expiry
- [x] `encrypt-user-ids` backfill idempotent on a migrated database

Process modes / console commands:

- [x] `booster-role` (default `run()`) → HTTP + Inertia on `PORT` (4025)
- [x] `booster-role discord:gateway` → bot process
- [x] `booster-role migrate --force` → migrations
- [x] `booster-role booster-role:encrypt-user-ids` → idempotent backfill

---

## 9. Testing Strategy

Port every existing suite to the framework test harness (`#[laravel::test]` with
`src/testing.rs`, `for_testing(env!("CARGO_MANIFEST_DIR"))`, `APP_ENV=testing`,
`CACHE_STORE=memory`, `SESSION_DRIVER=memory`, `OTEL_SDK_DISABLED=true`); keep fixture files and
exact assertions.

| Existing suite (count) | Target |
| --- | --- |
| `boostGreeting.test.ts` (2) | Rust unit test in `src/discord/events/boost_greeting.rs`; 5 variants from fixture |
| `guildMemberUpdate.test.ts` (2) | Rust unit test in `src/discord/events/guild_member_update.rs` with fake service |
| `interactionHandler.test.ts` (14) | Rust tests in `src/discord/interaction.rs` with a fake interaction + fake service; all reply/error/delivery paths |
| `registerCommands.test.ts` (1) | Rust test asserting the PUT route and exact command JSON fixture |
| `safeListener.test.ts` (11) | Rust tests for guarded dispatch, error reporting, retry classification, fatal-boot exit |
| `boostEligibility.test.ts` (2) | `src/domain/boost_eligibility.rs` |
| `roleGuards.test.ts` (5) | `src/domain/role_guards.rs` |
| `boostCleanupService.test.ts` (5) | `src/services/boost_cleanup.rs` with fake guild/member/role/store; add unreadable-row delete-by-role_id test |
| `boosterRoleService.test.ts` (13) | `src/services/booster_role_service.rs` with fakes (rollback, ownership, icon limits, gradient colors) |
| `drizzleBoosterRoleStore.test.ts` (3) | `src/services/booster_role_store.rs` with Postgres (or a fake store) — ciphertext never plaintext, per-guild hash scoping, metadata updates |
| `fieldCipher.test.ts` (8) | `src/services/field_cipher.rs` + `tests/fixtures/ciphertext-v1.json` (Node-produced ciphertext decrypts; round-trip; wrong guild/key/tamper rejected; `is_encrypted`) |
| `app.test.ts` (14) | `#[laravel::test]` HTTP tests in `tests/` with stub Discord/DB sources: bots list, OAuth flow, state mismatch, session issue/refusal, Discord error, 401/502/503, overview/roles |
| `managedRoles.test.ts` (3) | `src/services/managed_roles.rs` tests |
| `oauth.test.ts` (4) | `src/services/oauth.rs` tests (authorize URL, permission bits, guild selection) |
| `session.test.ts` (6) | `src/services/session.rs` or framework session tests (round-trip, wrong secret, tamper, expiry, malformed) |
| `packages/contracts/src/index.test.ts` (2) | `src/domain/verification.rs` tests (valid cosmetic role; elevated permissions + unsafe position rejected) |

Where the tests actually live: the pure-logic suites are integration tests in `tests/`
(`domain.rs`, `field_cipher.rs`, `booster_role_service.rs`, `boost_cleanup.rs`,
`interaction.rs`, `commands.rs`, `session.rs`, `oauth.rs`, `legal.rs`, `routes.rs`,
`store.rs`) so they exercise the library through its public surface; the HTTP and
store suites are `tests/api.rs`, `tests/pages.rs` and `tests/store.rs`. Fakes live in
`tests/common/mod.rs`. The route inventory parity test (`tests/routes.rs`) runs
`route:list --json` and compares it with `src/routes/catalog.rs`. `tests/legal.rs`
reads the legal components directly, since they are rendered in the browser.

Additional required tests:

- route inventory snapshot: every mounted route appears in `routes/catalog.rs` once; no phantom
  entries;
- config compatibility: legacy env vars produce the expected typed config values (PORT 4025,
  retention clamp 29/30, defaults for eligibility role, privacy/terms/contact URLs, cleanup
  interval 300000, `PUBLIC_BASE_URL` trailing-slash strip, `LOG_LEVEL`);
- error mapping and envelopes for 400/401/403/404/502/503 and the exact error strings;
- CORS preflight with the chosen policy;
- migration parity: apply migrations to fresh Postgres and compare table/column/index shape with
  the Drizzle baseline; `migrate` works standalone; backfill command idempotent;
- cipher parity: Node-produced ciphertext decrypts, Rust ciphertext has the `v1:` format and
  blind index matches the fixture;
- slash-command JSON byte parity and greeting/disclosure text snapshots;
- legal page text snapshots (headings, updated dates, contact email) for both bots;
- diagnostics endpoint returns the same verdicts as the contract tests;
- session cookie contract (name, flags, TTL) or the documented invalidation;
- Docker build and `docker run` serve `/api/health` + `/`;
- graceful shutdown stops the gateway and the HTTP server cleanly.

Gate commands (run before every merge/phase completion):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cargo run -- route:list
npm ci && npm run types:check && npm run build
```

Also keep documented manual/live commands (real Discord test guild, live Postgres migration
check). Do not claim completion from compilation alone; include actual command output in the
report.

---

## 10. Risks and Open Questions (resolve in Phase 0)

1. **Process topology and BWS secret isolation**: the bot (`booster-role` set) and the web
   (`dcbot-web` set) read different BWS sets on purpose. Default decision: one binary, two units
   (`discord:gateway` vs serve). Merging into one process (GMW-style) requires one merged secret
   set and couples gateway outages to the dashboard; do not do it without explicit operator
   approval.
2. **Session/cookie migration**: the existing `dcbot_session` is a stateless HMAC cookie, not a
   framework session. Decide whether the framework session driver replaces it (existing sessions
   invalidated; document) or a small middleware keeps the exact cookie format (existing sessions
   survive; framework session unused for this). The OAuth state cookie (`dcbot_oauth_state`,
   600 s) must keep working across the redirect; the callback path
   `/api/auth/discord/callback` is registered in the Discord Developer Portal and must not change.
3. **Discord OAuth details**: `scope=identify guilds`, `prompt=none`, permission bits
   `ADMINISTRATOR=0x8` / `MANAGE_GUILD=0x20`, redirect flags `?auth=state|denied|error`, and the
   login-time guild-manager decision carried for the session lifetime (no per-request re-check).
   Preserve exactly; the callback URL must stay `https://dcbot.asepharyana.my.id/api/auth/discord/callback`.
4. **Encryption/data compatibility**: `BOOSTER_ENCRYPTION_KEY` derives the AES key with Node
   `scryptSync(secret, "mytheclipse.booster-role.user-id", 32)` (N=16384, r=8, p=1) and is used
   directly as the HMAC key for `user_id_hash`; ciphertext format is
   `v1:<iv b64>:<tag b64>:<ciphertext b64>` with AAD = guild id. The Rust port must reproduce the
   derivation and format byte-compatibly (fixture test), and the backfill must run before the bot
   connects (boot order) or in the deploy. Existing production rows must decrypt.
5. **Cleanup defect for unreadable rows**: `delete(guildId, "")` hashes the empty id and does not
   match the row; fix deliberately with delete-by-`role_id` (and test) or keep behavior — decide
   and record.
6. **Discord bot lifecycle (serenity vs discord.js)**: intents `Guilds + GuildMembers` (Server
   Members privileged); gateway reconnect is serenity's job, but login retry (5 attempts, fresh
   client, transient-only), boot failure → non-zero exit, handler isolation (no panic kills the
   gateway), and the slash-command registration JSON/route must be preserved and tested. Command
   option descriptions are user-visible and part of the fixture.
7. **Framework beta drift**: `laravel-rust 0.4.x` is pre-1.0; pin the version, read bundled
   `docs/`, re-verify signatures before each phase, and do not copy reference-app code written
   for `0.3` without checking `docs/upgrade.md`.
8. **TrustHosts / route ordering / static assets**: framework defaults can reject loopback health
   checks or shadow static routes with the Inertia catch-all; configure `APP_URL`, `trust_hosts`
   (`dcbot.asepharyana.my.id`, `127.0.0.1`, `localhost`), `trust_proxies`, and register
   `/api/*`, `/up`, `/api/health` before the web catch-all. Test with the exact Host the deploy
   and Caddy send.
9. **Inertia vs the SPA**: TanStack Router paths, hash redirects (`/#help`), the 404 page, the
   pre-paint theme/locale script and the `RoleDiagnostics` playground (client-side
   `verifyBoosterRole` today) change shape. The diagnostics playground must call a server
   endpoint so the rules stay single-source in `domain/verification.rs`; legal pages must keep
   returning 200 at the exact Discord-verification URLs.
10. **Caddy lives in another repo**: `asepharyana/infra` serves the static SPA and proxies
    `/api/*`. Moving to Inertia requires a Caddy change (proxy all to `127.0.0.1:4025` or serve
    `public/build` and proxy the rest). Coordinate in Phase 6/7; keep the static path until the
    flip is verified.
11. **Deploy artifact and VPS toolchain**: today the VPS runs `pnpm install` + Vite build; the
    target builds the artifact on CI and ships binary + `public/` + `resources/views` +
    `database/migrations` + units. Verify the release binary's dynamic links (`ldd`) against the
    VPS glibc; keep `current.previous` rollback and the health checks; migrations run under the
    right `bws-exec` set and working directory (the framework reads `.env` from cwd).
12. **Release versioning**: `@semantic-release/npm` bumps `package.json` only; the release must
    also bump `Cargo.toml` `[package].version` and `Cargo.lock` (add an exec/prepare step or a
    bump script like TeleUploader's) so the binary version, tag and image tag agree. Keep the
    `booster-role` image in `.github/docker-images.json`; fix the compose image owner mismatch.
13. **CodeQL / Dependabot**: CodeQL has no Rust support; keep the `javascript-typescript` lane
    for `resources/js` or drop it per the ops template. Dependabot needs the npm lane at `/`
    (still used by `resources/js`) and the cargo lane at `/`; remove the stale `/apps/tauri` lane
    with the template sync.
14. **Runtime resources and `APP_BASE_PATH`**: Inertia views, `public/build`, fonts, migrations
    and legal content are runtime files; the deploy must ship them and set `APP_BASE_PATH` (or use
    embedded templates where safe). Verify no 404/500 after deploy.
15. **Docker container behavior**: today the image runs only the bot (`db:migrate; dev`); the new
    image must keep a working default command and document `serve` mode.
16. **Data files**: `data/booster-role.sqlite` is tracked and unreferenced — delete after audit.

---

## 11. Operating Rules for Implementation Agents

1. Inspect before editing; read the pinned crate's `docs/` for every framework API you touch.
2. Work in small vertical slices; keep the branch compiling and its tests passing after each
   slice. Do not start the next feature group while the previous group's gate is red.
3. Never invent framework APIs or imports; verify against the installed crate and reference
   repos (`TeleUploader`, `GitFerrum`, `GMW`).
4. Preserve public behavior first; cleanup/refactors second.
5. Keep domain rules (role guards, verification, cipher, disclosure, greetings) intact unless a
   compile-boundary change requires a minimal adapter; do not "improve" policy during this
   migration. The one deliberate fix (delete-by-`role_id` for unreadable cleanup rows) must be
   recorded and tested.
6. Update this plan's checklists/notes when a phase decision is made (especially Phase 0
   decisions); keep documentation truthful.
7. Report exactly: what changed, files/modules, commands run, pass/fail results, known
   limitations, next task. No completion claims without executed evidence.

---

## 12. Definition of Done

The migration is done only when:

- one root Cargo package with `[lib] name = "app"` and one binary (`booster-role`) exists;
  `apps/`, `packages/`, pnpm workspace, Moon and `legacy/` are gone;
- `laravel-rust` owns application startup, routing, config, middleware, database, migrations,
  console commands, logging and test harness; no Hono, discord.js, Drizzle, zod, TanStack
  Router/Query, Node runtime or custom framework bootstrap code remains;
- every HTTP route, web page, legal URL, slash-command subcommand, Discord event/cleanup behavior
  and the encryption backfill are preserved and verified by tests + running smoke checks;
- the `booster_roles` schema and ciphertext format are byte-compatible with production rows;
- the two units (`booster-role` gateway mode, `dcbot-web` serve mode) keep their names, BWS sets
  and health checks;
- CI gates, Docker build, artifact deploy, systemd units, version bump and release validation
  pass;
- README/docs/.env.example describe the actual Laravel Rust single-crate project;
- no known regression, hidden fallback, or unverified framework assumption remains.

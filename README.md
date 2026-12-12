# MythEclipse Bot Collections

Kumpulan bot Discord buatan MythEclipse dalam satu monorepo. Setiap bot punya
paket sendiri di `apps/`, sementara web dashboard, API, dan kontrak bersama
(`packages/contracts`) dipakai bersama supaya aturan tidak diduplikasi.

- Situs: <https://dcbot.asepharyana.my.id>
- Dashboard: login Discord, hanya terbuka untuk admin server yang bot-nya aktif

## Bots

| Bot | Paket | Status |
|---|---|---|
| Booster Role | `apps/booster-role` | live — role kosmetik untuk member yang boost |
| Nous (GMW) | repo terpisah (`GMW`, dashboard <https://gmw.asepharyana.my.id>) | live — moderasi otomatis berbasis AI (hapus pesan melanggar, anti-bypass multi-pesan, reset nickname ofensif) |
| Community Guard | — | coming soon, belum ada kode |

Bagian teknis di bawah ini menjelaskan bot Booster Role, bot pertama di koleksi
ini.

## Tech stack

- Node.js 24 + TypeScript
- discord.js
- PostgreSQL via Drizzle ORM
- Node.js test runner (`node:test`) dengan `expect`
- pnpm + Moonrepo workspace dengan web React berbasis TanStack Router,
  TanStack Query, Vite, dan Tailwind CSS v4

## Booster Role bot

### Prasyarat

- Node.js 24 dan pnpm terinstall
- Bot Discord dengan token dari Developer Portal
- Test guild/server Discord
- Bot punya permission `Manage Roles`
- Posisi role bot harus lebih tinggi dari role custom yang akan dibuat

### Setup

```bash
pnpm install
cp .env.example .env
```

Isi `.env`:

```env
DISCORD_TOKEN=token_bot_discord
DISCORD_CLIENT_ID=client_id_aplikasi_discord
DISCORD_GUILD_ID=id_server_discord
DATABASE_URL=postgresql://asephs:***@100.121.180.82:6432/boost
BOOSTER_ROLE_ANCHOR_ROLE_ID=id_role_pembatas_opsional
BOOSTER_ELIGIBILITY_ROLE_ID=1206431347925852162
LOG_LEVEL=info
```

`BOOSTER_ROLE_ANCHOR_ROLE_ID` dipakai sebagai batas posisi role. Role booster custom harus berada di bawah role ini agar tetap kosmetik dan tidak menyentuh role staff/admin.

### Database

Generate dan jalankan migration setelah schema siap:

```bash
pnpm run db:generate
pnpm run db:migrate
```

Pastikan `DATABASE_URL` mengarah ke database PostgreSQL external (pool PgBouncer imrnes `100.121.180.82:6432`) sebelum menjalankan migration.

### Menjalankan bot

```bash
pnpm run dev
```

## Web app (landing page + dashboard)

Workspace ini menyediakan web platform React untuk landing page publik, katalog
bot, public server lookup, dan dashboard admin server. Routing memakai TanStack
Router, data fetching/cache memakai TanStack Query, dan style pipeline
menggunakan Tailwind CSS v4 melalui Vite.

Dashboard login memakai **Discord OAuth** (`identify guilds`). Session hanya
diberikan kalau akun itu punya izin Administrator/Manage Server di guild
`DISCORD_GUILD_ID`; cookie session ditandatangani HMAC dan HttpOnly. Data
overview diambil live: nama/member/booster dari Discord, jumlah managed role dari
tabel `booster_roles`.

Kontrak verifikasi dan tenant dibagikan melalui `packages/contracts`, sehingga
aturan yang dipakai web tidak dibuat ulang secara terpisah dari bot. Dashboard
menjalankan panel **role safety** yang memanggil `verifyBoosterRole` dari paket
itu, jadi hasil di web selalu sama dengan aturan yang dipakai bot.

```bash
pnpm run web:dev
pnpm run web:build
pnpm run api:dev
```

API client memakai base URL same-origin secara default, jadi production tidak
butuh build-time URL: Caddy menyajikan SPA dan mem-proxy `/api` ke service yang
sama. Di dev, Vite mem-proxy `/api` ke `http://127.0.0.1:8787`; isi
`VITE_API_URL` kalau API berjalan di port lain.

### Production

- URL: <https://dcbot.asepharyana.my.id>
- Redirect URI OAuth yang harus terdaftar di Discord Developer Portal:
  `https://dcbot.asepharyana.my.id/api/auth/discord/callback`
- Secret set `dcbot_web_*` di BWS: `DISCORD_CLIENT_ID`, `DISCORD_CLIENT_SECRET`,
  `DISCORD_GUILD_ID`, `DISCORD_TOKEN`, `DATABASE_URL`, `PUBLIC_BASE_URL`,
  `SESSION_SECRET` (dibaca lewat `bws-exec dcbot-web`)
- Static SPA: `/opt/booster-role/current/apps/web/dist` (dilayani Caddy)
- API: unit `dcbot-web` di `127.0.0.1:4025`, route `/api/*` lewat Caddy
- Rute Caddy adalah source of truth di repo `asepharyana/infra`
  (`infra/caddy/Caddyfile.prod`)

### Discord app directory / verification

Link yang dipakai saat mengisi form verifikasi Discord (satu pasang URL per bot,
bukan per situs):

| Field | URL |
|---|---|
| Privacy policy (Booster Role) | <https://dcbot.asepharyana.my.id/apps/booster-role/privacy> |
| Terms of service (Booster Role) | <https://dcbot.asepharyana.my.id/apps/booster-role/terms> |
| Privacy policy (Nous / GMW) | <https://dcbot.asepharyana.my.id/apps/gmw/privacy> |
| Terms of service (Nous / GMW) | <https://dcbot.asepharyana.my.id/apps/gmw/terms> |
| Support | <https://dcbot.asepharyana.my.id/support> |
| Install link (Booster Role) | `https://discord.com/oauth2/authorize?client_id=1504869409687076864&permissions=268435456&integration_type=0&scope=bot+applications.commands` |
| Install link (Nous / GMW) | `https://discord.com/oauth2/authorize?client_id=1581172491869757542&permissions=134292480&integration_type=0&scope=bot` |

`permissions=268435456` adalah **Manage Roles** saja (Booster Role).
`permissions=134292480` adalah **View Channels**, **Read Message History**, **Manage Messages**, dan **Manage Nicknames** (Nous / GMW).

#### Cara Verifikasi Discord & Pengajuan Privileged Intents (Nous / GMW)

1. **General Information** (Discord Developer Portal → *General Information*):
   - **Terms of Service URL**: `https://dcbot.asepharyana.my.id/apps/gmw/terms`
   - **Privacy Policy URL**: `https://dcbot.asepharyana.my.id/apps/gmw/privacy`
   - **App Description**: `Automated AI moderation bot that monitors non-NSFW channels for rule violations, split-message bypasses, and offensive nicknames.`
2. **Privileged Gateway Intents** (Discord Developer Portal → *Bot → Privileged Gateway Intents*):
   - **Message Content Intent** (`YES`):
     > *Justification*: Nous (GMW) provides real-time automated AI content moderation for Discord servers. It requires `MESSAGE_CONTENT` to inspect message text, edits, embeds, stickers, and attachment metadata in monitored non-NSFW channels so it can detect hate speech, harassment, scams/phishing, gambling promotions, and multi-message/split-message evasion attempts, and automatically delete violating messages. Data is retained for 30 days for moderation audit logs; only anonymized, PII-scrubbed moderation examples may be used to fine-tune our private internal moderation classifier, and data is never sold or used for ads or public/general-purpose AI training.
   - **Server Members Intent** (`YES`):
     > *Justification*: Nous (GMW) requires `GUILD_MEMBERS` to read member display names/nicknames and role IDs in order to detect offensive nicknames, respect configured staff exempt roles, and automatically reset violating nicknames.
   - **Presence Intent** (`NO`): Tetap nonaktif.
3. **OAuth2 & Role Hierarchy**:
   - Gunakan install link dengan `permissions=134292480` (`scope=bot`).
   - Pastikan posisi role **Nous** di *Server Settings → Roles* berada **di atas** role member biasa agar `Manage Nicknames` tidak terkena `50013 Missing Permissions`.
4. **Checklist Sebelum Submit Verifikasi**:
   - Pastikan `https://dcbot.asepharyana.my.id/apps/gmw/privacy` dan `/apps/gmw/terms` dapat diakses publik (`200 OK`).
   - Pastikan dashboard `https://gmw.asepharyana.my.id` aktif dan bot `Nous` online di server target.

Halaman legal disimpan di `apps/web/src/legal/`: satu modul konten per bot plus
satu entri di `legal/index.ts`. Route-nya `/apps/$slug/privacy` dan
`/apps/$slug/terms`, jadi menambah bot baru cukup menambah modul + entri registry
(tanpa route baru). `/privacy` dan `/terms` adalah index koleksi yang menautkan
tiap bot. Kontak publik ada di satu konstanta (`legal/types.ts`).

Intent yang diminta bot hanya `Guilds` + `Server Members`; **Presence** dan
**Message Content** sengaja tidak diminta. Kalau suatu saat intent baru dipakai,
update dulu tabel intent di modul legal bot tersebut — halaman itu yang dibaca
reviewer Discord sebagai rujukan pemakaian data.

`scripts/deploy-direct.sh` membangun SPA di dalam release dir, lalu men-swap
`current` sehingga kode dan aset statis berganti (dan rollback) bersamaan. Wrapper
`deploy/bin/booster-role` dan unit `deploy/dcbot-web.service` ikut di-install dari
release yang sedang di-deploy karena keduanya terikat ke layout workspace.

## Multi-tenant platform

The workspace now contains:

- `apps/api` - Hono backend with tenant-scoped public and admin endpoints.
- `apps/web` - public landing page and server-admin dashboard.
- `packages/contracts` - shared verification and tenant types.
- `apps/booster-role` - Discord worker that remains isolated from other tenants.
- Moonrepo configuration lives in `.moon/workspace.yml` and each workspace
  package's `moon.yml`; use `moon run :typecheck` for task orchestration.

Run the API and web in separate terminals:

```bash
pnpm run api:dev
pnpm run web:dev
```

The dashboard authenticates with Discord OAuth and only opens for accounts that
can manage the configured guild. The public server lookup still reads the demo
store in `apps/api/src/tenantStore.ts`; the dashboard does not use it.

Saat startup, bot otomatis register slash command ke guild dari `DISCORD_GUILD_ID`, lalu menangani interaction command. Pastikan bot di-invite dengan scope `applications.commands`.

## Testing

```bash
pnpm test
pnpm --filter @mytheclipse/booster-role test src/domain/roleGuards.test.ts
pnpm run typecheck
pnpm run typecheck:all
pnpm run lint
```

## Keamanan role (Booster Role)

Bot ini dirancang supaya aman dari abuse:

- User tidak bisa claim role Discord yang sudah ada.
- Claim selalu membuat role baru yang dikelola bot.
- Rename, recolor, dan delete hanya berlaku untuk role yang tercatat di database sebagai milik user tersebut.
- Role custom dibuat dengan permission kosong.
- Icon/logo role opsional hanya bisa dipasang ke role bot-managed milik user tersebut.
- Attachment icon harus berupa image dan dibatasi ukuran agar tidak disalahgunakan.
- Permission berbahaya seperti `Administrator`, `ManageRoles`, `ManageChannels`, `BanMembers`, `KickMembers`, `MentionEveryone`, `ManageGuild`, dan `ManageWebhooks` ditolak.
- Jika user tidak punya role booster eligibility dari `BOOSTER_ELIGIBILITY_ROLE_ID`, claim ditolak.

## Slash command target (Booster Role)

Command utama yang disiapkan:

- `/booster-role claim name color icon` - claim role custom baru, dengan icon opsional.
- `/booster-role rename name` - rename role milik sendiri.
- `/booster-role recolor color` - ubah warna role milik sendiri.
- `/booster-role icon image` - pasang atau ganti logo/icon role milik sendiri.
- `/booster-role delete` - hapus role milik sendiri.
- `/booster-role admin-delete user` - admin dengan permission `Administrator` bisa hapus role custom user lain. User target bisa claim lagi jika masih eligible.

## Catatan eligibility boost (Booster Role)

Untuk sekarang, user eligible jika punya role dari `BOOSTER_ELIGIBILITY_ROLE_ID`. Jika role ini hilang dari user, role bot-managed miliknya akan dihapus lewat event `guildMemberUpdate`.

## Releases and container images

Every push to `main` is analysed by [semantic-release](https://semantic-release.gitbook.io/).
The commit prefix decides the version bump — nobody types a version number:

| Commit | Result |
|---|---|
| `feat(scope): …` | minor bump |
| `fix(scope): …` | patch bump |
| `BREAKING CHANGE:` in the footer | major bump |
| `chore`, `ci`, `docs`, `refactor`, `test`, `build` | patch bump, or no release at all |

A release publishes a tag, a GitHub Release and the changelog. The same workflow
then builds and pushes one container image per service to GHCR at exactly that
version, so an image tag always matches a git tag:

This repo publishes 1 image(s):

| Package | Image |
|---|---|
| `booster-role` | `ghcr.io/asepharyana/Booster-role:booster-role:<version>` |


Pull one without touching the registry UI:

```bash
docker pull ghcr.io/asepharyana/<repo>:<service>:<version>
```

### Adding or removing an image

Do not edit `.github/workflows/release.yml` to change which images are built.
The list lives in `.github/docker-images.json`:

```json
{ "images": [
  { "package": "<service>", "context": ".", "file": "Dockerfile" }
] }
```

- `package` becomes the GHCR path component, so it must be lowercase
  `[a-z0-9._-]`. It does not have to match the repo name.
- `context` is the build context directory, `file` the Dockerfile within it.
- `build_args` is an object of `KEY=value` pairs; the pipeline flattens it before
  the matrix, so both the object and a pre-joined `"A=1\nB=2"` string work.
- `"enabled": false` keeps an entry documented but skips building it. **An empty
  or fully disabled list fails the run** rather than publishing nothing.

Every enabled entry must have a `Dockerfile` **and** a `.dockerignore` in its
context, and both must be tracked by git — CI cannot see an untracked file, and a
missing `.dockerignore` silently ships `node_modules/` and `.git` inside the image.

`latest` tracks the newest stable release. Prereleases (`1.2.0-rc.1`) are
tagged but never promote `latest`.

### If a release fails

Check the run, then fix forward with a normal commit — do not re-tag by hand:

```bash
gh run list --workflow=release.yml --limit 5
gh run view <run-id> --log-failed
```

A run that only built images and published no tag is normal for a `chore` push:
there was nothing to release, so no version was derived and no image was tagged.
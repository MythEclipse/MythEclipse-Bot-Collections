# Changelog

From v1.10.0 the version is decided locally by `scripts/bump-version.mjs` in the lefthook
`pre-push` hook and this file is maintained by hand from the commit history. Entries up to
v1.9.4 were written by semantic-release.

## [Unreleased]

### Features

* **ci:** unified pipeline — `ci.yml` runs on PRs and pushes to `main`; `release.yml` builds the frontend once, builds each static musl binary once per architecture (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`), attaches `booster-role-linux-<arch>.tar.gz` to the GitHub Release and publishes a multi-arch GHCR image from those prebuilt binaries; `deploy.yml` builds a musl binary, uploads it as a workflow artifact and has the VPS pull it by run id.
* **docker:** `Dockerfile` is a single-stage `alpine:3.21` runtime that copies the prebuilt musl binary (`${TARGETARCH}/booster-role`), adds `ca-certificates`, runs as the non-root `booster-role` user and exposes a `HEALTHCHECK` on `/up`; the image is built for `linux/amd64` and `linux/arm64` via buildx with no Rust or Node toolchain inside Docker.

### Bug Fixes

* **ci:** `vp fmt` ignores `.github/**` so synced workflow files no longer fail `npm run check` (`74470df`).
* **deps:** `minimatch` is overridden to 11.0.21, clearing GHSA-c859-jr93-m5j4; Dependabot lanes are rendered from the manifests the repo has (`fce9b7e`).

## [1.10.0] — 2026-12-20

### Features

* **migration:** the pnpm/moon monorepo (`apps/api`, `apps/booster-role`, `apps/web`,
  `packages/contracts`) is replaced by one Laravel for Rust crate: the Discord gateway,
  the `/api/*` endpoints and the Inertia + React pages (landing, dashboard, per-bot legal
  documents) are served by the same binary. The ciphertext format, blind index, cookies,
  OAuth flow, slash commands, greeting, cleanup and role-safety rules are unchanged; the
  legacy 90 tests have Rust equivalents (119 tests, plus route-inventory and legal-text
  snapshots).
* **release:** hook-driven semver — `lefthook` `pre-push` runs `scripts/bump-version.mjs`,
  which bumps `package.json`, `package-lock.json`, `Cargo.toml` and `Cargo.lock`, commits
  the bump and creates the `vX.Y.Z` tag; `release.yml` is tag-triggered and validates the
  tag against the manifests. semantic-release and `.releaserc.json` are removed.

### Bug Fixes

* **web:** the web middleware group runs without `EncryptCookies`, `StartSession` and
  `PreventRequestForgery`; the dashboard authenticates with its own stateless cookie, so
  no `APP_KEY` and no sessions table are needed.

## [1.9.4](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.9.3...v1.9.4) (2026-12-20)

## [1.9.3](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.9.2...v1.9.3) (2026-12-18)

## [1.9.2](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.9.1...v1.9.2) (2026-12-12)

## [1.9.1](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.9.0...v1.9.1) (2026-12-12)

# [1.9.0](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.8...v1.9.0) (2026-12-12)


### Features

* **legal:** add Nous (GMW) privacy policy, terms, catalog, and verification guide ([17dafaf](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/17dafaffe1c4a786ea522b0bb5d070cefd187779))

## [1.8.8](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.7...v1.8.8) (2026-11-17)


### Bug Fixes

* **deps:** bump esbuild to 0.25.0 for GHSA-67mh-4wv8-2f99 ([af5fbf7](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/af5fbf70aa69453bc7509b6be873aaf60ecf20af))

## [1.8.7](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.6...v1.8.7) (2026-11-17)


### Bug Fixes

* **deps:** bump esbuild to 0.25.0 for GHSA-67mh-4wv8-2f99 ([4d2644f](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/4d2644fd41e22b2df08f449b08431528a8b71862))

## [1.8.6](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.5...v1.8.6) (2026-11-16)


### Bug Fixes

* **deps:** bump esbuild to 0.25.0 for GHSA-67mh-4wv8-2f99 ([3668f41](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/3668f4189ea79d6ce671b0b23f44952e7de3ded0))

## [1.8.5](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.4...v1.8.5) (2026-11-12)


### Bug Fixes

* **booster-role:** stop a listener rejection from killing the bot ([4f20350](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/4f2035030ccb507f6c0768d436d347f3d60f933a))

## [1.8.4](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.3...v1.8.4) (2026-11-05)


### Bug Fixes

* **deps:** stop the auto-merge gate reading its own check run ([a6f2c56](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/a6f2c56c0dbd4def06bcf4259e4d0fb64d9407be))

## [1.8.3](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.2...v1.8.3) (2026-11-03)

## [1.8.2](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.1...v1.8.2) (2026-11-03)

## [1.8.1](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.8.0...v1.8.1) (2026-11-03)


### Bug Fixes

* **booster-role:** align disclosure tests with the existing fakes ([8416a39](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/8416a395fe9ff903c2594338f387598c0d229609))
* **booster-role:** type the fake database rows as database rows ([aac8613](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/aac8613dca5685e9a27d18663ddd770e4187ef07))

# [1.8.0](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.7.4...v1.8.0) (2026-11-03)


### Bug Fixes

* **booster-role:** correct fieldCipher import path in migration ([7e6246f](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/7e6246f70b262efd1cf1ec74b0b5db614483d591))


### Features

* **booster-role:** add /booster-role privacy and mydata disclosure commands ([7058a96](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/7058a96f5f150c779cfbcbf591fd2472dde1350e))
* **booster-role:** add AES-256-GCM field cipher for stored user ids ([d592a6f](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/d592a6ff573d7e6becb8588d440e07493ecc2e14))
* **booster-role:** add privacy and data disclosure replies ([e9afe62](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/e9afe62da94bf3f25dc2b82a9c887fab18492979))
* **booster-role:** add privacy and mydata subcommands ([c017359](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/c017359bcf1b28356819d95ca9d6d00a3e32093b))
* **booster-role:** encrypt user ids at rest with a keyed blind index for lookups ([067fef1](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/067fef14ae7ba76dc2355d84c27eaa547e0523ff))
* **booster-role:** enforce a retention ceiling during cleanup ([cd0eb96](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/cd0eb965bf30d8ec038432b2faf784899f6ab8be))
* **booster-role:** expose the data-deletion contact address ([6f5b8a7](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/6f5b8a7e6c9e800190a2835ca5109a0cf89cc72b))
* **booster-role:** migrate existing rows to encrypted user ids ([eebc95e](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/eebc95e8d5496ac74b8f23f04f57442d8a709f56))
* **booster-role:** migrate stored ids on boot and enforce retention ([9b9a0ea](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/9b9a0eab2c00db254adfca28705bed45b9397b62))
* **booster-role:** require an encryption key and expose retention + legal URLs ([85f7e69](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/85f7e6946ce5e3434c13ee555d0665874523f542))
* **booster-role:** store user_id_hash and index it instead of the ciphertext column ([94d4f8b](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/94d4f8b5a27d9bd7e5a6daafc0f1d26370de0e53))
* **booster-role:** wire encryption key and disclosure deps into handlers ([72c972e](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/72c972eacffd3aff3162841637d419109fbb9b50))

## [1.7.4](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.7.3...v1.7.4) (2026-11-03)

## [1.7.3](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.7.2...v1.7.3) (2026-11-03)


### Bug Fixes

* **booster-role:** deleteRole tolerates an already-absent role, fetchRole keeps throwing ([ead2995](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/ead2995751604bc60f8e258372373db111bf1e4d))
* **booster-role:** treat an already-deleted Discord role as success ([d9641ab](https://github.com/MythEclipse/MythEclipse-Bot-Collections/commit/d9641ab9d89787476eb0b89481f7c2d81fe4383c))

## [1.7.2](https://github.com/MythEclipse/MythEclipse-Bot-Collections/compare/v1.7.1...v1.7.2) (2026-11-01)

## [1.7.1](https://github.com/asepharyana/MythEclipse-Bot-Collections/compare/v1.7.0...v1.7.1) (2026-11-01)


### Bug Fixes

* **web:** give every block room and stop stretching lone cards ([1f76c2c](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/1f76c2c8abf945c4b295e6ed23aea1875e458b1b))

# [1.7.0](https://github.com/asepharyana/MythEclipse-Bot-Collections/compare/v1.6.4...v1.7.0) (2026-11-01)


### Features

* **web:** fold support, privacy and terms into one landing section ([454a0e9](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/454a0e9dd06b27948909aeca1c7ae79807dbdded))

## [1.6.4](https://github.com/asepharyana/MythEclipse-Bot-Collections/compare/v1.6.3...v1.6.4) (2026-11-01)


### Bug Fixes

* **web:** one-word brand and a navbar that lines up ([4274abe](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/4274abec45350d73648c48d1036bd29abf3af4a0))

## [1.6.3](https://github.com/asepharyana/MythEclipse-Bot-Collections/compare/v1.6.2...v1.6.3) (2026-11-01)


### Bug Fixes

* **web:** rewrite the Indonesian copy that read like a translation ([673f6a0](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/673f6a0043bd8c698368368e6c004b88e938da82))

## [1.6.2](https://github.com/asepharyana/MythEclipse-Bot-Collections/compare/v1.6.1...v1.6.2) (2026-11-01)


### Bug Fixes

* remove the data the site was inventing ([6d6b439](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/6d6b439a4d5949c5b1738f747a26c5e3484c3320))

## [1.6.1](https://github.com/asepharyana/MythEclipse-Bot-Collections/compare/v1.6.0...v1.6.1) (2026-11-01)


### Bug Fixes

* **web:** show the real invocation in the hero instead of an invented role ([d674fe6](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/d674fe607468aac4a85f5f64b8709ee217e91d5c))

# [1.6.0](https://github.com/asepharyana/MythEclipse-Bot-Collections/compare/v1.5.0...v1.6.0) (2026-11-01)


### Features

* **api:** review the roles the bot created against the shared contract ([2e72fc1](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/2e72fc168a03421604faf1956941710a98d6d68e))
* **web:** rebuild the site, add themes and an EN/ID switcher ([31cc5ec](https://github.com/asepharyana/MythEclipse-Bot-Collections/commit/31cc5ecc062ae4b6eb6dbd4a3382c7b62e85bbdc))

# [1.5.0](https://github.com/asepharyana/Booster-role/compare/v1.4.0...v1.5.0) (2026-11-01)


### Features

* **web:** sign the dashboard in with discord oauth ([e1a8663](https://github.com/asepharyana/Booster-role/commit/e1a8663ddad757d9b306cb1e9a7f733f6a04a7bf))

# [1.4.0](https://github.com/asepharyana/Booster-role/compare/v1.3.0...v1.4.0) (2026-11-01)


### Features

* **web:** rebrand as MythEclipse Bot Collection with per-bot legal pages ([5aa7ec0](https://github.com/asepharyana/Booster-role/commit/5aa7ec03a68f8dbd79815f15e90b6966ce8e6eb3))

# [1.3.0](https://github.com/asepharyana/Booster-role/compare/v1.2.1...v1.3.0) (2026-11-01)


### Features

* **web:** document the discord intents and data in the legal pages ([83c5b12](https://github.com/asepharyana/Booster-role/commit/83c5b12c74d52598fd93b367faaf5316c93b9308))

## [1.2.1](https://github.com/asepharyana/Booster-role/compare/v1.2.0...v1.2.1) (2026-11-01)


### Bug Fixes

* **deploy:** move the web unit to port 4025 ([97dac70](https://github.com/asepharyana/Booster-role/commit/97dac70fe842c160f083f9133328e0ea34a374ec))

# [1.2.0](https://github.com/asepharyana/Booster-role/compare/v1.1.0...v1.2.0) (2026-11-01)


### Bug Fixes

* **deploy:** run the bot from apps/bot and ship the web unit ([d5ff8d9](https://github.com/asepharyana/Booster-role/commit/d5ff8d9767788bbff2ce942cf2aebfa5b24415da))


### Features

* **web:** finish landing page and server dashboard ([1b19585](https://github.com/asepharyana/Booster-role/commit/1b19585e9df4c50fa9a0ba8e34c3bec8b0625aeb))

# [1.1.0](https://github.com/asepharyana/Booster-role/compare/v1.0.5...v1.1.0) (2026-10-31)


### Features

* **workspace:** migrate to multi-tenant monorepo platform ([a670a8e](https://github.com/asepharyana/Booster-role/commit/a670a8e1c336c4c71342f3d26f375d224b361815))

## [1.0.5](https://github.com/asepharyana/Booster-role/compare/v1.0.4...v1.0.5) (2026-10-27)

## [1.0.4](https://github.com/asepharyana/Booster-role/compare/v1.0.3...v1.0.4) (2026-10-16)


### Bug Fixes

* auto-fix code quality [skip ci] ([41c7602](https://github.com/asepharyana/Booster-role/commit/41c7602461a46c9c998c627adb6f91602adf3802))
* auto-fix code quality [skip ci] ([0cbc114](https://github.com/asepharyana/Booster-role/commit/0cbc114ad2617c7bfc23d452589ad399e2014454))

## [1.0.3](https://github.com/asepharyana/Booster-role/compare/v1.0.2...v1.0.3) (2026-10-14)

## [1.0.2](https://github.com/asepharyana/Booster-role/compare/v1.0.1...v1.0.2) (2026-10-14)


### Bug Fixes

* **ci:** cap the release body, which GitHub limits to 125,000 chars ([3e7fa7e](https://github.com/asepharyana/Booster-role/commit/3e7fa7e0eda44a782aa2ad0cf776b55f3b1848a7))

## [1.0.1](https://github.com/asepharyana/Booster-role/compare/v1.0.0...v1.0.1) (2026-10-14)


### Bug Fixes

* **ci:** stop embedding the release notes in the release commit ([3a16e04](https://github.com/asepharyana/Booster-role/commit/3a16e046f45738dfe75d5b76384776396fcf0b16))

# 1.0.0 (2026-10-14)


### Bug Fixes

* change restart policy to always for booster-role service in docker-compose ([4a47855](https://github.com/asepharyana/Booster-role/commit/4a47855ad4f64c9ae9d2efa0f6c718e7a32661ca))
* **ci:** use deployment environment secrets ([ec9f27e](https://github.com/asepharyana/Booster-role/commit/ec9f27ee26396a544d06c5cd1d16f062f4d6b0c9))
* correct role position calculation in resolvePosition method ([4a50463](https://github.com/asepharyana/Booster-role/commit/4a504639cdafa9d9ca4f9cbe75bd460883b94ca9))
* **dependabot:** use "bun" package-ecosystem for "/" ([e73353b](https://github.com/asepharyana/Booster-role/commit/e73353b989da762939d5642920c90d9099e9ec66))
* **discord:** migrate deprecated Zod `error.errors` to `error.issues` and add CI quality gates ([a796034](https://github.com/asepharyana/Booster-role/commit/a796034241f4f16ad4c8a2b4cdb36c6fc092538d))
* **dockerfile:** prevent crash loop when migration fails ([016eddc](https://github.com/asepharyana/Booster-role/commit/016eddcce743d5753bcadd9e0037043e5b65e459))
* **dockerfile:** run db migration before bot startup ([03c5f73](https://github.com/asepharyana/Booster-role/commit/03c5f73891990c05fabdea8f3d74704e57ebdaae))
* **index:** adjust comment formatting for clarity ([0eec0af](https://github.com/asepharyana/Booster-role/commit/0eec0affbea36e59d82c765418d41ead98a6a0f3))
* **nix:** restrict flake to x86_64-linux (nixpkgs 26.11 dropped darwin) ([e1b8411](https://github.com/asepharyana/Booster-role/commit/e1b84112b658a963dc473a2753a5300c69c85b96))


### Features

* add booster eligibility role and logging functionality ([cc69758](https://github.com/asepharyana/Booster-role/commit/cc6975825fbf057e405bac7bef43f113b8af3ae3))
* add color2 gradient color support and defer interactions for slow commands ([bf03af5](https://github.com/asepharyana/Booster-role/commit/bf03af53affb280583ce407e41a419cab72c8a23))
* add dependabot auto-merge workflow ([fcf29dd](https://github.com/asepharyana/Booster-role/commit/fcf29dda670ef1bd1409c8fa2ec4460751bd3173))
* add dependabot config (npm auto-deps) ([b7c5fbc](https://github.com/asepharyana/Booster-role/commit/b7c5fbcc5ecdc193102c5702ddaab71f7bc0935d))
* add Docker configuration files for deployment and containerization ([dd22f0b](https://github.com/asepharyana/Booster-role/commit/dd22f0bb1fe0468aa02ec49a3ceaca01b1398e25))
* add optional role icon support and validation for booster roles ([9d0322b](https://github.com/asepharyana/Booster-role/commit/9d0322b1183d8892b1934157d9d610c853135600))
* **boost-greeting:** implement randomized greeting messages ([8ff4610](https://github.com/asepharyana/Booster-role/commit/8ff46104f1701820a86a01c73f4e4552043c8ff2))
* **boost-greeting:** integrate greeting into guild member update and clean up handler ([9c193c3](https://github.com/asepharyana/Booster-role/commit/9c193c35300bdd00861c2ee51fef37a452f806e2))
* **config:** add BOOSTER_GREETING_CHANNEL_ID environment variable ([898ae2d](https://github.com/asepharyana/Booster-role/commit/898ae2dd56b90b5c42cfebf35ec8795a2a3ff26b))
* **discord:** add Zod schema validation for booster-role command inputs ([917714f](https://github.com/asepharyana/Booster-role/commit/917714f2377cd1d7342bb0441363d67b02411cfc))
* **domain:** introduce typed error classes and replace fragile string-based error handling ([03e2a28](https://github.com/asepharyana/Booster-role/commit/03e2a28e97e1fb52fc29fe0b9c205937cddba326))
* enhance booster role functionality with error handling and database migration ([c155c94](https://github.com/asepharyana/Booster-role/commit/c155c94ea2fdd4ac1506fd05910dfdc7f51d8d5d))
* enhance role handling by updating reply structure and adding role assignment functionality ([41c6b56](https://github.com/asepharyana/Booster-role/commit/41c6b567a612f5fe817114c07cf23d6faa8b1c88))
* implement command registration for booster role bot and add tests ([972400e](https://github.com/asepharyana/Booster-role/commit/972400e4e46a03502991c16365807ed96cf8a87e))
* implement prepareSqlitePath function and add tests for database path handling ([c6ee7bb](https://github.com/asepharyana/Booster-role/commit/c6ee7bb8c6d2cdb4db66a83af136fdad5f69f473))
* initialize booster role bot with database and Discord integration ([c6b1087](https://github.com/asepharyana/Booster-role/commit/c6b1087eb365e12cb756f88ac9b4f303e8a4b433))
* migrate from SQLite to PostgreSQL and update database handling ([bfa9106](https://github.com/asepharyana/Booster-role/commit/bfa91063ff543fcd87c418e4ec3b32a241990b48))
* **services:** implement periodic booster role cleanup ([57699d6](https://github.com/asepharyana/Booster-role/commit/57699d60a8d721b30c40533db38ee00dda6314ca))
* update booster role eligibility logic and refactor related services ([acd4648](https://github.com/asepharyana/Booster-role/commit/acd4648d4914fc378608e1c8a1b7d6c5eb81d647))
* update dependabot config ([fbf242e](https://github.com/asepharyana/Booster-role/commit/fbf242e6786fbc76e5f12c1a0418399ad7af24ec))
* update dependabot config ([0792c75](https://github.com/asepharyana/Booster-role/commit/0792c7503166785289d6f797f5796d701d37e4bf))

# Changelog

All notable changes to booster-role-bot are documented here.
Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
and are derived automatically from
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).

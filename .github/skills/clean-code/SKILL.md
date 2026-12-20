---
name: clean-code
description: Use when writing or reviewing code in this repo. Covers the local style for Rust handlers, services and React pages.
---

# Clean code in this repo

The repo is small enough to read end to end. Keep it that way.

## Rust

- One responsibility per module. Handlers extract input, call a service, return a
  response — no business rules in `src/http/handlers/`.
- Pure rules belong in `src/domain/`; orchestration and external adapters in
  `src/services/`; Discord gateway glue in `src/discord/`.
- Errors are `BoosterRoleError` (`Validation` / `NotFound` / `Permission` /
  `Internal`). Domain errors are written for the member; `user_message()` decides
  what the member sees. Do not leak infrastructure text.
- Use `?` with `laravel::Result` in framework code; map foreign errors once, where
  they cross a boundary.
- Comments only for a non-obvious *why* (a privacy rule, a retry decision, a legacy
  compatibility reason). Never narrate what the next line does.
- No speculative abstractions: no repository traits for things that have one
  implementation and no test need. The existing traits (`BoosterRoleStore`,
  `RoleRepository`, `InteractionResponder`, `GuildDirectory`, `BoostingLookup`) exist
  because tests fake them.

## TypeScript / React

- Pages receive props from the server; no client-side data fetching except the
  logout POST and the diagnostics POST.
- Strings go through `useLocale()`; add new keys to both `en.ts` and `id.ts` (typed
  by `MessageKey`).
- Styling uses the existing Tailwind v4 tokens and classes in `resources/css/app.css`
  and the component classes already in the repo. Do not introduce a second design
  system.

## Tests

- Every behaviour change comes with a test. Feature tests use `#[laravel::test]`;
  pure logic uses `#[tokio::test]`; fakes live in `tests/common/mod.rs`.
- Assert exact user-facing strings and status codes — they are the contract.
- `cargo fmt`, `cargo clippy --all-targets --locked -- -D warnings`,
  `npm run types:check` and `npm run check` must pass before committing.

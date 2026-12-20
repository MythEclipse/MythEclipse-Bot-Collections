---
name: booster-role-engineering
description: Use when changing the Booster Role bot, its role rules, cipher or storage. Covers the safety boundaries, data model and tests that guard them.
---

# Booster Role engineering

The bot gives server boosters a cosmetic role. "Cosmetic" is the whole product: a
booster role must never grant permissions, must sit below the anchor role, and must
only ever be touched by the member who owns it.

## Where the rules live

- `src/domain/role_guards.rs` — name (3–32 chars, trimmed, not reserved, no `@`),
  hex colour (`#RRGGBB`, uppercased), name availability (case-insensitive against
  existing roles), ownership (guild, user and role id must all match the stored
  record), forbidden permissions list, position must be below the anchor.
- `src/domain/boost_eligibility.rs` — the member must currently hold the eligibility
  role to claim.
- `src/domain/verification.rs` — `verify_booster_role`: the five checks the dashboard
  shows. This is the only copy of the rules; the browser calls
  `POST /api/admin/diagnostics` instead of re-implementing them.
- `src/services/booster_role_service.rs` — claim / rename / recolor / icon / delete /
  remove-on-lost-boost. Claim order: eligibility → duplicate record → validate name
  and colours → name availability → create role with zero permissions at
  `anchor - 1` → validate and set icon → assign → store record; any failure rolls
  back (remove assignment, delete role, delete record, ignoring rollback errors).
- `src/discord/interaction.rs` — the `/booster-role` handler. Defers `claim` and
  `icon`; reply strings and the error mapping are part of the behaviour. A failed
  delivery is logged and swallowed; a handler error never propagates.
- `src/services/boost_cleanup.rs` — removes roles for members who left, lost the
  eligibility role, exceeded the retention window, or whose stored id cannot be
  decrypted (deleted by `role_id`, the only unambiguous key for such a row).

## Storage

`booster_roles` stores `user_id` encrypted: AES-256-GCM, `v1:<iv>:<tag>:<ciphertext>`
(base64), 12-byte random IV, guild id as AAD; key = scrypt(`BOOSTER_ENCRYPTION_KEY`,
`mytheclipse.booster-role.user-id`, N=16384, r=8, p=1, 32 bytes); blind index =
hex HMAC-SHA256(`BOOSTER_ENCRYPTION_KEY`, `"{guild_id}:{user_id}"`). Never store or
log the plaintext id from the bot. The format is byte-compatible with the TypeScript
bot — `tests/fixtures/ciphertext-v1.json` is a Node-produced ciphertext the Rust
cipher must decrypt.

The schema has no single-column primary key (uniqueness is `(guild_id, user_id_hash)`
and `(guild_id, role_id)`), so `booster_roles` is mapped as a `db::FromRow` row struct
in `src/models/booster_role.rs` and queried with `db::query!`.

## Tests to run

```bash
DATABASE_URL=… cargo test --locked --test booster_role_service --test interaction \
  --test boost_cleanup --test field_cipher --test store --test domain --test commands
```

Fixtures: `tests/fixtures/slash-command.json` (exact command JSON),
`tests/fixtures/ciphertext-v1.json` (cipher parity), `tests/fixtures/greetings.json`.
Fakes: `tests/common/mod.rs` (`MemoryStore`, `FakeRoleRepository`, `FakeResponder`).

## Boundaries

- Do not add permissions to created roles or change the anchor rule without an
  explicit product decision.
- Do not change the slash-command names, option names/descriptions or reply strings
  casually: they are the published interface.
- Do not rename the `BOOSTER_*` env vars.

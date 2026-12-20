use laravel::db;
use serde::Serialize;

use crate::domain::errors::BoosterRoleError;
use crate::services::field_cipher::FieldCipher;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BackfillSummary {
    pub encrypted: u64,
    pub skipped: u64,
    pub failed: u64,
}

/// Brings an existing `booster_roles` table up to the encrypted layout.
///
/// Three things have to happen, in this order:
///   1. add `user_id_hash` (nullable at first — rows already exist),
///   2. fill it, and encrypt any `user_id` that is still plaintext,
///   3. make the column NOT NULL and move the unique index onto it.
///
/// Safe to run twice: every step checks current state before acting, and a value
/// that already decrypts is left untouched. Rows are read and re-encrypted one at
/// a time, and a single unreadable row is reported and skipped instead of
/// aborting the batch, so a partially migrated table still converges on the next
/// run.
pub async fn encrypt_user_ids(cipher: &FieldCipher) -> Result<BackfillSummary, BoosterRoleError> {
    db::query!("ALTER TABLE booster_roles ADD COLUMN IF NOT EXISTS user_id_hash text")
        .statement()
        .await
        .map_err(db_error)?;

    let rows: Vec<BackfillRow> = db::query!("SELECT guild_id, user_id FROM booster_roles")
        .select_as()
        .await
        .map_err(db_error)?;

    let mut summary = BackfillSummary::default();

    for row in rows {
        let already_encrypted = FieldCipher::is_encrypted(&row.user_id);
        let plaintext = if already_encrypted {
            match cipher.decrypt(&row.user_id, &row.guild_id) {
                Some(plaintext) => plaintext,
                None => {
                    summary.failed += 1;
                    continue;
                }
            }
        } else {
            row.user_id.clone()
        };

        let hash = cipher.blind_index(&row.guild_id, &plaintext);
        let stored = if already_encrypted {
            row.user_id.clone()
        } else {
            cipher
                .encrypt(&plaintext, &row.guild_id)
                .map_err(BoosterRoleError::internal)?
        };

        let guild_id = &row.guild_id;
        let user_id = &row.user_id;

        if already_encrypted && stored == row.user_id {
            db::query!(
                "UPDATE booster_roles SET user_id_hash = {hash} WHERE guild_id = {guild_id} AND user_id = {user_id}"
            )
            .update()
            .await
            .map_err(db_error)?;
            summary.skipped += 1;
            continue;
        }

        db::query!(
            "UPDATE booster_roles SET user_id = {stored}, user_id_hash = {hash} \
             WHERE guild_id = {guild_id} AND user_id = {user_id}"
        )
        .update()
        .await
        .map_err(db_error)?;
        summary.encrypted += 1;
    }

    let missing: Option<i64> =
        db::query!("SELECT count(*)::bigint AS missing FROM booster_roles WHERE user_id_hash IS NULL")
            .scalar()
            .await
            .map_err(db_error)?;

    if let Some(missing) = missing.filter(|missing| *missing > 0) {
        return Err(BoosterRoleError::internal(format!(
            "cannot enforce NOT NULL: {missing} row(s) still have no user_id_hash; fix or delete them, then redeploy"
        )));
    }

    db::query!("ALTER TABLE booster_roles ALTER COLUMN user_id_hash SET NOT NULL")
        .statement()
        .await
        .map_err(db_error)?;

    // The old unique index covered (guild_id, user_id); the new one has to cover
    // the hash column. On a fresh install the schema builder created it as a
    // constraint, on a migrated database Drizzle created a plain index — drop
    // whichever exists before recreating it.
    let constraint: Option<String> = db::query!(
        "SELECT conname::text FROM pg_constraint          WHERE conname = 'booster_roles_guild_user_idx' AND conrelid = 'booster_roles'::regclass"
    )
    .scalar()
    .await
    .map_err(db_error)?
    .flatten();

    if constraint.is_some() {
        db::query!("ALTER TABLE booster_roles DROP CONSTRAINT booster_roles_guild_user_idx")
            .statement()
            .await
            .map_err(db_error)?;
    } else {
        db::query!("DROP INDEX IF EXISTS booster_roles_guild_user_idx")
            .statement()
            .await
            .map_err(db_error)?;
    }

    db::query!(
        "CREATE UNIQUE INDEX IF NOT EXISTS booster_roles_guild_user_idx ON booster_roles (guild_id, user_id_hash)"
    )
    .statement()
    .await
    .map_err(db_error)?;

    Ok(summary)
}

#[derive(Debug, db::FromRow)]
struct BackfillRow {
    guild_id: String,
    user_id: String,
}

fn db_error(error: impl std::fmt::Display) -> BoosterRoleError {
    BoosterRoleError::internal(format!("Failed query: {error}"))
}

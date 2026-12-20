use std::future::Future;
use std::sync::Arc;

use laravel::db;
use serde::{Deserialize, Serialize};

use crate::domain::errors::BoosterRoleError;
use crate::services::field_cipher::FieldCipher;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoosterRoleRecord {
    pub guild_id: String,
    pub user_id: String,
    pub role_id: String,
    pub name: String,
    pub color: Option<String>,
    pub color2: Option<String>,
    pub icon: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Which columns a stored role update changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoosterRoleUpdate {
    Name {
        name: String,
        updated_at: i64,
    },
    Colors {
        color: String,
        color2: Option<String>,
        updated_at: i64,
    },
    Icon {
        icon: String,
        updated_at: i64,
    },
}

/// Persists booster roles, keeping the booster's Discord user id encrypted.
///
/// The user id is stored as AES-GCM ciphertext with a fresh random IV per write,
/// so lookups go through `user_id_hash`, a deterministic keyed HMAC of
/// `(guild id, user id)` scoped per guild. Every value crossing this boundary is
/// plaintext: callers keep working with real user ids.
pub trait BoosterRoleStore: Send + Sync {
    fn find_by_user(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> impl Future<Output = Result<Option<BoosterRoleRecord>, BoosterRoleError>> + Send;

    fn find_by_guild(
        &self,
        guild_id: &str,
    ) -> impl Future<Output = Result<Vec<BoosterRoleRecord>, BoosterRoleError>> + Send;

    fn create(&self, record: BoosterRoleRecord) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;

    fn update(
        &self,
        guild_id: &str,
        user_id: &str,
        changes: BoosterRoleUpdate,
    ) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;

    fn delete(&self, guild_id: &str, user_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;

    /// Removes a row by the Discord role it describes. Used for rows whose stored
    /// user id cannot be decrypted: the hash of an empty id matches nothing, while
    /// the role id is unambiguous within the guild.
    fn delete_by_role_id(
        &self,
        guild_id: &str,
        role_id: &str,
    ) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;
}

#[derive(Debug, db::FromRow)]
struct StoredRow {
    guild_id: String,
    user_id: String,
    role_id: String,
    name: String,
    color: Option<String>,
    color2: Option<String>,
    icon: Option<String>,
    created_at: i64,
    updated_at: i64,
}

#[derive(Clone)]
pub struct PostgresBoosterRoleStore {
    cipher: FieldCipher,
}

impl PostgresBoosterRoleStore {
    pub fn new(encryption_key: &str) -> Result<Self, String> {
        Ok(Self {
            cipher: FieldCipher::new(encryption_key)?,
        })
    }

    pub fn cipher(&self) -> &FieldCipher {
        &self.cipher
    }

    fn to_record(&self, row: StoredRow) -> BoosterRoleRecord {
        // A row whose ciphertext cannot be authenticated yields an empty user id
        // rather than an error: one unreadable row must not abort a cleanup sweep.
        let user_id = self.cipher.decrypt(&row.user_id, &row.guild_id).unwrap_or_default();

        BoosterRoleRecord {
            guild_id: row.guild_id,
            user_id,
            role_id: row.role_id,
            name: row.name,
            color: row.color,
            color2: row.color2,
            icon: row.icon,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

fn db_error(error: impl std::fmt::Display) -> BoosterRoleError {
    BoosterRoleError::internal(format!("Failed query: {error}"))
}

impl BoosterRoleStore for PostgresBoosterRoleStore {
    fn find_by_user(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> impl Future<Output = Result<Option<BoosterRoleRecord>, BoosterRoleError>> + Send {
        let hash = self.cipher.blind_index(guild_id, user_id);
        let cipher = self.cipher.clone();

        async move {
            let row: Option<StoredRow> = db::query!(
                "SELECT guild_id, user_id, role_id, name, color, color2, icon, created_at, updated_at \
                 FROM booster_roles WHERE guild_id = {guild_id} AND user_id_hash = {hash} LIMIT 1"
            )
            .select_one_as()
            .await
            .map_err(db_error)?;

            let store = PostgresBoosterRoleStore { cipher };

            Ok(row.map(|row| store.to_record(row)))
        }
    }

    fn find_by_guild(
        &self,
        guild_id: &str,
    ) -> impl Future<Output = Result<Vec<BoosterRoleRecord>, BoosterRoleError>> + Send {
        let cipher = self.cipher.clone();

        async move {
            let rows: Vec<StoredRow> = db::query!(
                "SELECT guild_id, user_id, role_id, name, color, color2, icon, created_at, updated_at \
                 FROM booster_roles WHERE guild_id = {guild_id}"
            )
            .select_as()
            .await
            .map_err(db_error)?;

            let store = PostgresBoosterRoleStore { cipher };

            Ok(rows.into_iter().map(|row| store.to_record(row)).collect())
        }
    }

    fn create(&self, record: BoosterRoleRecord) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let encrypted_user_id = self
            .cipher
            .encrypt(&record.user_id, &record.guild_id)
            .map_err(BoosterRoleError::internal);
        let user_id_hash = self.cipher.blind_index(&record.guild_id, &record.user_id);
        let BoosterRoleRecord {
            guild_id,
            user_id: _,
            role_id,
            name,
            color,
            color2,
            icon,
            created_at,
            updated_at,
        } = record;

        async move {
            let user_id = encrypted_user_id?;

            db::query!(
                "INSERT INTO booster_roles \
                 (guild_id, user_id, user_id_hash, role_id, name, color, color2, icon, created_at, updated_at) \
                 VALUES ({guild_id}, {user_id}, {user_id_hash}, {role_id}, {name}, {color}, {color2}, {icon}, \
                 {created_at}, {updated_at})"
            )
            .insert()
            .await
            .map_err(db_error)?;

            Ok(())
        }
    }

    fn update(
        &self,
        guild_id: &str,
        user_id: &str,
        changes: BoosterRoleUpdate,
    ) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let hash = self.cipher.blind_index(guild_id, user_id);

        async move {
            match changes {
                BoosterRoleUpdate::Name { name, updated_at } => {
                    db::query!(
                        "UPDATE booster_roles SET name = {name}, updated_at = {updated_at} \
                         WHERE guild_id = {guild_id} AND user_id_hash = {hash}"
                    )
                    .update()
                    .await
                    .map_err(db_error)?;
                }
                BoosterRoleUpdate::Colors {
                    color,
                    color2,
                    updated_at,
                } => {
                    db::query!(
                        "UPDATE booster_roles SET color = {color}, color2 = {color2}, updated_at = {updated_at} \
                         WHERE guild_id = {guild_id} AND user_id_hash = {hash}"
                    )
                    .update()
                    .await
                    .map_err(db_error)?;
                }
                BoosterRoleUpdate::Icon { icon, updated_at } => {
                    db::query!(
                        "UPDATE booster_roles SET icon = {icon}, updated_at = {updated_at} \
                         WHERE guild_id = {guild_id} AND user_id_hash = {hash}"
                    )
                    .update()
                    .await
                    .map_err(db_error)?;
                }
            }

            Ok(())
        }
    }

    fn delete(&self, guild_id: &str, user_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let hash = self.cipher.blind_index(guild_id, user_id);

        async move {
            db::query!("DELETE FROM booster_roles WHERE guild_id = {guild_id} AND user_id_hash = {hash}")
                .delete()
                .await
                .map_err(db_error)?;

            Ok(())
        }
    }

    fn delete_by_role_id(
        &self,
        guild_id: &str,
        role_id: &str,
    ) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let guild_id = guild_id.to_owned();
        let role_id = role_id.to_owned();

        async move {
            db::query!("DELETE FROM booster_roles WHERE guild_id = {guild_id} AND role_id = {role_id}")
                .delete()
                .await
                .map_err(db_error)?;

            Ok(())
        }
    }
}

/// The store the API reads for the dashboard: a count and the raw stored rows.
#[derive(Clone)]
pub struct DashboardRoleStore;

impl DashboardRoleStore {
    pub async fn count_managed_roles(&self, guild_id: &str) -> Result<i64, BoosterRoleError> {
        let count: Option<i64> =
            db::query!("SELECT count(*)::bigint AS count FROM booster_roles WHERE guild_id = {guild_id}")
                .scalar()
                .await
                .map_err(db_error)?;

        Ok(count.unwrap_or(0))
    }

    /// Lists the stored roles for the dashboard. When the encryption key is
    /// available the stored user id is decrypted, so the dashboard can ask
    /// Discord whether that member is still boosting; without the key the stored
    /// ciphertext is returned unchanged (the legacy behaviour, which cannot look
    /// the member up).
    pub async fn list_stored_roles(
        &self,
        guild_id: &str,
        cipher: Option<&FieldCipher>,
    ) -> Result<Vec<StoredRole>, BoosterRoleError> {
        let rows: Vec<StoredRoleRow> =
            db::query!("SELECT user_id, role_id FROM booster_roles WHERE guild_id = {guild_id} ORDER BY role_id")
                .select_as()
                .await
                .map_err(db_error)?;

        Ok(rows
            .into_iter()
            .map(|row| {
                let user_id = match cipher {
                    Some(cipher) if FieldCipher::is_encrypted(&row.user_id) => {
                        cipher.decrypt(&row.user_id, guild_id).unwrap_or(row.user_id.clone())
                    }
                    _ => row.user_id,
                };

                StoredRole {
                    user_id,
                    role_id: row.role_id,
                }
            })
            .collect())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRole {
    pub user_id: String,
    pub role_id: String,
}

#[derive(Debug, db::FromRow)]
struct StoredRoleRow {
    user_id: String,
    role_id: String,
}

pub type SharedStore<S> = Arc<S>;

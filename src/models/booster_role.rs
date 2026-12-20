use laravel::db;
use serde::{Deserialize, Serialize};

/// A row of `booster_roles` exactly as stored.
///
/// `user_id` holds AES-256-GCM ciphertext, not a Discord id — see
/// `services::field_cipher`. Because every row carries its own random IV the
/// column cannot be searched, so `user_id_hash` (a keyed HMAC of guild id + user
/// id) is the column lookups use. The plaintext id never reaches this table.
///
/// The table has no single-column primary key: uniqueness is
/// `(guild_id, user_id_hash)` and `(guild_id, role_id)`. It is therefore mapped
/// as a row struct rather than a keyed model.
#[derive(Debug, Clone, db::FromRow, Serialize, Deserialize, PartialEq, Eq)]
pub struct BoosterRoleRow {
    pub guild_id: String,
    pub user_id: String,
    pub user_id_hash: String,
    pub role_id: String,
    pub name: String,
    pub color: Option<String>,
    pub color2: Option<String>,
    pub icon: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

use std::future::Future;

use crate::domain::errors::BoosterRoleError;
use crate::services::booster_role_service::RoleRepository;
use crate::services::booster_role_store::BoosterRoleStore;

#[derive(Debug, Clone)]
pub struct CleanupOptions {
    pub eligibility_role_id: String,
    pub retention_ms: i64,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CleanupSummary {
    pub removed_unreadable: usize,
    pub removed_missing_member: usize,
    pub removed_ineligible: usize,
    pub removed_expired: usize,
}

/// What the sweep needs to know about the guild's members.
pub trait GuildDirectory: Send + Sync {
    /// `None` when the member is not in the guild, `Some(true)` when they hold the
    /// booster eligibility role.
    fn has_role(
        &self,
        user_id: &str,
        role_id: &str,
    ) -> impl Future<Output = Result<Option<bool>, BoosterRoleError>> + Send;
}

/// Scans one guild for booster roles whose owners are no longer eligible (missed
/// while the bot was down) and removes the orphan role and its record.
pub async fn cleanup_guild<S, R, D>(
    guild_id: &str,
    store: &S,
    roles: &R,
    directory: &D,
    options: &CleanupOptions,
    now_ms: i64,
) -> Result<CleanupSummary, BoosterRoleError>
where
    S: BoosterRoleStore,
    R: RoleRepository,
    D: GuildDirectory,
{
    let records = store.find_by_guild(guild_id).await?;
    let mut summary = CleanupSummary::default();

    for record in records {
        // A record whose stored id could not be decrypted has no owner we can
        // verify. Keeping it would mean retaining personal data we cannot even
        // read, so it is removed on the same path as an owner who left.
        if record.user_id.is_empty() {
            tracing::warn!(
                guild_id,
                role_id = %record.role_id,
                "Boost cleanup: unreadable user id, removing record"
            );
            roles.delete_role(&record.role_id).await?;
            store.delete_by_role_id(guild_id, &record.role_id).await?;
            summary.removed_unreadable += 1;
            continue;
        }

        match directory
            .has_role(&record.user_id, &options.eligibility_role_id)
            .await?
        {
            None => {
                tracing::info!(
                    guild_id,
                    user_id = %record.user_id,
                    role_id = %record.role_id,
                    "Boost cleanup: member left guild, removing role"
                );
                roles.delete_role(&record.role_id).await?;
                store.delete(guild_id, &record.user_id).await?;
                summary.removed_missing_member += 1;
            }
            Some(false) => {
                tracing::info!(
                    guild_id,
                    user_id = %record.user_id,
                    role_id = %record.role_id,
                    "Boost cleanup: member lost boost, removing role"
                );
                roles.delete_role(&record.role_id).await?;
                store.delete(guild_id, &record.user_id).await?;
                summary.removed_ineligible += 1;
            }
            Some(true) => {
                // Retention ceiling: a role that is still legitimate but older than
                // the published retention window is deleted and the member may claim
                // again, because the developer policy caps how long stored API data
                // may be kept.
                let age = now_ms - record.updated_at;
                if age > options.retention_ms {
                    tracing::info!(
                        guild_id,
                        user_id = %record.user_id,
                        role_id = %record.role_id,
                        age_days = age / 86_400_000,
                        "Boost cleanup: record exceeded retention window, removing role"
                    );
                    roles.delete_role(&record.role_id).await?;
                    store.delete(guild_id, &record.user_id).await?;
                    summary.removed_expired += 1;
                }
            }
        }
    }

    Ok(summary)
}

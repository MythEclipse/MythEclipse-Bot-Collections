use std::collections::HashSet;
use std::future::Future;

use laravel::http::client;
use serde::{Deserialize, Serialize};

use crate::domain::errors::BoosterRoleError;
use crate::domain::verification::{VerificationInput, VerificationResult, verify_booster_role};
use crate::services::booster_role_store::StoredRole;

const DISCORD_API: &str = "https://discord.com/api/v10";

/// The slice of a Discord guild role the safety rules actually read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildRole {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub permissions: String,
}

/// `anchor_position` is the highest position the bot itself holds: anything at or
/// above it cannot be managed, so it is the line every cosmetic role must stay below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildRoleSnapshot {
    pub roles: Vec<GuildRole>,
    pub anchor_position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagedRoleReview {
    pub role_id: String,
    pub user_id: String,
    pub role_name: String,
    pub result: VerificationResult,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagedRoleReviews {
    pub guild_id: String,
    pub roles: Vec<ManagedRoleReview>,
    pub fetched_at: String,
}

/// Whether a member is currently boosting, as Discord reports it.
pub trait BoostingLookup: Send + Sync {
    fn is_boosting(&self, guild_id: &str, user_id: &str)
    -> impl Future<Output = Result<bool, BoosterRoleError>> + Send;

    /// Returns the members of `guild_id` that are currently boosting, in a
    /// single lookup where possible. The default implementation probes each
    /// user individually; overrides can batch with `GET /guilds/{guild}/members`
    /// to stay within Discord's per-route rate limits.
    fn boosting_users(
        &self,
        guild_id: &str,
        users: &[String],
    ) -> impl Future<Output = Result<HashSet<String>, BoosterRoleError>> + Send {
        let users = users.to_vec();
        async move {
            let mut boosting = HashSet::new();
            for user in users {
                if self.is_boosting(guild_id, &user).await? {
                    boosting.insert(user);
                }
            }
            Ok(boosting)
        }
    }
}

/// The roles the bot created, judged by the same contract the bot enforces.
pub async fn load_managed_role_reviews<B: BoostingLookup>(
    guild_id: &str,
    snapshot: GuildRoleSnapshot,
    stored: Vec<StoredRole>,
    boosting: &B,
    fetched_at: String,
) -> ManagedRoleReviews {
    let user_ids: Vec<String> = stored.iter().map(|row| row.user_id.clone()).collect();
    // One batched member lookup instead of one Discord request per stored role,
    // so a server with many booster roles stays within Discord's per-route rate
    // limits. A failed lookup reports every role as not boosting rather than
    // hiding the roles.
    let eligible_users = boosting.boosting_users(guild_id, &user_ids).await.unwrap_or_default();

    let mut roles = Vec::with_capacity(stored.len());

    for row in stored {
        let role = snapshot.roles.iter().find(|candidate| candidate.id == row.role_id);
        let eligible = eligible_users.contains(&row.user_id);

        let result = verify_booster_role(&VerificationInput {
            guild_id: guild_id.to_owned(),
            user_id: row.user_id.clone(),
            role_id: row.role_id.clone(),
            role_name: role.map(|role| role.name.clone()).unwrap_or_default(),
            role_managed: role.is_some(),
            role_permissions: role.map(|role| permission_bits(&role.permissions)).unwrap_or_default(),
            role_position: role.map(|role| role.position).unwrap_or(0),
            anchor_position: snapshot.anchor_position,
            stored_guild_id: guild_id.to_owned(),
            stored_user_id: row.user_id.clone(),
            stored_role_id: row.role_id.clone(),
            eligible,
        });

        roles.push(ManagedRoleReview {
            role_id: row.role_id,
            user_id: row.user_id,
            role_name: role
                .map(|role| role.name.clone())
                .unwrap_or_else(|| "Role no longer in Discord".to_owned()),
            result,
        });
    }

    ManagedRoleReviews {
        guild_id: guild_id.to_owned(),
        roles,
        fetched_at,
    }
}

/// Discord sends permissions as a bitfield string. The safety rule only asks
/// whether any bit is set, so the bits themselves are the honest payload.
pub fn permission_bits(bitfield: &str) -> Vec<String> {
    let raw = if bitfield.is_empty() { "0" } else { bitfield };
    let Ok(value) = raw.parse::<u128>() else {
        return vec!["unparsed".to_owned()];
    };

    let mut bits = Vec::new();
    for index in 0..64u32 {
        if value & (1u128 << index) != 0 {
            bits.push(index.to_string());
        }
    }
    bits
}

pub async fn fetch_role_snapshot(bot_token: &str, guild_id: &str) -> Result<GuildRoleSnapshot, String> {
    #[derive(Deserialize)]
    struct RolePayload {
        id: String,
        name: String,
        position: i64,
        permissions: String,
    }

    #[derive(Deserialize)]
    struct BotUser {
        id: String,
    }

    #[derive(Deserialize)]
    struct BotMember {
        roles: Vec<String>,
    }

    let roles_path = format!("/guilds/{guild_id}/roles");
    let (roles, bot_user) = tokio::join!(
        get_json::<Vec<RolePayload>>(bot_token, &roles_path),
        get_json::<BotUser>(bot_token, "/users/@me"),
    );
    let roles = roles?;
    let bot_user = bot_user?;
    let bot_member: BotMember = get_json(bot_token, &format!("/guilds/{guild_id}/members/{}", bot_user.id)).await?;

    let bot_role_ids: HashSet<&str> = bot_member.roles.iter().map(String::as_str).collect();
    let anchor_position = roles
        .iter()
        .filter(|role| bot_role_ids.contains(role.id.as_str()))
        .map(|role| role.position)
        .max()
        .unwrap_or(0);

    Ok(GuildRoleSnapshot {
        roles: roles
            .into_iter()
            .map(|role| GuildRole {
                id: role.id,
                name: role.name,
                position: role.position,
                permissions: role.permissions,
            })
            .collect(),
        anchor_position,
    })
}

pub struct DiscordBoostingLookup {
    bot_token: String,
}

impl DiscordBoostingLookup {
    pub fn new(bot_token: impl Into<String>) -> Self {
        Self {
            bot_token: bot_token.into(),
        }
    }
}

impl BoostingLookup for DiscordBoostingLookup {
    fn is_boosting(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> impl Future<Output = Result<bool, BoosterRoleError>> + Send {
        let bot_token = self.bot_token.clone();
        let path = format!("/guilds/{guild_id}/members/{user_id}");

        async move {
            #[derive(Deserialize)]
            struct MemberPayload {
                premium_since: Option<String>,
            }

            let member: MemberPayload = get_json(&bot_token, &path).await.map_err(BoosterRoleError::internal)?;

            Ok(member.premium_since.is_some())
        }
    }

    /// Looks up every member of the guild in a single `GET /guilds/{guild}/members`
    /// request instead of one request per stored role, then reports which of the
    /// requested users are boosting.
    fn boosting_users(
        &self,
        guild_id: &str,
        _users: &[String],
    ) -> impl Future<Output = Result<HashSet<String>, BoosterRoleError>> + Send {
        let bot_token = self.bot_token.clone();
        let guild_id = guild_id.to_owned();

        async move {
            #[derive(Deserialize)]
            struct UserPayload {
                id: String,
            }

            #[derive(Deserialize)]
            struct MemberPayload {
                user: UserPayload,
                premium_since: Option<String>,
            }

            let members: Vec<MemberPayload> = get_json(&bot_token, &format!("/guilds/{guild_id}/members?limit=1000"))
                .await
                .map_err(BoosterRoleError::internal)?;

            let boosting: HashSet<String> = members
                .into_iter()
                .filter(|member| member.premium_since.is_some())
                .map(|member| member.user.id)
                .collect();

            Ok(boosting)
        }
    }
}

async fn get_json<T: serde::de::DeserializeOwned>(bot_token: &str, path: &str) -> Result<T, String> {
    let url = format!("{DISCORD_API}{path}");
    let response = client::get(&url)
        .header("authorization", format!("Bot {bot_token}"))
        .await
        .map_err(|error| format!("Discord request failed: {error}"))?;

    if !response.successful() {
        return Err(format!("Discord request failed ({}) for {path}", response.status()));
    }

    response
        .json()
        .map_err(|error| format!("Discord request returned invalid JSON for {path}: {error}"))
}

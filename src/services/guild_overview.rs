use laravel::http::client;
use serde::{Deserialize, Serialize};

use crate::support::clock::now_ms;

const DISCORD_API: &str = "https://discord.com/api/v10";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuildOverview {
    pub guild_id: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub member_count: i64,
    pub booster_count: i64,
    pub managed_role_count: Option<i64>,
    pub fetched_at: String,
}

/// Everything the overview needs from Discord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildSnapshot {
    pub id: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub member_count: i64,
    pub booster_count: i64,
}

/// A broken database must not take the whole dashboard down: the Discord facts
/// are still true, so the role count degrades to `null` and renders as "—".
pub fn load_guild_overview(guild: GuildSnapshot, managed_role_count: Option<i64>, fetched_at: String) -> GuildOverview {
    GuildOverview {
        guild_id: guild.id,
        name: guild.name,
        icon_url: guild.icon_url,
        member_count: guild.member_count,
        booster_count: guild.booster_count,
        managed_role_count,
        fetched_at,
    }
}

pub async fn fetch_guild(bot_token: &str, guild_id: &str) -> Result<GuildSnapshot, String> {
    let response = client::get(format!("{DISCORD_API}/guilds/{guild_id}"))
        .query([("with_counts", "true")])
        .header("authorization", format!("Bot {bot_token}"))
        .await
        .map_err(|error| format!("Discord guild lookup failed: {error}"))?;

    if !response.successful() {
        return Err(format!("Discord guild lookup failed ({})", response.status()));
    }

    #[derive(Deserialize)]
    struct GuildPayload {
        id: String,
        name: String,
        icon: Option<String>,
        approximate_member_count: Option<i64>,
        premium_subscription_count: Option<i64>,
    }

    let payload: GuildPayload = response
        .json()
        .map_err(|error| format!("Discord guild lookup returned invalid JSON: {error}"))?;

    let icon_url = payload
        .icon
        .map(|icon| format!("https://cdn.discordapp.com/icons/{}/{icon}.png?size=128", payload.id));

    Ok(GuildSnapshot {
        id: payload.id,
        name: payload.name,
        icon_url,
        member_count: payload.approximate_member_count.unwrap_or(0),
        booster_count: payload.premium_subscription_count.unwrap_or(0),
    })
}

/// `new Date().toISOString()` — UTC with millisecond precision.
pub fn iso_now() -> String {
    let now = laravel::now();
    let timestamp = now.timestamp();
    let millis = timestamp.subsec_nanosecond() / 1_000_000;

    format!("{}.{millis:03}Z", timestamp.strftime("%Y-%m-%dT%H:%M:%S"))
}

pub fn now_millis() -> i64 {
    now_ms()
}

use laravel::http::client;
use serde_json::{Value, json};

const DISCORD_API: &str = "https://discord.com/api/v10";

/// The `/booster-role` command as Discord receives it.
///
/// Option types follow the Discord API: 1 = subcommand, 3 = string, 6 = user,
/// 11 = attachment. The text is user-visible in the command picker, so it is
/// part of the public contract.
pub fn booster_role_command() -> Value {
    json!({
        "name": "booster-role",
        "description": "Manage your cosmetic booster role",
        "options": [
            {
                "name": "claim",
                "description": "Claim a new custom cosmetic booster role",
                "type": 1,
                "options": [
                    { "name": "name", "description": "Role name", "type": 3, "required": true },
                    { "name": "color", "description": "Primary hex color like #AABBCC", "type": 3 },
                    { "name": "color2", "description": "Secondary gradient hex color like #CCDDEE", "type": 3 },
                    { "name": "icon", "description": "Optional role icon image", "type": 11 }
                ]
            },
            {
                "name": "rename",
                "description": "Rename your bot-managed booster role",
                "type": 1,
                "options": [
                    { "name": "name", "description": "New role name", "type": 3, "required": true }
                ]
            },
            {
                "name": "recolor",
                "description": "Recolor your bot-managed booster role",
                "type": 1,
                "options": [
                    { "name": "color", "description": "Primary hex color like #AABBCC", "type": 3, "required": true },
                    { "name": "color2", "description": "Secondary gradient hex color like #CCDDEE", "type": 3 }
                ]
            },
            {
                "name": "icon",
                "description": "Set an optional icon on your bot-managed booster role",
                "type": 1,
                "options": [
                    { "name": "image", "description": "Role icon image", "type": 11, "required": true }
                ]
            },
            {
                "name": "delete",
                "description": "Delete your bot-managed booster role",
                "type": 1
            },
            {
                "name": "admin-delete",
                "description": "Delete another user's bot-managed booster role",
                "type": 1,
                "options": [
                    { "name": "user", "description": "User whose booster role should be deleted", "type": 6, "required": true }
                ]
            },
            {
                "name": "privacy",
                "description": "Where your data goes, and how to have it deleted",
                "type": 1
            },
            {
                "name": "mydata",
                "description": "Show what this bot stores about you",
                "type": 1
            }
        ]
    })
}

pub fn guild_commands_url(client_id: &str, guild_id: &str) -> String {
    format!("{DISCORD_API}/applications/{client_id}/guilds/{guild_id}/commands")
}

/// Replaces the guild's command list with the single `/booster-role` command.
pub async fn register_guild_commands(client_id: &str, guild_id: &str, token: &str) -> Result<(), String> {
    let url = guild_commands_url(client_id, guild_id);
    let response = client::put(&url)
        .header("authorization", format!("Bot {token}"))
        .json(json!([booster_role_command()]))
        .await
        .map_err(|error| format!("register guild commands failed: {error}"))?;

    if !response.successful() {
        return Err(format!("register guild commands failed ({})", response.status()));
    }

    Ok(())
}

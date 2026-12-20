use laravel::http::client;
use serde::Deserialize;
use url::Url;

const DISCORD_API: &str = "https://discord.com/api/v10";

// A guild owner always carries ADMINISTRATOR in the permissions bitfield that
// /users/@me/guilds returns, so these two bits are enough to answer "may this
// person manage the workspace?" without asking the bot.
const ADMINISTRATOR: u128 = 0x8;
const MANAGE_GUILD: u128 = 0x20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscordUser {
    pub id: String,
    pub username: String,
    pub global_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscordGuild {
    pub id: String,
    pub name: String,
    pub permissions: String,
}

pub fn authorize_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    let mut url = Url::parse("https://discord.com/oauth2/authorize").expect("the authorize URL is valid");

    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", "identify guilds")
        .append_pair("state", state)
        .append_pair("prompt", "none");

    url.to_string()
}

pub async fn exchange_code(
    client_id: &str,
    client_secret: &str,
    code: &str,
    redirect_uri: &str,
) -> Result<String, String> {
    let response = client::post(format!("{DISCORD_API}/oauth2/token"))
        .form([
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
        ])
        .await
        .map_err(|error| format!("Discord token exchange failed: {error}"))?;

    if !response.successful() {
        return Err(format!(
            "Discord rejected the authorization code ({})",
            response.status()
        ));
    }

    #[derive(Deserialize)]
    struct TokenPayload {
        access_token: Option<String>,
    }

    let payload: TokenPayload = response
        .json()
        .map_err(|error| format!("Discord token response was invalid: {error}"))?;

    payload
        .access_token
        .ok_or_else(|| "Discord returned no access token".to_owned())
}

pub async fn fetch_user(access_token: &str) -> Result<DiscordUser, String> {
    #[derive(Deserialize)]
    struct UserPayload {
        id: String,
        username: String,
        global_name: Option<String>,
    }

    let payload: UserPayload = get_json(access_token, "/users/@me").await?;

    Ok(DiscordUser {
        id: payload.id,
        username: payload.username,
        global_name: payload.global_name,
    })
}

pub async fn fetch_guilds(access_token: &str) -> Result<Vec<DiscordGuild>, String> {
    #[derive(Deserialize)]
    struct GuildPayload {
        id: String,
        name: String,
        permissions: String,
    }

    let payloads: Vec<GuildPayload> = get_json(access_token, "/users/@me/guilds").await?;

    Ok(payloads
        .into_iter()
        .map(|guild| DiscordGuild {
            id: guild.id,
            name: guild.name,
            permissions: guild.permissions,
        })
        .collect())
}

pub fn can_manage_guild(permissions: &str) -> bool {
    let Ok(bits) = permissions.parse::<u128>() else {
        return false;
    };

    (bits & ADMINISTRATOR) == ADMINISTRATOR || (bits & MANAGE_GUILD) == MANAGE_GUILD
}

pub fn find_manageable_guild<'a>(guilds: &'a [DiscordGuild], guild_id: &str) -> Option<&'a DiscordGuild> {
    guilds
        .iter()
        .find(|guild| guild.id == guild_id && can_manage_guild(&guild.permissions))
}

async fn get_json<T: serde::de::DeserializeOwned>(access_token: &str, path: &str) -> Result<T, String> {
    let url = format!("{DISCORD_API}{path}");
    let response = client::get(&url)
        .header("authorization", format!("Bearer {access_token}"))
        .await
        .map_err(|error| format!("Discord API {url} failed: {error}"))?;

    if !response.successful() {
        return Err(format!("Discord API {url} failed ({})", response.status()));
    }

    response
        .json()
        .map_err(|error| format!("Discord API {url} returned invalid JSON: {error}"))
}

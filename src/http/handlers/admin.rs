use laravel::prelude::*;
use serde_json::json;

use crate::config::Settings;
use crate::domain::verification::{VerificationInput, verify_booster_role};
use crate::http::handlers::auth::{current_session, ok_json};
use crate::services::booster_role_store::DashboardRoleStore;
use crate::services::field_cipher::FieldCipher;
use crate::services::guild_overview::{GuildOverview, fetch_guild, iso_now, load_guild_overview};
use crate::services::managed_roles::{
    DiscordBoostingLookup, ManagedRoleReviews, fetch_role_snapshot, load_managed_role_reviews,
};

pub async fn load_overview(settings: &Settings) -> Result<GuildOverview, String> {
    let Some(guild_id) = settings.discord_guild_id.as_deref() else {
        return Err("DISCORD_GUILD_ID is not set".to_owned());
    };
    let Some(bot_token) = settings.discord_token.as_deref() else {
        return Err("DISCORD_TOKEN is not set, so the guild cannot be read".to_owned());
    };

    let snapshot = fetch_guild(bot_token, guild_id).await?;
    // A broken database must not take the whole dashboard down: the Discord facts
    // are still true, so the role count degrades to null and renders as "—".
    let managed_role_count = if settings.database_url.is_some() {
        DashboardRoleStore.count_managed_roles(guild_id).await.ok()
    } else {
        None
    };

    Ok(load_guild_overview(snapshot, managed_role_count, iso_now()))
}

pub async fn load_roles(settings: &Settings) -> Result<ManagedRoleReviews, String> {
    let Some(guild_id) = settings.discord_guild_id.as_deref() else {
        return Err("DISCORD_GUILD_ID is not set".to_owned());
    };
    let Some(bot_token) = settings.discord_token.as_deref() else {
        return Err("DISCORD_TOKEN is not set".to_owned());
    };

    let cipher = settings
        .encryption_key
        .as_deref()
        .and_then(|key| FieldCipher::new(key).ok());
    let (snapshot, stored) = tokio::join!(
        fetch_role_snapshot(bot_token, guild_id),
        DashboardRoleStore.list_stored_roles(guild_id, cipher.as_ref()),
    );
    let snapshot = snapshot?;
    let stored = stored.map_err(|error| error.to_string())?;
    let boosting = DiscordBoostingLookup::new(bot_token);

    Ok(load_managed_role_reviews(guild_id, snapshot, stored, &boosting, iso_now()).await)
}

// The session is only issued to someone who could manage the guild at login
// time; it carries that decision for its lifetime instead of re-asking Discord
// on every dashboard request.
pub async fn overview(request: Request) -> Response {
    let settings = Settings::from_config();

    let Some(session) = current_session(&request, &settings) else {
        return no_store(json_error(
            StatusCode::UNAUTHORIZED,
            "Sign in with Discord to open the dashboard",
        ));
    };

    if settings.discord_guild_id.is_none() {
        return no_store(json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Dashboard data source is not configured",
        ));
    }

    match load_overview(&settings).await {
        Ok(overview) => no_store(ok_json(json!({ "overview": overview, "user": session.user }))),
        Err(_) => no_store(json_error(
            StatusCode::BAD_GATEWAY,
            "Could not load this server from Discord",
        )),
    }
}

// The roles the bot created, judged by the same contract the bot enforces.
pub async fn roles(request: Request) -> Response {
    let settings = Settings::from_config();

    let Some(session) = current_session(&request, &settings) else {
        return no_store(json_error(
            StatusCode::UNAUTHORIZED,
            "Sign in with Discord to open the dashboard",
        ));
    };

    if settings.discord_token.is_none() || settings.database_url.is_none() || settings.discord_guild_id.is_none() {
        return no_store(json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Role data source is not configured",
        ));
    }

    match load_roles(&settings).await {
        Ok(reviews) => no_store(ok_json(json!({ "reviews": reviews, "user": session.user }))),
        Err(_) => no_store(json_error(
            StatusCode::BAD_GATEWAY,
            "Could not read this server's roles from Discord",
        )),
    }
}

/// Judges a role by hand with the same contract the bot uses.
pub async fn diagnostics(request: Request) -> Response {
    let settings = Settings::from_config();

    if current_session(&request, &settings).is_none() {
        return no_store(json_error(
            StatusCode::UNAUTHORIZED,
            "Sign in with Discord to open the dashboard",
        ));
    }

    match request
        .json::<serde_json::Value>()
        .ok()
        .and_then(|value| serde_json::from_value::<VerificationInput>(value).ok())
    {
        Some(input) => no_store(Json(verify_booster_role(&input)).into_response()),
        None => no_store(json_error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid verification input",
        )),
    }
}

fn no_store(response: Response) -> Response {
    response.with_header("cache-control", "no-store")
}

fn json_error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

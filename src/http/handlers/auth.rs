use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::Settings;
use crate::http::cookies::{auth_cookie, clear_cookie};
use crate::services::oauth::{authorize_url, exchange_code, fetch_guilds, fetch_user, find_manageable_guild};
use crate::services::session::{
    SESSION_COOKIE, SESSION_TTL_MS, STATE_COOKIE, STATE_TTL_SECONDS, Session, SessionUser, random_token, sign_session,
    verify_session,
};
use crate::support::clock::now_ms;

#[laravel::query]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
}

/// The session carried by the request's signed cookie, if any.
pub fn current_session(request: &Request, settings: &Settings) -> Option<Session> {
    let secret = settings.session_secret.as_deref()?;
    let token = request.cookie(SESSION_COOKIE);

    verify_session(secret, token.as_deref(), now_ms())
}

pub async fn discord() -> Response {
    let settings = Settings::from_config();

    let Some(client_id) = settings.discord_client_id.as_deref() else {
        return json_error(StatusCode::SERVICE_UNAVAILABLE, "Discord sign-in is not configured");
    };

    let state = random_token(24);
    let location = authorize_url(client_id, &settings.callback_url(), &state);
    let cookie = auth_cookie(STATE_COOKIE, state, STATE_TTL_SECONDS, settings.is_secure_base());

    Redirect::to(&location)
        .into_response()
        .with_cookie(cookie)
        .with_header("cache-control", "no-store")
}

pub async fn callback(request: Request) -> Response {
    let settings = Settings::from_config();
    let expected_state = request.cookie(STATE_COOKIE);
    let query = request.query::<CallbackQuery>().await.unwrap_or(CallbackQuery {
        code: None,
        state: None,
    });

    let dashboard_url = format!("{}/dashboard", settings.public_base_url);
    let secure = settings.is_secure_base();

    let code = query.code.filter(|value| !value.is_empty());
    let state = query.state.filter(|value| !value.is_empty());
    let valid_state = matches!(
        (code.as_deref(), state.as_deref(), expected_state.as_deref()),
        (Some(_), Some(state), Some(expected)) if state == expected
    );

    if !valid_state {
        return finish_login_redirect(&format!("{dashboard_url}?auth=state"), secure, None);
    }

    let (Some(client_id), Some(client_secret), Some(guild_id)) = (
        settings.discord_client_id.as_deref(),
        settings.discord_client_secret.as_deref(),
        settings.discord_guild_id.as_deref(),
    ) else {
        return finish_login_redirect(&format!("{dashboard_url}?auth=error"), secure, None);
    };

    let code = code.unwrap_or_default();

    match complete_login(&settings, client_id, client_secret, guild_id, &code).await {
        Ok(user) => {
            let Some(secret) = settings.session_secret.as_deref() else {
                return finish_login_redirect(&format!("{dashboard_url}?auth=error"), secure, None);
            };

            let session = Session {
                user,
                expires_at: now_ms() + SESSION_TTL_MS,
            };
            let cookie = auth_cookie(
                SESSION_COOKIE,
                sign_session(secret, &session),
                SESSION_TTL_MS / 1000,
                secure,
            );

            finish_login_redirect(&dashboard_url, secure, Some(cookie))
        }
        Err(LoginFailure::Denied) => finish_login_redirect(&format!("{dashboard_url}?auth=denied"), secure, None),
        Err(LoginFailure::Error) => finish_login_redirect(&format!("{dashboard_url}?auth=error"), secure, None),
    }
}

pub async fn session(request: Request) -> Response {
    let settings = Settings::from_config();

    match current_session(&request, &settings) {
        Some(session) => Json(json!({
            "user": session.user,
            "expiresAt": session.expires_at,
        }))
        .into_response()
        .with_header("cache-control", "no-store"),
        None => json_error(StatusCode::UNAUTHORIZED, "Not signed in").with_header("cache-control", "no-store"),
    }
}

pub async fn logout() -> Response {
    let settings = Settings::from_config();

    NoContent
        .into_response()
        .without_cookie(clear_cookie(SESSION_COOKIE, settings.is_secure_base()))
}

enum LoginFailure {
    /// The account cannot manage the configured guild.
    Denied,
    /// The exchange or a Discord API call failed.
    Error,
}

async fn complete_login(
    settings: &Settings,
    client_id: &str,
    client_secret: &str,
    guild_id: &str,
    code: &str,
) -> Result<SessionUser, LoginFailure> {
    let redirect_uri = settings.callback_url();
    let access_token = exchange_code(client_id, client_secret, code, &redirect_uri)
        .await
        .map_err(|_| LoginFailure::Error)?;
    let user = fetch_user(&access_token).await.map_err(|_| LoginFailure::Error)?;
    let guilds = fetch_guilds(&access_token).await.map_err(|_| LoginFailure::Error)?;

    if find_manageable_guild(&guilds, guild_id).is_none() {
        return Err(LoginFailure::Denied);
    }

    Ok(SessionUser {
        id: user.id,
        name: user.global_name.unwrap_or(user.username),
    })
}

fn finish_login_redirect(location: &str, secure: bool, session_cookie: Option<laravel::cookie::Cookie>) -> Response {
    let mut response = Redirect::to(location)
        .into_response()
        .without_cookie(clear_cookie(STATE_COOKIE, secure));

    if let Some(cookie) = session_cookie {
        response = response.with_cookie(cookie);
    }

    response
}

fn json_error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

pub fn ok_json(value: Value) -> Response {
    Json(value).into_response()
}

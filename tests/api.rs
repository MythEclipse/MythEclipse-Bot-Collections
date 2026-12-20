use std::time::{SystemTime, UNIX_EPOCH};

use laravel::Application;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

use app::services::booster_role_service::{CreatedRole, NewRole, RoleEdit};
use app::services::booster_role_store::{BoosterRoleRecord, BoosterRoleStore, PostgresBoosterRoleStore};
use app::services::field_cipher::FieldCipher;
use app::services::session::{Session, SessionUser, sign_session};

const GUILD_ID: &str = "1206212469148749834";
const SESSION_SECRET: &str = "booster-role-test-session-secret";
const ENCRYPTION_KEY: &str = "booster-role-test-encryption-key";

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64
}

fn session_cookie(user_id: &str, name: &str) -> String {
    sign_session(
        SESSION_SECRET,
        &Session {
            user: SessionUser {
                id: user_id.to_owned(),
                name: name.to_owned(),
            },
            expires_at: now_ms() + 3_600_000,
        },
    )
}

fn valid_state(location: &str) -> String {
    location
        .split("state=")
        .nth(1)
        .unwrap()
        .split('&')
        .next()
        .unwrap()
        .to_owned()
}

#[laravel::test]
async fn health_returns_the_service_envelope(app: Application) {
    app.get("/api/health")
        .await
        .assert_ok()
        .assert_json(json!({ "ok": true, "service": "booster-role-api" }));
}

#[laravel::test]
async fn public_bots_returns_the_collection(app: Application) {
    app.get("/api/public/bots").await.assert_ok().assert_json(json!({
        "bots": [
            { "id": "booster-role", "slug": "booster-role", "status": "available", "dashboardUrl": "/dashboard" },
            { "id": "gmw", "slug": "gmw", "status": "available", "dashboardUrl": "https://gmw.asepharyana.my.id" }
        ]
    }));
}

#[laravel::test]
async fn auth_discord_redirects_with_a_state_cookie(app: Application) {
    let response = app.get("/api/auth/discord").await;

    response.assert_status(302);
    let location = response.header("location").unwrap().to_owned();
    assert!(
        location.starts_with("https://discord.com/oauth2/authorize?"),
        "{location}"
    );
    assert!(location.contains("client_id=test-client-id"));
    assert!(location.contains("redirect_uri=https%3A%2F%2Fdcbot.example.test%2Fapi%2Fauth%2Fdiscord%2Fcallback"));
    assert!(location.contains("response_type=code"));
    assert!(location.contains("scope=identify+guilds"));
    assert!(location.contains("prompt=none"));
    assert!(location.contains("state="));
    response.assert_header("cache-control", "no-store");
    response.assert_cookie_present("dcbot_oauth_state");
}

#[laravel::test]
async fn auth_callback_rejects_a_mismatched_state(app: Application) {
    let authorize = app.get("/api/auth/discord").await;

    let callback = app
        .get("/api/auth/discord/callback?code=auth-code&state=wrong-state")
        .with_cookies_from(&authorize)
        .await;

    callback
        .assert_status(302)
        .assert_redirect_to("https://dcbot.example.test/dashboard?auth=state");
    callback.assert_cookie_expired("dcbot_oauth_state");
    callback.assert_cookie_missing("dcbot_session");
}

#[laravel::test]
async fn auth_callback_rejects_a_missing_state_cookie(app: Application) {
    let callback = app
        .get("/api/auth/discord/callback?code=auth-code&state=some-state")
        .await;

    callback
        .assert_status(302)
        .assert_redirect_to("https://dcbot.example.test/dashboard?auth=state");
}

#[laravel::test]
async fn auth_callback_issues_a_session_for_a_guild_manager(app: Application) {
    let _http = client::fake()
        .with(
            "discord.com/api/v10/users/@me/guilds",
            json!([{ "id": GUILD_ID, "name": "Server", "permissions": "8" }]),
        )
        .with(
            "discord.com/api/v10/users/@me",
            json!({ "id": "123", "username": "admin", "global_name": "Admin" }),
        )
        .with("discord.com/api/v10/oauth2/token", json!({ "access_token": "token" }));

    let authorize = app.get("/api/auth/discord").await;
    let state = valid_state(authorize.header("location").unwrap());

    let callback = app
        .get(format!("/api/auth/discord/callback?code=auth-code&state={state}"))
        .with_cookies_from(&authorize)
        .await;

    callback
        .assert_status(302)
        .assert_redirect_to("https://dcbot.example.test/dashboard");
    callback.assert_cookie_present("dcbot_session");
    callback.assert_cookie_expired("dcbot_oauth_state");

    app.get("/api/auth/session")
        .with_cookies_from(&callback)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "user": { "id": "123", "name": "Admin" } }));
}

#[laravel::test]
async fn auth_callback_falls_back_to_the_username_without_a_global_name(app: Application) {
    let _http = client::fake()
        .with(
            "discord.com/api/v10/users/@me/guilds",
            json!([{ "id": GUILD_ID, "name": "Server", "permissions": "32" }]),
        )
        .with(
            "discord.com/api/v10/users/@me",
            json!({ "id": "123", "username": "plainuser" }),
        )
        .with("discord.com/api/v10/oauth2/token", json!({ "access_token": "token" }));

    let authorize = app.get("/api/auth/discord").await;
    let state = valid_state(authorize.header("location").unwrap());
    let callback = app
        .get(format!("/api/auth/discord/callback?code=auth-code&state={state}"))
        .with_cookies_from(&authorize)
        .await;

    app.get("/api/auth/session")
        .with_cookies_from(&callback)
        .await
        .assert_ok()
        .assert_json(json!({ "user": { "id": "123", "name": "plainuser" } }));
}

#[laravel::test]
async fn auth_callback_denies_a_user_who_cannot_manage_the_guild(app: Application) {
    let _http = client::fake()
        .with(
            "discord.com/api/v10/users/@me/guilds",
            json!([{ "id": GUILD_ID, "name": "Server", "permissions": "0" }]),
        )
        .with(
            "discord.com/api/v10/users/@me",
            json!({ "id": "123", "username": "member" }),
        )
        .with("discord.com/api/v10/oauth2/token", json!({ "access_token": "token" }));

    let authorize = app.get("/api/auth/discord").await;
    let state = valid_state(authorize.header("location").unwrap());
    let callback = app
        .get(format!("/api/auth/discord/callback?code=auth-code&state={state}"))
        .with_cookies_from(&authorize)
        .await;

    callback
        .assert_status(302)
        .assert_redirect_to("https://dcbot.example.test/dashboard?auth=denied");
    callback.assert_cookie_missing("dcbot_session");
}

#[laravel::test]
async fn auth_callback_reports_an_error_when_the_token_exchange_fails(app: Application) {
    let _http = client::fake().with("discord.com/api/v10/oauth2/token", 400);

    let authorize = app.get("/api/auth/discord").await;
    let state = valid_state(authorize.header("location").unwrap());
    let callback = app
        .get(format!("/api/auth/discord/callback?code=auth-code&state={state}"))
        .with_cookies_from(&authorize)
        .await;

    callback
        .assert_status(302)
        .assert_redirect_to("https://dcbot.example.test/dashboard?auth=error");
}

#[laravel::test]
async fn session_requires_a_cookie(app: Application) {
    app.get("/api/auth/session")
        .await
        .assert_unauthorized()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "error": "Not signed in" }));
}

#[laravel::test]
async fn session_rejects_a_forged_cookie(app: Application) {
    let forged = sign_session(
        "another-secret",
        &Session {
            user: SessionUser {
                id: "123".to_owned(),
                name: "Admin".to_owned(),
            },
            expires_at: now_ms() + 3_600_000,
        },
    );

    app.get("/api/auth/session")
        .cookie("dcbot_session", forged)
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn session_round_trips_a_signed_cookie(app: Application) {
    let cookie = session_cookie("123", "Admin");

    app.get("/api/auth/session")
        .cookie("dcbot_session", cookie)
        .await
        .assert_ok()
        .assert_json(json!({ "user": { "id": "123", "name": "Admin" } }));
}

#[laravel::test]
async fn logout_clears_the_session_cookie(app: Application) {
    let response = app.post("/api/auth/logout").await;

    response.assert_no_content();
    response.assert_cookie_expired("dcbot_session");
}

#[laravel::test]
async fn admin_overview_requires_a_session(app: Application) {
    app.get("/api/admin/overview")
        .await
        .assert_unauthorized()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "error": "Sign in with Discord to open the dashboard" }));
}

#[laravel::test]
async fn admin_overview_reports_discord_failures(app: Application) {
    let _http = client::fake().with("discord.com/api/v10/guilds/*", 500);

    app.get("/api/admin/overview")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_status(502)
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "error": "Could not load this server from Discord" }));
}

#[laravel::test]
async fn admin_overview_returns_the_guild_and_the_role_count(app: Application) {
    let _http = client::fake().with(
        "discord.com/api/v10/guilds/*",
        json!({
            "id": GUILD_ID,
            "name": "Server",
            "icon": "abc",
            "approximate_member_count": 42,
            "premium_subscription_count": 7
        }),
    );

    app.get("/api/admin/overview")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({
            "overview": {
                "guildId": GUILD_ID,
                "name": "Server",
                "iconUrl": format!("https://cdn.discordapp.com/icons/{GUILD_ID}/abc.png?size=128"),
                "memberCount": 42,
                "boosterCount": 7,
                "managedRoleCount": 0
            },
            "user": { "id": "123", "name": "Admin" }
        }));
}

#[laravel::test]
async fn admin_roles_requires_a_session(app: Application) {
    app.get("/api/admin/roles")
        .await
        .assert_unauthorized()
        .assert_json(json!({ "error": "Sign in with Discord to open the dashboard" }));
}

#[laravel::test]
async fn admin_roles_reports_discord_failures(app: Application) {
    let _http = client::fake().with("discord.com/api/v10/*", 500);

    app.get("/api/admin/roles")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_status(502)
        .assert_json(json!({ "error": "Could not read this server's roles from Discord" }));
}

#[laravel::test]
async fn admin_roles_judges_every_stored_role(app: Application) {
    let store = PostgresBoosterRoleStore::new(ENCRYPTION_KEY).unwrap();
    let now = now_ms();
    store
        .create(BoosterRoleRecord {
            guild_id: GUILD_ID.to_owned(),
            user_id: "352042144430817281".to_owned(),
            role_id: "900000000000000001".to_owned(),
            name: "My Booster Role".to_owned(),
            color: Some("#AABBCC".to_owned()),
            color2: None,
            icon: None,
            created_at: now,
            updated_at: now,
        })
        .await
        .unwrap();

    let _http = client::fake()
        .with(
            &format!("discord.com/api/v10/guilds/{GUILD_ID}/members/352042144430817281"),
            json!({ "premium_since": "2026-12-01T00:00:00.000000+00:00" }),
        )
        .with(
            &format!("discord.com/api/v10/guilds/{GUILD_ID}/members/bot-id"),
            json!({ "roles": ["bot-role-id"] }),
        )
        .with("discord.com/api/v10/users/@me", json!({ "id": "bot-id" }))
        .with(
            &format!("discord.com/api/v10/guilds/{GUILD_ID}/roles"),
            json!([
                { "id": "bot-role-id", "name": "Booster Bot", "position": 10, "permissions": "0" },
                { "id": "900000000000000001", "name": "My Booster Role", "position": 4, "permissions": "0" }
            ]),
        );

    let response = app
        .get("/api/admin/roles")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await;

    response.assert_ok().assert_header("cache-control", "no-store");
    let body = response.json();
    assert_eq!(body["reviews"]["roles"][0]["userId"], "352042144430817281");
    assert_eq!(body["reviews"]["guildId"], GUILD_ID);
    assert_eq!(body["reviews"]["roles"][0]["roleName"], "My Booster Role");
    assert_eq!(body["reviews"]["roles"][0]["result"]["valid"], true);
    assert_eq!(body["user"]["id"], "123");
}

#[laravel::test]
async fn diagnostics_requires_a_session(app: Application) {
    app.post("/api/admin/diagnostics")
        .json(json!({}))
        .await
        .assert_unauthorized()
        .assert_json(json!({ "error": "Sign in with Discord to open the dashboard" }));
}

#[laravel::test]
async fn diagnostics_judges_the_submitted_role(app: Application) {
    app.post("/api/admin/diagnostics")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .json(json!({
            "guildId": "guild",
            "userId": "user",
            "roleId": "role",
            "roleName": "My Booster Role",
            "roleManaged": true,
            "rolePermissions": [],
            "rolePosition": 4,
            "anchorPosition": 10,
            "storedGuildId": "guild",
            "storedUserId": "user",
            "storedRoleId": "role",
            "eligible": true
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "valid": true }));
}

#[laravel::test]
async fn diagnostics_rejects_malformed_input(app: Application) {
    app.post("/api/admin/diagnostics")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .json(json!({ "not": "valid" }))
        .await
        .assert_status(422)
        .assert_json(json!({ "error": "Invalid verification input" }));
}

#[laravel::test]
async fn unknown_api_routes_answer_with_a_json_404(app: Application) {
    app.get("/api/unknown")
        .await
        .assert_not_found()
        .assert_json(json!({ "message": "Not Found" }));
}

#[laravel::test]
async fn admin_overview_reports_a_missing_guild_configuration(_app: Application) {
    let app = app::testing::configure().with_envs([("DISCORD_GUILD_ID", "")]).create();

    app.get("/api/admin/overview")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_status(503)
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "error": "Dashboard data source is not configured" }));
}

#[laravel::test]
async fn admin_roles_reports_a_missing_guild_configuration(_app: Application) {
    let app = app::testing::configure().with_envs([("DISCORD_GUILD_ID", "")]).create();

    app.get("/api/admin/roles")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_status(503)
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "error": "Role data source is not configured" }));
}

#[laravel::test]
async fn admin_roles_reports_a_missing_bot_token(_app: Application) {
    let app = app::testing::configure().with_envs([("DISCORD_TOKEN", "")]).create();

    app.get("/api/admin/roles")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_status(503)
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "error": "Role data source is not configured" }));
}

#[laravel::test]
async fn api_answers_cors_preflight(app: Application) {
    let response = app
        .request(laravel::http::Method::OPTIONS, "/api/health")
        .header("origin", "https://example.test")
        .header("access-control-request-method", "GET")
        .await;

    response.assert_successful();
    response.assert_header("access-control-allow-origin", "*");
    response.assert_header_contains("access-control-allow-methods", "GET");
}

// Keep the cipher helper referenced so the compiler notices if the fixture key
// drifts from what the tests use.
#[test]
fn test_encryption_key_is_usable() {
    assert!(FieldCipher::new(ENCRYPTION_KEY).is_ok());
}

#[allow(dead_code)]
fn _role_types_are_linked(_: &dyn Fn() -> (NewRole, RoleEdit, CreatedRole)) {}

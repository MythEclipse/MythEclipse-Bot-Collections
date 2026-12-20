use std::time::{SystemTime, UNIX_EPOCH};

use laravel::Application;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

use app::services::session::{Session, SessionUser, sign_session};

const GUILD_ID: &str = "1206212469148749834";
const SESSION_SECRET: &str = "booster-role-test-session-secret";

fn session_cookie(user_id: &str, name: &str) -> String {
    let expires_at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64 + 3_600_000;

    sign_session(
        SESSION_SECRET,
        &Session {
            user: SessionUser {
                id: user_id.to_owned(),
                name: name.to_owned(),
            },
            expires_at,
        },
    )
}

#[laravel::test]
async fn landing_page_renders_through_inertia(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Landing")
        .has_count("products", 2)
        .first("products", |product| {
            product
                .equals("id", "booster-role")
                .equals("command", "/booster-role claim")
                .etc()
        })
        .etc();
}

#[laravel::test]
async fn dashboard_asks_a_signed_out_visitor_to_sign_in(app: Application) {
    app.get("/dashboard")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("signedIn", false)
        .equals("overview", serde_json::Value::Null)
        .equals("roles", serde_json::Value::Null);
}

#[laravel::test]
async fn dashboard_passes_the_auth_notice_from_the_callback(app: Application) {
    app.get("/dashboard?auth=denied")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("auth", "denied");
}

#[laravel::test]
async fn dashboard_loads_overview_and_roles_for_a_signed_in_visitor(app: Application) {
    let _http = client::fake()
        .with(
            &format!("discord.com/api/v10/guilds/{GUILD_ID}/members/bot-id"),
            json!({ "roles": ["bot-role-id"] }),
        )
        .with("discord.com/api/v10/users/@me", json!({ "id": "bot-id" }))
        .with(
            &format!("discord.com/api/v10/guilds/{GUILD_ID}/roles"),
            json!([{ "id": "bot-role-id", "name": "Booster Bot", "position": 10, "permissions": "0" }]),
        )
        .with(
            &format!("discord.com/api/v10/guilds/{GUILD_ID}?*"),
            json!({
                "id": GUILD_ID,
                "name": "Server",
                "icon": null,
                "approximate_member_count": 42,
                "premium_subscription_count": 7
            }),
        );

    app.get("/dashboard")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("signedIn", true)
        .equals("user.name", "Admin")
        .has("overview")
        .equals("overview.name", "Server")
        .equals("overview.memberCount", 42)
        .equals("roles.guildId", GUILD_ID)
        .equals("guildId", GUILD_ID)
        .equals("overviewError", serde_json::Value::Null)
        .equals("rolesError", serde_json::Value::Null);
}

#[laravel::test]
async fn dashboard_reports_discord_failures_as_page_props(app: Application) {
    let _http = client::fake().with("discord.com/api/v10/*", 500);

    app.get("/dashboard")
        .cookie("dcbot_session", session_cookie("123", "Admin"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("signedIn", true)
        .has("overviewError")
        .has("rolesError");
}

#[laravel::test]
async fn legal_documents_render_for_each_bot_and_kind(app: Application) {
    app.get("/apps/booster-role/privacy")
        .await
        .assert_ok()
        .assert_inertia()
        .component("LegalDocument")
        .equals("slug", "booster-role")
        .equals("kind", "privacy");

    app.get("/apps/booster-role/terms")
        .await
        .assert_ok()
        .assert_inertia()
        .component("LegalDocument")
        .equals("slug", "booster-role")
        .equals("kind", "terms");

    app.get("/apps/gmw/privacy")
        .await
        .assert_ok()
        .assert_inertia()
        .component("LegalDocument")
        .equals("slug", "gmw")
        .equals("kind", "privacy");

    app.get("/apps/gmw/terms")
        .await
        .assert_ok()
        .assert_inertia()
        .component("LegalDocument")
        .equals("slug", "gmw")
        .equals("kind", "terms");
}

#[laravel::test]
async fn an_unknown_legal_slug_still_renders_the_document_page(app: Application) {
    app.get("/apps/unknown/privacy")
        .await
        .assert_ok()
        .assert_inertia()
        .component("LegalDocument")
        .equals("slug", "unknown")
        .equals("kind", "privacy");
}

#[laravel::test]
async fn old_help_routes_redirect_to_the_landing_page_section(app: Application) {
    for path in ["/support", "/privacy", "/terms"] {
        app.get(path).await.assert_redirect_to("/#help");
    }
}

#[laravel::test]
async fn unknown_pages_render_the_not_found_page(app: Application) {
    app.get("/does-not-exist").await.assert_not_found();
}

#[laravel::test]
async fn the_health_route_answers(app: Application) {
    app.get("/up").await.assert_ok();
}

use laravel::Application;
use laravel::http::Method;
use laravel::http::client;
use serde_json::json;

use app::discord::commands::{booster_role_command, guild_commands_url, register_guild_commands};

#[test]
fn command_definition_matches_the_published_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/slash-command.json"
        ))
        .unwrap(),
    )
    .unwrap();

    assert_eq!(booster_role_command(), fixture);
}

#[test]
fn guild_command_url_is_scoped_to_the_application_and_guild() {
    assert_eq!(
        guild_commands_url("client-1", "guild-1"),
        "https://discord.com/api/v10/applications/client-1/guilds/guild-1/commands"
    );
}

#[laravel::test]
async fn register_guild_commands_replaces_the_guilds_command_list(_app: Application) {
    let http = client::fake().with("discord.com/api/v10/applications/*", json!([]));

    register_guild_commands("client-1", "guild-1", "bot-token")
        .await
        .unwrap();

    http.assert_sent(|request| {
        request.method() == Method::PUT
            && request.url() == "https://discord.com/api/v10/applications/client-1/guilds/guild-1/commands"
            && request.has_header("authorization", "Bot bot-token")
            && request.data()[0]["name"] == "booster-role"
            && request.data()[0]["options"]
                .as_array()
                .is_some_and(|options| options.len() == 8)
    });
    http.assert_sent_count(1);
}

#[laravel::test]
async fn register_guild_commands_reports_an_unsuccessful_response(_app: Application) {
    let _http = client::fake().with("discord.com/api/v10/applications/*", 403);

    let error = register_guild_commands("client-1", "guild-1", "bot-token")
        .await
        .unwrap_err();

    assert!(error.contains("403"), "unexpected error: {error}");
}

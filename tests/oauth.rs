use app::services::oauth::{DiscordGuild, authorize_url, can_manage_guild, find_manageable_guild};

const GUILD: &str = "1206212469148749834";

fn guild(id: &str, permissions: &str) -> DiscordGuild {
    DiscordGuild {
        id: id.to_owned(),
        name: "Server".to_owned(),
        permissions: permissions.to_owned(),
    }
}

#[test]
fn authorize_url_matches_the_discord_contract() {
    let url = authorize_url(
        "client-1",
        "https://dcbot.asepharyana.my.id/api/auth/discord/callback",
        "state-1",
    );

    assert!(url.starts_with("https://discord.com/oauth2/authorize?"));
    assert!(url.contains("client_id=client-1"));
    assert!(url.contains("redirect_uri=https%3A%2F%2Fdcbot.asepharyana.my.id%2Fapi%2Fauth%2Fdiscord%2Fcallback"));
    assert!(url.contains("response_type=code"));
    assert!(url.contains("scope=identify+guilds"));
    assert!(url.contains("state=state-1"));
    assert!(url.contains("prompt=none"));
}

#[test]
fn administrator_and_manage_guild_bits_allow_management() {
    assert!(can_manage_guild("8"));
    assert!(can_manage_guild("32"));
    assert!(can_manage_guild("40"));
    assert!(can_manage_guild(&(0x8u64 | 0x400u64).to_string()));
}

#[test]
fn other_or_missing_permissions_do_not() {
    assert!(!can_manage_guild("0"));
    assert!(!can_manage_guild("1"));
    assert!(!can_manage_guild(""));
    assert!(!can_manage_guild("nonsense"));
    assert!(!can_manage_guild("-1"));
}

#[test]
fn find_manageable_guild_requires_the_configured_id_and_permission() {
    let guilds = vec![guild("other", "8"), guild(GUILD, "0"), guild("third", "32")];

    assert!(find_manageable_guild(&guilds, GUILD).is_none());
    assert_eq!(find_manageable_guild(&guilds, "other").unwrap().id, "other");
    assert_eq!(find_manageable_guild(&guilds, "third").unwrap().id, "third");
    assert!(find_manageable_guild(&[], GUILD).is_none());
}

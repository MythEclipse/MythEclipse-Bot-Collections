use laravel::Application;

use app::config::Settings;
use app::discord::events::{BOOST_GREETINGS, EligibilityChange, eligibility_changed, greeting_for};
use app::domain::boost_eligibility::assert_boost_eligibility;
use app::domain::errors::BoosterRoleError;
use app::domain::permissions::FORBIDDEN_ROLE_PERMISSIONS;
use app::domain::role_guards::{
    ExistingRole, ManagedRoleIdentity, assert_can_manage_stored_role, assert_cosmetic_permissions,
    assert_role_name_is_available, assert_role_position_is_safe, normalize_hex_color, normalize_optional_hex_color,
    validate_role_name,
};
use app::domain::verification::{VerificationInput, verify_booster_role};
use app::services::booster_role_store::BoosterRoleRecord;
use app::services::catalog::bot_products;
use app::services::disclosure::{DisclosureLinks, my_data_message, privacy_message};
use app::services::guild_overview::{GuildSnapshot, load_guild_overview};
use app::services::managed_roles::permission_bits;
use app::support::retry::{backoff_ms, is_transient_network_error};

#[test]
fn boost_eligibility_allows_users_who_are_currently_boosting() {
    assert!(assert_boost_eligibility(true).is_ok());
}

#[test]
fn boost_eligibility_rejects_users_who_are_not_currently_boosting() {
    let error = assert_boost_eligibility(false).unwrap_err();
    assert_eq!(
        error,
        BoosterRoleError::Permission("User must be currently boosting to claim a custom role".to_owned())
    );
}

#[test]
fn role_guards_reject_a_name_already_used_by_an_unmanaged_role() {
    let error = assert_role_name_is_available(
        "VIP",
        &[
            ExistingRole {
                id: "role-1".to_owned(),
                name: "VIP".to_owned(),
            },
            ExistingRole {
                id: "role-2".to_owned(),
                name: "Member".to_owned(),
            },
        ],
    )
    .unwrap_err();

    assert!(error.user_message().contains("Role name is already used"));
}

#[test]
fn role_guards_allow_managing_only_the_role_stored_for_the_requesting_user() {
    let stored = ManagedRoleIdentity {
        guild_id: "guild".to_owned(),
        user_id: "user".to_owned(),
        role_id: "managed-role".to_owned(),
    };

    let wrong_user = ManagedRoleIdentity {
        guild_id: "guild".to_owned(),
        user_id: "attacker".to_owned(),
        role_id: "managed-role".to_owned(),
    };
    assert!(
        assert_can_manage_stored_role(&stored, &wrong_user)
            .unwrap_err()
            .user_message()
            .contains("Role is not owned by this user")
    );

    let wrong_role = ManagedRoleIdentity {
        guild_id: "guild".to_owned(),
        user_id: "user".to_owned(),
        role_id: "other-role".to_owned(),
    };
    assert!(
        assert_can_manage_stored_role(&stored, &wrong_role)
            .unwrap_err()
            .user_message()
            .contains("Role is not bot-managed")
    );

    assert!(assert_can_manage_stored_role(&stored, &stored).is_ok());
}

#[test]
fn role_guards_reject_dangerous_permissions() {
    for permission in FORBIDDEN_ROLE_PERMISSIONS {
        let error = assert_cosmetic_permissions(&[permission.to_owned()]).unwrap_err();
        assert!(error.user_message().contains("Booster roles must be cosmetic"));
    }

    assert!(assert_cosmetic_permissions(&[]).is_ok());
}

#[test]
fn role_guards_reject_role_positions_at_or_above_the_anchor_role() {
    assert!(assert_role_position_is_safe(10, 10).is_err());
    assert!(assert_role_position_is_safe(11, 10).is_err());
    assert!(assert_role_position_is_safe(9, 10).is_ok());
}

#[test]
fn role_guards_validate_role_names_and_hex_colors() {
    assert_eq!(validate_role_name("  My Booster Role  ").unwrap(), "My Booster Role");
    assert!(
        validate_role_name("@everyone")
            .unwrap_err()
            .user_message()
            .contains("Role name is not allowed")
    );
    assert!(
        validate_role_name("ab")
            .unwrap_err()
            .user_message()
            .contains("Role name must be 3-32 characters")
    );
    assert_eq!(normalize_hex_color("#aabbcc").unwrap(), "#AABBCC");
    assert!(
        normalize_hex_color("blue")
            .unwrap_err()
            .user_message()
            .contains("Color must be a hex value")
    );
    assert_eq!(normalize_optional_hex_color(Some("")).unwrap(), None);
    assert_eq!(normalize_optional_hex_color(None).unwrap(), None);
    assert_eq!(
        normalize_optional_hex_color(Some("#aabbcc")).unwrap().as_deref(),
        Some("#AABBCC")
    );
}

fn cosmetic_input() -> VerificationInput {
    VerificationInput {
        guild_id: "guild".to_owned(),
        user_id: "user".to_owned(),
        role_id: "role".to_owned(),
        role_name: "My Booster Role".to_owned(),
        role_managed: true,
        role_permissions: vec![],
        role_position: 4,
        anchor_position: 10,
        stored_guild_id: "guild".to_owned(),
        stored_user_id: "user".to_owned(),
        stored_role_id: "role".to_owned(),
        eligible: true,
    }
}

#[test]
fn verification_accepts_a_cosmetic_role_below_the_anchor() {
    let result = verify_booster_role(&cosmetic_input());

    assert!(result.valid);
    assert_eq!(result.checks.len(), 5);
    assert_eq!(result.checks[0].label, "Booster eligibility");
    assert_eq!(result.checks[1].label, "Role ownership");
    assert_eq!(result.checks[2].label, "Bot-managed role");
    assert_eq!(result.checks[3].label, "Cosmetic permissions");
    assert_eq!(result.checks[4].label, "Safe role position");
}

#[test]
fn verification_rejects_a_role_with_elevated_permissions_and_unsafe_position() {
    let mut input = cosmetic_input();
    input.role_permissions = vec!["8".to_owned()];
    input.role_position = 10;
    input.eligible = false;

    let result = verify_booster_role(&input);

    assert!(!result.valid);
    let failing: Vec<&str> = result
        .checks
        .iter()
        .filter(|check| !check.passed)
        .map(|check| check.label.as_str())
        .collect();
    assert_eq!(
        failing,
        vec!["Booster eligibility", "Cosmetic permissions", "Safe role position"]
    );
}

#[test]
fn permission_bits_reports_set_bits_and_unparsed_values() {
    assert_eq!(permission_bits("0"), Vec::<String>::new());
    assert_eq!(permission_bits(""), Vec::<String>::new());
    assert_eq!(permission_bits("8"), vec!["3"]);
    assert_eq!(permission_bits("9"), vec!["0", "3"]);
    assert_eq!(permission_bits("nonsense"), vec!["unparsed"]);
}

#[test]
fn overview_degrades_the_role_count_to_null() {
    let overview = load_guild_overview(
        GuildSnapshot {
            id: "guild".to_owned(),
            name: "Server".to_owned(),
            icon_url: None,
            member_count: 12,
            booster_count: 3,
        },
        None,
        "2026-12-20T00:00:00.000Z".to_owned(),
    );

    assert_eq!(overview.managed_role_count, None);
    assert_eq!(overview.member_count, 12);
    assert_eq!(overview.booster_count, 3);
}

#[test]
fn greetings_match_the_published_variants() {
    let fixture: Vec<String> = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/greetings.json")).unwrap(),
    )
    .unwrap();

    assert_eq!(BOOST_GREETINGS.len(), fixture.len());
    for (index, template) in fixture.iter().enumerate() {
        assert_eq!(greeting_for(index, "user-123"), template.replace("{user}", "user-123"));
    }
    assert_eq!(greeting_for(5, "user-123"), greeting_for(0, "user-123"));
    assert!(greeting_for(0, "user-123").contains("/booster-role claim"));
}

#[test]
fn eligibility_changes_are_classified() {
    assert_eq!(eligibility_changed(true, false), EligibilityChange::Lost);
    assert_eq!(eligibility_changed(false, true), EligibilityChange::Gained);
    assert_eq!(eligibility_changed(true, true), EligibilityChange::Unchanged);
    assert_eq!(eligibility_changed(false, false), EligibilityChange::Unchanged);
}

fn disclosure() -> DisclosureLinks {
    DisclosureLinks {
        privacy_policy_url: "https://dcbot.asepharyana.my.id/apps/booster-role/privacy".to_owned(),
        terms_of_service_url: "https://dcbot.asepharyana.my.id/apps/booster-role/terms".to_owned(),
        contact_email: "superaseph@gmail.com".to_owned(),
        retention_days: 29,
    }
}

#[test]
fn privacy_reply_discloses_storage_and_deletion_route() {
    let message = privacy_message(&disclosure());

    assert!(message.starts_with("**What this bot stores about you**"));
    assert!(message.contains("• your Discord user id — encrypted at rest"));
    assert!(message.contains("• email **superaseph@gmail.com**"));
    assert!(message.contains("Records are kept at most **29 days**"));
    assert!(message.contains("Privacy policy: https://dcbot.asepharyana.my.id/apps/booster-role/privacy"));
    assert!(message.contains("Terms of service: https://dcbot.asepharyana.my.id/apps/booster-role/terms"));
}

#[test]
fn mydata_reply_describes_the_stored_record_or_nothing() {
    assert_eq!(
        my_data_message(None, 29),
        "This bot stores nothing about you in this server. Claim a role with `/booster-role claim` and a record will exist for as long as you keep it."
    );

    let record = BoosterRoleRecord {
        guild_id: "guild".to_owned(),
        user_id: "user".to_owned(),
        role_id: "role".to_owned(),
        name: "My Booster Role".to_owned(),
        color: Some("#AABBCC".to_owned()),
        color2: Some("#CCDDEE".to_owned()),
        icon: None,
        created_at: 1_767_225_600_000, // 2026-01-01T00:00:00Z
        updated_at: 1_767_225_600_000,
    };

    let message = my_data_message(Some(&record), 29);
    assert!(message.contains("• Discord user id: `user` — stored encrypted, never in plaintext"));
    assert!(message.contains("• Your role: <@&role> (`role`)"));
    assert!(message.contains("• Colours: #AABBCC → #CCDDEE"));
    assert!(message.contains("• Icon: none"));
    assert!(message.contains("• Created: 2026-01-01 · last changed: 2026-01-01"));
    assert!(message.contains("Kept at most **29 days**"));
}

#[test]
fn catalog_serves_the_two_bots_in_order() {
    let products = bot_products();

    assert_eq!(products.len(), 2);
    assert_eq!(products[0].id, "booster-role");
    assert_eq!(products[0].status, "available");
    assert_eq!(products[0].command.as_deref(), Some("/booster-role claim"));
    assert_eq!(products[0].dashboard_url.as_deref(), Some("/dashboard"));
    assert_eq!(products[1].id, "gmw");
    assert_eq!(
        products[1].dashboard_url.as_deref(),
        Some("https://gmw.asepharyana.my.id")
    );
}

#[test]
fn retry_helpers_recognise_transient_network_errors() {
    assert!(is_transient_network_error("getaddrinfo EAI_AGAIN discord.com"));
    assert!(is_transient_network_error("connection refused"));
    assert!(is_transient_network_error("dns error: failed to lookup address"));
    assert!(!is_transient_network_error("Missing Permissions"));
    assert!(!is_transient_network_error("401 Unauthorized"));

    assert_eq!(backoff_ms(1), 1_000);
    assert_eq!(backoff_ms(2), 2_000);
    assert_eq!(backoff_ms(3), 4_000);
    assert_eq!(backoff_ms(4), 8_000);
    assert_eq!(backoff_ms(5), 15_000);
    assert_eq!(backoff_ms(10), 15_000);
}

#[test]
fn settings_derive_urls_and_defaults() {
    let settings = Settings {
        discord_token: None,
        discord_client_id: Some("client".to_owned()),
        discord_client_secret: None,
        discord_guild_id: Some("guild".to_owned()),
        session_secret: None,
        public_base_url: "https://dcbot.example.test".to_owned(),
        database_url: None,
        anchor_role_id: None,
        eligibility_role_id: "1206431347925852162".to_owned(),
        cleanup_interval_ms: 300_000,
        greeting_channel_id: None,
        encryption_key: None,
        retention_days: 29,
        retention_ms: 29 * 86_400_000,
        privacy_url: "https://dcbot.example.test/apps/booster-role/privacy".to_owned(),
        terms_url: "https://dcbot.example.test/apps/booster-role/terms".to_owned(),
        contact_email: "superaseph@gmail.com".to_owned(),
    };

    assert_eq!(
        settings.callback_url(),
        "https://dcbot.example.test/api/auth/discord/callback"
    );
    assert!(settings.is_secure_base());

    let plain = Settings {
        public_base_url: "http://localhost:4025".to_owned(),
        ..settings
    };
    assert!(!plain.is_secure_base());
}

#[test]
fn config_compatibility_caps_and_defaults() {
    use app::config::{cleanup_interval_ms, retention_days};

    assert_eq!(retention_days(None), 29.0);
    assert_eq!(retention_days(Some("")), 29.0);
    assert_eq!(retention_days(Some("0")), 29.0);
    assert_eq!(retention_days(Some("-3")), 29.0);
    assert_eq!(retention_days(Some("abc")), 29.0);
    assert_eq!(retention_days(Some("7")), 7.0);
    assert_eq!(retention_days(Some("30")), 30.0);
    assert_eq!(retention_days(Some("45")), 30.0);
    assert_eq!(retention_days(Some("1e400")), 29.0);

    assert_eq!(cleanup_interval_ms(None), 300_000);
    assert_eq!(cleanup_interval_ms(Some("")), 300_000);
    assert_eq!(cleanup_interval_ms(Some("0")), 300_000);
    assert_eq!(cleanup_interval_ms(Some("abc")), 300_000);
    assert_eq!(cleanup_interval_ms(Some("60000")), 60_000);
    assert_eq!(cleanup_interval_ms(Some("0.5")), 1);
}

#[laravel::test]
async fn settings_from_the_test_environment_keep_the_legacy_defaults(_app: Application) {
    let settings = Settings::from_config();

    assert_eq!(settings.eligibility_role_id, "1206431347925852162");
    assert_eq!(settings.cleanup_interval_ms, 300_000);
    assert_eq!(settings.retention_days, 29);
    assert_eq!(settings.retention_ms, 29 * 86_400_000);
    assert_eq!(
        settings.privacy_url,
        "https://dcbot.asepharyana.my.id/apps/booster-role/privacy"
    );
    assert_eq!(
        settings.terms_url,
        "https://dcbot.asepharyana.my.id/apps/booster-role/terms"
    );
    assert_eq!(settings.contact_email, "superaseph@gmail.com");
    assert_eq!(settings.public_base_url, "https://dcbot.example.test");
    assert_eq!(
        settings.callback_url(),
        "https://dcbot.example.test/api/auth/discord/callback"
    );
    assert!(settings.anchor_role_id.is_none());
    assert!(settings.greeting_channel_id.is_none());
}

#[test]
fn public_base_url_loses_trailing_slashes() {
    use app::config::normalize_base_url;

    assert_eq!(
        normalize_base_url("https://dcbot.example.test/"),
        "https://dcbot.example.test"
    );
    assert_eq!(
        normalize_base_url("https://dcbot.example.test"),
        "https://dcbot.example.test"
    );
    assert_eq!(normalize_base_url("http://localhost:4025//"), "http://localhost:4025");
    assert_eq!(
        normalize_base_url("https://dcbot.example.test/base/"),
        "https://dcbot.example.test/base"
    );
}

#[tokio::test]
async fn transient_retry_retries_until_success() {
    use std::sync::atomic::{AtomicU32, Ordering};

    let calls = AtomicU32::new(0);
    let result: Result<u32, String> = app::support::retry::with_transient_retry("test", 5, || {
        let attempt = calls.fetch_add(1, Ordering::SeqCst) + 1;
        async move {
            if attempt < 3 {
                Err("connection refused".to_owned())
            } else {
                Ok(attempt)
            }
        }
    })
    .await;

    assert_eq!(result.unwrap(), 3);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn transient_retry_stops_on_a_non_transient_error() {
    use std::sync::atomic::{AtomicU32, Ordering};

    let calls = AtomicU32::new(0);
    let result: Result<(), String> = app::support::retry::with_transient_retry("test", 5, || {
        calls.fetch_add(1, Ordering::SeqCst);
        async { Err("Missing Permissions".to_owned()) }
    })
    .await;

    assert_eq!(result.unwrap_err(), "Missing Permissions");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn transient_retry_gives_up_after_the_last_attempt() {
    use std::sync::atomic::{AtomicU32, Ordering};

    let calls = AtomicU32::new(0);
    let result: Result<(), String> = app::support::retry::with_transient_retry("test", 2, || {
        calls.fetch_add(1, Ordering::SeqCst);
        async { Err("dns error: failed to lookup address".to_owned()) }
    })
    .await;

    assert!(result.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn dashboard_loaders_report_missing_configuration() {
    use app::http::handlers::admin::{load_overview, load_roles};

    let mut settings = Settings {
        discord_token: None,
        discord_client_id: None,
        discord_client_secret: None,
        discord_guild_id: None,
        session_secret: None,
        public_base_url: "https://dcbot.example.test".to_owned(),
        database_url: None,
        anchor_role_id: None,
        eligibility_role_id: "1206431347925852162".to_owned(),
        cleanup_interval_ms: 300_000,
        greeting_channel_id: None,
        encryption_key: None,
        retention_days: 29,
        retention_ms: 29 * 86_400_000,
        privacy_url: "https://dcbot.example.test/apps/booster-role/privacy".to_owned(),
        terms_url: "https://dcbot.example.test/apps/booster-role/terms".to_owned(),
        contact_email: "superaseph@gmail.com".to_owned(),
    };

    assert_eq!(
        load_overview(&settings).await.unwrap_err(),
        "DISCORD_GUILD_ID is not set"
    );
    assert_eq!(load_roles(&settings).await.unwrap_err(), "DISCORD_GUILD_ID is not set");

    settings.discord_guild_id = Some("guild".to_owned());
    assert_eq!(
        load_overview(&settings).await.unwrap_err(),
        "DISCORD_TOKEN is not set, so the guild cannot be read"
    );
    assert_eq!(load_roles(&settings).await.unwrap_err(), "DISCORD_TOKEN is not set");
}

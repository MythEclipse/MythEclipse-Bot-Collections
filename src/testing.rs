use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
            // Application settings the tests rely on. Values that a test wants to
            // vary are overridden per test with `with_envs`.
            ("APP_URL", "https://dcbot.example.test"),
            ("PUBLIC_BASE_URL", "https://dcbot.example.test"),
            ("DISCORD_CLIENT_ID", "test-client-id"),
            ("DISCORD_CLIENT_SECRET", "test-client-secret"),
            ("DISCORD_GUILD_ID", "1206212469148749834"),
            ("DISCORD_TOKEN", "test-bot-token"),
            ("SESSION_SECRET", "booster-role-test-session-secret"),
            ("BOOSTER_ENCRYPTION_KEY", "booster-role-test-encryption-key"),
            ("BOOSTER_ELIGIBILITY_ROLE_ID", "1206431347925852162"),
        ])
        .refresh_database()
}

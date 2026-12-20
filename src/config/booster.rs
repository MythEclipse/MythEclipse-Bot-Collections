use laravel::config::Section;

/// The Discord application credentials and bot token.
///
/// Every field is optional in the section because the bot process and the web
/// process read different secret sets. Each caller requires the values it needs
/// when it uses them, so a missing secret fails the bot boot or the OAuth flow
/// instead of refusing to start the other process.
#[derive(Debug, Clone, Section)]
pub struct Discord {
    #[env("DISCORD_TOKEN")]
    pub token: Option<String>,
    #[env("DISCORD_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("DISCORD_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    #[env("DISCORD_GUILD_ID")]
    pub guild_id: Option<String>,
}

/// Booster Role bot settings.
#[derive(Debug, Clone, Section)]
pub struct Booster {
    #[env("BOOSTER_ROLE_ANCHOR_ROLE_ID")]
    pub anchor_role_id: Option<String>,
    #[env("BOOSTER_ELIGIBILITY_ROLE_ID", default = "1206431347925852162")]
    pub eligibility_role_id: String,
    #[env("BOOST_CLEANUP_INTERVAL_MS")]
    pub cleanup_interval_ms: Option<String>,
    #[env("BOOSTER_GREETING_CHANNEL_ID")]
    pub greeting_channel_id: Option<String>,
    #[env("BOOSTER_ENCRYPTION_KEY")]
    pub encryption_key: Option<String>,
    #[env("BOOSTER_RETENTION_DAYS")]
    pub retention_days: Option<String>,
    #[env(
        "BOOSTER_PRIVACY_URL",
        default = "https://dcbot.asepharyana.my.id/apps/booster-role/privacy"
    )]
    pub privacy_url: String,
    #[env(
        "BOOSTER_TERMS_URL",
        default = "https://dcbot.asepharyana.my.id/apps/booster-role/terms"
    )]
    pub terms_url: String,
    #[env("BOOSTER_CONTACT_EMAIL", default = "superaseph@gmail.com")]
    pub contact_email: String,
}

/// Dashboard web settings.
#[derive(Debug, Clone, Section)]
pub struct Web {
    #[env("SESSION_SECRET")]
    pub session_secret: Option<String>,
    #[env("PUBLIC_BASE_URL", default = "https://dcbot.asepharyana.my.id")]
    pub public_base_url: String,
}

/// The database URL, read so the dashboard can tell "no database configured"
/// (the legacy 503 branch) from "the database is configured but failed".
#[derive(Debug, Clone, Section)]
pub struct DatabaseSettings {
    #[env("DATABASE_URL")]
    pub url: Option<String>,
}

/// Developer policy caps stored API data at 30 days; 29 leaves room for clock skew.
const DEFAULT_RETENTION_DAYS: f64 = 29.0;
const MAX_RETENTION_DAYS: f64 = 30.0;
const DEFAULT_CLEANUP_INTERVAL_MS: u64 = 5 * 60 * 1000;

/// The environment resolved into the values the application actually uses.
#[derive(Debug, Clone)]
pub struct Settings {
    pub discord_token: Option<String>,
    pub discord_client_id: Option<String>,
    pub discord_client_secret: Option<String>,
    pub discord_guild_id: Option<String>,
    pub session_secret: Option<String>,
    pub public_base_url: String,
    pub database_url: Option<String>,
    pub anchor_role_id: Option<String>,
    pub eligibility_role_id: String,
    pub cleanup_interval_ms: u64,
    pub greeting_channel_id: Option<String>,
    pub encryption_key: Option<String>,
    pub retention_days: i64,
    pub retention_ms: i64,
    pub privacy_url: String,
    pub terms_url: String,
    pub contact_email: String,
}

impl Settings {
    pub fn from_config() -> Self {
        let config = laravel::config();
        let discord = config.section::<Discord>().clone();
        let booster = config.section::<Booster>().clone();
        let web = config.section::<Web>().clone();
        let database = config.section::<DatabaseSettings>().clone();

        let retention_days = retention_days(booster.retention_days.as_deref());
        let retention_ms = (retention_days * 86_400_000.0) as i64;

        Self {
            discord_token: present(discord.token),
            discord_client_id: present(discord.client_id),
            discord_client_secret: present(discord.client_secret),
            discord_guild_id: present(discord.guild_id),
            session_secret: present(web.session_secret),
            public_base_url: normalize_base_url(&web.public_base_url),
            database_url: present(database.url),
            anchor_role_id: present(booster.anchor_role_id),
            eligibility_role_id: booster.eligibility_role_id,
            cleanup_interval_ms: cleanup_interval_ms(booster.cleanup_interval_ms.as_deref()),
            greeting_channel_id: present(booster.greeting_channel_id),
            encryption_key: present(booster.encryption_key),
            retention_days: retention_ms_rounded_days(retention_ms),
            retention_ms,
            privacy_url: booster.privacy_url,
            terms_url: booster.terms_url,
            contact_email: booster.contact_email,
        }
    }

    /// Must match the redirect registered on the Discord application, byte for byte.
    pub fn callback_url(&self) -> String {
        format!("{}/api/auth/discord/callback", self.public_base_url)
    }

    pub fn is_secure_base(&self) -> bool {
        self.public_base_url.starts_with("https://")
    }
}

/// The OAuth redirect URI is built from this value, so a trailing slash would
/// produce `//api/auth/discord/callback`, which Discord does not match.
pub fn normalize_base_url(url: &str) -> String {
    url.trim_end_matches('/').to_owned()
}

fn present(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub fn retention_days(configured: Option<&str>) -> f64 {
    let parsed = configured.and_then(|value| value.trim().parse::<f64>().ok());
    match parsed {
        Some(days) if days.is_finite() && days > 0.0 => days.min(MAX_RETENTION_DAYS),
        _ => DEFAULT_RETENTION_DAYS,
    }
}

fn retention_ms_rounded_days(retention_ms: i64) -> i64 {
    (retention_ms as f64 / 86_400_000.0).round() as i64
}

pub fn cleanup_interval_ms(configured: Option<&str>) -> u64 {
    let parsed = configured.and_then(|value| value.trim().parse::<f64>().ok());
    match parsed {
        Some(ms) if ms.is_finite() && ms != 0.0 => {
            if ms < 1.0 {
                1
            } else {
                ms as u64
            }
        }
        _ => DEFAULT_CLEANUP_INTERVAL_MS,
    }
}

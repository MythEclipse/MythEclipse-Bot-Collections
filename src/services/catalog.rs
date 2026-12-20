use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotProduct {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub status: String,
    pub accent: String,
    /// The slash command a member actually types, when the bot has one.
    pub command: Option<String>,
    /// External or internal URL for the bot's dashboard; defaults to /dashboard.
    pub dashboard_url: Option<String>,
}

/// Every bot in the collection, in the order the landing page shows them.
pub fn bot_products() -> Vec<BotProduct> {
    vec![
        BotProduct {
            id: "booster-role".to_owned(),
            slug: "booster-role".to_owned(),
            name: "Booster Role".to_owned(),
            tagline: "Cosmetic roles that respect your server.".to_owned(),
            description: "Give boosters a safe, polished way to express themselves without touching staff permissions."
                .to_owned(),
            status: "available".to_owned(),
            accent: "#c6f36b".to_owned(),
            command: Some("/booster-role claim".to_owned()),
            dashboard_url: Some("/dashboard".to_owned()),
        },
        BotProduct {
            id: "gmw".to_owned(),
            slug: "gmw".to_owned(),
            name: "Nous (GMW)".to_owned(),
            tagline: "Automated AI moderation that catches rule breaks and split-message bypasses.".to_owned(),
            description: "Monitors text, edits, attachments, and nicknames in non-NSFW channels, automatically removing violating messages and resetting offensive nicknames."
                .to_owned(),
            status: "available".to_owned(),
            accent: "#38bdf8".to_owned(),
            command: None,
            dashboard_url: Some("https://gmw.asepharyana.my.id".to_owned()),
        },
    ]
}

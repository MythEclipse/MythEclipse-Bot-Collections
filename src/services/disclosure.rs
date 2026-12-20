use crate::services::booster_role_store::BoosterRoleRecord;

/// Replies that disclose what the bot stores and how to get it deleted.
///
/// The developer policy asks that users be told about their data, and a link on a
/// website is easy to never see. A member who just ran `/booster-role claim` can
/// ask the bot itself, in the same place, and get an answer that reflects what is
/// actually stored for them.
#[derive(Debug, Clone)]
pub struct DisclosureLinks {
    pub privacy_policy_url: String,
    pub terms_of_service_url: String,
    pub contact_email: String,
    pub retention_days: i64,
}

pub fn privacy_message(links: &DisclosureLinks) -> String {
    [
        "**What this bot stores about you**".to_owned(),
        "• your Discord user id — encrypted at rest, and only so the role can be proven to be yours".to_owned(),
        "• the server (guild) id".to_owned(),
        "• the id, name, colours and icon of the role the bot created for you".to_owned(),
        "• when the record was created and last changed".to_owned(),
        String::new(),
        "It does **not** store your username, avatar, messages, presence, activity or email. It reads no message content and no online status.".to_owned(),
        String::new(),
        "**How to have it deleted**".to_owned(),
        "• `/booster-role delete` — deletes your role and its record immediately".to_owned(),
        "• stop boosting — the role and record are removed automatically".to_owned(),
        format!("• email **{}** for anything a command cannot cover", links.contact_email),
        String::new(),
        format!("Records are kept at most **{} days**, then deleted automatically.", links.retention_days),
        String::new(),
        format!("Privacy policy: {}", links.privacy_policy_url),
        format!("Terms of service: {}", links.terms_of_service_url),
    ]
    .join("\n")
}

pub fn my_data_message(record: Option<&BoosterRoleRecord>, retention_days: i64) -> String {
    let Some(record) = record else {
        return "This bot stores nothing about you in this server. Claim a role with `/booster-role claim` and a record will exist for as long as you keep it.".to_owned();
    };

    let created = iso_date(record.created_at);
    let updated = iso_date(record.updated_at);
    let colours = match &record.color2 {
        Some(color2) => format!("{} → {}", record.color.as_deref().unwrap_or("default"), color2),
        None => record.color.clone().unwrap_or_else(|| "default".to_owned()),
    };

    [
        "**What this bot stores about you in this server**".to_owned(),
        format!(
            "• Discord user id: `{}` — stored encrypted, never in plaintext",
            record.user_id
        ),
        format!("• Server id: `{}`", record.guild_id),
        format!("• Your role: <@&{}> (`{}`)", record.role_id, record.role_id),
        format!("• Role name: {}", record.name),
        format!("• Colours: {colours}"),
        format!("• Icon: {}", if record.icon.is_some() { "set" } else { "none" }),
        format!("• Created: {created} · last changed: {updated}"),
        String::new(),
        format!("Kept at most **{retention_days} days**, then deleted automatically."),
        "Delete it now with `/booster-role delete`.".to_owned(),
    ]
    .join("\n")
}

/// `new Date(ms).toISOString().slice(0, 10)` — the UTC calendar date.
fn iso_date(ms: i64) -> String {
    let timestamp = laravel::time::Timestamp::from_millisecond(ms)
        .unwrap_or_else(|_| laravel::time::Timestamp::from_millisecond(0).expect("epoch is a valid timestamp"));

    timestamp.strftime("%Y-%m-%d").to_string()
}

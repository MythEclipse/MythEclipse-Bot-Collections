use std::future::Future;

use crate::domain::errors::BoosterRoleError;
use crate::services::booster_role_service::{BoosterRoleService, ClaimRole, RoleIcon, RoleRepository};
use crate::services::booster_role_store::{BoosterRoleRecord, BoosterRoleStore};
use crate::services::disclosure::{DisclosureLinks, my_data_message, privacy_message};

pub const COMMAND_NAME: &str = "booster-role";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentInput {
    pub content_type: Option<String>,
    pub size: u64,
    pub url: String,
}

/// The option values of one `/booster-role` invocation, already resolved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InteractionOptions {
    pub subcommand: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub color2: Option<String>,
    pub user_id: Option<String>,
    pub attachment: Option<AttachmentInput>,
}

/// One chat-input command invocation, independent of the Discord gateway types so
/// the handler can be exercised without a live connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractionRequest {
    pub command_name: String,
    pub guild_id: Option<String>,
    pub user_id: String,
    pub is_administrator: bool,
    pub is_boosting: bool,
    /// Whether the interaction was already acknowledged before the handler ran.
    pub already_deferred: bool,
    pub already_replied: bool,
    pub options: InteractionOptions,
}

/// How the handler answers the interaction. Every call is fallible because a
/// failed delivery must be logged, never propagated as a panic.
pub trait InteractionResponder: Send + Sync {
    fn defer(&self) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;
    fn reply(&self, content: &str, ephemeral: bool) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;
    fn edit_reply(&self, content: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;
    fn follow_up(&self, content: &str, ephemeral: bool) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;
}

/// Handles one `/booster-role` invocation. It never returns an error: every
/// failure is turned into a reply, and a reply that itself fails is logged and
/// swallowed so a DNS outage cannot take the bot down.
pub async fn handle_interaction<S, R, P>(
    request: &InteractionRequest,
    service: &BoosterRoleService<S, R>,
    disclosure: &DisclosureLinks,
    responder: &P,
) where
    S: BoosterRoleStore,
    R: RoleRepository,
    P: InteractionResponder,
{
    if request.command_name != COMMAND_NAME {
        return;
    }

    let mut deferred = request.already_deferred;
    let mut replied = request.already_replied;

    let outcome = dispatch(request, service, disclosure, responder, &mut deferred, &mut replied).await;

    if let Err(error) = outcome {
        let content = error.user_message();
        tracing::warn!(error = %content, "Booster-role command failed");

        let delivery = if deferred {
            responder.edit_reply(&content).await
        } else if replied {
            responder.follow_up(&content, true).await
        } else {
            responder.reply(&content, false).await
        };

        if let Err(delivery_error) = delivery {
            tracing::error!(
                error = %delivery_error,
                intended_content = %content,
                "Failed to deliver booster-role error reply"
            );
        }
    }
}

async fn dispatch<S, R, P>(
    request: &InteractionRequest,
    service: &BoosterRoleService<S, R>,
    disclosure: &DisclosureLinks,
    responder: &P,
    deferred: &mut bool,
    replied: &mut bool,
) -> Result<(), BoosterRoleError>
where
    S: BoosterRoleStore,
    R: RoleRepository,
    P: InteractionResponder,
{
    let guild_id = request
        .guild_id
        .clone()
        .ok_or_else(|| BoosterRoleError::internal("This command can only be used in a server"))?;
    let user_id = request.user_id.as_str();
    let subcommand = request.options.subcommand.as_str();

    // Defer replies for potentially slow commands (claim, icon) so Discord does
    // not expire the interaction with "Unknown interaction".
    if subcommand == "claim" || subcommand == "icon" {
        responder.defer().await?;
        *deferred = true;
    }

    match subcommand {
        "claim" => {
            tracing::info!(guild_id = %guild_id, user_id, subcommand, "Handling booster-role command");
            let name = require_string(request.options.name.as_deref(), "name")?;
            let parsed = parse_claim_options(
                name,
                request.options.color.as_deref(),
                request.options.color2.as_deref(),
            )?;
            let role = service
                .claim_role(ClaimRole {
                    guild_id,
                    user_id: user_id.to_owned(),
                    name: parsed.name,
                    color: parsed.color,
                    color2: parsed.color2,
                    icon: optional_icon(request.options.attachment.as_ref())?,
                    is_boosting: request.is_boosting,
                })
                .await?;
            responder
                .edit_reply(&format!("Booster role created: <@&{}>", role.role_id))
                .await?;
        }
        "rename" => {
            tracing::info!(guild_id = %guild_id, user_id, subcommand, "Handling booster-role command");
            let name = require_string(request.options.name.as_deref(), "name")?;
            let name = parse_rename_options(name)?;
            service.rename_role(&guild_id, user_id, &name).await?;
            responder.reply("Booster role renamed.", false).await?;
            *replied = true;
        }
        "recolor" => {
            tracing::info!(guild_id = %guild_id, user_id, subcommand, "Handling booster-role command");
            let color = require_string(request.options.color.as_deref(), "color")?;
            let (color, color2) = parse_recolor_options(color, request.options.color2.as_deref())?;
            service
                .recolor_role(&guild_id, user_id, &color, color2.as_deref())
                .await?;
            responder.reply("Booster role color updated.", false).await?;
            *replied = true;
        }
        "icon" => {
            tracing::info!(guild_id = %guild_id, user_id, subcommand, "Handling booster-role command");
            let icon = require_icon(request.options.attachment.as_ref(), "image")?;
            service.set_role_icon(&guild_id, user_id, &icon).await?;
            responder.edit_reply("Booster role icon updated.").await?;
        }
        "delete" => {
            tracing::info!(guild_id = %guild_id, user_id, subcommand, "Handling booster-role command");
            service.delete_role(&guild_id, user_id).await?;
            responder.reply("Booster role deleted.", false).await?;
            *replied = true;
        }
        "admin-delete" => {
            require_administrator(request.is_administrator)?;
            let target_user_id = require_user(request.options.user_id.as_deref(), "user")?;
            tracing::info!(
                guild_id = %guild_id,
                user_id,
                subcommand,
                target_user_id = %target_user_id,
                "Handling booster-role admin command"
            );
            service.delete_role(&guild_id, target_user_id).await?;
            responder.reply("Booster role deleted by admin.", false).await?;
            *replied = true;
        }
        // Disclosure replies are ephemeral: they show the caller their own data
        // and the deletion route, which is nobody else's business in the channel.
        "privacy" => {
            responder.reply(&privacy_message(disclosure), true).await?;
            *replied = true;
        }
        "mydata" => {
            let record = service.find_record(&guild_id, user_id).await?;
            responder
                .reply(&my_data_message(record.as_ref(), disclosure.retention_days), true)
                .await?;
            *replied = true;
        }
        _ => {
            return Err(BoosterRoleError::internal("Unknown booster-role subcommand"));
        }
    }

    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedClaimOptions {
    name: String,
    color: Option<String>,
    color2: Option<String>,
}

const ROLE_NAME_RULE: &str = "Role name must be 3-32 characters";
const HEX_COLOR_RULE: &str = "Color must be a hex value like #AABBCC";

fn parse_claim_options(
    name: &str,
    color: Option<&str>,
    color2: Option<&str>,
) -> Result<ParsedClaimOptions, BoosterRoleError> {
    let mut issues = Vec::new();

    if !(3..=32).contains(&name.chars().count()) {
        issues.push(ROLE_NAME_RULE);
    }
    if color.is_some_and(|value| !is_hex_color(value)) {
        issues.push(HEX_COLOR_RULE);
    }
    if color2.is_some_and(|value| !is_hex_color(value)) {
        issues.push(HEX_COLOR_RULE);
    }

    if !issues.is_empty() {
        return Err(BoosterRoleError::validation(issues.join("; ")));
    }

    Ok(ParsedClaimOptions {
        name: name.to_owned(),
        color: color.map(str::to_owned),
        color2: color2.map(str::to_owned),
    })
}

fn parse_rename_options(name: &str) -> Result<String, BoosterRoleError> {
    if !(3..=32).contains(&name.chars().count()) {
        return Err(BoosterRoleError::validation(ROLE_NAME_RULE));
    }

    Ok(name.to_owned())
}

fn parse_recolor_options(color: &str, color2: Option<&str>) -> Result<(String, Option<String>), BoosterRoleError> {
    let mut issues = Vec::new();

    if !is_hex_color(color) {
        issues.push(HEX_COLOR_RULE);
    }
    if color2.is_some_and(|value| !is_hex_color(value)) {
        issues.push(HEX_COLOR_RULE);
    }

    if !issues.is_empty() {
        return Err(BoosterRoleError::validation(issues.join("; ")));
    }

    Ok((color.to_owned(), color2.map(str::to_owned)))
}

fn is_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(byte) || (b'a'..=b'f').contains(byte))
}

fn require_string<'a>(value: Option<&'a str>, name: &str) -> Result<&'a str, BoosterRoleError> {
    match value {
        Some(value) if !value.is_empty() => Ok(value),
        _ => Err(BoosterRoleError::internal(format!("{name} is required"))),
    }
}

fn require_user<'a>(value: Option<&'a str>, name: &str) -> Result<&'a str, BoosterRoleError> {
    match value {
        Some(value) if !value.is_empty() => Ok(value),
        _ => Err(BoosterRoleError::internal(format!("{name} is required"))),
    }
}

fn require_administrator(is_administrator: bool) -> Result<(), BoosterRoleError> {
    if !is_administrator {
        return Err(BoosterRoleError::internal("Administrator permission is required"));
    }

    Ok(())
}

fn require_icon(attachment: Option<&AttachmentInput>, _name: &str) -> Result<RoleIcon, BoosterRoleError> {
    optional_icon(attachment)?.ok_or_else(|| BoosterRoleError::internal("Role icon image is required"))
}

/// Validates an optional attachment before it becomes a role icon. A missing
/// attachment means "no icon"; an attachment that is not an image or is empty
/// (for example a zero-byte file Discord labels `image/png`) is rejected
/// instead of being stored as the role icon.
fn optional_icon(attachment: Option<&AttachmentInput>) -> Result<Option<RoleIcon>, BoosterRoleError> {
    let Some(attachment) = attachment else {
        return Ok(None);
    };

    let content_type = attachment.content_type.as_deref().unwrap_or("application/octet-stream");
    if !content_type.starts_with("image/") {
        return Err(BoosterRoleError::validation("Role icon must be an image"));
    }
    if attachment.size == 0 {
        return Err(BoosterRoleError::validation("Role icon is empty"));
    }

    Ok(Some(RoleIcon {
        content_type: content_type.to_owned(),
        size: attachment.size,
        data_uri: attachment.url.clone(),
    }))
}

/// The record a `/booster-role mydata` reply would describe, exposed for tests.
pub type StoredRecord = BoosterRoleRecord;

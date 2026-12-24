use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use laravel::context::Context as AppContext;
use serenity::all::{
    Attachment, AttachmentId, ChannelId, Client, CommandDataOption, CommandDataOptionValue, CommandInteraction,
    Context, CreateInteractionResponse, CreateInteractionResponseFollowup, CreateInteractionResponseMessage,
    EditInteractionResponse, EventHandler, GatewayIntents, GuildId, Interaction, Member, Permissions, Ready, RoleId,
};
use serenity::async_trait;
use serenity::http::Http;

use crate::config::Settings;
use crate::discord::commands::register_guild_commands;
use crate::discord::events::{BOOST_GREETINGS, EligibilityChange, eligibility_changed, greeting_for};
use crate::discord::interaction::{
    AttachmentInput, InteractionOptions, InteractionRequest, InteractionResponder, handle_interaction,
};
use crate::discord::role_repository::DiscordRoleRepository;
use crate::domain::errors::BoosterRoleError;
use crate::services::backfill::encrypt_user_ids;
use crate::services::boost_cleanup::{CleanupOptions, GuildDirectory, cleanup_guild};
use crate::services::booster_role_service::{BoosterRoleService, ServiceOptions};
use crate::services::booster_role_store::PostgresBoosterRoleStore;
use crate::services::disclosure::DisclosureLinks;
use crate::support::clock::now_ms;
use crate::support::retry::{backoff_ms, is_transient_network_error, with_transient_retry};

const LOGIN_ATTEMPTS: u32 = 5;

/// Starts the bot: encrypts any plaintext stored ids, registers the guild
/// command, connects the gateway and keeps the cleanup sweep running.
///
/// Boot failures are deliberately not swallowed: an error here ends the process
/// with a non-zero status so systemd restarts it, instead of leaving a process
/// that is alive but never connected to Discord.
pub async fn run_gateway() -> Result<(), String> {
    let settings = Settings::from_config();

    let token = settings
        .discord_token
        .clone()
        .ok_or_else(|| "DISCORD_TOKEN is required".to_owned())?;
    let client_id = settings
        .discord_client_id
        .clone()
        .ok_or_else(|| "DISCORD_CLIENT_ID is required".to_owned())?;
    let guild_id = settings
        .discord_guild_id
        .clone()
        .ok_or_else(|| "DISCORD_GUILD_ID is required".to_owned())?;
    let encryption_key = settings
        .encryption_key
        .clone()
        .ok_or_else(|| "BOOSTER_ENCRYPTION_KEY is required".to_owned())?;

    let store = Arc::new(PostgresBoosterRoleStore::new(&encryption_key)?);

    // Runs before the client starts: a row still holding a plaintext id would be
    // readable on disk until the next restart, and the migration is idempotent so
    // running it on every boot is cheaper than getting it wrong once.
    let summary = with_transient_retry("encryption migration", LOGIN_ATTEMPTS, || async {
        encrypt_user_ids(store.cipher())
            .await
            .map_err(|error| error.to_string())
    })
    .await?;
    tracing::info!(
        encrypted = summary.encrypted,
        skipped = summary.skipped,
        failed = summary.failed,
        "Encryption migration complete"
    );

    tracing::info!(guild_id = %guild_id, "Registering guild commands");
    with_transient_retry("register guild commands", LOGIN_ATTEMPTS, || async {
        register_guild_commands(&client_id, &guild_id, &token).await
    })
    .await?;
    tracing::info!(guild_id = %guild_id, "Guild commands registered");

    // Serenity runs event callbacks on its own tokio tasks, so capture the
    // application context here and re-enter it in every callback that touches
    // Laravel's database or HTTP client.
    let app_context = AppContext::current()
        .ok_or_else(|| "discord:gateway must run inside the Laravel application context".to_owned())?;

    login_with_retry(settings, token, store, guild_id, app_context).await?;

    tracing::info!("Bot is running");
    Ok(())
}

/// A fresh client per attempt: a failed login leaves the websocket unusable, and
/// retrying covers the case that actually took the unit down — the host briefly
/// unable to resolve discord.com — instead of leaving systemd to restart-loop the
/// whole process.
async fn login_with_retry(
    settings: Settings,
    token: String,
    store: Arc<PostgresBoosterRoleStore>,
    guild_id: String,
    app_context: AppContext,
) -> Result<(), String> {
    let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_MEMBERS;
    let mut attempt = 1;

    loop {
        tracing::info!(attempt, attempts = LOGIN_ATTEMPTS, "Logging in Discord client");

        let handler = BoosterRoleEventHandler {
            settings: settings.clone(),
            store: store.clone(),
            guild_id: guild_id.clone(),
            app_context: app_context.clone(),
        };

        let outcome = async {
            let mut client = Client::builder(&token, intents)
                .event_handler(handler)
                .await
                .map_err(|error| format!("Failed to build Discord client: {error}"))?;

            client
                .start()
                .await
                .map_err(|error| format!("Discord client exited with error: {error}"))
        }
        .await;

        match outcome {
            Ok(()) => return Ok(()),
            Err(message) => {
                if attempt >= LOGIN_ATTEMPTS || !is_transient_network_error(&message) {
                    return Err(message);
                }

                let delay = backoff_ms(attempt);
                tracing::warn!(
                    attempt,
                    attempts = LOGIN_ATTEMPTS,
                    retry_in_ms = delay,
                    error = %message,
                    "Discord login failed on a transient network error, retrying"
                );
                tokio::time::sleep(Duration::from_millis(delay)).await;
                attempt += 1;
            }
        }
    }
}

struct BoosterRoleEventHandler {
    settings: Settings,
    store: Arc<PostgresBoosterRoleStore>,
    guild_id: String,
    app_context: AppContext,
}

impl BoosterRoleEventHandler {
    fn disclosure(&self) -> DisclosureLinks {
        DisclosureLinks {
            privacy_policy_url: self.settings.privacy_url.clone(),
            terms_of_service_url: self.settings.terms_url.clone(),
            contact_email: self.settings.contact_email.clone(),
            retention_days: self.settings.retention_days,
        }
    }

    fn role_repository(&self) -> DiscordRoleRepository {
        DiscordRoleRepository::new(
            self.settings.discord_token.clone().unwrap_or_default(),
            self.guild_id.clone(),
        )
    }

    fn service(&self, anchor_position: i64) -> BoosterRoleService<PostgresBoosterRoleStore, DiscordRoleRepository> {
        BoosterRoleService::new(
            self.store.clone(),
            Arc::new(self.role_repository()),
            ServiceOptions::new(anchor_position),
        )
    }
}

#[async_trait]
impl EventHandler for BoosterRoleEventHandler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        tracing::info!(bot = %ready.user.name, "Discord client ready");

        let ctx = ctx.clone();
        let settings = self.settings.clone();
        let store = self.store.clone();
        let guild_id = self.guild_id.clone();
        let app_context = self.app_context.clone();

        // First tick fires immediately, then every cleanup interval: boosts that
        // ended while the bot was down are reconciled on startup.
        tokio::spawn(app_context.scope(async move {
            let mut ticker = tokio::time::interval(Duration::from_millis(settings.cleanup_interval_ms));

            loop {
                ticker.tick().await;
                run_cleanup_sweep(&ctx, &settings, &store, &guild_id).await;
            }
        }));

        tracing::info!(interval_ms = self.settings.cleanup_interval_ms, "Boost cleanup started");
    }

    async fn guild_member_update(
        &self,
        ctx: Context,
        old: Option<Member>,
        new: Option<Member>,
        event: serenity::all::GuildMemberUpdateEvent,
    ) {
        let Some(old) = old else {
            return;
        };
        let Some(eligibility_id) = self.settings.eligibility_role_id.parse::<u64>().map(RoleId::new).ok() else {
            return;
        };

        let had = old.roles.contains(&eligibility_id);
        let new_roles = new.as_ref().map(|member| member.roles.clone()).unwrap_or(event.roles);
        let has = new_roles.contains(&eligibility_id);
        let guild_id = new
            .as_ref()
            .map(|member| member.guild_id)
            .unwrap_or(event.guild_id)
            .get()
            .to_string();
        let user_id = new
            .as_ref()
            .map(|member| member.user.id)
            .unwrap_or(event.user.id)
            .get()
            .to_string();

        match eligibility_changed(had, has) {
            EligibilityChange::Lost => {
                // Removal does not depend on the role anchor position.
                let service = self.service(0);
                let outcome = self
                    .app_context
                    .clone()
                    .scope(service.remove_role_for_lost_boost(&guild_id, &user_id))
                    .await;

                if let Err(error) = outcome {
                    tracing::error!(%error, guild_id, user_id, "Failed to remove booster role after boost ended");
                }
            }
            EligibilityChange::Gained => {
                let Some(channel_id) = self
                    .settings
                    .greeting_channel_id
                    .as_deref()
                    .and_then(|id| id.parse::<u64>().ok())
                else {
                    return;
                };

                let variant = rand::random_range(0..BOOST_GREETINGS.len());
                let content = greeting_for(variant, &user_id);

                if let Err(error) = ChannelId::new(channel_id).say(&ctx.http, content).await {
                    tracing::error!(%error, guild_id, user_id, "Failed to send boost greeting");
                } else {
                    tracing::info!(guild_id, user_id, variant, "Boost greeting sent");
                }
            }
            EligibilityChange::Unchanged => {}
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        let Interaction::Command(command) = interaction else {
            return;
        };

        if command.data.name != crate::discord::interaction::COMMAND_NAME {
            return;
        }

        let request = build_request(&command, &self.settings.eligibility_role_id);
        let anchor_position = resolve_anchor_position(&ctx, &self.settings);
        let service = self.service(anchor_position);
        let disclosure = self.disclosure();
        let responder = SerenityResponder {
            http: ctx.http.clone(),
            interaction: command,
        };

        self.app_context
            .clone()
            .scope(handle_interaction(&request, &service, &disclosure, &responder))
            .await;
    }
}

struct SerenityResponder {
    http: Arc<Http>,
    interaction: CommandInteraction,
}

impl InteractionResponder for SerenityResponder {
    fn defer(&self) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let http = self.http.clone();
        let interaction = self.interaction.clone();

        async move {
            interaction
                .defer(http.as_ref())
                .await
                .map_err(|error| BoosterRoleError::internal(format!("defer failed: {error}")))
        }
    }

    fn reply(&self, content: &str, ephemeral: bool) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let http = self.http.clone();
        let interaction = self.interaction.clone();
        let content = content.to_owned();

        async move {
            interaction
                .create_response(
                    http.as_ref(),
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .content(content)
                            .ephemeral(ephemeral),
                    ),
                )
                .await
                .map_err(|error| BoosterRoleError::internal(format!("reply failed: {error}")))
        }
    }

    fn edit_reply(&self, content: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let http = self.http.clone();
        let interaction = self.interaction.clone();
        let content = content.to_owned();

        async move {
            interaction
                .edit_response(http.as_ref(), EditInteractionResponse::new().content(content))
                .await
                .map(|_| ())
                .map_err(|error| BoosterRoleError::internal(format!("edit reply failed: {error}")))
        }
    }

    fn follow_up(&self, content: &str, ephemeral: bool) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let http = self.http.clone();
        let interaction = self.interaction.clone();
        let content = content.to_owned();

        async move {
            interaction
                .create_followup(
                    http.as_ref(),
                    CreateInteractionResponseFollowup::new()
                        .content(content)
                        .ephemeral(ephemeral),
                )
                .await
                .map(|_| ())
                .map_err(|error| BoosterRoleError::internal(format!("follow-up failed: {error}")))
        }
    }
}

fn build_request(command: &CommandInteraction, eligibility_role_id: &str) -> InteractionRequest {
    let user_id = command
        .member
        .as_ref()
        .map(|member| member.user.id)
        .unwrap_or(command.user.id);
    let roles = command
        .member
        .as_ref()
        .map(|member| member.roles.clone())
        .unwrap_or_default();
    let is_boosting = eligibility_role_id
        .parse::<u64>()
        .map(|id| roles.contains(&RoleId::new(id)))
        .unwrap_or(false);
    let is_administrator = command
        .member
        .as_ref()
        .and_then(|member| member.permissions)
        .is_some_and(|permissions| permissions.contains(Permissions::ADMINISTRATOR));
    let options = parse_options(&command.data.options, &command.data.resolved.attachments);

    InteractionRequest {
        command_name: command.data.name.clone(),
        guild_id: command.guild_id.map(|guild| guild.get().to_string()),
        user_id: user_id.get().to_string(),
        is_administrator,
        is_boosting,
        already_deferred: false,
        already_replied: false,
        options,
    }
}

fn parse_options(options: &[CommandDataOption], attachments: &HashMap<AttachmentId, Attachment>) -> InteractionOptions {
    let mut parsed = InteractionOptions::default();

    for option in options {
        let CommandDataOptionValue::SubCommand(nested) = &option.value else {
            continue;
        };

        parsed.subcommand = option.name.clone();

        for item in nested {
            match (item.name.as_str(), &item.value) {
                ("name", CommandDataOptionValue::String(value)) => parsed.name = Some(value.clone()),
                ("color", CommandDataOptionValue::String(value)) => parsed.color = Some(value.clone()),
                ("color2", CommandDataOptionValue::String(value)) => parsed.color2 = Some(value.clone()),
                ("user", CommandDataOptionValue::User(id)) => parsed.user_id = Some(id.get().to_string()),
                ("icon" | "image", CommandDataOptionValue::Attachment(id)) => {
                    if let Some(attachment) = attachments.get(id) {
                        parsed.attachment = Some(AttachmentInput {
                            content_type: attachment.content_type.clone(),
                            size: attachment.size as u64,
                            url: attachment.url.clone(),
                        });
                    }
                }
                _ => {}
            }
        }
    }

    parsed
}

/// The highest position the bot can manage below: its own highest role, capped by
/// the configured anchor role when one is set.
fn resolve_anchor_position(ctx: &Context, settings: &Settings) -> i64 {
    let Some(guild_id) = settings
        .discord_guild_id
        .as_deref()
        .and_then(|id| id.parse::<u64>().ok())
    else {
        return 1;
    };
    let guild_id = GuildId::new(guild_id);
    let Some(guild) = ctx.cache.guild(guild_id) else {
        return 1;
    };

    let bot_id = ctx.cache.current_user().id;
    let bot_position = guild
        .members
        .get(&bot_id)
        .map(|member| {
            member
                .roles
                .iter()
                .filter_map(|role_id| guild.roles.get(role_id))
                .map(|role| role.position as i64)
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(1);

    let anchor = settings
        .anchor_role_id
        .as_deref()
        .and_then(|id| id.parse::<u64>().ok())
        .and_then(|id| guild.roles.get(&RoleId::new(id)))
        .map(|role| role.position as i64);

    match anchor {
        Some(position) => position.min(bot_position),
        None => bot_position,
    }
}

async fn run_cleanup_sweep(ctx: &Context, settings: &Settings, store: &Arc<PostgresBoosterRoleStore>, guild_id: &str) {
    let Some(guild) = guild_id.parse::<u64>().ok().map(GuildId::new) else {
        return;
    };

    let members = match fetch_all_members(ctx, guild).await {
        Ok(members) => members,
        Err(error) => {
            tracing::error!(%error, guild_id = %guild, "Boost cleanup: could not fetch guild members");
            return;
        }
    };

    let directory = MemberDirectory::from_members(&members);
    let roles = DiscordRoleRepository::new(
        settings.discord_token.clone().unwrap_or_default(),
        guild.get().to_string(),
    );
    let options = CleanupOptions {
        eligibility_role_id: settings.eligibility_role_id.clone(),
        retention_ms: settings.retention_ms,
    };

    match cleanup_guild(
        &guild.get().to_string(),
        store.as_ref(),
        &roles,
        &directory,
        &options,
        now_ms(),
    )
    .await
    {
        Ok(summary) => tracing::info!(
            guild_id = %guild,
            removed = summary.removed_unreadable
                + summary.removed_missing_member
                + summary.removed_ineligible
                + summary.removed_expired,
            "Boost cleanup completed"
        ),
        Err(error) => tracing::error!(%error, guild_id = %guild, "Boost cleanup failed"),
    }
}

async fn fetch_all_members(ctx: &Context, guild_id: GuildId) -> Result<Vec<Member>, String> {
    let mut all = Vec::new();
    let mut after: Option<u64> = None;

    loop {
        let page = ctx
            .http
            .get_guild_members(guild_id, Some(1_000), after)
            .await
            .map_err(|error| error.to_string())?;
        let last = page.last().map(|member| member.user.id.get());

        let exhausted = page.len() < 1_000;
        all.extend(page);

        match last {
            Some(last) if !exhausted => after = Some(last),
            _ => break,
        }
    }

    Ok(all)
}

struct MemberDirectory {
    roles: HashMap<String, HashSet<String>>,
}

impl MemberDirectory {
    fn from_members(members: &[Member]) -> Self {
        Self {
            roles: members
                .iter()
                .map(|member| {
                    (
                        member.user.id.get().to_string(),
                        member.roles.iter().map(|role| role.get().to_string()).collect(),
                    )
                })
                .collect(),
        }
    }
}

impl GuildDirectory for MemberDirectory {
    fn has_role(
        &self,
        user_id: &str,
        role_id: &str,
    ) -> impl Future<Output = Result<Option<bool>, BoosterRoleError>> + Send {
        let answer = self.roles.get(user_id).map(|roles| roles.contains(role_id));

        async move { Ok(answer) }
    }
}

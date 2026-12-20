use std::future::Future;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use laravel::http::client;
use serde_json::{Value, json};

use crate::domain::errors::BoosterRoleError;
use crate::domain::role_guards::ExistingRole;
use crate::services::booster_role_service::{CreatedRole, NewRole, RoleEdit, RoleRepository};

const DISCORD_API: &str = "https://discord.com/api/v10";

/// Talks to Discord's role REST endpoints with the bot token.
///
/// The bot's gateway connection comes from serenity, but every role operation is
/// a plain REST call: keeping them on the shared HTTP client makes them testable
/// with the client fake and keeps the exact Discord payloads in one place.
#[derive(Clone)]
pub struct DiscordRoleRepository {
    token: String,
    guild_id: String,
}

impl DiscordRoleRepository {
    pub fn new(token: impl Into<String>, guild_id: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            guild_id: guild_id.into(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{DISCORD_API}{path}")
    }

    fn auth(&self) -> String {
        format!("Bot {}", self.token)
    }

    fn role_url(&self, role_id: &str) -> String {
        self.url(&format!("/guilds/{}/roles/{role_id}", self.guild_id))
    }

    async fn fetch_role(&self, role_id: &str) -> Result<Option<Value>, BoosterRoleError> {
        let response = client::get(self.role_url(role_id))
            .header("authorization", self.auth())
            .await
            .map_err(|error| BoosterRoleError::internal(format!("Discord fetch role failed: {error}")))?;

        if response.status() == 404 {
            return Ok(None);
        }

        ensure_success(response, "fetch role").await.map(Some)
    }
}

impl RoleRepository for DiscordRoleRepository {
    fn list_roles(&self) -> impl Future<Output = Result<Vec<ExistingRole>, BoosterRoleError>> + Send {
        let url = self.url(&format!("/guilds/{}/roles", self.guild_id));
        let auth = self.auth();

        async move {
            #[derive(serde::Deserialize)]
            struct RolePayload {
                id: String,
                name: String,
            }

            let response = client::get(&url)
                .header("authorization", auth)
                .await
                .map_err(|error| BoosterRoleError::internal(format!("Discord list roles failed: {error}")))?;

            if !response.successful() {
                return Err(discord_error(response, "list roles").await);
            }

            let roles: Vec<RolePayload> = response.json().map_err(|error| {
                BoosterRoleError::internal(format!("Discord list roles returned invalid JSON: {error}"))
            })?;

            Ok(roles
                .into_iter()
                .map(|role| ExistingRole {
                    id: role.id,
                    name: role.name,
                })
                .collect())
        }
    }

    fn create_role(&self, input: NewRole) -> impl Future<Output = Result<CreatedRole, BoosterRoleError>> + Send {
        let url = self.url(&format!("/guilds/{}/roles", self.guild_id));
        let auth = self.auth();

        async move {
            let mut body = json!({ "name": input.name, "permissions": "0" });

            if let Some(colors) = &input.colors {
                let mut colors_body = json!({ "primary_color": color_int(&colors.primary_color)? });
                if let Some(secondary) = &colors.secondary_color {
                    colors_body["secondary_color"] = json!(color_int(secondary)?);
                }
                body["colors"] = colors_body;
            }

            if let Some(color) = &input.color {
                body["color"] = json!(color_int(color)?);
            }

            let response = client::post(&url)
                .header("authorization", &auth)
                .json(body)
                .await
                .map_err(|error| BoosterRoleError::internal(format!("Discord create role failed: {error}")))?;
            let payload = ensure_success(response, "create role").await?;

            let id = payload["id"]
                .as_str()
                .ok_or_else(|| BoosterRoleError::internal("Discord returned no role id"))?
                .to_owned();

            // Discord assigns a new role above @everyone regardless of where it
            // should sit, so its position is set explicitly afterwards.
            let position = input.position.max(1);
            let response = client::patch(format!("{DISCORD_API}/guilds/{}/roles/{id}", self.guild_id))
                .header("authorization", &auth)
                .json(json!({ "position": position }))
                .await
                .map_err(|error| BoosterRoleError::internal(format!("Discord position role failed: {error}")))?;
            ensure_success(response, "position role").await?;

            Ok(CreatedRole { id })
        }
    }

    fn update_role(&self, role_id: &str, edit: RoleEdit) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let repo = self.clone();
        let role_id = role_id.to_owned();

        async move {
            if repo.fetch_role(&role_id).await?.is_none() {
                return Err(BoosterRoleError::internal("Discord role not found"));
            }

            let body = match edit {
                RoleEdit::Name(name) => json!({ "name": name }),
                RoleEdit::Colors(colors) => match colors {
                    Some(colors) => {
                        let mut colors_body = json!({ "primary_color": color_int(&colors.primary_color)? });
                        if let Some(secondary) = &colors.secondary_color {
                            colors_body["secondary_color"] = json!(color_int(secondary)?);
                        }
                        json!({ "colors": colors_body })
                    }
                    None => json!({ "colors": null }),
                },
                RoleEdit::Icon(icon) => json!({ "icon": icon_data_uri(&icon).await? }),
            };

            let response = client::patch(repo.role_url(&role_id))
                .header("authorization", repo.auth())
                .json(body)
                .await
                .map_err(|error| BoosterRoleError::internal(format!("Discord update role failed: {error}")))?;
            ensure_success(response, "update role").await?;

            Ok(())
        }
    }

    fn assign_role(&self, user_id: &str, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let url = self.url(&format!("/guilds/{}/members/{user_id}/roles/{role_id}", self.guild_id));
        let auth = self.auth();

        async move {
            let response = client::put(&url)
                .header("authorization", auth)
                .await
                .map_err(|error| BoosterRoleError::internal(format!("Discord assign role failed: {error}")))?;
            ensure_success(response, "assign role").await?;

            Ok(())
        }
    }

    fn remove_role(&self, user_id: &str, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let url = self.url(&format!("/guilds/{}/members/{user_id}/roles/{role_id}", self.guild_id));
        let auth = self.auth();

        async move {
            let response = client::delete(&url)
                .header("authorization", auth)
                .await
                .map_err(|error| BoosterRoleError::internal(format!("Discord remove role failed: {error}")))?;
            ensure_success(response, "remove role").await?;

            Ok(())
        }
    }

    fn delete_role(&self, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let repo = self.clone();
        let role_id = role_id.to_owned();

        async move {
            // A role deleted by hand is already the desired state.
            if repo.fetch_role(&role_id).await?.is_none() {
                return Ok(());
            }

            let response = client::delete(repo.role_url(&role_id))
                .header("authorization", repo.auth())
                .await
                .map_err(|error| BoosterRoleError::internal(format!("Discord delete role failed: {error}")))?;

            if response.status() == 404 {
                return Ok(());
            }

            ensure_success(response, "delete role").await?;

            Ok(())
        }
    }
}

fn color_int(hex: &str) -> Result<u64, BoosterRoleError> {
    u64::from_str_radix(hex.trim_start_matches('#'), 16)
        .map_err(|_| BoosterRoleError::validation("Color must be a hex value like #AABBCC"))
}

/// Discord expects a role icon as an image data URI. The bot stores the
/// attachment URL Discord handed it, so the image is fetched once and inlined.
async fn icon_data_uri(icon: &str) -> Result<String, BoosterRoleError> {
    if icon.starts_with("data:") {
        return Ok(icon.to_owned());
    }

    let response = client::get(icon)
        .await
        .map_err(|error| BoosterRoleError::internal(format!("Discord icon download failed: {error}")))?;

    if !response.successful() {
        return Err(BoosterRoleError::internal(format!(
            "Discord icon download failed ({})",
            response.status()
        )));
    }

    let content_type = response
        .header("content-type")
        .map(str::to_owned)
        .unwrap_or_else(|| "image/png".to_owned());

    Ok(format!(
        "data:{content_type};base64,{}",
        STANDARD.encode(response.bytes())
    ))
}

async fn ensure_success(response: client::Response, action: &str) -> Result<Value, BoosterRoleError> {
    if response.successful() {
        return Ok(response.json::<Value>().unwrap_or(Value::Null));
    }

    Err(discord_error(response, action).await)
}

async fn discord_error(response: client::Response, action: &str) -> BoosterRoleError {
    let status = response.status();
    let message = response
        .json::<Value>()
        .ok()
        .and_then(|payload| payload["message"].as_str().map(str::to_owned))
        .unwrap_or_else(|| response.text().into_owned());

    BoosterRoleError::internal(format!("Discord {action} failed ({status}): {message}"))
}

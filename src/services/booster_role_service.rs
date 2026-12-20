use std::future::Future;
use std::sync::Arc;

use crate::domain::boost_eligibility::assert_boost_eligibility;
use crate::domain::errors::BoosterRoleError;
use crate::domain::role_guards::{
    ExistingRole, ManagedRoleIdentity, assert_can_manage_stored_role, assert_cosmetic_permissions,
    assert_role_name_is_available, assert_role_position_is_safe, normalize_hex_color, normalize_optional_hex_color,
    validate_role_name,
};
use crate::services::booster_role_store::{BoosterRoleRecord, BoosterRoleStore, BoosterRoleUpdate};

pub const DEFAULT_MAX_ICON_BYTES: u64 = 512_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleIcon {
    pub content_type: String,
    pub size: u64,
    pub data_uri: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleColors {
    pub primary_color: String,
    pub secondary_color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRole {
    pub name: String,
    pub color: Option<String>,
    pub colors: Option<RoleColors>,
    pub permissions: Vec<String>,
    pub position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedRole {
    pub id: String,
}

/// One change to a Discord role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleEdit {
    Name(String),
    Colors(Option<RoleColors>),
    Icon(String),
}

/// The Discord role operations the service needs, behind a trait so the service
/// can be exercised without a live guild.
pub trait RoleRepository: Send + Sync {
    fn list_roles(&self) -> impl Future<Output = Result<Vec<ExistingRole>, BoosterRoleError>> + Send;

    fn create_role(&self, input: NewRole) -> impl Future<Output = Result<CreatedRole, BoosterRoleError>> + Send;

    fn update_role(&self, role_id: &str, edit: RoleEdit) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;

    fn assign_role(&self, user_id: &str, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;

    fn remove_role(&self, user_id: &str, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;

    fn delete_role(&self, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send;
}

#[derive(Debug, Clone)]
pub struct ServiceOptions {
    pub anchor_position: i64,
    pub max_icon_bytes: u64,
    /// Fixed clock for tests; production uses the application clock.
    pub now_ms: Option<i64>,
}

impl ServiceOptions {
    pub fn new(anchor_position: i64) -> Self {
        Self {
            anchor_position,
            max_icon_bytes: DEFAULT_MAX_ICON_BYTES,
            now_ms: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClaimRole {
    pub guild_id: String,
    pub user_id: String,
    pub name: String,
    pub color: Option<String>,
    pub color2: Option<String>,
    pub icon: Option<RoleIcon>,
    pub is_boosting: bool,
}

pub struct BoosterRoleService<S: BoosterRoleStore, R: RoleRepository> {
    store: Arc<S>,
    roles: Arc<R>,
    options: ServiceOptions,
}

impl<S: BoosterRoleStore, R: RoleRepository> BoosterRoleService<S, R> {
    pub fn new(store: Arc<S>, roles: Arc<R>, options: ServiceOptions) -> Self {
        Self { store, roles, options }
    }

    fn now(&self) -> i64 {
        self.options.now_ms.unwrap_or_else(crate::support::clock::now_ms)
    }

    pub async fn claim_role(&self, input: ClaimRole) -> Result<BoosterRoleRecord, BoosterRoleError> {
        assert_boost_eligibility(input.is_boosting)?;

        if self
            .store
            .find_by_user(&input.guild_id, &input.user_id)
            .await?
            .is_some()
        {
            return Err(BoosterRoleError::validation("User already has a booster role"));
        }

        let name = validate_role_name(&input.name)?;
        let color = normalize_optional_hex_color(input.color.as_deref())?;
        let color2 = normalize_optional_hex_color(input.color2.as_deref())?;
        let colors = resolve_gradient_colors(color.as_deref(), color2.as_deref());

        assert_role_name_is_available(&name, &self.roles.list_roles().await?)?;
        // Booster roles always start with no permissions.
        assert_cosmetic_permissions(&[])?;

        let position = self.options.anchor_position - 1;
        assert_role_position_is_safe(position, self.options.anchor_position)?;

        let role = self
            .roles
            .create_role(NewRole {
                name: name.clone(),
                color: color.clone(),
                colors,
                permissions: Vec::new(),
                position,
            })
            .await?;

        let mut assigned = false;
        let outcome: Result<BoosterRoleRecord, BoosterRoleError> = async {
            if let Some(icon) = &input.icon {
                self.validate_role_icon(icon)?;
                self.roles
                    .update_role(&role.id, RoleEdit::Icon(icon.data_uri.clone()))
                    .await?;
            }

            self.roles.assign_role(&input.user_id, &role.id).await?;
            assigned = true;

            let timestamp = self.now();
            let record = BoosterRoleRecord {
                guild_id: input.guild_id.clone(),
                user_id: input.user_id.clone(),
                role_id: role.id.clone(),
                name,
                color,
                color2,
                icon: input.icon.as_ref().map(|icon| icon.data_uri.clone()),
                created_at: timestamp,
                updated_at: timestamp,
            };

            self.store.create(record.clone()).await?;

            Ok(record)
        }
        .await;

        match outcome {
            Ok(record) => Ok(record),
            Err(error) => {
                self.rollback_claim(&input.guild_id, &input.user_id, &role.id, assigned)
                    .await;
                Err(error)
            }
        }
    }

    pub async fn rename_role(&self, guild_id: &str, user_id: &str, name: &str) -> Result<(), BoosterRoleError> {
        let record = self.get_user_record(guild_id, user_id).await?;
        assert_can_manage_stored_role(&identity(&record), &requested(guild_id, user_id, &record.role_id))?;

        let name = validate_role_name(name)?;
        let existing: Vec<ExistingRole> = self
            .roles
            .list_roles()
            .await?
            .into_iter()
            .filter(|role| role.id != record.role_id)
            .collect();
        assert_role_name_is_available(&name, &existing)?;

        self.roles
            .update_role(&record.role_id, RoleEdit::Name(name.clone()))
            .await?;
        self.store
            .update(
                guild_id,
                user_id,
                BoosterRoleUpdate::Name {
                    name,
                    updated_at: self.now(),
                },
            )
            .await?;

        Ok(())
    }

    pub async fn recolor_role(
        &self,
        guild_id: &str,
        user_id: &str,
        color: &str,
        color2: Option<&str>,
    ) -> Result<(), BoosterRoleError> {
        let record = self.get_user_record(guild_id, user_id).await?;
        assert_can_manage_stored_role(&identity(&record), &requested(guild_id, user_id, &record.role_id))?;

        let primary_color = normalize_hex_color(color)?;
        let secondary_color = normalize_optional_hex_color(color2)?;
        let colors = resolve_gradient_colors(Some(&primary_color), secondary_color.as_deref());

        self.roles
            .update_role(&record.role_id, RoleEdit::Colors(colors))
            .await?;
        self.store
            .update(
                guild_id,
                user_id,
                BoosterRoleUpdate::Colors {
                    color: primary_color,
                    color2: secondary_color,
                    updated_at: self.now(),
                },
            )
            .await?;

        Ok(())
    }

    pub async fn set_role_icon(&self, guild_id: &str, user_id: &str, icon: &RoleIcon) -> Result<(), BoosterRoleError> {
        let record = self.get_user_record(guild_id, user_id).await?;
        assert_can_manage_stored_role(&identity(&record), &requested(guild_id, user_id, &record.role_id))?;

        self.validate_role_icon(icon)?;
        self.roles
            .update_role(&record.role_id, RoleEdit::Icon(icon.data_uri.clone()))
            .await?;
        self.store
            .update(
                guild_id,
                user_id,
                BoosterRoleUpdate::Icon {
                    icon: icon.data_uri.clone(),
                    updated_at: self.now(),
                },
            )
            .await?;

        Ok(())
    }

    pub async fn delete_role(&self, guild_id: &str, user_id: &str) -> Result<(), BoosterRoleError> {
        let record = self.get_user_record(guild_id, user_id).await?;
        assert_can_manage_stored_role(&identity(&record), &requested(guild_id, user_id, &record.role_id))?;

        self.roles.delete_role(&record.role_id).await?;
        self.store.delete(guild_id, user_id).await?;

        Ok(())
    }

    pub async fn remove_role_for_lost_boost(&self, guild_id: &str, user_id: &str) -> Result<(), BoosterRoleError> {
        let Some(record) = self.store.find_by_user(guild_id, user_id).await? else {
            return Ok(());
        };

        self.roles.delete_role(&record.role_id).await?;
        self.store.delete(guild_id, user_id).await?;

        Ok(())
    }

    pub async fn find_record(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> Result<Option<BoosterRoleRecord>, BoosterRoleError> {
        self.store.find_by_user(guild_id, user_id).await
    }

    async fn rollback_claim(&self, guild_id: &str, user_id: &str, role_id: &str, assigned: bool) {
        if assigned {
            let _ = self.roles.remove_role(user_id, role_id).await;
        }

        let _ = self.roles.delete_role(role_id).await;
        let _ = self.store.delete(guild_id, user_id).await;
    }

    fn validate_role_icon(&self, icon: &RoleIcon) -> Result<(), BoosterRoleError> {
        if !icon.content_type.starts_with("image/") {
            return Err(BoosterRoleError::validation("Role icon must be an image"));
        }
        if icon.size == 0 {
            return Err(BoosterRoleError::validation("Role icon is empty"));
        }
        if icon.size > self.options.max_icon_bytes {
            return Err(BoosterRoleError::validation("Role icon is too large"));
        }

        Ok(())
    }

    async fn get_user_record(&self, guild_id: &str, user_id: &str) -> Result<BoosterRoleRecord, BoosterRoleError> {
        self.store
            .find_by_user(guild_id, user_id)
            .await?
            .ok_or_else(|| BoosterRoleError::not_found("No booster role found for this user"))
    }
}

fn identity(record: &BoosterRoleRecord) -> ManagedRoleIdentity {
    ManagedRoleIdentity {
        guild_id: record.guild_id.clone(),
        user_id: record.user_id.clone(),
        role_id: record.role_id.clone(),
    }
}

fn requested(guild_id: &str, user_id: &str, role_id: &str) -> ManagedRoleIdentity {
    ManagedRoleIdentity {
        guild_id: guild_id.to_owned(),
        user_id: user_id.to_owned(),
        role_id: role_id.to_owned(),
    }
}

fn resolve_gradient_colors(color: Option<&str>, color2: Option<&str>) -> Option<RoleColors> {
    let primary_color = color?;

    Some(RoleColors {
        primary_color: primary_color.to_owned(),
        secondary_color: color2.map(str::to_owned),
    })
}

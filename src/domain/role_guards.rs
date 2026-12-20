use crate::domain::errors::BoosterRoleError;
use crate::domain::permissions::FORBIDDEN_ROLE_PERMISSIONS;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingRole {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedRoleIdentity {
    pub guild_id: String,
    pub user_id: String,
    pub role_id: String,
}

const RESERVED_ROLE_NAMES: [&str; 3] = ["@everyone", "here", "everyone"];

pub fn assert_role_name_is_available(name: &str, existing_roles: &[ExistingRole]) -> Result<(), BoosterRoleError> {
    let normalized_name = normalize_name(name);
    let taken = existing_roles
        .iter()
        .any(|role| normalize_name(&role.name) == normalized_name);

    if taken {
        return Err(BoosterRoleError::validation(
            "Role name is already used by an existing server role",
        ));
    }

    Ok(())
}

pub fn assert_can_manage_stored_role(
    stored: &ManagedRoleIdentity,
    requested: &ManagedRoleIdentity,
) -> Result<(), BoosterRoleError> {
    if stored.guild_id != requested.guild_id {
        return Err(BoosterRoleError::permission("Role is not bot-managed in this guild"));
    }

    if stored.user_id != requested.user_id {
        return Err(BoosterRoleError::permission("Role is not owned by this user"));
    }

    if stored.role_id != requested.role_id {
        return Err(BoosterRoleError::permission("Role is not bot-managed for this user"));
    }

    Ok(())
}

pub fn assert_cosmetic_permissions(permissions: &[String]) -> Result<(), BoosterRoleError> {
    let dangerous = permissions
        .iter()
        .any(|permission| FORBIDDEN_ROLE_PERMISSIONS.contains(&permission.as_str()));

    if dangerous {
        return Err(BoosterRoleError::permission(
            "Booster roles must be cosmetic and cannot grant elevated permissions",
        ));
    }

    Ok(())
}

pub fn assert_role_position_is_safe(target_position: i64, anchor_position: i64) -> Result<(), BoosterRoleError> {
    if target_position >= anchor_position {
        return Err(BoosterRoleError::permission(
            "Role position is not safe for a cosmetic booster role",
        ));
    }

    Ok(())
}

pub fn validate_role_name(name: &str) -> Result<String, BoosterRoleError> {
    let trimmed_name = name.trim();
    let length = trimmed_name.chars().count();

    if !(3..=32).contains(&length) {
        return Err(BoosterRoleError::validation("Role name must be 3-32 characters"));
    }

    if RESERVED_ROLE_NAMES.contains(&normalize_name(trimmed_name).as_str()) || trimmed_name.contains('@') {
        return Err(BoosterRoleError::validation("Role name is not allowed"));
    }

    Ok(trimmed_name.to_owned())
}

pub fn normalize_hex_color(color: &str) -> Result<String, BoosterRoleError> {
    let normalized = color.trim().to_uppercase();
    let bytes = normalized.as_bytes();
    let is_hex = bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(byte));

    if !is_hex {
        return Err(BoosterRoleError::validation("Color must be a hex value like #AABBCC"));
    }

    Ok(normalized)
}

pub fn normalize_optional_hex_color(color: Option<&str>) -> Result<Option<String>, BoosterRoleError> {
    match color {
        Some(color) if !color.is_empty() => normalize_hex_color(color).map(Some),
        _ => Ok(None),
    }
}

fn normalize_name(name: &str) -> String {
    name.trim().to_lowercase()
}

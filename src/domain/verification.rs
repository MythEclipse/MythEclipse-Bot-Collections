use serde::{Deserialize, Serialize};

/// The inputs the dashboard's diagnostics playground sends for one role.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerificationInput {
    pub guild_id: String,
    pub user_id: String,
    pub role_id: String,
    pub role_name: String,
    pub role_managed: bool,
    pub role_permissions: Vec<String>,
    pub role_position: i64,
    pub anchor_position: i64,
    pub stored_guild_id: String,
    pub stored_user_id: String,
    pub stored_role_id: String,
    pub eligible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Check {
    pub label: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationResult {
    pub valid: bool,
    pub checks: Vec<Check>,
}

/// Judges one stored booster role against the rules the bot enforces before it
/// touches a role. The dashboard renders this result instead of re-deriving the
/// rules, so the two can never disagree.
pub fn verify_booster_role(input: &VerificationInput) -> VerificationResult {
    let checks = vec![
        Check {
            label: "Booster eligibility".to_owned(),
            passed: input.eligible,
            detail: if input.eligible {
                "User is eligible".to_owned()
            } else {
                "User is not eligible".to_owned()
            },
        },
        Check {
            label: "Role ownership".to_owned(),
            passed: input.guild_id == input.stored_guild_id
                && input.user_id == input.stored_user_id
                && input.role_id == input.stored_role_id,
            detail: "Stored role ownership matches the requested user".to_owned(),
        },
        Check {
            label: "Bot-managed role".to_owned(),
            passed: input.role_managed,
            detail: if input.role_managed {
                "Role is managed by the bot".to_owned()
            } else {
                "Role is not bot-managed".to_owned()
            },
        },
        Check {
            label: "Cosmetic permissions".to_owned(),
            passed: input.role_permissions.is_empty(),
            detail: if input.role_permissions.is_empty() {
                "Role has no elevated permissions".to_owned()
            } else {
                format!("Role has {} permission(s)", input.role_permissions.len())
            },
        },
        Check {
            label: "Safe role position".to_owned(),
            passed: input.role_position < input.anchor_position,
            detail: "Role is below the configured staff/admin anchor".to_owned(),
        },
    ];

    VerificationResult {
        valid: checks.iter().all(|check| check.passed),
        checks,
    }
}

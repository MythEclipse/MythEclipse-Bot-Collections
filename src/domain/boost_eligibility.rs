use crate::domain::errors::BoosterRoleError;

/// A member may claim a custom role only while they are boosting the server.
pub fn assert_boost_eligibility(is_boosting: bool) -> Result<(), BoosterRoleError> {
    if !is_boosting {
        return Err(BoosterRoleError::permission(
            "User must be currently boosting to claim a custom role",
        ));
    }

    Ok(())
}

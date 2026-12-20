/// Errors raised while managing a booster role.
///
/// The three domain variants are safe to show to the end user directly. The
/// `Internal` variant carries the message of an unexpected failure; the
/// interaction handler decides how much of it the user may see.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BoosterRoleError {
    /// Input validation failures — the user provided an invalid name, colour, icon, etc.
    #[error("{0}")]
    Validation(String),
    /// Resource not found — no stored role, no Discord role, etc.
    #[error("{0}")]
    NotFound(String),
    /// Permission or authorisation failures — the user does not own the role, the bot
    /// lacks permissions, the position is unsafe, etc.
    #[error("{0}")]
    Permission(String),
    /// Infrastructure or unexpected failures.
    #[error("{0}")]
    Internal(String),
}

impl BoosterRoleError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn permission(message: impl Into<String>) -> Self {
        Self::Permission(message.into())
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }

    /// The message the bot may show the member who ran the command.
    ///
    /// Domain errors are written for members. Infrastructure details stay hidden:
    /// a Discord permission failure and a storage failure get a stable sentence
    /// that says what happened to the role.
    pub fn user_message(&self) -> String {
        match self {
            Self::Validation(message) | Self::NotFound(message) | Self::Permission(message) => message.clone(),
            Self::Internal(message) => internal_message(message),
        }
    }
}

fn internal_message(message: &str) -> String {
    if message.contains("Missing Permissions") {
        return "Bot is missing permissions or role position to manage this role.".to_owned();
    }

    if message.contains("Failed query") || message.contains("insert") {
        return "Failed to save booster role. Any created role was cleaned up. Try again.".to_owned();
    }

    message.to_owned()
}

/// Permissions a booster role may never hold.
pub const FORBIDDEN_ROLE_PERMISSIONS: [&str; 8] = [
    "Administrator",
    "ManageRoles",
    "ManageChannels",
    "BanMembers",
    "KickMembers",
    "MentionEveryone",
    "ManageGuild",
    "ManageWebhooks",
];

/// A cosmetic booster role carries no permissions at all.
pub const COSMETIC_ROLE_PERMISSIONS: [&str; 0] = [];

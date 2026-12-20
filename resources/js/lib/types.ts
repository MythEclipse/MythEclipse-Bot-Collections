/**
 * Wire types shared with the Rust application. They mirror the serde structs in
 * `src/services` and `src/domain/verification.rs`; the rule engine itself lives
 * on the server, so nothing here re-implements a check.
 */

export type VerificationInput = {
    guildId: string;
    userId: string;
    roleId: string;
    roleName: string;
    roleManaged: boolean;
    rolePermissions: string[];
    rolePosition: number;
    anchorPosition: number;
    storedGuildId: string;
    storedUserId: string;
    storedRoleId: string;
    eligible: boolean;
};

export type VerificationResult = {
    valid: boolean;
    checks: Array<{ label: string; passed: boolean; detail: string }>;
};

export type GuildOverview = {
    guildId: string;
    name: string;
    iconUrl: string | null;
    memberCount: number;
    boosterCount: number;
    managedRoleCount: number | null;
    fetchedAt: string;
};

export type SessionUser = {
    id: string;
    name: string;
};

export type ManagedRoleReview = {
    roleId: string;
    userId: string;
    roleName: string;
    result: VerificationResult;
};

export type ManagedRoleReviews = {
    guildId: string;
    roles: ManagedRoleReview[];
    fetchedAt: string;
};

export type BotProduct = {
    id: string;
    slug: string;
    name: string;
    tagline: string;
    description: string;
    status: 'available' | 'coming-soon';
    accent: string;
    command: string | null;
    dashboardUrl?: string | null;
};

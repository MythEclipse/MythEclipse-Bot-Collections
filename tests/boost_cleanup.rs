mod common;

use std::collections::HashMap;
use std::future::Future;

use app::domain::errors::BoosterRoleError;
use app::services::boost_cleanup::{CleanupOptions, GuildDirectory, cleanup_guild};
use app::services::booster_role_store::BoosterRoleRecord;
use common::{FakeRoleRepository, MemoryStore};

const GUILD: &str = "guild-1";
const ELIGIBILITY: &str = "booster-role-id";

fn record(user_id: &str, role_id: &str, updated_at: i64) -> BoosterRoleRecord {
    BoosterRoleRecord {
        guild_id: GUILD.to_owned(),
        user_id: user_id.to_owned(),
        role_id: role_id.to_owned(),
        name: "Role".to_owned(),
        color: None,
        color2: None,
        icon: None,
        created_at: updated_at,
        updated_at,
    }
}

/// The members the sweep sees: `None` for a member who is not in the guild.
struct Directory {
    members: HashMap<String, Vec<String>>,
}

impl Directory {
    fn new() -> Self {
        Self {
            members: HashMap::new(),
        }
    }

    fn member(mut self, user_id: &str, roles: &[&str]) -> Self {
        self.members.insert(
            user_id.to_owned(),
            roles.iter().map(|role| (*role).to_owned()).collect(),
        );
        self
    }
}

impl GuildDirectory for Directory {
    fn has_role(
        &self,
        user_id: &str,
        role_id: &str,
    ) -> impl Future<Output = Result<Option<bool>, BoosterRoleError>> + Send {
        let answer = self
            .members
            .get(user_id)
            .map(|roles| roles.contains(&role_id.to_owned()));
        async move { Ok(answer) }
    }
}

fn options() -> CleanupOptions {
    CleanupOptions {
        eligibility_role_id: ELIGIBILITY.to_owned(),
        retention_ms: 30 * 86_400_000,
    }
}

const NOW: i64 = 1_767_225_600_000;

#[tokio::test]
async fn cleans_up_records_for_members_who_left_the_guild() {
    let store = MemoryStore::seed(vec![record("left-user", "role-left", NOW)]);
    let repo = FakeRoleRepository::new();

    let summary = cleanup_guild(GUILD, &store, &repo, &Directory::new(), &options(), NOW)
        .await
        .unwrap();

    assert_eq!(summary.removed_missing_member, 1);
    assert_eq!(repo.deleted(), vec!["role-left".to_owned()]);
    assert!(store.get(GUILD, "left-user").is_none());
}

#[tokio::test]
async fn cleans_up_records_for_members_who_lost_the_booster_role() {
    let store = MemoryStore::seed(vec![record("stale-user", "role-stale", NOW)]);
    let repo = FakeRoleRepository::new();
    let directory = Directory::new().member("stale-user", &["some-other-role"]);

    let summary = cleanup_guild(GUILD, &store, &repo, &directory, &options(), NOW)
        .await
        .unwrap();

    assert_eq!(summary.removed_ineligible, 1);
    assert_eq!(repo.deleted(), vec!["role-stale".to_owned()]);
    assert!(store.get(GUILD, "stale-user").is_none());
}

#[tokio::test]
async fn keeps_records_for_members_who_still_have_the_booster_role() {
    let store = MemoryStore::seed(vec![record("active-user", "role-active", NOW)]);
    let repo = FakeRoleRepository::new();
    let directory = Directory::new().member("active-user", &[ELIGIBILITY]);

    let summary = cleanup_guild(GUILD, &store, &repo, &directory, &options(), NOW)
        .await
        .unwrap();

    assert_eq!(summary, Default::default());
    assert!(repo.deleted().is_empty());
    assert!(store.get(GUILD, "active-user").is_some());
}

#[tokio::test]
async fn handles_a_guild_without_records() {
    let store = MemoryStore::new();
    let repo = FakeRoleRepository::new();

    let summary = cleanup_guild(GUILD, &store, &repo, &Directory::new(), &options(), NOW)
        .await
        .unwrap();

    assert_eq!(summary, Default::default());
    assert!(repo.deleted().is_empty());
}

#[tokio::test]
async fn removes_a_record_that_outlived_the_retention_window_even_while_still_boosting() {
    let thirty_one_days_ago = NOW - 31 * 86_400_000;
    let store = MemoryStore::seed(vec![record("old-user", "role-old", thirty_one_days_ago)]);
    let repo = FakeRoleRepository::new();
    let directory = Directory::new().member("old-user", &[ELIGIBILITY]);

    let summary = cleanup_guild(GUILD, &store, &repo, &directory, &options(), NOW)
        .await
        .unwrap();

    assert_eq!(summary.removed_expired, 1);
    assert_eq!(repo.deleted(), vec!["role-old".to_owned()]);
    assert!(store.get(GUILD, "old-user").is_none());
}

#[tokio::test]
async fn removes_a_record_whose_user_id_could_not_be_decrypted_by_role_id() {
    let store = MemoryStore::seed(vec![record("", "role-unreadable", NOW)]);
    let repo = FakeRoleRepository::new();

    let summary = cleanup_guild(GUILD, &store, &repo, &Directory::new(), &options(), NOW)
        .await
        .unwrap();

    assert_eq!(summary.removed_unreadable, 1);
    assert_eq!(repo.deleted(), vec!["role-unreadable".to_owned()]);
    assert_eq!(store.len(), 0);
}

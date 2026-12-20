mod common;

use std::collections::HashSet;
use std::future::Future;
use std::sync::{Arc, Mutex};

use app::domain::errors::BoosterRoleError;
use app::services::booster_role_store::StoredRole;
use app::services::managed_roles::{BoostingLookup, GuildRole, GuildRoleSnapshot, load_managed_role_reviews};

const GUILD: &str = "guild-1";

fn snapshot() -> GuildRoleSnapshot {
    GuildRoleSnapshot {
        roles: vec![GuildRole {
            id: "role-1".to_owned(),
            name: "Role One".to_owned(),
            position: 5,
            permissions: "0".to_owned(),
        }],
        anchor_position: 10,
    }
}

fn stored() -> Vec<StoredRole> {
    vec![
        StoredRole {
            user_id: "user-boosting".to_owned(),
            role_id: "role-1".to_owned(),
        },
        StoredRole {
            user_id: "user-not-boosting".to_owned(),
            role_id: "role-1".to_owned(),
        },
    ]
}

struct CallLog {
    boosting_users_calls: Mutex<Vec<(String, Vec<String>)>>,
    is_boosting_calls: Mutex<Vec<(String, String)>>,
}

impl Default for CallLog {
    fn default() -> Self {
        Self {
            boosting_users_calls: Mutex::new(Vec::new()),
            is_boosting_calls: Mutex::new(Vec::new()),
        }
    }
}

#[derive(Clone, Default)]
struct FakeBoosting {
    log: Arc<CallLog>,
    boosting: HashSet<String>,
    fail_boosting_users: bool,
}

impl BoostingLookup for FakeBoosting {
    fn is_boosting(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> impl Future<Output = Result<bool, BoosterRoleError>> + Send {
        self.log
            .is_boosting_calls
            .lock()
            .unwrap()
            .push((guild_id.to_owned(), user_id.to_owned()));
        async move { Ok(false) }
    }

    fn boosting_users(
        &self,
        guild_id: &str,
        users: &[String],
    ) -> impl Future<Output = Result<HashSet<String>, BoosterRoleError>> + Send {
        let log = self.log.clone();
        let guild_id = guild_id.to_owned();
        let users = users.to_vec();
        let boosting = self.boosting.clone();
        let fail = self.fail_boosting_users;
        async move {
            log.boosting_users_calls.lock().unwrap().push((guild_id, users.clone()));
            if fail {
                return Err(BoosterRoleError::internal("Discord is down"));
            }
            let mut result = HashSet::new();
            for user in users {
                if boosting.contains(&user) {
                    result.insert(user);
                }
            }
            Ok(result)
        }
    }
}

#[derive(Default)]
struct PerUserLookup {
    calls: Mutex<Vec<String>>,
    boosting: HashSet<String>,
}

/// A lookup that only implements the per-user probe: it exercises the trait's
/// default batched implementation, which must call `is_boosting` once per user.
impl BoostingLookup for PerUserLookup {
    fn is_boosting(
        &self,
        _guild_id: &str,
        user_id: &str,
    ) -> impl Future<Output = Result<bool, BoosterRoleError>> + Send {
        self.calls.lock().unwrap().push(user_id.to_owned());
        let boosting = self.boosting.clone();
        async move { Ok(boosting.contains(user_id)) }
    }
}

#[tokio::test]
async fn load_managed_role_reviews_looks_up_boosting_in_one_batched_call() {
    let lookup = FakeBoosting {
        boosting: HashSet::from(["user-boosting".to_owned()]),
        ..Default::default()
    };

    let reviews = load_managed_role_reviews(GUILD, snapshot(), stored(), &lookup, "now".to_owned()).await;

    // One batched member lookup for every stored user; the per-user probe is
    // never used in production.
    assert_eq!(lookup.log.is_boosting_calls.lock().unwrap().len(), 0);
    assert_eq!(lookup.log.boosting_users_calls.lock().unwrap().len(), 1);
    assert_eq!(
        lookup.log.boosting_users_calls.lock().unwrap()[0],
        (
            GUILD.to_owned(),
            vec!["user-boosting".to_owned(), "user-not-boosting".to_owned(),]
        )
    );

    assert_eq!(reviews.roles.len(), 2);
    assert_eq!(reviews.roles[0].user_id, "user-boosting");
    assert_eq!(reviews.roles[0].role_id, "role-1");
    assert!(reviews.roles[0].result.valid);
    assert_eq!(reviews.roles[1].user_id, "user-not-boosting");
    assert!(!reviews.roles[1].result.valid);
}

#[tokio::test]
async fn load_managed_role_reviews_treats_a_failed_boosting_lookup_as_ineligible() {
    let lookup = FakeBoosting {
        fail_boosting_users: true,
        ..Default::default()
    };

    let reviews = load_managed_role_reviews(GUILD, snapshot(), stored(), &lookup, "now".to_owned()).await;

    assert_eq!(lookup.log.is_boosting_calls.lock().unwrap().len(), 0);
    assert_eq!(lookup.log.boosting_users_calls.lock().unwrap().len(), 1);

    // Roles are still reported, but every member is treated as not boosting so
    // a failed lookup never hides a role.
    assert_eq!(reviews.roles.len(), 2);
    assert!(!reviews.roles[0].result.valid);
    assert!(!reviews.roles[1].result.valid);
}

#[tokio::test]
async fn the_default_boosting_lookup_probes_each_user_individually() {
    let lookup = PerUserLookup {
        boosting: HashSet::from(["user-boosting".to_owned()]),
        ..Default::default()
    };

    let reviews = load_managed_role_reviews(GUILD, snapshot(), stored(), &lookup, "now".to_owned()).await;

    assert_eq!(lookup.calls.lock().unwrap().len(), 2);
    assert!(reviews.roles[0].result.valid);
    assert!(!reviews.roles[1].result.valid);
}

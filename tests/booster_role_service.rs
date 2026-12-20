mod common;

use std::sync::Arc;

use app::domain::errors::BoosterRoleError;
use app::services::booster_role_service::{
    BoosterRoleService, ClaimRole, RoleColors, RoleEdit, RoleIcon, ServiceOptions,
};
use app::services::booster_role_store::{BoosterRoleRecord, BoosterRoleUpdate};
use common::{FakeRoleRepository, MemoryStore};

const GUILD: &str = "guild-1";
const USER: &str = "user-1";

fn record(role_id: &str, updated_at: i64) -> BoosterRoleRecord {
    BoosterRoleRecord {
        guild_id: GUILD.to_owned(),
        user_id: USER.to_owned(),
        role_id: role_id.to_owned(),
        name: "Old Name".to_owned(),
        color: Some("#112233".to_owned()),
        color2: None,
        icon: None,
        created_at: updated_at,
        updated_at,
    }
}

fn make_service(
    store: MemoryStore,
    repo: FakeRoleRepository,
    anchor_position: i64,
) -> BoosterRoleService<MemoryStore, FakeRoleRepository> {
    BoosterRoleService::new(
        Arc::new(store),
        Arc::new(repo),
        ServiceOptions {
            anchor_position,
            max_icon_bytes: 512_000,
            now_ms: Some(1_767_225_600_000),
        },
    )
}

fn claim(name: &str) -> ClaimRole {
    ClaimRole {
        guild_id: GUILD.to_owned(),
        user_id: USER.to_owned(),
        name: name.to_owned(),
        color: None,
        color2: None,
        icon: None,
        is_boosting: true,
    }
}

#[tokio::test]
async fn claim_creates_a_cosmetic_role_at_the_anchor_and_stores_it() {
    let store = MemoryStore::new();
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    let created = service
        .claim_role(ClaimRole {
            color: Some("#aabbcc".to_owned()),
            color2: Some("#ccddee".to_owned()),
            ..claim("My Booster Role")
        })
        .await
        .unwrap();

    assert_eq!(created.role_id, "role-1");
    assert_eq!(created.name, "My Booster Role");
    assert_eq!(created.color.as_deref(), Some("#AABBCC"));
    assert_eq!(created.color2.as_deref(), Some("#CCDDEE"));
    assert_eq!(created.created_at, 1_767_225_600_000);

    let created_roles = repo.created();
    assert_eq!(created_roles.len(), 1);
    assert_eq!(created_roles[0].name, "My Booster Role");
    assert_eq!(created_roles[0].permissions, Vec::<String>::new());
    assert_eq!(created_roles[0].position, 9);
    assert_eq!(
        created_roles[0].colors,
        Some(RoleColors {
            primary_color: "#AABBCC".to_owned(),
            secondary_color: Some("#CCDDEE".to_owned()),
        })
    );
    assert_eq!(repo.assigned(), vec![(USER.to_owned(), "role-1".to_owned())]);
    assert!(store.get(GUILD, USER).is_some());
}

#[tokio::test]
async fn claim_rejects_a_member_who_is_not_boosting() {
    let service = make_service(MemoryStore::new(), FakeRoleRepository::new(), 10);

    let error = service
        .claim_role(ClaimRole {
            is_boosting: false,
            ..claim("My Booster Role")
        })
        .await
        .unwrap_err();

    assert_eq!(
        error.user_message(),
        "User must be currently boosting to claim a custom role"
    );
}

#[tokio::test]
async fn claim_rejects_a_member_who_already_has_a_role() {
    let store = MemoryStore::seed(vec![record("role-old", 1)]);
    let service = make_service(store, FakeRoleRepository::new(), 10);

    let error = service.claim_role(claim("My Booster Role")).await.unwrap_err();

    assert_eq!(error.user_message(), "User already has a booster role");
}

#[tokio::test]
async fn claim_rejects_a_name_taken_by_an_existing_role() {
    let repo = FakeRoleRepository::with_roles(vec![app::domain::role_guards::ExistingRole {
        id: "role-9".to_owned(),
        name: "VIP".to_owned(),
    }]);
    let service = make_service(MemoryStore::new(), repo, 10);

    let error = service.claim_role(claim("vip")).await.unwrap_err();

    assert_eq!(
        error.user_message(),
        "Role name is already used by an existing server role"
    );
}

#[tokio::test]
async fn claim_validates_name_and_color() {
    let service = make_service(MemoryStore::new(), FakeRoleRepository::new(), 10);

    assert_eq!(
        service.claim_role(claim("ab")).await.unwrap_err().user_message(),
        "Role name must be 3-32 characters"
    );
    assert_eq!(
        service
            .claim_role(ClaimRole {
                color: Some("blue".to_owned()),
                ..claim("My Booster Role")
            })
            .await
            .unwrap_err()
            .user_message(),
        "Color must be a hex value like #AABBCC"
    );
}

#[tokio::test]
async fn claim_validates_the_icon_type_and_size() {
    let service = make_service(MemoryStore::new(), FakeRoleRepository::new(), 10);

    let wrong_type = service
        .claim_role(ClaimRole {
            icon: Some(RoleIcon {
                content_type: "text/plain".to_owned(),
                size: 10,
                data_uri: "https://cdn.example/icon.txt".to_owned(),
            }),
            ..claim("My Booster Role")
        })
        .await
        .unwrap_err();
    assert_eq!(wrong_type.user_message(), "Role icon must be an image");

    let too_large = service
        .claim_role(ClaimRole {
            icon: Some(RoleIcon {
                content_type: "image/png".to_owned(),
                size: 512_001,
                data_uri: "https://cdn.example/icon.png".to_owned(),
            }),
            ..claim("My Booster Role")
        })
        .await
        .unwrap_err();
    assert_eq!(too_large.user_message(), "Role icon is too large");

    let empty = service
        .claim_role(ClaimRole {
            icon: Some(RoleIcon {
                content_type: "image/png".to_owned(),
                size: 0,
                data_uri: "https://cdn.example/empty.png".to_owned(),
            }),
            ..claim("My Booster Role")
        })
        .await
        .unwrap_err();
    assert_eq!(empty.user_message(), "Role icon is empty");
}

#[tokio::test]
async fn claim_rolls_back_the_role_when_a_later_step_fails() {
    let store = MemoryStore::new();
    let repo = FakeRoleRepository::new();
    repo.state.lock().unwrap().fail_assign = true;
    let service = make_service(store.clone(), repo.clone(), 10);

    let error = service.claim_role(claim("My Booster Role")).await.unwrap_err();

    assert_eq!(
        error.user_message(),
        "Bot is missing permissions or role position to manage this role."
    );
    assert_eq!(repo.deleted(), vec!["role-1".to_owned()]);
    assert!(repo.removed().is_empty());
    assert_eq!(store.len(), 0);
}

#[tokio::test]
async fn claim_rolls_back_the_role_and_assignment_when_saving_fails() {
    let store = MemoryStore::new();
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    // An icon update fails after the role exists but before assignment.
    repo.state.lock().unwrap().fail_update = true;
    let error = service
        .claim_role(ClaimRole {
            icon: Some(RoleIcon {
                content_type: "image/png".to_owned(),
                size: 100,
                data_uri: "https://cdn.example/icon.png".to_owned(),
            }),
            ..claim("My Booster Role")
        })
        .await
        .unwrap_err();

    assert_eq!(
        error.user_message(),
        "Bot is missing permissions or role position to manage this role."
    );
    assert_eq!(repo.deleted(), vec!["role-1".to_owned()]);
    assert_eq!(store.len(), 0);
}

#[tokio::test]
async fn rename_updates_the_discord_role_and_the_record() {
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    service.rename_role(GUILD, USER, "  New Name  ").await.unwrap();

    assert_eq!(
        repo.updated(),
        vec![("role-1".to_owned(), RoleEdit::Name("New Name".to_owned()))]
    );
    let stored = store.get(GUILD, USER).unwrap();
    assert_eq!(stored.name, "New Name");
    assert_eq!(stored.updated_at, 1_767_225_600_000);
}

#[tokio::test]
async fn rename_rejects_a_missing_record_and_a_taken_name() {
    let service = make_service(MemoryStore::new(), FakeRoleRepository::new(), 10);
    assert_eq!(
        service
            .rename_role(GUILD, USER, "New Name")
            .await
            .unwrap_err()
            .user_message(),
        "No booster role found for this user"
    );

    let repo = FakeRoleRepository::with_roles(vec![
        app::domain::role_guards::ExistingRole {
            id: "role-1".to_owned(),
            name: "Old Name".to_owned(),
        },
        app::domain::role_guards::ExistingRole {
            id: "role-2".to_owned(),
            name: "Taken".to_owned(),
        },
    ]);
    let service = make_service(MemoryStore::seed(vec![record("role-1", 1)]), repo, 10);
    assert_eq!(
        service
            .rename_role(GUILD, USER, "taken")
            .await
            .unwrap_err()
            .user_message(),
        "Role name is already used by an existing server role"
    );
}

#[tokio::test]
async fn recolor_normalizes_the_colors_and_updates_the_record() {
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    service
        .recolor_role(GUILD, USER, "#aabbcc", Some("#ccddee"))
        .await
        .unwrap();

    assert_eq!(
        repo.updated(),
        vec![(
            "role-1".to_owned(),
            RoleEdit::Colors(Some(RoleColors {
                primary_color: "#AABBCC".to_owned(),
                secondary_color: Some("#CCDDEE".to_owned()),
            }))
        )]
    );
    let stored = store.get(GUILD, USER).unwrap();
    assert_eq!(stored.color.as_deref(), Some("#AABBCC"));
    assert_eq!(stored.color2.as_deref(), Some("#CCDDEE"));
}

#[tokio::test]
async fn recolor_without_a_secondary_color_clears_the_gradient() {
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    service.recolor_role(GUILD, USER, "#aabbcc", None).await.unwrap();

    assert_eq!(store.get(GUILD, USER).unwrap().color2, None);
    assert_eq!(
        repo.updated(),
        vec![(
            "role-1".to_owned(),
            RoleEdit::Colors(Some(RoleColors {
                primary_color: "#AABBCC".to_owned(),
                secondary_color: None,
            }))
        )]
    );
}

#[tokio::test]
async fn set_role_icon_validates_and_updates_the_record() {
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    let icon = RoleIcon {
        content_type: "image/png".to_owned(),
        size: 100,
        data_uri: "https://cdn.example/icon.png".to_owned(),
    };
    service.set_role_icon(GUILD, USER, &icon).await.unwrap();

    assert_eq!(
        repo.updated(),
        vec![(
            "role-1".to_owned(),
            RoleEdit::Icon("https://cdn.example/icon.png".to_owned())
        )]
    );
    assert_eq!(
        store.get(GUILD, USER).unwrap().icon.as_deref(),
        Some("https://cdn.example/icon.png")
    );

    let wrong_type = RoleIcon {
        content_type: "text/plain".to_owned(),
        size: 100,
        data_uri: "https://cdn.example/icon.txt".to_owned(),
    };
    assert_eq!(
        service
            .set_role_icon(GUILD, USER, &wrong_type)
            .await
            .unwrap_err()
            .user_message(),
        "Role icon must be an image"
    );
}

#[tokio::test]
async fn delete_removes_the_discord_role_and_the_record() {
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    service.delete_role(GUILD, USER).await.unwrap();

    assert_eq!(repo.deleted(), vec!["role-1".to_owned()]);
    assert_eq!(store.len(), 0);
}

#[tokio::test]
async fn delete_rejects_a_user_without_a_role() {
    let service = make_service(MemoryStore::new(), FakeRoleRepository::new(), 10);

    let error = service.delete_role(GUILD, USER).await.unwrap_err();

    assert_eq!(
        error,
        BoosterRoleError::NotFound("No booster role found for this user".to_owned())
    );
}

#[tokio::test]
async fn remove_role_for_lost_boost_deletes_the_role_and_record() {
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    let repo = FakeRoleRepository::new();
    let service = make_service(store.clone(), repo.clone(), 10);

    service.remove_role_for_lost_boost(GUILD, USER).await.unwrap();

    assert_eq!(repo.deleted(), vec!["role-1".to_owned()]);
    assert_eq!(store.len(), 0);
}

#[tokio::test]
async fn remove_role_for_lost_boost_is_a_no_op_without_a_record() {
    let repo = FakeRoleRepository::new();
    let service = make_service(MemoryStore::new(), repo.clone(), 10);

    service.remove_role_for_lost_boost(GUILD, USER).await.unwrap();

    assert!(repo.deleted().is_empty());
}

#[tokio::test]
async fn find_record_returns_the_stored_role() {
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    let service = make_service(store, FakeRoleRepository::new(), 10);

    let found = service.find_record(GUILD, USER).await.unwrap().unwrap();
    assert_eq!(found.role_id, "role-1");
    assert!(service.find_record(GUILD, "someone-else").await.unwrap().is_none());
}

#[tokio::test]
async fn store_updates_leave_other_fields_untouched() {
    // Guards the in-memory fake the other tests rely on against drift from the
    // real store's partial-update contract.
    let store = MemoryStore::seed(vec![record("role-1", 1)]);
    app::services::booster_role_store::BoosterRoleStore::update(
        &store,
        GUILD,
        USER,
        BoosterRoleUpdate::Name {
            name: "Renamed".to_owned(),
            updated_at: 2,
        },
    )
    .await
    .unwrap();

    let stored = store.get(GUILD, USER).unwrap();
    assert_eq!(stored.name, "Renamed");
    assert_eq!(stored.color.as_deref(), Some("#112233"));
    assert_eq!(stored.role_id, "role-1");
}

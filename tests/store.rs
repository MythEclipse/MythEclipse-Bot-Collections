use laravel::Application;
use laravel::db;

use app::services::backfill::encrypt_user_ids;
use app::services::booster_role_store::{
    BoosterRoleRecord, BoosterRoleStore, BoosterRoleUpdate, PostgresBoosterRoleStore,
};
use app::services::field_cipher::FieldCipher;

const GUILD: &str = "guild-store-test";
const USER: &str = "352042144430817281";
const KEY: &str = "booster-role-test-encryption-key";

fn store() -> PostgresBoosterRoleStore {
    PostgresBoosterRoleStore::new(KEY).unwrap()
}

fn record(user_id: &str, role_id: &str) -> BoosterRoleRecord {
    BoosterRoleRecord {
        guild_id: GUILD.to_owned(),
        user_id: user_id.to_owned(),
        role_id: role_id.to_owned(),
        name: "My Booster Role".to_owned(),
        color: Some("#AABBCC".to_owned()),
        color2: Some("#CCDDEE".to_owned()),
        icon: None,
        created_at: 1_767_225_600_000,
        updated_at: 1_767_225_600_000,
    }
}

#[laravel::test]
async fn create_stores_an_encrypted_user_id_and_a_blind_index(_app: Application) {
    let store = store();
    store.create(record(USER, "role-1")).await.unwrap();

    let found = store.find_by_user(GUILD, USER).await.unwrap().unwrap();
    assert_eq!(found.user_id, USER);
    assert_eq!(found.role_id, "role-1");
    assert_eq!(found.color.as_deref(), Some("#AABBCC"));

    #[derive(db::FromRow)]
    struct RawRow {
        user_id: String,
        user_id_hash: String,
    }
    let raw: Option<RawRow> =
        db::query!("SELECT user_id, user_id_hash FROM booster_roles WHERE guild_id = {GUILD} AND role_id = 'role-1'")
            .select_one_as()
            .await
            .unwrap();
    let raw = raw.unwrap();

    assert!(FieldCipher::is_encrypted(&raw.user_id));
    assert_ne!(raw.user_id, USER);
    assert!(!raw.user_id.contains(USER));
    assert_eq!(raw.user_id_hash, store.cipher().blind_index(GUILD, USER));
}

#[laravel::test]
async fn find_by_user_is_scoped_to_the_guild(_app: Application) {
    let store = store();
    store.create(record(USER, "role-1")).await.unwrap();

    assert!(store.find_by_user(GUILD, USER).await.unwrap().is_some());
    assert!(store.find_by_user("another-guild", USER).await.unwrap().is_none());
    assert!(store.find_by_user(GUILD, "someone-else").await.unwrap().is_none());
}

#[laravel::test]
async fn find_by_guild_returns_only_that_guilds_roles(_app: Application) {
    let store = store();
    store.create(record(USER, "role-1")).await.unwrap();
    store
        .create(BoosterRoleRecord {
            guild_id: "other-guild".to_owned(),
            ..record("another-user", "role-2")
        })
        .await
        .unwrap();

    let roles = store.find_by_guild(GUILD).await.unwrap();
    assert_eq!(roles.len(), 1);
    assert_eq!(roles[0].role_id, "role-1");
    assert_eq!(roles[0].user_id, USER);
}

#[laravel::test]
async fn update_changes_only_the_requested_columns(_app: Application) {
    let store = store();
    store.create(record(USER, "role-1")).await.unwrap();

    store
        .update(
            GUILD,
            USER,
            BoosterRoleUpdate::Name {
                name: "Renamed".to_owned(),
                updated_at: 1_767_225_700_000,
            },
        )
        .await
        .unwrap();
    let after_rename = store.find_by_user(GUILD, USER).await.unwrap().unwrap();
    assert_eq!(after_rename.name, "Renamed");
    assert_eq!(after_rename.color.as_deref(), Some("#AABBCC"));
    assert_eq!(after_rename.updated_at, 1_767_225_700_000);

    store
        .update(
            GUILD,
            USER,
            BoosterRoleUpdate::Colors {
                color: "#000000".to_owned(),
                color2: None,
                updated_at: 1_767_225_800_000,
            },
        )
        .await
        .unwrap();
    let after_recolor = store.find_by_user(GUILD, USER).await.unwrap().unwrap();
    assert_eq!(after_recolor.color.as_deref(), Some("#000000"));
    assert_eq!(after_recolor.color2, None);
    assert_eq!(after_recolor.name, "Renamed");

    store
        .update(
            GUILD,
            USER,
            BoosterRoleUpdate::Icon {
                icon: "https://cdn.example/icon.png".to_owned(),
                updated_at: 1_767_225_900_000,
            },
        )
        .await
        .unwrap();
    let after_icon = store.find_by_user(GUILD, USER).await.unwrap().unwrap();
    assert_eq!(after_icon.icon.as_deref(), Some("https://cdn.example/icon.png"));
    assert_eq!(after_icon.color.as_deref(), Some("#000000"));
}

#[laravel::test]
async fn delete_removes_the_row_by_user_and_by_role_id(_app: Application) {
    let store = store();
    store.create(record(USER, "role-1")).await.unwrap();
    store.delete(GUILD, USER).await.unwrap();
    assert!(store.find_by_user(GUILD, USER).await.unwrap().is_none());

    store.create(record(USER, "role-2")).await.unwrap();
    store.delete_by_role_id(GUILD, "role-2").await.unwrap();
    assert!(store.find_by_user(GUILD, USER).await.unwrap().is_none());
}

#[laravel::test]
async fn the_schema_matches_the_legacy_table(_app: Application) {
    #[derive(db::FromRow)]
    struct ColumnRow {
        column_name: String,
        data_type: String,
        is_nullable: String,
    }

    let columns: Vec<ColumnRow> = db::query!(
        "SELECT column_name, data_type, is_nullable FROM information_schema.columns \
         WHERE table_name = 'booster_roles' ORDER BY ordinal_position"
    )
    .select_as()
    .await
    .unwrap();

    let names: Vec<&str> = columns.iter().map(|column| column.column_name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "guild_id",
            "user_id",
            "user_id_hash",
            "role_id",
            "name",
            "color",
            "color2",
            "icon",
            "created_at",
            "updated_at"
        ]
    );
    assert_eq!(columns[0].data_type, "text");
    assert_eq!(columns[8].data_type, "bigint");
    assert_eq!(columns[8].is_nullable, "NO");
    assert_eq!(columns[5].is_nullable, "YES");

    #[derive(db::FromRow)]
    struct IndexRow {
        indexname: String,
    }
    let indexes: Vec<IndexRow> = db::query!(
        "SELECT indexname FROM pg_indexes WHERE tablename = 'booster_roles' AND indexname LIKE 'booster_roles_%'"
    )
    .select_as()
    .await
    .unwrap();
    let index_names: Vec<&str> = indexes.iter().map(|index| index.indexname.as_str()).collect();
    assert!(index_names.contains(&"booster_roles_guild_user_idx"));
    assert!(index_names.contains(&"booster_roles_guild_role_idx"));
}

#[laravel::test]
async fn backfill_encrypts_plaintext_rows_and_is_idempotent(_app: Application) {
    // Simulate a row written before the encryption migration existed: the column
    // was added by the backfill, so it starts out nullable.
    db::query!("ALTER TABLE booster_roles ALTER COLUMN user_id_hash DROP NOT NULL")
        .statement()
        .await
        .unwrap();
    db::query!(
        "INSERT INTO booster_roles (guild_id, user_id, user_id_hash, role_id, name, created_at, updated_at) \
         VALUES ({GUILD}, 'legacy-user-1', NULL, 'legacy-role-1', 'Legacy Role', 1, 1)"
    )
    .insert()
    .await
    .unwrap();

    let cipher = FieldCipher::new(KEY).unwrap();
    let first = encrypt_user_ids(&cipher).await.unwrap();
    assert_eq!(first.encrypted, 1);
    assert_eq!(first.skipped, 0);
    assert_eq!(first.failed, 0);

    #[derive(db::FromRow)]
    struct RawRow {
        user_id: String,
        user_id_hash: Option<String>,
    }
    let raw: Option<RawRow> =
        db::query!("SELECT user_id, user_id_hash FROM booster_roles WHERE role_id = 'legacy-role-1'")
            .select_one_as()
            .await
            .unwrap();
    let raw = raw.unwrap();
    assert!(FieldCipher::is_encrypted(&raw.user_id));
    assert_eq!(cipher.decrypt(&raw.user_id, GUILD).as_deref(), Some("legacy-user-1"));
    assert_eq!(
        raw.user_id_hash.as_deref(),
        Some(cipher.blind_index(GUILD, "legacy-user-1").as_str())
    );

    let second = encrypt_user_ids(&cipher).await.unwrap();
    assert_eq!(second.encrypted, 0);
    assert_eq!(second.skipped, 1);
    assert_eq!(second.failed, 0);

    let store = store();
    let found = store.find_by_user(GUILD, "legacy-user-1").await.unwrap().unwrap();
    assert_eq!(found.role_id, "legacy-role-1");
}

#[laravel::test]
async fn backfill_refuses_to_enforce_not_null_while_a_row_is_unreadable(_app: Application) {
    db::query!("ALTER TABLE booster_roles ALTER COLUMN user_id_hash DROP NOT NULL")
        .statement()
        .await
        .unwrap();
    db::query!(
        "INSERT INTO booster_roles (guild_id, user_id, user_id_hash, role_id, name, created_at, updated_at) \
         VALUES ({GUILD}, 'v1:bad:bad:bad', NULL, 'broken-role-1', 'Broken Role', 1, 1)"
    )
    .insert()
    .await
    .unwrap();

    let cipher = FieldCipher::new(KEY).unwrap();
    let error = encrypt_user_ids(&cipher).await.unwrap_err();

    assert!(error.to_string().contains("cannot enforce NOT NULL"), "{error}");
}

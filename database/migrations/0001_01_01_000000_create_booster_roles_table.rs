use laravel::db;
use laravel::db::Transaction;

/// Creates `booster_roles` with the layout the TypeScript bot used.
///
/// The production database already has this table, created by Drizzle before the
/// migration. Like GMW's baseline migration, this one stops when the table
/// exists: the `migrate` command then records it as applied and later migrations
/// still run against the existing data.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let exists: Option<String> = db::query!("SELECT to_regclass('public.booster_roles')::text")
        .scalar()
        .await?
        .flatten();

    if exists.is_some() {
        return Ok(());
    }

    tx.schema()
        .create("booster_roles", |table| {
            table.text("guild_id");
            table.text("user_id");
            table.text("user_id_hash");
            table.text("role_id");
            table.text("name");
            table.text("color").nullable();
            table.text("color2").nullable();
            table.text("icon").nullable();
            table.big_integer("created_at");
            table.big_integer("updated_at");
            table
                .unique(["guild_id", "user_id_hash"])
                .name("booster_roles_guild_user_idx");
            table
                .unique(["guild_id", "role_id"])
                .name("booster_roles_guild_role_idx");
        })
        .await?;

    Ok(())
}

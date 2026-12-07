use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("code").length(64);
            table.string("name");
            table.text("description").nullable();
            table.boolean("is_system").default(true);
            table.timestamps();

            table.unique(["company_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.uuid("id").primary();
            table.string("code").length(128).unique();
            table.string("module").length(64).index();
            table.text("description").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("user_roles", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("user_id")
                .references("users")
                .cascade_on_delete();
            table
                .foreign_uuid("role_id")
                .references("roles")
                .cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["user_id", "role_id"]);
        })
        .await?;

    tx.schema()
        .create("role_permissions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("role_id")
                .references("roles")
                .cascade_on_delete();
            table
                .foreign_uuid("permission_id")
                .references("permissions")
                .cascade_on_delete();

            table.unique(["role_id", "permission_id"]);
        })
        .await?;

    tx.schema()
        .create("user_branches", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("user_id")
                .references("users")
                .cascade_on_delete();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table.boolean("is_default").default(false);
            table.timestamp("created_at");

            table.unique(["user_id", "branch_id"]);
        })
        .await
}

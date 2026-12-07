use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.uuid("id").primary();
            table.uuid("company_id").nullable().index();
            table.uuid("default_branch_id").nullable().index();
            table.string("name");
            table.string("username").length(64).unique();
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.boolean("is_active").default(true);
            table.timestamp("last_login_at").nullable();
            table.remember_token();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.uuid("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}

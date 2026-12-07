use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let data_type: Option<String> = db::query!(
        tx,
        "SELECT data_type
         FROM information_schema.columns
         WHERE table_schema = 'public' AND table_name = 'users' AND column_name = 'id'"
    )
    .scalar()
    .await?;

    if data_type.as_deref() == Some("uuid") {
        return Ok(());
    }

    db::query!(
        tx,
        "ALTER TABLE users
         DROP COLUMN id CASCADE,
         ADD COLUMN id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
         ADD COLUMN IF NOT EXISTS company_id UUID NULL,
         ADD COLUMN IF NOT EXISTS default_branch_id UUID NULL,
         ADD COLUMN IF NOT EXISTS username VARCHAR(64) UNIQUE,
         ADD COLUMN IF NOT EXISTS is_active BOOLEAN NOT NULL DEFAULT TRUE,
         ADD COLUMN IF NOT EXISTS last_login_at TIMESTAMP NULL,
         ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMP NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "ALTER TABLE sessions
         DROP COLUMN user_id,
         ADD COLUMN user_id UUID NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS sessions_user_id_index ON sessions (user_id)"
    )
    .update()
    .await?;

    Ok(())
}

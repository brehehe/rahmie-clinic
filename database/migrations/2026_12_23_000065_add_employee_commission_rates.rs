use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE employees
         ADD COLUMN IF NOT EXISTS consultation_commission_rate NUMERIC(6,2) NULL,
         ADD COLUMN IF NOT EXISTS treatment_commission_rate NUMERIC(6,2) NULL,
         ADD COLUMN IF NOT EXISTS recommendation_commission_rate NUMERIC(6,2) NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS employee_treatment_commissions (
            id UUID PRIMARY KEY,
            employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
            treatment_id UUID NOT NULL REFERENCES treatments(id) ON DELETE CASCADE,
            commission_rate NUMERIC(6,2) NOT NULL,
            recommendation_rate NUMERIC(6,2) NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (employee_id, treatment_id)
        )"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_emp_trt_comm_emp ON employee_treatment_commissions (employee_id)"
    )
    .update()
    .await?;

    Ok(())
}

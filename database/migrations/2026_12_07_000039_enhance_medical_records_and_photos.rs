use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE medical_records
         ADD COLUMN IF NOT EXISTS chief_complaint TEXT,
         ADD COLUMN IF NOT EXISTS medical_history TEXT,
         ADD COLUMN IF NOT EXISTS blood_pressure VARCHAR(32),
         ADD COLUMN IF NOT EXISTS heart_rate INTEGER,
         ADD COLUMN IF NOT EXISTS temperature_c NUMERIC(4,1),
         ADD COLUMN IF NOT EXISTS weight_kg NUMERIC(5,2),
         ADD COLUMN IF NOT EXISTS height_cm NUMERIC(5,2),
         ADD COLUMN IF NOT EXISTS fitzpatrick_type VARCHAR(16),
         ADD COLUMN IF NOT EXISTS skin_type VARCHAR(32),
         ADD COLUMN IF NOT EXISTS skin_problems TEXT,
         ADD COLUMN IF NOT EXISTS icd10_code VARCHAR(32),
         ADD COLUMN IF NOT EXISTS differential_diagnosis TEXT,
         ADD COLUMN IF NOT EXISTS contraindications TEXT,
         ADD COLUMN IF NOT EXISTS follow_up_date DATE,
         ADD COLUMN IF NOT EXISTS clinical_notes TEXT"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS medical_record_photos (
            id UUID PRIMARY KEY,
            medical_record_id UUID NOT NULL REFERENCES medical_records(id) ON DELETE CASCADE,
            patient_id UUID NOT NULL REFERENCES patients(id) ON DELETE CASCADE,
            photo_type VARCHAR(16) NOT NULL,
            body_area VARCHAR(64),
            image_url TEXT NOT NULL,
            caption TEXT,
            taken_at TIMESTAMP(6) NOT NULL DEFAULT NOW(),
            created_by UUID REFERENCES users(id) ON DELETE SET NULL,
            created_at TIMESTAMP(6) NOT NULL DEFAULT NOW()
        )"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_mr_photos_record_id ON medical_record_photos (medical_record_id, taken_at ASC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_mr_photos_patient_id ON medical_record_photos (patient_id, taken_at DESC)"
    )
    .update()
    .await?;

    Ok(())
}

use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Patient, User, Visit};

#[model]
pub struct MedicalRecord {
    pub id: Uuid,
    pub company_id: Uuid,
    pub branch_id: Uuid,
    pub visit_id: Uuid,
    pub patient_id: Uuid,
    pub doctor_id: Uuid,
    pub chief_complaint: Option<String>,
    pub medical_history: Option<String>,
    pub subjective: Option<String>,
    pub blood_pressure: Option<String>,
    pub heart_rate: Option<i32>,
    pub temperature_c: Option<Decimal>,
    pub weight_kg: Option<Decimal>,
    pub height_cm: Option<Decimal>,
    pub objective: Option<String>,
    pub fitzpatrick_type: Option<String>,
    pub skin_type: Option<String>,
    pub skin_problems: Option<String>,
    pub skin_condition: Option<String>,
    pub icd10_code: Option<String>,
    pub assessment_diagnosis: Option<String>,
    pub differential_diagnosis: Option<String>,
    pub contraindications: Option<String>,
    pub plan: Option<String>,
    pub follow_up_date: Option<Date>,
    pub clinical_notes: Option<String>,
    #[default]
    pub status: String,
    pub finalized_at: Option<Timestamp>,
    pub finalized_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub visit: BelongsTo<Visit>,
    #[belongs_to]
    pub patient: BelongsTo<Patient>,
    #[belongs_to]
    pub doctor: BelongsTo<User>,
}

#[model]
pub struct MedicalRecordAddendum {
    pub id: Uuid,
    pub medical_record_id: Uuid,
    pub doctor_id: Uuid,
    pub reason: String,
    pub content: String,
    pub created_at: Timestamp,
}

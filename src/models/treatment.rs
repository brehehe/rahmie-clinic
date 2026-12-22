use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Patient, User, Visit};

#[model]
pub struct TreatmentCategory {
    pub id: Uuid,
    pub company_id: Uuid,
    pub name: String,
    pub group_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct Treatment {
    pub id: Uuid,
    pub company_id: Uuid,
    pub category_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    #[default]
    pub service_type: String,
    pub description: Option<String>,
    #[default]
    pub base_price: Decimal,
    #[default]
    pub commission_rate: Decimal,
    #[default]
    pub recommendation_rate: Decimal,
    #[default]
    pub duration_minutes: i32,
    #[default]
    pub requires_doctor: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub category: BelongsTo<Option<TreatmentCategory>>,
}

#[model]
pub struct TreatmentOrder {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub visit_id: Uuid,
    pub patient_id: Uuid,
    pub doctor_id: Uuid,
    pub order_number: String,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub visit: BelongsTo<Visit>,
    #[belongs_to]
    pub patient: BelongsTo<Patient>,
    #[belongs_to]
    pub doctor: BelongsTo<User>,
    #[has_many]
    pub items: HasMany<TreatmentOrderItem>,
}

#[model]
pub struct TreatmentOrderItem {
    pub id: Uuid,
    pub treatment_order_id: Uuid,
    pub treatment_id: Uuid,
    pub assigned_executor_id: Option<Uuid>,
    #[default]
    pub qty: i32,
    pub unit_price_snapshot: Decimal,
    #[default]
    pub discount_amount: Decimal,
    pub subtotal: Decimal,
    pub instructions: Option<String>,
    #[default]
    pub status: String,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,

    #[belongs_to]
    pub treatment: BelongsTo<Treatment>,
}

#[model]
pub struct Prescription {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub visit_id: Uuid,
    pub patient_id: Uuid,
    pub doctor_id: Uuid,
    pub prescription_number: String,
    #[default]
    pub status: String,
    pub notes: Option<String>,
    pub submitted_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub visit: BelongsTo<Visit>,
    #[belongs_to]
    pub patient: BelongsTo<Patient>,
    #[belongs_to]
    pub doctor: BelongsTo<User>,
    #[has_many]
    pub items: HasMany<PrescriptionItem>,
}

#[model]
pub struct PrescriptionItem {
    pub id: Uuid,
    pub prescription_id: Uuid,
    pub product_id: Option<Uuid>,
    pub product_name_snapshot: String,
    #[default]
    pub qty: i32,
    pub dosage_instruction: String,
    pub notes: Option<String>,
}

#[model]
pub struct Commission {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub employee_user_id: Uuid,
    pub source_type: String,
    pub source_id: Uuid,
    pub reference_number: String,
    #[default]
    pub base_amount: Decimal,
    #[default]
    pub commission_rate: Decimal,
    #[default]
    pub commission_amount: Decimal,
    #[default]
    pub status: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

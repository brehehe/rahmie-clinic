use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Patient;

#[model]
pub struct Deposit {
    pub id: Uuid,
    pub company_id: Uuid,
    pub branch_id: Uuid,
    pub patient_id: Uuid,
    pub service_type: String,
    pub label: String,
    #[default]
    pub balance: Decimal,
    #[default]
    pub remaining_qty: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub patient: BelongsTo<Patient>,
}

#[model]
pub struct DepositTransaction {
    pub id: Uuid,
    pub deposit_id: Uuid,
    pub branch_id: Uuid,
    pub document_number: String,
    pub tx_type: String,
    pub amount: Decimal,
    #[default]
    pub qty_delta: i32,
    pub balance_after: Decimal,
    pub payment_id: Option<Uuid>,
    pub refund_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    pub created_at: Timestamp,
}

#[model]
pub struct TreatmentPackage {
    pub id: Uuid,
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    pub treatment_id: Uuid,
    pub total_sessions: i32,
    pub price: Decimal,
    #[default]
    pub validity_days: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PatientPackage {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub treatment_package_id: Uuid,
    pub branch_id: Uuid,
    pub invoice_id: Uuid,
    pub total_sessions: i32,
    #[default]
    pub used_sessions: i32,
    pub expires_at: Option<Timestamp>,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PackageUsage {
    pub id: Uuid,
    pub patient_package_id: Uuid,
    pub treatment_order_item_id: Uuid,
    pub used_at: Timestamp,
    pub recorded_by: Option<Uuid>,
}

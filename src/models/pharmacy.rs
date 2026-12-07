use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Patient, Prescription};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandoverStatus {
    WaitingPayment,
    ReadyForPickup,
    HandedOver,
    Cancelled,
}

impl HandoverStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WaitingPayment => "waiting_payment",
            Self::ReadyForPickup => "ready_for_pickup",
            Self::HandedOver => "handed_over",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn can_handover(invoice_status: &str, handover_status: &str) -> bool {
        invoice_status == "paid" && handover_status == Self::ReadyForPickup.as_str()
    }
}

#[model]
pub struct PharmacyOrder {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub visit_id: Option<Uuid>,
    pub prescription_id: Option<Uuid>,
    pub patient_id: Option<Uuid>,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub bill_number: String,
    pub sale_type: String,
    pub consultant_id: Option<Uuid>,
    pub pharmacist_id: Uuid,
    pub recommended_by_employee_id: Option<Uuid>,
    #[default]
    pub subtotal: Decimal,
    #[default]
    pub discount_total: Decimal,
    #[default]
    pub grand_total: Decimal,
    #[default]
    pub handover_status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub patient: BelongsTo<Option<Patient>>,
    #[belongs_to]
    pub prescription: BelongsTo<Option<Prescription>>,
    #[has_many]
    pub items: HasMany<PharmacyOrderItem>,
}

#[model]
pub struct PharmacyOrderItem {
    pub id: Uuid,
    pub pharmacy_order_id: Uuid,
    pub product_id: Option<Uuid>,
    pub product_name_snapshot: String,
    #[default]
    pub qty: i32,
    pub unit_price_snapshot: Decimal,
    #[default]
    pub discount_amount: Decimal,
    pub subtotal: Decimal,
}

#[model]
pub struct Handover {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub pharmacy_order_id: Uuid,
    pub invoice_id: Uuid,
    pub handed_over_by: Uuid,
    pub received_by_name: Option<String>,
    pub handed_over_at: Timestamp,
    pub notes: Option<String>,
}

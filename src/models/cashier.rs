use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Patient;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvoiceStatus {
    Draft,
    Issued,
    PartiallyPaid,
    Paid,
    Voided,
    Refunded,
}

impl InvoiceStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Issued => "issued",
            Self::PartiallyPaid => "partially_paid",
            Self::Paid => "paid",
            Self::Voided => "voided",
            Self::Refunded => "refunded",
        }
    }

    pub fn can_accept_payment(self) -> bool {
        matches!(self, Self::Issued | Self::PartiallyPaid)
    }
}

#[model]
pub struct CashierSession {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub cashier_id: Uuid,
    pub opened_at: Timestamp,
    #[default]
    pub opening_cash: Decimal,
    pub closed_at: Option<Timestamp>,
    pub expected_cash: Option<Decimal>,
    pub actual_cash: Option<Decimal>,
    pub variance_amount: Option<Decimal>,
    pub variance_reason: Option<String>,
    #[default]
    pub status: String,
}

#[model]
pub struct Invoice {
    pub id: Uuid,
    pub company_id: Uuid,
    pub branch_id: Uuid,
    pub patient_id: Option<Uuid>,
    pub visit_id: Option<Uuid>,
    pub invoice_number: String,
    #[default]
    pub subtotal: Decimal,
    #[default]
    pub discount_total: Decimal,
    #[default]
    pub tax_total: Decimal,
    #[default]
    pub grand_total: Decimal,
    #[default]
    pub paid_amount: Decimal,
    #[default]
    pub status: String,
    pub discount_reason: Option<String>,
    pub discount_approved_by: Option<Uuid>,
    pub issued_by: Option<Uuid>,
    pub issued_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub patient: BelongsTo<Option<Patient>>,
    #[has_many]
    pub items: HasMany<InvoiceItem>,
}

#[model]
pub struct InvoiceItem {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub item_type: String,
    pub source_id: Uuid,
    pub description: String,
    #[default]
    pub qty: i32,
    pub unit_price: Decimal,
    #[default]
    pub discount_amount: Decimal,
    pub line_total: Decimal,
    /// Set when the discount came from an active promotion, so the invoice explains itself.
    pub promotion_item_id: Option<Uuid>,
    pub member_discount_id: Option<Uuid>,
    pub promotion_name: Option<String>,
}

#[model]
pub struct Payment {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub cashier_session_id: Option<Uuid>,
    pub patient_id: Option<Uuid>,
    pub payment_number: String,
    pub payment_method: String,
    pub amount: Decimal,
    pub cash_received: Option<Decimal>,
    #[default]
    pub change_amount: Decimal,
    pub reference_no: Option<String>,
    pub idempotency_key: String,
    #[default]
    pub status: String,
    /// True when this payment is a deposit top-up: cash in, but a liability rather than revenue.
    #[default]
    pub is_deposit_topup: bool,
    pub paid_at: Timestamp,
    pub processed_by: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PaymentAllocation {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub invoice_id: Uuid,
    pub allocated_amount: Decimal,
}

#[model]
pub struct Refund {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub invoice_id: Uuid,
    pub payment_id: Uuid,
    pub refund_number: String,
    pub amount: Decimal,
    pub reason: String,
    #[default]
    pub status: String,
    pub requested_by: Uuid,
    pub approved_by: Option<Uuid>,
    pub completed_at: Option<Timestamp>,
    /// How the money went back. Cash refunds reduce the shift's expected cash.
    #[default]
    pub payment_method: String,
    pub cashier_session_id: Option<Uuid>,
    pub cashier_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use crate::models::Warehouse;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferStatus {
    Draft,
    Approved,
    Dispatched,
    PartiallyReceived,
    Received,
    Cancelled,
}

impl TransferStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Approved => "approved",
            Self::Dispatched => "dispatched",
            Self::PartiallyReceived => "partially_received",
            Self::Received => "received",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpnameStatus {
    Draft,
    Counting,
    InReview,
    Approved,
    Done,
    Cancelled,
}

impl OpnameStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Counting => "counting",
            Self::InReview => "in_review",
            Self::Approved => "approved",
            Self::Done => "done",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn can_approve(created_by: Uuid, approver_id: Uuid, current_status: &str) -> bool {
        created_by != approver_id && matches!(current_status, "draft" | "counting" | "in_review")
    }
}

#[model]
pub struct ProductCategory {
    pub id: Uuid,
    pub company_id: Uuid,
    pub prefix_code: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct Product {
    pub id: Uuid,
    pub company_id: Uuid,
    pub category_id: Option<Uuid>,
    pub sku: String,
    pub name: String,
    #[default]
    pub unit: String,
    #[default]
    pub purchase_price: Decimal,
    #[default]
    pub sell_price: Decimal,
    #[default]
    pub min_stock: i32,
    #[default]
    pub requires_prescription: bool,
    #[default]
    pub track_expiry: bool,
    pub photo_path: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub category: BelongsTo<Option<ProductCategory>>,
}

#[model]
pub struct Supplier {
    pub id: Uuid,
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    #[default]
    pub payment_terms_days: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct ProductBatch {
    pub id: Uuid,
    pub product_id: Uuid,
    pub batch_number: String,
    pub expired_date: Option<Date>,
    #[default]
    pub cost_price: Decimal,
    pub created_at: Timestamp,
}

#[model]
pub struct ProductStock {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub product_batch_id: Option<Uuid>,
    #[default]
    pub on_hand_qty: i32,
    #[default]
    pub reserved_qty: i32,
    #[default]
    pub in_transit_qty: i32,
    #[default]
    pub quarantined_qty: i32,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub warehouse: BelongsTo<Warehouse>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

impl ProductStock {
    pub fn compute_available(on_hand: i32, reserved: i32, quarantined: i32) -> i32 {
        (on_hand - reserved - quarantined).max(0)
    }

    pub fn available_qty(&self) -> i32 {
        Self::compute_available(self.on_hand_qty, self.reserved_qty, self.quarantined_qty)
    }
}

#[model]
pub struct StockMovement {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub product_batch_id: Option<Uuid>,
    pub movement_type: String,
    pub qty_delta: i32,
    pub balance_after: i32,
    pub document_number: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub actor_id: Option<Uuid>,
    pub created_at: Timestamp,
}

#[model]
pub struct StockTransfer {
    pub id: Uuid,
    pub source_warehouse_id: Uuid,
    pub destination_warehouse_id: Uuid,
    pub document_number: String,
    #[default]
    pub status: String,
    pub created_by: Uuid,
    pub approved_by: Option<Uuid>,
    pub dispatched_by: Option<Uuid>,
    pub received_by: Option<Uuid>,
    pub dispatched_at: Option<Timestamp>,
    pub received_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub items: HasMany<StockTransferItem>,
}

#[model]
pub struct StockTransferItem {
    pub id: Uuid,
    pub stock_transfer_id: Uuid,
    pub product_id: Uuid,
    pub product_batch_id: Option<Uuid>,
    pub qty_sent: i32,
    #[default]
    pub qty_received: i32,
    #[default]
    pub qty_damaged: i32,
}

#[model]
pub struct StockOpname {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub document_number: String,
    pub pic_name: String,
    #[default]
    pub status: String,
    pub created_by: Uuid,
    pub approved_by: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub warehouse: BelongsTo<Warehouse>,
    #[has_many]
    pub items: HasMany<StockOpnameItem>,
}

#[model]
pub struct StockOpnameItem {
    pub id: Uuid,
    pub stock_opname_id: Uuid,
    pub product_id: Uuid,
    pub product_batch_id: Option<Uuid>,
    pub system_qty: i32,
    pub physical_qty: i32,
    pub variance_qty: i32,
    pub reason: Option<String>,
}

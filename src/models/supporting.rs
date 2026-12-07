use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Branch, Department, Product, Warehouse};

#[model]
pub struct Income {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub category_id: Option<Uuid>,
    pub invoice_number: String,
    pub title: String,
    pub recorded_on: Date,
    pub amount: Decimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Expense {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub category_id: Option<Uuid>,
    pub invoice_number: String,
    pub title: String,
    pub recorded_on: Date,
    pub amount: Decimal,
    #[default]
    pub status: String,
    pub created_by: Option<Uuid>,
    pub approved_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Employee {
    pub id: Uuid,
    pub company_id: Uuid,
    pub branch_id: Uuid,
    pub department_id: Option<Uuid>,
    pub position_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub employee_code: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub branch: BelongsTo<Branch>,
    #[belongs_to]
    pub department: BelongsTo<Option<Department>>,
}

#[model]
pub struct Promotion {
    pub id: Uuid,
    pub company_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub start_at: Timestamp,
    pub end_at: Timestamp,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Promotion {
    pub fn is_active_at(is_active: bool, start_at: Timestamp, end_at: Timestamp, at: Timestamp) -> bool {
        is_active && start_at <= at && at <= end_at
    }
}

#[model]
pub struct OnlineStockAllocation {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    #[default]
    pub allocated_qty: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub warehouse: BelongsTo<Warehouse>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

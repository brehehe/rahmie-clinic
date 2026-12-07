use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Branch, Company};

#[model]
pub struct Warehouse {
    pub id: Uuid,
    pub company_id: Uuid,
    pub branch_id: Option<Uuid>,
    pub code: String,
    pub name: String,
    pub warehouse_type: String,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub deleted_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub company: BelongsTo<Company>,
    #[belongs_to]
    pub branch: BelongsTo<Option<Branch>>,
}

#[factory(Warehouse)]
pub struct WarehouseFactory;

impl WarehouseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Warehouse> {
        create!(Warehouse {
            company: Company::factory(),
            code: format!("WH-{}", fake.unique().number(100..999)),
            name: format!("Gudang {}", fake.city()),
            warehouse_type: "branch".to_string(),
        })
    }
}

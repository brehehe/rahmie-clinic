use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Company, Warehouse};

#[model]
pub struct Branch {
    pub id: Uuid,
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    #[default]
    pub office_type: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    #[default]
    pub timezone: String,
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
    #[has_many]
    pub warehouses: HasMany<Warehouse>,
}

#[factory(Branch)]
pub struct BranchFactory;

impl BranchFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Branch> {
        create!(Branch {
            company: Company::factory(),
            code: format!("{:02}", fake.unique().number(10..99)),
            name: fake.city(),
        })
    }
}

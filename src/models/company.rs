use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Branch, Department, Warehouse};

#[model]
pub struct Company {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub logo_path: Option<String>,
    pub small_logo_path: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub deleted_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many]
    pub branches: HasMany<Branch>,
    #[has_many]
    pub warehouses: HasMany<Warehouse>,
    #[has_many]
    pub departments: HasMany<Department>,
}

#[factory(Company)]
pub struct CompanyFactory;

impl CompanyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Company> {
        create!(Company {
            code: format!("CMP-{}", fake.unique().number(100..999)),
            name: fake.company(),
        })
    }
}

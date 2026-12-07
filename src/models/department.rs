use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Company;

#[model]
pub struct Department {
    pub id: Uuid,
    pub company_id: Uuid,
    pub name: String,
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
    pub positions: HasMany<Position>,
}

#[factory(Department)]
pub struct DepartmentFactory;

impl DepartmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Department> {
        create!(Department {
            company: Company::factory(),
            name: fake.unique().word(),
        })
    }
}

#[model]
pub struct Position {
    pub id: Uuid,
    pub company_id: Uuid,
    pub department_id: Uuid,
    pub name: String,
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
    pub department: BelongsTo<Department>,
}

use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: Uuid,
    pub company_id: Option<Uuid>,
    pub default_branch_id: Option<Uuid>,
    pub name: String,
    pub username: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub is_active: bool,
    pub last_login_at: Option<Timestamp>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view(actor: &User, target: &User) -> bool {
        actor.id == target.id || (actor.company_id.is_some() && actor.company_id == target.company_id)
    }

    pub fn update(actor: &User, target: &User) -> bool {
        actor.id == target.id
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            username: format!("user_{}", fake.unique().number(10000..99999)),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }
}

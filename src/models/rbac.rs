use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Branch, Company, User};

#[model]
pub struct Role {
    pub id: Uuid,
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
}

#[model]
pub struct Permission {
    pub id: Uuid,
    pub code: String,
    pub module: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct UserRole {
    pub id: Uuid,
    pub user_id: Uuid,
    pub role_id: Uuid,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub role: BelongsTo<Role>,
}

#[model]
pub struct RolePermission {
    pub id: Uuid,
    pub role_id: Uuid,
    pub permission_id: Uuid,

    #[belongs_to]
    pub role: BelongsTo<Role>,
    #[belongs_to]
    pub permission: BelongsTo<Permission>,
}

#[model]
pub struct UserBranch {
    pub id: Uuid,
    pub user_id: Uuid,
    pub branch_id: Uuid,
    #[default]
    pub is_default: bool,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub branch: BelongsTo<Branch>,
}

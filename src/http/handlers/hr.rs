use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::hr::{
    CreateEmployeeInput, EmployeeTreatmentCommissionInputLine, UpdateEmployeeInput, create_branch_master,
    create_doctor_schedule, create_employee_full, delete_doctor_schedule, get_employee_catalog, get_employee_detail,
    list_branches_master_data, list_doctor_schedules_data, list_employees_data, list_role_permissions_matrix,
    list_roles_and_users_data, toggle_branch_status, toggle_doctor_schedule, toggle_employee_status,
    toggle_role_permission, update_employee_full, update_user_access,
};
use crate::actions::rbac::user_has_permission;
use crate::models::{Branch, Employee, Role, User};

#[laravel::query]
pub struct EmployeeFilters {
    pub branch_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub status: Option<String>,
    pub search: Option<String>,
}

#[laravel::query]
pub struct ScheduleFilters {
    pub branch_id: Option<Uuid>,
}

#[laravel::input]
pub struct EmployeeTreatmentCommissionForm {
    pub treatment_id: Uuid,
    pub commission_rate: f64,
    pub recommendation_rate: Option<f64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreEmployeeForm {
    pub employee_code: Option<String>,
    #[validate(required, max_length(255))]
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    #[validate(required)]
    pub branch_id: Uuid,
    #[serde(default)]
    pub branch_ids: Vec<Uuid>,
    pub department_id: Option<Uuid>,
    pub position_id: Option<Uuid>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    #[serde(default)]
    pub create_account: bool,
    pub username: Option<String>,
    pub password: Option<String>,
    pub role_id: Option<Uuid>,
    pub consultation_commission_rate: Option<f64>,
    pub treatment_commission_rate: Option<f64>,
    pub recommendation_commission_rate: Option<f64>,
    #[serde(default)]
    pub treatment_commissions: Vec<EmployeeTreatmentCommissionForm>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEmployeeForm {
    #[validate(required, max_length(255))]
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    #[validate(required)]
    pub branch_id: Uuid,
    #[serde(default)]
    pub branch_ids: Vec<Uuid>,
    pub department_id: Option<Uuid>,
    pub position_id: Option<Uuid>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    pub consultation_commission_rate: Option<f64>,
    pub treatment_commission_rate: Option<f64>,
    pub recommendation_commission_rate: Option<f64>,
    #[serde(default)]
    pub treatment_commissions: Vec<EmployeeTreatmentCommissionForm>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserAccessForm {
    #[serde(default)]
    pub role_ids: Vec<Uuid>,
    #[serde(default)]
    pub branch_ids: Vec<Uuid>,
    pub default_branch_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreScheduleForm {
    #[validate(required)]
    pub branch_id: Uuid,
    #[validate(required)]
    pub doctor_id: Uuid,
    #[validate(required, max_length(100))]
    pub poli_name: String,
    pub day_of_week: i32,
    #[validate(required, max_length(10))]
    pub start_time: String,
    #[validate(required, max_length(10))]
    pub end_time: String,
}

fn default_true() -> bool {
    true
}

pub async fn employees(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<EmployeeFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_employees_data(
        company_id,
        filters.branch_id,
        filters.department_id,
        filters.status.as_deref(),
        filters.search.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "hr/Employees",
        props! {
            employees => data.employees,
            summary => data.summary,
            branches => data.catalog.branches,
            departments => data.catalog.departments,
            filters => props! {
                branch_id => filters.branch_id,
                department_id => filters.department_id,
                status => filters.status,
                search => filters.search,
            },
        },
    ))
}

pub async fn create_employee(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let catalog = get_employee_catalog(company_id).await?;
    Ok(inertia::render(
        "hr/EmployeeCreate",
        props! {
            branches => catalog.branches,
            departments => catalog.departments,
            positions => catalog.positions,
            treatments => catalog.treatments,
            roles => if user_has_permission(user.id, "roles.manage").await? { catalog.roles } else { Vec::new() },
        },
    ))
}

pub async fn store_employee(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreEmployeeForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let branch = Branch::query()
        .filter(Branch::id.eq(input.branch_id) & Branch::company_id.eq(company_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if input.create_account
        && let Some(role_id) = input.role_id
    {
        crate::actions::rbac::require_permission(user.id, "roles.manage").await?;
        if !Role::query()
            .filter(Role::id.eq(role_id) & Role::company_id.eq(company_id))
            .exists()
            .await?
        {
            return Err(laravel::abort(422));
        }
    }

    let emp_id = create_employee_full(CreateEmployeeInput {
        company_id: branch.company_id,
        actor_id: user.id,
        employee_code: input.employee_code,
        name: input.name,
        phone: input.phone,
        email: input.email,
        branch_id: input.branch_id,
        branch_ids: input.branch_ids,
        department_id: input.department_id,
        position_id: input.position_id,
        is_active: input.is_active,
        create_account: input.create_account,
        username: input.username,
        password: input.password,
        role_id: input.role_id,
        consultation_commission_rate: input.consultation_commission_rate,
        treatment_commission_rate: input.treatment_commission_rate,
        recommendation_commission_rate: input.recommendation_commission_rate,
        treatment_commissions: input
            .treatment_commissions
            .into_iter()
            .map(|c| EmployeeTreatmentCommissionInputLine {
                treatment_id: c.treatment_id,
                commission_rate: c.commission_rate,
                recommendation_rate: c.recommendation_rate,
            })
            .collect(),
    })
    .await?;

    Ok(Redirect::to(format!("/hr/employees/{emp_id}")))
}

pub async fn show_employee(
    Authenticated(user): Authenticated<User>,
    Params(employee): Params<Uuid>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    if !Employee::query()
        .filter(Employee::id.eq(employee) & Employee::company_id.eq(company_id) & Employee::deleted_at.is_null())
        .exists()
        .await?
    {
        return Err(laravel::abort(404));
    }

    let item = get_employee_detail(employee).await?;
    Ok(inertia::render("hr/EmployeeDetail", props! { employee => item }))
}

pub async fn edit_employee(
    Authenticated(user): Authenticated<User>,
    Params(employee): Params<Uuid>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    if !Employee::query()
        .filter(Employee::id.eq(employee) & Employee::company_id.eq(company_id) & Employee::deleted_at.is_null())
        .exists()
        .await?
    {
        return Err(laravel::abort(404));
    }

    let (item_res, catalog_res) = tokio::join!(get_employee_detail(employee), get_employee_catalog(company_id));
    let item = item_res?;
    let catalog = catalog_res?;

    Ok(inertia::render(
        "hr/EmployeeEdit",
        props! {
            employee => item,
            branches => catalog.branches,
            departments => catalog.departments,
            positions => catalog.positions,
            treatments => catalog.treatments,
        },
    ))
}

pub async fn update_employee(
    Authenticated(user): Authenticated<User>,
    Params(employee): Params<Uuid>,
    Valid(input): Valid<UpdateEmployeeForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    if !Employee::query()
        .filter(Employee::id.eq(employee) & Employee::company_id.eq(company_id) & Employee::deleted_at.is_null())
        .exists()
        .await?
    {
        return Err(laravel::abort(404));
    }

    if !Branch::query()
        .filter(Branch::id.eq(input.branch_id) & Branch::company_id.eq(company_id) & Branch::deleted_at.is_null())
        .exists()
        .await?
    {
        return Err(laravel::abort(422));
    }

    update_employee_full(
        employee,
        UpdateEmployeeInput {
            actor_id: user.id,
            name: input.name,
            phone: input.phone,
            email: input.email,
            branch_id: input.branch_id,
            branch_ids: input.branch_ids,
            department_id: input.department_id,
            position_id: input.position_id,
            is_active: input.is_active,
            consultation_commission_rate: input.consultation_commission_rate,
            treatment_commission_rate: input.treatment_commission_rate,
            recommendation_commission_rate: input.recommendation_commission_rate,
            treatment_commissions: input
                .treatment_commissions
                .into_iter()
                .map(|c| EmployeeTreatmentCommissionInputLine {
                    treatment_id: c.treatment_id,
                    commission_rate: c.commission_rate,
                    recommendation_rate: c.recommendation_rate,
                })
                .collect(),
        },
    )
    .await?;

    Ok(Redirect::to(format!("/hr/employees/{employee}")))
}

pub async fn toggle_employee(
    Authenticated(user): Authenticated<User>,
    Params(employee): Params<Uuid>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    if !Employee::query()
        .filter(Employee::id.eq(employee) & Employee::company_id.eq(company_id) & Employee::deleted_at.is_null())
        .exists()
        .await?
    {
        return Err(laravel::abort(404));
    }

    toggle_employee_status(employee).await?;
    Ok(Redirect::back())
}

pub async fn roles(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "roles.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_roles_and_users_data(company_id).await?;
    Ok(inertia::render(
        "hr/Roles",
        props! {
            users => data.users,
            roles => data.roles,
            branches => data.branches,
        },
    ))
}

pub async fn update_user_access_handler(
    Authenticated(user): Authenticated<User>,
    Params(target_user): Params<Uuid>,
    Valid(input): Valid<UpdateUserAccessForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "roles.manage").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    update_user_access(
        company_id,
        target_user,
        input.role_ids,
        input.branch_ids,
        input.default_branch_id,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn schedules(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ScheduleFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let data = list_doctor_schedules_data(filters.branch_id).await?;
    Ok(inertia::render(
        "hr/Schedules",
        props! {
            schedules => data.schedules,
            dutySessions => data.duty_sessions,
            branches => data.branches,
            doctors => data.doctors,
            filters => props! { branch_id => filters.branch_id },
        },
    ))
}

pub async fn store_schedule(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreScheduleForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    let _ = create_doctor_schedule(
        input.branch_id,
        input.doctor_id,
        input.poli_name,
        input.day_of_week,
        input.start_time,
        input.end_time,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn toggle_schedule(
    Authenticated(user): Authenticated<User>,
    Params(schedule): Params<Uuid>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    toggle_doctor_schedule(schedule).await?;
    Ok(Redirect::back())
}

pub async fn delete_schedule(
    Authenticated(user): Authenticated<User>,
    Params(schedule): Params<Uuid>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }

    delete_doctor_schedule(schedule).await?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBranchForm {
    #[validate(required, max_length(32))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleRolePermissionForm {
    #[validate(required)]
    pub role_id: Uuid,
    #[validate(required)]
    pub permission_id: Uuid,
}

pub async fn branches(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }
    let branches = list_branches_master_data().await?;
    Ok(inertia::render("branches/Index", props! { branches }))
}

pub async fn store_branch(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreBranchForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }
    let company_id = match user.company_id {
        Some(cid) => cid,
        None => laravel::db::query!("SELECT id FROM companies ORDER BY created_at ASC LIMIT 1")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?,
    };
    let _ = create_branch_master(company_id, input.code, input.name, input.phone, input.address).await?;
    Ok(Redirect::back())
}

pub async fn toggle_branch(
    Authenticated(user): Authenticated<User>,
    Params(branch): Params<Uuid>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "users.manage").await? {
        return Err(laravel::abort(403));
    }
    toggle_branch_status(branch).await?;
    Ok(Redirect::back())
}

pub async fn branch_permissions(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "roles.manage").await? {
        return Err(laravel::abort(403));
    }
    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_role_permissions_matrix(company_id).await?;
    Ok(inertia::render(
        "branches/Permissions",
        props! {
            roles => data.roles,
            permissions => data.permissions,
            assigned => data.assigned,
        },
    ))
}

pub async fn toggle_branch_permission(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ToggleRolePermissionForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "roles.manage").await? {
        return Err(laravel::abort(403));
    }
    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    toggle_role_permission(company_id, input.role_id, input.permission_id).await?;
    Ok(Redirect::back())
}

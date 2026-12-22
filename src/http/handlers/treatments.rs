use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::rbac::{require_permission, user_has_branch_access, user_has_permission};
use crate::actions::treatments::{
    complete_treatment_order, create_master_treatment, list_commissions_data, list_master_treatments,
    list_treatment_orders_data, start_treatment_order, update_master_treatment,
};
use crate::models::{Branch, Treatment, TreatmentOrder, User};

#[laravel::query]
pub struct TreatmentFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub category_id: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StartTreatmentInput {
    #[validate(required)]
    pub executor_id: Uuid,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CompleteTreatmentInput {
    pub recommended_by_employee_id: Option<Uuid>,
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMasterTreatmentInput {
    #[validate(
        required.message("Kode tindakan wajib diisi."),
        max_length(32).message("Kode tindakan maksimal 32 karakter.")
    )]
    pub code: String,
    #[validate(
        required.message("Nama tindakan wajib diisi."),
        max_length(255).message("Nama tindakan maksimal 255 karakter.")
    )]
    pub name: String,
    pub category_id: Option<Uuid>,
    #[validate(
        required.message("Jenis layanan wajib diisi."),
        max_length(32).message("Jenis layanan maksimal 32 karakter.")
    )]
    pub service_type: String,
    pub base_price: f64,
    pub commission_rate: Option<f64>,
    pub recommendation_rate: Option<f64>,
    pub duration_minutes: i32,
    #[serde(default)]
    pub requires_doctor: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMasterTreatmentInput {
    #[validate(
        required.message("Nama tindakan wajib diisi."),
        max_length(255).message("Nama tindakan maksimal 255 karakter.")
    )]
    pub name: String,
    pub category_id: Option<Uuid>,
    #[validate(
        required.message("Jenis layanan wajib diisi."),
        max_length(32).message("Jenis layanan maksimal 32 karakter.")
    )]
    pub service_type: String,
    pub base_price: f64,
    pub commission_rate: Option<f64>,
    pub recommendation_rate: Option<f64>,
    pub duration_minutes: i32,
    #[serde(default)]
    pub requires_doctor: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

fn active_branch_for_user(session: &Session, user: &User) -> Option<Uuid> {
    session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<TreatmentFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "treatments.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data =
        list_treatment_orders_data(Some(branch_id), filters.search.as_deref(), filters.status.as_deref()).await?;

    Ok(inertia::render(
        "treatments/Index",
        props! {
            orders => data.orders,
            executors => data.executors,
            summary => data.summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

pub async fn start(
    Authenticated(user): Authenticated<User>,
    order: TreatmentOrder,
    Valid(input): Valid<StartTreatmentInput>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "treatments.execute").await?;
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(403));
    }

    start_treatment_order(order, input.executor_id, user.id).await?;
    Ok(Redirect::back())
}

pub async fn complete(
    Authenticated(user): Authenticated<User>,
    order: TreatmentOrder,
    Valid(input): Valid<CompleteTreatmentInput>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "treatments.execute").await?;
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(403));
    }
    crate::actions::treatments::require_doctor_for_treatments(&order, None, user.id).await?;
    if order.status == "ordered" || order.status == "pending" {
        return Err(laravel::abort_with(
            422,
            "Tindakan harus dimulai terlebih dahulu sebelum diselesaikan.",
        ));
    }

    complete_treatment_order(order, user.id, input.recommended_by_employee_id, input.notes).await?;
    Ok(Redirect::back())
}

pub async fn master(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TreatmentFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "treatments.manage").await?;

    let data = list_master_treatments(filters.search.as_deref(), filters.category_id.as_deref()).await?;

    Ok(inertia::render(
        "treatments/Master",
        props! {
            treatments => data.treatments,
            categories => data.categories,
            filters => props! {
                search => filters.search,
                categoryId => filters.category_id,
            },
        },
    ))
}

pub async fn store_master(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreMasterTreatmentInput>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "treatments.manage").await?;

    let company_id = if let Some(cid) = user.company_id {
        cid
    } else {
        let bid = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
        Branch::query()
            .filter(Branch::id.eq(bid))
            .first()
            .await?
            .map(|b| b.company_id)
            .ok_or_else(|| laravel::abort(404))?
    };

    create_master_treatment(
        company_id,
        input.code,
        input.name,
        input.category_id,
        input.service_type,
        input.base_price,
        input.commission_rate.unwrap_or(5.0),
        input.recommendation_rate.unwrap_or(0.0),
        input.duration_minutes,
        input.requires_doctor,
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn update_master(
    Authenticated(user): Authenticated<User>,
    session: Session,
    treatment: Treatment,
    Valid(input): Valid<UpdateMasterTreatmentInput>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "treatments.manage").await?;

    let company_id = if let Some(cid) = user.company_id {
        cid
    } else {
        let bid = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
        Branch::query()
            .filter(Branch::id.eq(bid))
            .first()
            .await?
            .map(|b| b.company_id)
            .ok_or_else(|| laravel::abort(404))?
    };

    if treatment.company_id != company_id || treatment.deleted_at.is_some() {
        return Err(laravel::abort(404));
    }

    update_master_treatment(
        treatment,
        input.name,
        input.category_id,
        input.service_type,
        input.base_price,
        input.commission_rate.unwrap_or(5.0),
        input.recommendation_rate.unwrap_or(0.0),
        input.duration_minutes,
        input.requires_doctor,
        input.is_active,
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn commissions(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<TreatmentFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "treatments.view").await? && !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data = list_commissions_data(Some(branch_id), filters.search.as_deref(), filters.status.as_deref()).await?;

    Ok(inertia::render(
        "treatments/Commissions",
        props! {
            commissions => data.commissions,
            summary => data.summary,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

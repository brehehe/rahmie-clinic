use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::finance::{TopupDepositInput, list_deposits_data, topup_patient_deposit};
use crate::actions::rbac::{user_has_branch_access, user_has_permission};
use crate::models::{Branch, User};

#[laravel::query]
pub struct DepositFilters {
    pub search: Option<String>,
    pub service_type: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TopupDepositForm {
    #[validate(required)]
    pub patient_id: Uuid,
    #[validate(required, max_length(32))]
    pub service_type: String,
    pub tx_type: Option<String>,
    #[validate(required, max_length(255))]
    pub label: String,
    pub amount: Decimal,
    #[serde(default)]
    pub qty_delta: i32,
    /// Only used for top-ups; defaults to cash when omitted.
    pub payment_method: Option<String>,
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
    Query(filters): Query<DepositFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "deposits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user);
    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let data = list_deposits_data(branch_id, filters.search.as_deref(), filters.service_type.as_deref()).await?;

    Ok(inertia::render(
        "finance/Deposits",
        props! {
            deposits => data.deposits,
            transactions => data.transactions,
            summary => data.summary,
            patients => data.patients,
            treatments => data.treatments,
            products => data.products,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                serviceType => filters.service_type,
            },
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<TopupDepositForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "deposits.manage").await?
        && !user_has_permission(user.id, "payments.collect").await?
    {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    topup_patient_deposit(TopupDepositInput {
        branch,
        actor_id: user.id,
        patient_id: input.patient_id,
        service_type: input.service_type,
        tx_type: input.tx_type.unwrap_or_else(|| "topup".to_string()),
        label: input.label,
        amount: input.amount,
        qty_delta: input.qty_delta,
        payment_method: input.payment_method,
    })
    .await?;

    Ok(Redirect::back())
}

use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::actions::finance::{
    create_expense_record, create_income_record, list_expenses_data, list_incomes_data, update_expense_status,
};
use crate::actions::rbac::{require_permission, user_has_branch_access, user_has_permission};
use crate::models::{Branch, Expense, User};

#[laravel::query]
pub struct FinanceFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub category_id: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreIncomeForm {
    pub category_id: Option<String>,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(20))]
    pub recorded_on: String,
    pub amount: Decimal,
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreExpenseForm {
    pub category_id: Option<String>,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(20))]
    pub recorded_on: String,
    pub amount: Decimal,
}

fn parse_optional_category_id(raw: Option<&str>) -> laravel::Result<Option<Uuid>> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let Ok(id) = Uuid::parse_str(trimmed) else {
        invalid!(category_id => "Kategori tidak valid.");
    };
    Ok(Some(id))
}

fn active_branch_for_user(session: &Session, user: &User) -> Option<Uuid> {
    session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id)
}

pub async fn incomes(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<FinanceFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "finance.manage").await? && !user_has_permission(user.id, "deposits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data = list_incomes_data(
        Some(branch_id),
        filters.search.as_deref(),
        filters.category_id.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "finance/Incomes",
        props! {
            incomes => data.incomes,
            categories => data.categories,
            summary => data.summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                categoryId => filters.category_id,
            },
        },
    ))
}

pub async fn store_income(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreIncomeForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "finance.manage").await?;

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let category_id = parse_optional_category_id(input.category_id.as_deref())?;
    create_income_record(
        branch,
        user.id,
        category_id,
        input.title,
        input.recorded_on,
        input.amount,
        input.notes,
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn expenses(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<FinanceFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "finance.manage").await? && !user_has_permission(user.id, "deposits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data = list_expenses_data(
        Some(branch_id),
        filters.search.as_deref(),
        filters.status.as_deref(),
        filters.category_id.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "finance/Expenses",
        props! {
            expenses => data.expenses,
            categories => data.categories,
            summary => data.summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
                categoryId => filters.category_id,
            },
        },
    ))
}

pub async fn store_expense(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreExpenseForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "finance.manage").await?;

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let category_id = parse_optional_category_id(input.category_id.as_deref())?;
    create_expense_record(
        branch,
        user.id,
        category_id,
        input.title,
        input.recorded_on,
        input.amount,
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn approve_expense(Authenticated(user): Authenticated<User>, expense: Expense) -> laravel::Result<Redirect> {
    require_permission(user.id, "finance.approve").await?;
    if !user_has_branch_access(user.id, expense.branch_id).await? {
        return Err(laravel::abort(403));
    }

    update_expense_status(expense, user.id, "approved").await?;
    Ok(Redirect::back())
}

pub async fn reject_expense(Authenticated(user): Authenticated<User>, expense: Expense) -> laravel::Result<Redirect> {
    require_permission(user.id, "finance.approve").await?;
    if !user_has_branch_access(user.id, expense.branch_id).await? {
        return Err(laravel::abort(403));
    }

    update_expense_status(expense, user.id, "rejected").await?;
    Ok(Redirect::back())
}

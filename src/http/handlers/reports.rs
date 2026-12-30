use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::rbac::{user_branches, user_has_permission};
use crate::actions::reports::{
    ReportDetailFilter, ReportOption, get_attendance_report_filtered, get_cashier_report_filtered,
    get_expenses_report_filtered, get_finance_report_filtered, get_incomes_report_filtered,
    get_inventory_report_filtered, get_mutations_detail_report_filtered, get_payroll_report_filtered,
    get_pharmacy_detail_report_filtered, get_pharmacy_report_filtered, get_transactions_report_filtered,
    get_treatments_detail_report_filtered, get_treatments_report_filtered, get_visits_report_filtered,
};
use crate::models::{Branch, User, Warehouse};

#[laravel::query]
pub struct ReportFilters {
    pub branch_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub search: Option<String>,
    pub status: Option<String>,
    pub category: Option<String>,
    pub method: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

fn detail_filter(filters: &ReportFilters) -> ReportDetailFilter {
    ReportDetailFilter::from_opts(
        filters.search.clone(),
        filters.status.clone(),
        filters.category.clone(),
        filters.method.clone(),
    )
}

fn days_to_ymd(days_since_unix_epoch: i64) -> String {
    let z = days_since_unix_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

fn parse_strict_report_date(raw: &str) -> laravel::Result<String> {
    let trimmed = raw.trim();
    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return Err(laravel::abort_with(
            422,
            "Format tanggal laporan tidak valid (gunakan YYYY-MM-DD).",
        ));
    }
    let y = parts[0]
        .parse::<i16>()
        .map_err(|_| laravel::abort_with(422, "Format tanggal laporan tidak valid (gunakan YYYY-MM-DD)."))?;
    let m = parts[1]
        .parse::<i8>()
        .map_err(|_| laravel::abort_with(422, "Format tanggal laporan tidak valid (gunakan YYYY-MM-DD)."))?;
    let d = parts[2]
        .parse::<i8>()
        .map_err(|_| laravel::abort_with(422, "Format tanggal laporan tidak valid (gunakan YYYY-MM-DD)."))?;
    let date = laravel::time::civil::Date::new(y, m, d)
        .map_err(|_| laravel::abort_with(422, "Tanggal laporan tidak valid."))?;
    Ok(format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day()))
}

fn resolve_date_range(start_date: Option<String>, end_date: Option<String>) -> laravel::Result<(String, String)> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
        + 7 * 3600;
    let today_days = secs.div_euclid(86_400);
    let default_start = days_to_ymd(today_days - 29);
    let default_end = days_to_ymd(today_days);

    let sd = match start_date.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        Some(raw) => parse_strict_report_date(&raw)?,
        None => default_start,
    };
    let ed = match end_date.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        Some(raw) => parse_strict_report_date(&raw)?,
        None => default_end,
    };
    Ok((sd, ed))
}

async fn resolve_report_branch(
    user: &User,
    session: &Session,
    requested: Option<Uuid>,
) -> laravel::Result<(Option<Uuid>, Vec<ReportOption>)> {
    let branches = report_user_branches(user).await?;
    let branch_id = requested
        .or_else(|| {
            session
                .get::<String>("active_branch_id")
                .and_then(|s| s.parse::<Uuid>().ok())
        })
        .or(user.default_branch_id)
        .or_else(|| branches.first().map(|branch| branch.id));

    let branch_id = branch_id
        .filter(|id| branches.iter().any(|branch| branch.id == *id))
        .ok_or_else(|| laravel::abort(403))?;
    let options = branches
        .into_iter()
        .map(|branch| ReportOption {
            id: branch.id.to_string(),
            name: branch.name,
        })
        .collect();
    Ok((Some(branch_id), options))
}

async fn report_user_branches(user: &User) -> laravel::Result<Vec<Branch>> {
    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let mut branches = user_branches(user.id).await?;
    branches.retain(|branch| branch.company_id == company_id);
    Ok(branches)
}

async fn resolve_report_warehouses(user: &User, requested: Option<Uuid>) -> laravel::Result<Vec<Uuid>> {
    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let branches: Vec<_> = report_user_branches(user)
        .await?
        .into_iter()
        .map(|branch| branch.id)
        .collect();
    let mut scope = Warehouse::branch_id.is_null();
    if !branches.is_empty() {
        scope |= Warehouse::branch_id.is_in(branches);
    }

    let warehouses = Warehouse::query()
        .filter(Warehouse::company_id.eq(company_id) & scope)
        .get()
        .await?;
    let ids: Vec<_> = warehouses.into_iter().map(|warehouse| warehouse.id).collect();

    if requested.is_some_and(|id| !ids.contains(&id)) {
        return Err(laravel::abort(404));
    }

    Ok(ids)
}

pub async fn pharmacy_summary(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }

    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let data = get_pharmacy_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;

    Ok(inertia::render(
        "reports/PharmacySummary",
        props! {
            rows => data.rows,
            pagination => data.pagination,
            summary => data.summary,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
                category => detail.category,
            },
        },
    ))
}

pub async fn treatments(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }

    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let data = get_treatments_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;

    Ok(inertia::render(
        "reports/Treatments",
        props! {
            rows => data.rows,
            pagination => data.pagination,
            summary => data.summary,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
                category => detail.category,
            },
        },
    ))
}

pub async fn cashier(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }

    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let data = get_cashier_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;

    Ok(inertia::render(
        "reports/Cashier",
        props! {
            sessions => data.sessions,
            pagination => data.pagination,
            methods => data.methods,
            summary => data.summary,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
            },
        },
    ))
}

pub async fn finance(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }

    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let data = get_finance_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;

    Ok(inertia::render(
        "reports/Finance",
        props! {
            rows => data.rows,
            pagination => data.pagination,
            summary => data.summary,
            chart_series => data.chart_series,
            method_breakdown => data.method_breakdown,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
                category => detail.category,
            },
        },
    ))
}

pub async fn inventory(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }

    let warehouses = resolve_report_warehouses(&user, filters.warehouse_id).await?;
    let detail = detail_filter(&filters);
    let data = get_inventory_report_filtered(
        filters.warehouse_id,
        &warehouses,
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/Inventory",
        props! {
            rows => data.rows,
            pagination => data.pagination,
            summary => data.summary,
            warehouses => data.warehouses,
            filters => props! {
                warehouse_id => filters.warehouse_id,
                search => detail.search,
                status => detail.status,
            },
        },
    ))
}

pub async fn visits(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }

    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let data = get_visits_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;

    Ok(inertia::render(
        "reports/Visits",
        props! {
            rows => data.rows,
            pagination => data.pagination,
            summary => data.summary,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
                category => detail.category,
            },
        },
    ))
}

pub async fn pharmacy_detail(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let (rows, pagination) = get_pharmacy_detail_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/PharmacyDetail",
        props! {
            rows,
            pagination,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                category => detail.category,
            },
        },
    ))
}

pub async fn treatments_detail(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let (rows, pagination) = get_treatments_detail_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/TreatmentsDetail",
        props! {
            rows,
            pagination,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
            },
        },
    ))
}

pub async fn mutations_detail(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let warehouse_ids = resolve_report_warehouses(&user, filters.warehouse_id).await?;
    let detail = detail_filter(&filters);
    let (rows, pagination, warehouses) = get_mutations_detail_report_filtered(
        filters.warehouse_id,
        &warehouse_ids,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/MutationsDetail",
        props! {
            rows,
            pagination,
            warehouses,
            filters => props! {
                warehouse_id => filters.warehouse_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                category => detail.category,
            },
        },
    ))
}

pub async fn payroll(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let (rows, pagination) = get_payroll_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/Payroll",
        props! {
            rows,
            pagination,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
            },
        },
    ))
}

pub async fn attendance(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let (rows, pagination) = get_attendance_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/Attendance",
        props! {
            rows,
            pagination,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
            },
        },
    ))
}

pub async fn incomes(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let (rows, pagination) = get_incomes_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/Incomes",
        props! {
            rows,
            pagination,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                category => detail.category,
            },
        },
    ))
}

pub async fn transactions(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let data = get_transactions_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/Transactions",
        props! {
            rows => data.rows,
            pagination => data.pagination,
            summary => data.summary,
            chart_series => data.chart_series,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
                method => detail.method,
            },
        },
    ))
}

pub async fn expenses(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "reports.view").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, branches) = resolve_report_branch(&user, &session, filters.branch_id).await?;
    let (start_date, end_date) = resolve_date_range(filters.start_date.clone(), filters.end_date.clone())?;
    let detail = detail_filter(&filters);
    let (rows, pagination) = get_expenses_report_filtered(
        branch_id,
        Some(start_date.as_str()),
        Some(end_date.as_str()),
        filters.page,
        filters.per_page,
        &detail,
    )
    .await?;
    Ok(inertia::render(
        "reports/Expenses",
        props! {
            rows,
            pagination,
            branches,
            filters => props! {
                branch_id => branch_id,
                start_date => start_date,
                end_date => end_date,
                search => detail.search,
                status => detail.status,
            },
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RecordExportForm {
    #[validate(required, max_length(64))]
    pub report_key: String,
    pub branch_id: Option<Uuid>,
    #[validate(required, max_length(8))]
    pub format: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    #[serde(default)]
    pub row_count: i64,
}

/// Records an export triggered from the report page. `reports.export` gates it, and the branch is
/// resolved through the same scope check as the report itself.
pub async fn record_export_handler(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<RecordExportForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "reports.export").await? {
        return Err(laravel::abort(403));
    }
    let (branch_id, _) = resolve_report_branch(&user, &session, input.branch_id).await?;
    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;

    crate::actions::exports::record_export(crate::actions::exports::ExportTraceInput {
        company_id,
        branch_id,
        user_id: user.id,
        report_key: input.report_key,
        format: input.format,
        start_date: input.start_date,
        end_date: input.end_date,
        row_count: input.row_count,
    })
    .await?;

    Ok(Redirect::back())
}

use laravel::auth::Auth;
use laravel::http::Query;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::dashboard::build_dashboard_data;
use crate::models::User;

#[laravel::query]
pub struct DashboardQuery {
    pub period: Option<String>,
    pub branch_id: Option<String>,
    pub month: Option<String>,
}

pub async fn show(
    auth: Auth<User>,
    session: Session,
    Query(query): Query<DashboardQuery>,
) -> laravel::Result<Page> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::Error::msg("Silakan login terlebih dahulu."))?;

    let session_branch = session
        .get::<String>("active_branch_id")
        .and_then(|id| id.parse::<Uuid>().ok());

    let data = build_dashboard_data(
        user.id,
        session_branch,
        query.period.as_deref(),
        query.branch_id.as_deref(),
        query.month.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "dashboard/Index",
        props! {
            filters => data.filters,
            summary => data.summary,
            operationalQueues => data.operational_queues,
            roleCounts => data.role_counts,
            calendarEvents => data.calendar_events,
            upcomingPromotions => data.upcoming_promotions,
            recentActivities => data.recent_activities,
            lowStockAlerts => data.low_stock_alerts,
        },
    ))
}

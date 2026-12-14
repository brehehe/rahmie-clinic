use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::rbac::{require_permission, user_branches};
use crate::actions::visits_queue::default_poli_for_purpose;
use crate::models::{Patient, User, Visit};

#[laravel::query]
pub struct PatientVisitFilters {
    pub patient: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PatientVisitRow {
    visit_number: String,
    checked_in_at: String,
    branch_name: String,
    destination: String,
    status: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PatientVisitFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "patients.view").await?;
    require_permission(user.id, "visits.view").await?;

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let branches = user_branches(user.id).await?;
    if branches.is_empty() {
        return Err(laravel::abort(403));
    }

    let patient_code = filters
        .patient
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .ok_or_else(|| laravel::abort(404))?;
    let patient = Patient::query()
        .filter(
            Patient::company_id.eq(company_id) & Patient::patient_code.eq(patient_code) & Patient::deleted_at.is_null(),
        )
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let visits = Visit::query()
        .filter(
            Visit::company_id.eq(company_id)
                & Visit::patient_id.eq(patient.id)
                & Visit::branch_id.is_in(branches.iter().map(|branch| branch.id).collect::<Vec<_>>()),
        )
        .order_by(Visit::checked_in_at.desc())
        .order_by(Visit::id.desc())
        .simple_paginate(25)
        .await?
        .with_query_string()
        .map(|visit| PatientVisitRow {
            visit_number: visit.visit_number,
            checked_in_at: visit.checked_in_at.to_string(),
            branch_name: branches
                .iter()
                .find(|branch| branch.id == visit.branch_id)
                .map(|branch| branch.name.clone())
                .unwrap_or_default(),
            destination: visit
                .poli_name
                .unwrap_or_else(|| default_poli_for_purpose(&visit.purpose).to_string()),
            status: visit.status,
        });

    Ok(inertia::render(
        "patients/VisitHistory",
        props! {
            patientName => patient.name,
            patientCode => patient.patient_code,
            previousPage => visits.previous_page_url(),
            nextPage => visits.next_page_url(),
            visits => visits.into_items(),
        },
    ))
}

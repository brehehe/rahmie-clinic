use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::actions::clinical::{
    InitialClinicalDraftInput, RegisterVisitInput, create_initial_clinical_draft, register_visit,
};
use crate::http::handlers::clinical::{parse_opt_decimal, validate_vital_signs};
use crate::actions::rbac::{user_has_branch_access, user_has_permission};
use crate::actions::registrations::{
    CreateBookingInput, add_adhoc_duty_session, call_patient_visit, cancel_booking_appointment,
    checkin_booking_appointment, create_booking_appointment, get_queue_display_data, list_bookings_data,
    list_registration_history_data, list_registrations_data,
};
use crate::models::{Appointment, Branch, User, Visit};

#[laravel::query]
pub struct RegistrationFilters {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[laravel::query]
pub struct RegistrationHistoryFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[laravel::input]
pub struct PlannedDepositInput {
    pub deposit_id: Uuid,
    pub qty: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateRegistrationInput {
    pub patient_id: Option<Uuid>,
    pub new_patient_name: Option<String>,
    pub new_patient_phone: Option<String>,
    pub new_patient_gender: Option<String>,
    #[validate(required)]
    pub purpose: String,
    pub poli_name: Option<String>,
    #[validate(required)]
    pub source: String,
    pub consultant_id: Option<Uuid>,
    pub planned_deposit_ids: Option<Vec<Uuid>>,
    pub planned_deposits: Option<Vec<PlannedDepositInput>>,
    pub chief_complaint: Option<String>,
    pub medical_history: Option<String>,
    pub subjective: Option<String>,
    pub blood_pressure: Option<String>,
    pub heart_rate: Option<serde_json::Value>,
    pub temperature_c: Option<String>,
    pub weight_kg: Option<String>,
    pub height_cm: Option<String>,
    pub objective: Option<String>,
    pub icd10_code: Option<String>,
    pub assessment_diagnosis: Option<String>,
    pub plan: Option<String>,
    pub clinical_notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddDutySessionInput {
    #[validate(required)]
    pub doctor_id: Uuid,
    #[validate(required)]
    pub poli_name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBookingForm {
    pub patient_id: Option<Uuid>,
    pub new_patient_name: Option<String>,
    pub new_patient_phone: Option<String>,
    #[validate(required)]
    pub purpose: String,
    #[validate(required)]
    pub source: String,
    pub consultant_id: Option<Uuid>,
    #[validate(required)]
    pub scheduled_at: String,
    pub notes: Option<String>,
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
    Query(filters): Query<RegistrationFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "visits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_registrations_data(
        company_id,
        Some(branch_id),
        filters.search.as_deref(),
        filters.status.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "registrations/Index",
        props! {
            visits => data.visits,
            patients => data.patients,
            patientDeposits => data.patient_deposits,
            activeDoctors => data.active_doctors,
            allDoctors => data.all_doctors,
            queueSummary => data.queue_summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

pub async fn bookings(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<RegistrationFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "visits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_bookings_data(
        company_id,
        Some(branch_id),
        filters.search.as_deref(),
        filters.status.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "registrations/Bookings",
        props! {
            bookings => data.bookings,
            patients => data.patients,
            allDoctors => data.all_doctors,
            scheduledBookingsCount => data.scheduled_bookings_count,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

pub async fn history(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<RegistrationHistoryFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "visits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data = list_registration_history_data(
        Some(branch_id),
        filters.search.as_deref(),
        filters.status.as_deref(),
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "registrations/History",
        props! {
            visits => data.visits,
            summary => data.summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
                startDate => filters.start_date,
                endDate => filters.end_date,
            },
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<CreateRegistrationInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    if !matches!(
        input.purpose.trim().to_ascii_lowercase().as_str(),
        "doctor" | "treatment" | "consultation" | "follow_up"
    ) {
        invalid!(purpose => "Tujuan layanan tidak valid.");
    }
    if !matches!(
        input.source.trim().to_ascii_lowercase().as_str(),
        "offline" | "online" | "walk-in" | "referral" | "whatsapp" | "instagram"
    ) {
        invalid!(source => "Sumber kunjungan tidak valid.");
    }

    if input.patient_id.is_none()
        && input
            .new_patient_name
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty)
    {
        invalid!(new_patient_name => "Nama pasien baru wajib diisi.");
    }

    if let Some(pid) = input.patient_id {
        let today = crate::support::business_date::clinic_date_now();
        let active_exists: bool = laravel::db::query!(
            "SELECT EXISTS(
                SELECT 1 FROM visits
                WHERE branch_id = {branch_id}
                  AND patient_id = {pid}
                  AND COALESCE(business_date, (checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) = {today}
                  AND status IN ('registered', 'waiting', 'in_examination', 'in_treatment')
            )"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if active_exists {
            invalid!(patient_id => "Pasien ini masih memiliki kunjungan aktif di antrean hari ini.");
        }
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if let Some(doc_id) = input.consultant_id {
        let company_id = branch.company_id;
        let doc_exists: bool = laravel::db::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE id = {doc_id} AND company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !doc_exists {
            invalid!(consultant_id => "Dokter/konsultan tidak ditemukan atau tidak aktif.");
        }
    }

    let hr_msg = "Detak jantung (nadi) harus berupa angka bulat 30–220 bpm.";
    let parsed_heart_rate = match input.heart_rate.as_ref() {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::Number(n)) => match n.as_i64().and_then(|v| i32::try_from(v).ok()) {
            Some(v) => Some(v),
            None => invalid!(heart_rate => hr_msg),
        },
        Some(serde_json::Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                match trimmed.parse::<i32>() {
                    Ok(v) => Some(v),
                    Err(_) => invalid!(heart_rate => hr_msg),
                }
            }
        }
        Some(_) => invalid!(heart_rate => hr_msg),
    };

    validate_vital_signs(
        input.blood_pressure.as_deref(),
        parsed_heart_rate,
        input.temperature_c.as_deref(),
        input.weight_kg.as_deref(),
        input.height_cm.as_deref(),
    )?;

    let has_initial_clinical = [
        input.chief_complaint.as_deref(),
        input.medical_history.as_deref(),
        input.subjective.as_deref(),
        input.blood_pressure.as_deref(),
        input.temperature_c.as_deref(),
        input.weight_kg.as_deref(),
        input.height_cm.as_deref(),
        input.objective.as_deref(),
        input.icd10_code.as_deref(),
        input.assessment_diagnosis.as_deref(),
        input.plan.as_deref(),
        input.clinical_notes.as_deref(),
    ]
    .into_iter()
    .any(|val| val.is_some_and(|s| !s.trim().is_empty()))
        || parsed_heart_rate.is_some();

    let visit = register_visit(RegisterVisitInput {
        company_id: branch.company_id,
        branch,
        actor_id: user.id,
        patient_id: input.patient_id,
        new_patient_name: input.new_patient_name,
        new_patient_phone: input.new_patient_phone,
        new_patient_gender: input.new_patient_gender,
        purpose: input.purpose,
        poli_name: input.poli_name,
        source: input.source,
        consultant_id: input.consultant_id,
        appointment_id: None,
    })
    .await?;

    let planned_items: Vec<(Uuid, i32)> = if let Some(items) = input.planned_deposits.filter(|v| !v.is_empty()) {
        items.into_iter().map(|i| (i.deposit_id, i.qty.max(1))).collect()
    } else if let Some(ids) = input.planned_deposit_ids.filter(|v| !v.is_empty()) {
        ids.into_iter().map(|id| (id, 1)).collect()
    } else {
        Vec::new()
    };

    if !planned_items.is_empty() {
        let visit_id = visit.id;
        let visit_branch_id = visit.branch_id;
        let visit_company_id = visit.company_id;
        let visit_patient_id = visit.patient_id;
        for (dep_id, req_qty) in planned_items {
            laravel::db::query!(
                "INSERT INTO visit_planned_deposits (visit_id, deposit_id, planned_qty)
                 SELECT {visit_id}, d.id,
                        CASE WHEN d.remaining_qty > 0 THEN LEAST({req_qty}, d.remaining_qty) ELSE {req_qty} END
                 FROM deposits d
                 WHERE d.id = {dep_id}
                   AND d.company_id = {visit_company_id}
                   AND d.branch_id = {visit_branch_id}
                   AND d.patient_id = {visit_patient_id}
                   AND d.balance > 0
                 ON CONFLICT (visit_id, deposit_id) DO UPDATE SET planned_qty = EXCLUDED.planned_qty"
            )
            .update()
            .await?;
        }
    }

    if has_initial_clinical {
        let trim_opt = |opt: Option<String>| opt.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        create_initial_clinical_draft(
            &visit,
            user.id,
            InitialClinicalDraftInput {
                chief_complaint: trim_opt(input.chief_complaint),
                medical_history: trim_opt(input.medical_history),
                subjective: trim_opt(input.subjective),
                blood_pressure: trim_opt(input.blood_pressure),
                heart_rate: parsed_heart_rate,
                temperature_c: parse_opt_decimal(input.temperature_c.as_deref()),
                weight_kg: parse_opt_decimal(input.weight_kg.as_deref()),
                height_cm: parse_opt_decimal(input.height_cm.as_deref()),
                objective: trim_opt(input.objective),
                icd10_code: trim_opt(input.icd10_code),
                assessment_diagnosis: trim_opt(input.assessment_diagnosis),
                plan: trim_opt(input.plan),
                clinical_notes: trim_opt(input.clinical_notes),
            },
        )
        .await?;
    }

    Ok(Redirect::back())
}

pub async fn call(Authenticated(user): Authenticated<User>, visit: Visit) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.view").await?
        && !user_has_permission(user.id, "medical_records.view").await?
    {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(403));
    }

    call_patient_visit(visit.id, user.id).await?;
    Ok(Redirect::back())
}

pub async fn store_duty_session(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<AddDutySessionInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await?
        && !user_has_permission(user.id, "medical_records.view").await?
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

    let doc_id = input.doctor_id;
    let company_id = branch.company_id;
    let doc_exists: bool = laravel::db::query!(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = {doc_id} AND company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL)"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if !doc_exists {
        return Err(laravel::abort_with(422, "Dokter/konsultan tidak ditemukan atau tidak aktif."));
    }

    add_adhoc_duty_session(branch, input.doctor_id, input.poli_name, user.id).await?;
    Ok(Redirect::back())
}

pub async fn store_booking(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreBookingForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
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

    if let Some(doc_id) = input.consultant_id {
        let company_id = branch.company_id;
        let doc_exists: bool = laravel::db::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE id = {doc_id} AND company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !doc_exists {
            return Err(laravel::abort_with(422, "Dokter/konsultan tidak ditemukan atau tidak aktif."));
        }
    }

    create_booking_appointment(CreateBookingInput {
        branch,
        actor_id: user.id,
        patient_id: input.patient_id,
        new_patient_name: input.new_patient_name,
        new_patient_phone: input.new_patient_phone,
        purpose: input.purpose,
        source: input.source,
        consultant_id: input.consultant_id,
        scheduled_at: input.scheduled_at,
        notes: input.notes,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn checkin_booking(
    Authenticated(user): Authenticated<User>,
    appointment: Appointment,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, appointment.branch_id).await? {
        return Err(laravel::abort(403));
    }

    checkin_booking_appointment(appointment, user.id).await?;
    Ok(Redirect::back())
}

pub async fn cancel_booking(
    Authenticated(user): Authenticated<User>,
    appointment: Appointment,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, appointment.branch_id).await? {
        return Err(laravel::abort(403));
    }

    cancel_booking_appointment(appointment, user.id).await?;
    Ok(Redirect::back())
}

pub async fn queue_display(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "visits.view").await?
        && !user_has_permission(user.id, "medical_records.view").await?
    {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data = get_queue_display_data(Some(branch_id)).await?;

    Ok(inertia::render(
        "registrations/QueueDisplay",
        props! {
            branchId => branch_id,
            branchName => data.branch_name,
            nowCalling => data.now_calling,
            nextWaiting => data.next_waiting,
        },
    ))
}

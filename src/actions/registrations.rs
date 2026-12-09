use std::collections::HashSet;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::clinical::{RegisterVisitInput, register_visit};
use crate::actions::document_sequences::next_document_number;
use crate::models::{Appointment, Branch, DoctorDutySession, Patient, Visit, VisitStatus};
use crate::support::document_number::DocumentType;

fn today_date() -> laravel::time::civil::Date {
    let now = laravel::time::Timestamp::now().to_string();
    let y = now.get(0..4).and_then(|s| s.parse::<i16>().ok()).unwrap_or(2026);
    let m = now.get(5..7).and_then(|s| s.parse::<i8>().ok()).unwrap_or(12);
    let d = now.get(8..10).and_then(|s| s.parse::<i8>().ok()).unwrap_or(4);
    laravel::time::civil::Date::new(y, m, d).unwrap_or_else(|_| laravel::time::civil::Date::constant(2026, 12, 4))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveDoctorItem {
    pub id: String,
    pub name: String,
    pub poli_name: String,
    pub schedule_type: String,
    pub time_range: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorOption {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitQueueRow {
    pub id: String,
    pub visit_number: String,
    pub queue_number: i32,
    pub purpose: String,
    pub poli_name: String,
    pub source: String,
    pub status: String,
    pub called_at: Option<String>,
    pub checked_in_at: String,
    pub doctor_name: Option<String>,
    pub patient: Option<PatientMini>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientMini {
    pub id: String,
    pub name: String,
    pub patient_code: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSummary {
    pub waiting: i64,
    pub in_examination: i64,
    pub completed: i64,
    pub active_doctors: i64,
    pub scheduled_bookings: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingRow {
    pub id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_code: String,
    pub doctor_name: Option<String>,
    pub purpose: String,
    pub source: String,
    pub scheduled_at: String,
    pub status: String,
    pub notes: Option<String>,
}

pub struct CreateBookingInput {
    pub branch: Branch,
    pub actor_id: Uuid,
    pub patient_id: Option<Uuid>,
    pub new_patient_name: Option<String>,
    pub new_patient_phone: Option<String>,
    pub purpose: String,
    pub source: String,
    pub consultant_id: Option<Uuid>,
    pub scheduled_at: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueDisplayRow {
    pub id: String,
    pub queue_number: i32,
    pub masked_name: String,
    pub poli_name: String,
    pub doctor_name: String,
    pub status: String,
    pub called_at: Option<String>,
}

pub struct RegistrationsPageData {
    pub visits: Vec<VisitQueueRow>,
    pub patients: Vec<Patient>,
    pub active_doctors: Vec<ActiveDoctorItem>,
    pub all_doctors: Vec<DoctorOption>,
    pub queue_summary: QueueSummary,
    pub branch_name: String,
}

pub struct BookingsPageData {
    pub bookings: Vec<BookingRow>,
    pub patients: Vec<Patient>,
    pub all_doctors: Vec<DoctorOption>,
    pub scheduled_bookings_count: i64,
    pub branch_name: String,
}

pub struct QueueDisplayData {
    pub branch_name: String,
    pub now_calling: Vec<QueueDisplayRow>,
    pub next_waiting: Vec<QueueDisplayRow>,
}

async fn resolve_branch_label(branch_id: Option<Uuid>) -> laravel::Result<String> {
    if let Some(bid) = branch_id {
        Ok(Branch::query()
            .filter(Branch::id.eq(bid) & Branch::deleted_at.is_null())
            .first()
            .await?
            .map(|b| format!("{} — {}", b.code, b.name))
            .unwrap_or_else(|| "Cabang Aktif".to_string()))
    } else {
        Ok("Semua Cabang".to_string())
    }
}

pub async fn list_registrations_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    status: Option<&str>,
) -> laravel::Result<RegistrationsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let status_filter = status
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());
    let today_str = laravel::time::Timestamp::now()
        .to_string()
        .get(0..10)
        .unwrap_or("2026-12-04")
        .to_string();

    let (branch_name_res, visit_rows, summary_row, patients, all_doctors, active_doctors) = tokio::join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT v.id::text AS id, v.visit_number, v.queue_number, v.purpose,
                        v.poli_name, v.source, v.status, v.called_at::text AS called_at,
                        v.checked_in_at::text AS checked_in_at,
                        doc.name AS doctor_name,
                        p.id::text AS patient_id, p.name AS patient_name, p.patient_code
                 FROM visits v
                 LEFT JOIN patients p ON p.id = v.patient_id
                 LEFT JOIN users doc ON doc.id = v.consultant_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND ({status_filter}::text IS NULL OR LOWER(v.status) = {status_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR v.visit_number ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )
                 ORDER BY v.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT
                    COUNT(*) FILTER (WHERE status IN ('registered', 'waiting'))::bigint AS waiting,
                    COUNT(*) FILTER (WHERE status IN ('in_examination', 'in_treatment'))::bigint AS in_examination,
                    COUNT(*) FILTER (WHERE status IN ('examined', 'completed'))::bigint AS completed
                 FROM visits
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND checked_in_at >= {today_str}::date::timestamptz
                   AND checked_in_at < ({today_str}::date + INTERVAL '1 day')::timestamptz"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            Patient::query()
                .filter(Patient::deleted_at.is_null())
                .order_by(Patient::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
        },
        fetch_all_clinic_doctors(),
        fetch_active_doctors_for_today(branch_id),
    );

    let branch_name = branch_name_res?;
    let active_doctors_count = active_doctors.len() as i64;

    let visits: Vec<VisitQueueRow> = visit_rows
        .into_iter()
        .map(|row| {
            let purpose: String = row.try_get("purpose").unwrap_or_default();
            let poli_label = row
                .try_get::<Option<String>>("poli_name")
                .ok()
                .flatten()
                .unwrap_or_else(|| default_poli_for_purpose(&purpose).to_string());
            let patient = row
                .try_get::<Option<String>>("patient_id")
                .ok()
                .flatten()
                .map(|pid| PatientMini {
                    id: pid,
                    name: row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string()),
                    patient_code: row.try_get("patient_code").unwrap_or_else(|_| "—".to_string()),
                });

            VisitQueueRow {
                id: row.try_get("id").unwrap_or_default(),
                visit_number: row.try_get("visit_number").unwrap_or_default(),
                queue_number: row.try_get("queue_number").unwrap_or(0),
                purpose,
                poli_name: poli_label,
                source: row.try_get("source").unwrap_or_default(),
                status: row.try_get("status").unwrap_or_default(),
                called_at: row.try_get::<Option<String>>("called_at").ok().flatten(),
                checked_in_at: row.try_get("checked_in_at").unwrap_or_default(),
                doctor_name: row.try_get::<Option<String>>("doctor_name").ok().flatten(),
                patient,
            }
        })
        .collect();

    let (waiting, in_examination, completed) = match summary_row {
        Some(row) => (
            row.try_get("waiting").unwrap_or(0),
            row.try_get("in_examination").unwrap_or(0),
            row.try_get("completed").unwrap_or(0),
        ),
        None => (0, 0, 0),
    };

    Ok(RegistrationsPageData {
        visits,
        patients,
        active_doctors,
        all_doctors,
        queue_summary: QueueSummary {
            waiting,
            in_examination,
            completed,
            active_doctors: active_doctors_count,
            scheduled_bookings: 0,
        },
        branch_name,
    })
}

pub async fn list_bookings_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    status: Option<&str>,
) -> laravel::Result<BookingsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let status_filter = status
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (branch_name_res, booking_rows, scheduled_count, patients, all_doctors) = tokio::join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT a.id::text AS id, a.patient_id::text AS patient_id,
                        COALESCE(p.name, 'Pasien') AS patient_name,
                        COALESCE(p.patient_code, '—') AS patient_code,
                        doc.name AS doctor_name,
                        a.purpose, a.source, a.scheduled_at::text AS scheduled_at,
                        a.status, a.notes
                 FROM appointments a
                 LEFT JOIN patients p ON p.id = a.patient_id
                 LEFT JOIN users doc ON doc.id = a.consultant_id
                 WHERE ({branch_id}::uuid IS NULL OR a.branch_id = {branch_id})
                   AND ({status_filter}::text IS NULL OR LOWER(a.status) = {status_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )
                 ORDER BY a.scheduled_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM appointments
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND status = 'scheduled'"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0)
        },
        async {
            Patient::query()
                .filter(Patient::deleted_at.is_null())
                .order_by(Patient::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
        },
        fetch_all_clinic_doctors(),
    );

    let branch_name = branch_name_res?;

    let bookings: Vec<BookingRow> = booking_rows
        .into_iter()
        .map(|row| BookingRow {
            id: row.try_get("id").unwrap_or_default(),
            patient_id: row.try_get("patient_id").unwrap_or_default(),
            patient_name: row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string()),
            patient_code: row.try_get("patient_code").unwrap_or_else(|_| "—".to_string()),
            doctor_name: row.try_get::<Option<String>>("doctor_name").ok().flatten(),
            purpose: row.try_get("purpose").unwrap_or_default(),
            source: row.try_get("source").unwrap_or_default(),
            scheduled_at: row.try_get("scheduled_at").unwrap_or_default(),
            status: row.try_get("status").unwrap_or_default(),
            notes: row.try_get::<Option<String>>("notes").ok().flatten(),
        })
        .collect();

    Ok(BookingsPageData {
        bookings,
        patients,
        all_doctors,
        scheduled_bookings_count: scheduled_count,
        branch_name,
    })
}

pub async fn create_booking_appointment(input: CreateBookingInput) -> laravel::Result<Appointment> {
    let branch_id = input.branch.id;
    let branch_code = input.branch.code.clone();

    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());
    let patient = if let Some(pid) = input.patient_id {
        Patient::query()
            .filter(Patient::id.eq(pid) & Patient::deleted_at.is_null())
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?
    } else {
        let code = next_document_number(
            input.branch.company_id,
            branch_id,
            &branch_code,
            DocumentType::PatientCode,
            period_year,
            period_month,
        )
        .await?;
        let name = input
            .new_patient_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Pasien Booking".to_string());
        create!(Patient {
            company_id: input.branch.company_id,
            origin_branch_id: branch_id,
            patient_code: code,
            name,
            phone: input.new_patient_phone.clone(),
            created_by: Some(input.actor_id),
        })
        .await?
    };

    let parsed_ts = parse_booking_timestamp(&input.scheduled_at);
    let appointment = create!(Appointment {
        company_id: input.branch.company_id,
        branch_id,
        patient_id: patient.id,
        consultant_id: input.consultant_id,
        purpose: input.purpose,
        source: input.source,
        scheduled_at: parsed_ts,
        status: "scheduled",
        notes: input.notes,
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(input.branch.company_id),
        branch_id: Some(branch_id),
        actor_id: Some(input.actor_id),
        action: "appointment.created".to_string(),
        resource_type: "appointment".to_string(),
        resource_id: Some(appointment.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "patient_id": patient.id, "purpose": appointment.purpose })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(appointment)
}

pub async fn checkin_booking_appointment(mut appointment: Appointment, actor_id: Uuid) -> laravel::Result<Visit> {
    if appointment.status != "scheduled" {
        return Err(laravel::abort(422));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(appointment.branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let poli_name = default_poli_for_purpose(&appointment.purpose).to_string();
    let visit = register_visit(RegisterVisitInput {
        company_id: branch.company_id,
        branch,
        actor_id,
        patient_id: Some(appointment.patient_id),
        new_patient_name: None,
        new_patient_phone: None,
        new_patient_gender: None,
        purpose: appointment.purpose.clone(),
        poli_name: Some(poli_name),
        source: "booking".to_string(),
        consultant_id: appointment.consultant_id,
        appointment_id: Some(appointment.id),
    })
    .await?;

    update!(appointment { status: "checked_in" }).await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(appointment.company_id),
        branch_id: Some(appointment.branch_id),
        actor_id: Some(actor_id),
        action: "appointment.checked_in".to_string(),
        resource_type: "appointment".to_string(),
        resource_id: Some(appointment.id),
        request_id: None,
        before_data: Some(json!({ "status": "scheduled" })),
        after_data: Some(json!({ "status": "checked_in", "visit_id": visit.id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(visit)
}

pub async fn cancel_booking_appointment(mut appointment: Appointment, actor_id: Uuid) -> laravel::Result<()> {
    if appointment.status != "scheduled" {
        return Err(laravel::abort(422));
    }

    update!(appointment { status: "cancelled" }).await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(appointment.company_id),
        branch_id: Some(appointment.branch_id),
        actor_id: Some(actor_id),
        action: "appointment.cancelled".to_string(),
        resource_type: "appointment".to_string(),
        resource_id: Some(appointment.id),
        request_id: None,
        before_data: Some(json!({ "status": "scheduled" })),
        after_data: Some(json!({ "status": "cancelled" })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(())
}

fn parse_booking_timestamp(raw: &str) -> laravel::time::Timestamp {
    let trimmed = raw.trim();
    let normalized = if trimmed.len() == 16 {
        format!("{trimmed}:00+07:00")
    } else if !trimmed.contains('+') && !trimmed.ends_with('Z') {
        format!("{trimmed}+07:00")
    } else {
        trimmed.to_string()
    };
    normalized
        .parse::<laravel::time::Timestamp>()
        .unwrap_or_else(|_| laravel::now().into())
}

pub async fn add_adhoc_duty_session(
    branch: Branch,
    doctor_id: Uuid,
    poli_name: String,
    actor_id: Uuid,
) -> laravel::Result<DoctorDutySession> {
    let today = today_date();

    let existing = DoctorDutySession::query()
        .filter(
            DoctorDutySession::branch_id.eq(branch.id)
                & DoctorDutySession::doctor_id.eq(doctor_id)
                & DoctorDutySession::duty_date.eq(today)
                & DoctorDutySession::status.eq("active"),
        )
        .first()
        .await?;

    if let Some(mut session) = existing {
        update!(session {
            poli_name: poli_name.clone(),
        })
        .await?;
        return Ok(session);
    }

    let created = create!(DoctorDutySession {
        branch_id: branch.id,
        doctor_id,
        poli_name: poli_name.clone(),
        duty_date: today,
        session_type: "ad_hoc",
        status: "active",
        created_by: Some(actor_id),
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(branch.company_id),
        branch_id: Some(branch.id),
        actor_id: Some(actor_id),
        action: "doctor_duty_session.created".to_string(),
        resource_type: "doctor_duty_session".to_string(),
        resource_id: Some(created.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({
            "doctor_id": doctor_id,
            "poli_name": poli_name,
            "session_type": "ad_hoc",
        })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(created)
}

pub async fn call_patient_visit(visit_id: Uuid, actor_id: Uuid) -> laravel::Result<Visit> {
    let mut visit = Visit::query()
        .filter(Visit::id.eq(visit_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let current = match visit.status.as_str() {
        "registered" => VisitStatus::Registered,
        "waiting" => VisitStatus::Waiting,
        "in_examination" => VisitStatus::InExamination,
        _ => return Err(laravel::abort(422)),
    };

    if current != VisitStatus::InExamination && !current.can_transition_to(VisitStatus::InExamination) {
        return Err(laravel::abort(422));
    }

    let now = laravel::now();
    let old_status = visit.status.clone();
    update!(visit {
        status: VisitStatus::InExamination.as_str(),
        called_at: Some(now),
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(visit.company_id),
        branch_id: Some(visit.branch_id),
        actor_id: Some(actor_id),
        action: "visit.patient_called".to_string(),
        resource_type: "visit".to_string(),
        resource_id: Some(visit.id),
        request_id: None,
        before_data: Some(json!({ "status": old_status })),
        after_data: Some(json!({ "status": "in_examination" })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(visit)
}

pub async fn get_queue_display_data(branch_id: Option<Uuid>) -> laravel::Result<QueueDisplayData> {
    let today_str = laravel::time::Timestamp::now()
        .to_string()
        .get(0..10)
        .unwrap_or("2026-12-04")
        .to_string();

    let (branch_name_res, calling_rows, waiting_rows) = tokio::join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT v.id::text AS id, v.queue_number, v.purpose, v.poli_name,
                        v.status, v.called_at::text AS called_at,
                        COALESCE(p.name, 'Pasien') AS patient_name,
                        COALESCE(doc.name, 'Dokter Jaga') AS doctor_name
                 FROM visits v
                 LEFT JOIN patients p ON p.id = v.patient_id
                 LEFT JOIN users doc ON doc.id = v.consultant_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND v.status = 'in_examination'
                   AND v.checked_in_at >= {today_str}::date::timestamptz
                 ORDER BY v.called_at DESC NULLS LAST, v.queue_number ASC
                 LIMIT 4"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT v.id::text AS id, v.queue_number, v.purpose, v.poli_name,
                        v.status, v.called_at::text AS called_at,
                        COALESCE(p.name, 'Pasien') AS patient_name,
                        COALESCE(doc.name, 'Dokter Jaga') AS doctor_name
                 FROM visits v
                 LEFT JOIN patients p ON p.id = v.patient_id
                 LEFT JOIN users doc ON doc.id = v.consultant_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND v.status IN ('waiting', 'registered')
                   AND v.checked_in_at >= {today_str}::date::timestamptz
                 ORDER BY v.queue_number ASC
                 LIMIT 8"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let map_rows = |rows: Vec<laravel::db::AnyRow>| -> Vec<QueueDisplayRow> {
        rows.into_iter()
            .map(|row| {
                let purpose: String = row.try_get("purpose").unwrap_or_default();
                let raw_name: String = row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string());
                let poli = row
                    .try_get::<Option<String>>("poli_name")
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| default_poli_for_purpose(&purpose).to_string());
                QueueDisplayRow {
                    id: row.try_get("id").unwrap_or_default(),
                    queue_number: row.try_get("queue_number").unwrap_or(0),
                    masked_name: mask_patient_name(&raw_name),
                    poli_name: poli,
                    doctor_name: row.try_get("doctor_name").unwrap_or_else(|_| "Dokter Jaga".to_string()),
                    status: row.try_get("status").unwrap_or_default(),
                    called_at: row.try_get::<Option<String>>("called_at").ok().flatten(),
                }
            })
            .collect()
    };

    Ok(QueueDisplayData {
        branch_name: branch_name_res?,
        now_calling: map_rows(calling_rows),
        next_waiting: map_rows(waiting_rows),
    })
}

async fn fetch_all_clinic_doctors() -> Vec<DoctorOption> {
    let rows = db::query!(
        "SELECT DISTINCT u.id::text AS id, u.name
         FROM users u
         INNER JOIN user_roles ur ON ur.user_id = u.id
         INNER JOIN roles r ON r.id = ur.role_id
         WHERE u.is_active = TRUE AND u.deleted_at IS NULL AND r.code IN ('dokter', 'doctor', 'super_admin')
         ORDER BY u.name ASC"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|row| DoctorOption {
            id: row.try_get("id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
        })
        .collect()
}

async fn fetch_active_doctors_for_today(branch_id: Option<Uuid>) -> Vec<ActiveDoctorItem> {
    let today = today_date().to_string();
    let weekday = today_date().weekday().to_sunday_zero_offset() as i32;

    let mut seen_ids = HashSet::new();
    let mut items = Vec::new();

    let (session_rows, schedule_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT s.doctor_id::text AS doctor_id, COALESCE(u.name, 'Dokter Jaga') AS doctor_name,
                        s.poli_name, s.session_type
                 FROM doctor_duty_sessions s
                 LEFT JOIN users u ON u.id = s.doctor_id
                 WHERE ({branch_id}::uuid IS NULL OR s.branch_id = {branch_id})
                   AND s.duty_date = {today}::date
                   AND s.status = 'active'"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT ds.doctor_id::text AS doctor_id, COALESCE(u.name, 'Dokter') AS doctor_name,
                        ds.poli_name, ds.start_time, ds.end_time
                 FROM doctor_schedules ds
                 LEFT JOIN users u ON u.id = ds.doctor_id
                 WHERE ({branch_id}::uuid IS NULL OR ds.branch_id = {branch_id})
                   AND ds.day_of_week = {weekday}
                   AND ds.is_active = TRUE"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    for row in session_rows {
        let doc_id: String = row.try_get("doctor_id").unwrap_or_default();
        if seen_ids.insert(doc_id.clone()) {
            items.push(ActiveDoctorItem {
                id: doc_id,
                name: row.try_get("doctor_name").unwrap_or_else(|_| "Dokter Jaga".to_string()),
                poli_name: row.try_get("poli_name").unwrap_or_default(),
                schedule_type: row.try_get("session_type").unwrap_or_default(),
                time_range: "Jaga Hari Ini".to_string(),
            });
        }
    }

    for row in schedule_rows {
        let doc_id: String = row.try_get("doctor_id").unwrap_or_default();
        if seen_ids.insert(doc_id.clone()) {
            let start_time: String = row.try_get("start_time").unwrap_or_default();
            let end_time: String = row.try_get("end_time").unwrap_or_default();
            items.push(ActiveDoctorItem {
                id: doc_id,
                name: row.try_get("doctor_name").unwrap_or_else(|_| "Dokter".to_string()),
                poli_name: row.try_get("poli_name").unwrap_or_default(),
                schedule_type: "rutin".to_string(),
                time_range: format!("{start_time} – {end_time}"),
            });
        }
    }

    items
}

fn default_poli_for_purpose(purpose: &str) -> &'static str {
    match purpose {
        "doctor" => "Poli Dokter Kecantikan",
        "treatment" => "Ruang Perawatan / Facial",
        "pharmacy" => "Apotek",
        _ => "Poli Umum",
    }
}

fn mask_patient_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "Pasien".to_string();
    }
    trimmed
        .split_whitespace()
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{first}***"),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

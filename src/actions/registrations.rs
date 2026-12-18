use std::collections::HashSet;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::clinical::{RegisterVisitInput, register_visit};
use crate::actions::document_sequences::next_document_number;
use crate::actions::visits_queue::{default_poli_for_purpose, queue_code};
use crate::events::clinical::QueuePatientCalled;
use crate::models::{Appointment, Branch, DoctorDutySession, Patient, Visit};
use crate::support::business_date::{clinic_date, clinic_date_now};
use crate::support::document_number::DocumentType;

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
    pub queue_code: String,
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
    pub queue_code: String,
    pub poli_name: String,
    pub doctor_name: Option<String>,
    pub call_timestamp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patient_first_name: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationPatientDeposit {
    pub id: String,
    pub patient_id: String,
    pub label: String,
    pub service_type: String,
    pub balance: f64,
    pub remaining_qty: i32,
}

pub struct RegistrationsPageData {
    pub visits: Vec<VisitQueueRow>,
    pub patients: Vec<Patient>,
    pub patient_deposits: Vec<RegistrationPatientDeposit>,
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
    company_id: Uuid,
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
    let today = clinic_date_now();

    let (branch_name_res, visit_rows, summary_row, patients, deposit_rows, all_doctors, active_doctors) = tokio::join!(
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
                   AND COALESCE(v.business_date, (v.checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) = {today}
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
                   AND COALESCE(business_date, (checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) = {today}"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            Patient::query()
                .filter(Patient::company_id.eq(company_id) & Patient::deleted_at.is_null())
                .order_by(Patient::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, patient_id::text AS patient_id, label, service_type,
                        COALESCE(balance, 0)::float8 AS balance, remaining_qty
                 FROM deposits
                 WHERE company_id = {company_id}
                   AND ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND balance > 0
                 ORDER BY label ASC, id ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        fetch_all_clinic_doctors(company_id, branch_id),
        fetch_active_doctors_for_today(branch_id),
    );

    let branch_name = branch_name_res?;
    let active_doctors_count = active_doctors.len() as i64;

    let visits: Vec<VisitQueueRow> = visit_rows
        .into_iter()
        .map(|row| {
            let purpose: String = row.try_get("purpose").unwrap_or_default();
            let poli = row.try_get::<Option<String>>("poli_name").ok().flatten();
            let queue_number = row.try_get("queue_number").unwrap_or(0);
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
                queue_number,
                queue_code: queue_code(poli.as_deref(), queue_number),
                poli_name: poli.unwrap_or_else(|| default_poli_for_purpose(&purpose).to_string()),
                purpose,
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

    let patient_deposits: Vec<RegistrationPatientDeposit> = deposit_rows
        .into_iter()
        .map(|row| RegistrationPatientDeposit {
            id: row.try_get("id").unwrap_or_default(),
            patient_id: row.try_get("patient_id").unwrap_or_default(),
            label: row.try_get("label").unwrap_or_default(),
            service_type: row.try_get("service_type").unwrap_or_default(),
            balance: row.try_get("balance").unwrap_or(0.0),
            remaining_qty: row.try_get("remaining_qty").unwrap_or(0),
        })
        .collect();

    Ok(RegistrationsPageData {
        visits,
        patients,
        patient_deposits,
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
    company_id: Uuid,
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
                        a.purpose, a.source,
                        (to_char(a.scheduled_at AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS') || 'Z') AS scheduled_at,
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
                .filter(Patient::company_id.eq(company_id) & Patient::deleted_at.is_null())
                .order_by(Patient::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
        },
        fetch_all_clinic_doctors(company_id, branch_id),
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
    let scheduled_at = parse_booking_timestamp(&input.scheduled_at)?;
    if scheduled_at < laravel::now().into() {
        return Err(laravel::abort_with(422, "Waktu booking tidak boleh di masa lalu."));
    }
    if input.patient_id.is_none()
        && input
            .new_patient_name
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty)
    {
        return Err(laravel::abort_with(422, "Nama pasien baru wajib diisi."));
    }

    let branch_id = input.branch.id;
    let branch_code = input.branch.code.clone();

    if let Some(doc_id) = input.consultant_id {
        let company_id = input.branch.company_id;
        let doc_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE id = {doc_id} AND company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !doc_exists {
            return Err(laravel::abort_with(422, "Dokter/konsultan tidak ditemukan atau tidak aktif."));
        }
        let conflict: bool = db::query!(
            "SELECT EXISTS(
                SELECT 1 FROM appointments
                WHERE branch_id = {branch_id}
                  AND consultant_id = {doc_id}
                  AND status = 'scheduled'
                  AND scheduled_at = {scheduled_at}
            )"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if conflict {
            return Err(laravel::abort_with(422, "Dokter sudah memiliki booking pada jam tersebut."));
        }
    }

    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());
    let patient = if let Some(pid) = input.patient_id {
        Patient::query()
            .filter(
                Patient::id.eq(pid) & Patient::company_id.eq(input.branch.company_id) & Patient::deleted_at.is_null(),
            )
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

    let appointment = create!(Appointment {
        company_id: input.branch.company_id,
        branch_id,
        patient_id: patient.id,
        consultant_id: input.consultant_id,
        purpose: input.purpose,
        source: input.source,
        scheduled_at,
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

pub async fn checkin_booking_appointment(appointment: Appointment, actor_id: Uuid) -> laravel::Result<Visit> {
    let booking_date = clinic_date(appointment.scheduled_at);
    let today = clinic_date_now();
    if booking_date > today {
        return Err(laravel::abort_with(
            422,
            "Booking untuk tanggal mendatang belum dapat di-check-in hari ini.",
        ));
    }

    let appointment_id = appointment.id;
    let visit = db::transaction(async |tx| {
        let claimed = db::query!(
            tx,
            "UPDATE appointments SET status = 'checked_in', updated_at = NOW()
             WHERE id = {appointment_id} AND status = 'scheduled'"
        )
        .update()
        .await?;
        if claimed != 1 {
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
        Ok(visit)
    })
    .await?;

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

pub async fn cancel_booking_appointment(appointment: Appointment, actor_id: Uuid) -> laravel::Result<()> {
    let appointment_id = appointment.id;
    let updated = db::query!(
        "UPDATE appointments SET status = 'cancelled', updated_at = NOW()
         WHERE id = {appointment_id} AND status = 'scheduled'"
    )
    .update()
    .await?;
    if updated != 1 {
        return Err(laravel::abort(422));
    }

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

fn parse_booking_timestamp(raw: &str) -> laravel::Result<laravel::time::Timestamp> {
    let trimmed = raw.trim();
    let local = if trimmed.len() == 16 {
        format!("{trimmed}:00+07:00")
    } else {
        format!("{trimmed}+07:00")
    };
    trimmed
        .parse()
        .or_else(|_| local.parse())
        .map_err(|_| laravel::abort(422))
}

pub async fn add_adhoc_duty_session(
    branch: Branch,
    doctor_id: Uuid,
    poli_name: String,
    actor_id: Uuid,
) -> laravel::Result<DoctorDutySession> {
    let today = clinic_date_now();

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

pub async fn call_patient_visit(visit_id: Uuid, actor_id: Uuid) -> laravel::Result<()> {
    let visit = Visit::query()
        .filter(Visit::id.eq(visit_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let now = laravel::now();
    let today = clinic_date(now.timestamp());
    let call = db::query!(
        "UPDATE visits
         SET status = 'in_examination', called_at = {now}, updated_at = {now}
         WHERE id = {visit_id}
           AND status IN ('registered', 'waiting', 'in_examination')
           AND COALESCE(business_date, (checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) = {today}
         RETURNING (EXTRACT(EPOCH FROM called_at) * 1000000)::bigint AS call_timestamp,
                   (SELECT p.name FROM patients p
                    WHERE p.id = visits.patient_id AND p.company_id = visits.company_id AND p.deleted_at IS NULL) AS patient_name"
    )
    .update_returning()
    .await?
    .ok_or_else(|| laravel::abort(422))?;
    let patient_name: Option<String> = call.try_get("patient_name")?;

    if let Err(error) = (QueuePatientCalled {
        branch_id: visit.branch_id,
        visit_id: visit.id,
        call_timestamp: call.try_get("call_timestamp")?,
        queue_code: queue_code(visit.poli_name.as_deref(), visit.queue_number),
        patient_first_name: patient_name.as_deref().and_then(queue_first_name),
        poli_name: visit
            .poli_name
            .as_deref()
            .unwrap_or_else(|| default_poli_for_purpose(&visit.purpose))
            .to_string(),
    })
    .dispatch()
    .await
    {
        tracing::warn!(visit_id = %visit.id, %error, "Failed to broadcast queue call");
    }

    let _ = record_audit_log(AuditEntry {
        company_id: Some(visit.company_id),
        branch_id: Some(visit.branch_id),
        actor_id: Some(actor_id),
        action: "visit.patient_called".to_string(),
        resource_type: "visit".to_string(),
        resource_id: Some(visit.id),
        request_id: None,
        before_data: Some(json!({ "status": visit.status })),
        after_data: Some(json!({ "status": "in_examination" })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(())
}

fn queue_first_name(name: &str) -> Option<String> {
    name.split_whitespace().next().map(str::to_string)
}

pub async fn get_queue_display_data(branch_id: Option<Uuid>) -> laravel::Result<QueueDisplayData> {
    let today = clinic_date_now().to_string();

    let (branch_name, calling_rows, waiting_rows) = tokio::try_join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT v.id::text AS id, v.queue_number, v.purpose, v.poli_name,
                        (EXTRACT(EPOCH FROM v.called_at) * 1000000)::bigint AS call_timestamp,
                        doc.name AS doctor_name,
                        CASE WHEN v.called_at IS NOT NULL THEN p.name END AS patient_name
                 FROM visits v
                 LEFT JOIN users doc ON doc.id = v.consultant_id
                 LEFT JOIN patients p ON p.id = v.patient_id AND p.company_id = v.company_id AND p.deleted_at IS NULL
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND v.status = 'in_examination'
                   AND (
                     v.business_date = {today}::date OR (
                       v.business_date IS NULL
                       AND v.checked_in_at >= ({today}::date::timestamp AT TIME ZONE 'Asia/Jakarta')
                       AND v.checked_in_at < (({today}::date + 1)::timestamp AT TIME ZONE 'Asia/Jakarta')
                     )
                   )
                 ORDER BY v.called_at DESC NULLS LAST, v.queue_number ASC, v.id ASC
                 LIMIT 4"
            )
            .select()
            .await
        },
        async {
            db::query!(
                "SELECT v.id::text AS id, v.queue_number, v.purpose, v.poli_name,
                        NULL::bigint AS call_timestamp, doc.name AS doctor_name, NULL::text AS patient_name
                 FROM visits v
                 LEFT JOIN users doc ON doc.id = v.consultant_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND v.status IN ('waiting', 'registered')
                   AND (
                     v.business_date = {today}::date OR (
                       v.business_date IS NULL
                       AND v.checked_in_at >= ({today}::date::timestamp AT TIME ZONE 'Asia/Jakarta')
                       AND v.checked_in_at < (({today}::date + 1)::timestamp AT TIME ZONE 'Asia/Jakarta')
                     )
                   )
                 ORDER BY v.queue_number ASC, v.checked_in_at ASC, v.id ASC
                 LIMIT 8"
            )
            .select()
            .await
        },
    )?;

    let map_rows = |rows: Vec<laravel::db::AnyRow>| -> Vec<QueueDisplayRow> {
        rows.into_iter()
            .map(|row| {
                let purpose: String = row.try_get("purpose").unwrap_or_default();
                let poli = row.try_get::<Option<String>>("poli_name").ok().flatten();
                let queue_number = row.try_get("queue_number").unwrap_or(0);
                let patient_name: Option<String> = row.try_get("patient_name").unwrap_or_default();
                QueueDisplayRow {
                    id: row.try_get("id").unwrap_or_default(),
                    queue_number,
                    queue_code: queue_code(poli.as_deref(), queue_number),
                    poli_name: poli.unwrap_or_else(|| default_poli_for_purpose(&purpose).to_string()),
                    doctor_name: row.try_get("doctor_name").unwrap_or_default(),
                    call_timestamp: row.try_get("call_timestamp").unwrap_or_default(),
                    patient_first_name: patient_name.as_deref().and_then(queue_first_name),
                }
            })
            .collect()
    };

    Ok(QueueDisplayData {
        branch_name,
        now_calling: map_rows(calling_rows),
        next_waiting: map_rows(waiting_rows),
    })
}

async fn fetch_all_clinic_doctors(company_id: Uuid, branch_id: Option<Uuid>) -> Vec<DoctorOption> {
    let rows = db::query!(
        "SELECT DISTINCT u.id::text AS id, u.name
         FROM users u
         INNER JOIN user_roles ur ON ur.user_id = u.id
         INNER JOIN roles r ON r.id = ur.role_id
         WHERE u.company_id = {company_id} AND r.company_id = u.company_id
           AND u.is_active = TRUE AND u.deleted_at IS NULL AND r.code IN ('dokter', 'doctor')
           AND ({branch_id}::uuid IS NULL OR EXISTS (
             SELECT 1 FROM user_branches ub WHERE ub.user_id = u.id AND ub.branch_id = {branch_id}
           ))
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
    let business_date = clinic_date_now();
    let today = business_date.to_string();
    let weekday = business_date.weekday().to_sunday_zero_offset() as i32;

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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationHistoryRow {
    pub id: String,
    pub visit_number: String,
    pub queue_code: String,
    pub purpose: String,
    pub poli_name: String,
    pub source: String,
    pub status: String,
    pub checked_in_at: String,
    pub business_date: String,
    pub doctor_name: Option<String>,
    pub patient_name: Option<String>,
    pub patient_code: Option<String>,
    pub planned_deposits: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationHistorySummary {
    pub total: i64,
    pub active: i64,
    pub completed: i64,
    pub cancelled: i64,
}

pub struct RegistrationHistoryPageData {
    pub visits: Vec<RegistrationHistoryRow>,
    pub summary: RegistrationHistorySummary,
    pub branch_name: String,
}

pub async fn list_registration_history_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    status: Option<&str>,
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> laravel::Result<RegistrationHistoryPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let status_filter = status
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());
    let start_filter = start_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let end_filter = end_date.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);

    let (branch_name_res, visit_rows, summary_row) = tokio::join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT v.id::text AS id, v.visit_number, v.queue_number, v.purpose,
                        v.poli_name, v.source, v.status,
                        v.checked_in_at::text AS checked_in_at,
                        COALESCE(v.business_date, (v.checked_in_at AT TIME ZONE 'Asia/Jakarta')::date)::text AS business_date,
                        doc.name AS doctor_name,
                        p.name AS patient_name, p.patient_code,
                        (
                            SELECT STRING_AGG(
                                CASE WHEN vpd.planned_qty > 0 THEN d.label || ' (' || vpd.planned_qty || 'x)' ELSE d.label END,
                                ', ' ORDER BY d.label
                            )
                            FROM visit_planned_deposits vpd
                            JOIN deposits d ON d.id = vpd.deposit_id
                            WHERE vpd.visit_id = v.id
                        ) AS planned_deposits
                 FROM visits v
                 LEFT JOIN patients p ON p.id = v.patient_id
                 LEFT JOIN users doc ON doc.id = v.consultant_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND ({status_filter}::text IS NULL OR LOWER(v.status) = {status_filter})
                   AND ({start_filter}::text IS NULL OR COALESCE(v.business_date, (v.checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) >= {start_filter}::date)
                   AND ({end_filter}::text IS NULL OR COALESCE(v.business_date, (v.checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) <= {end_filter}::date)
                   AND (
                     {search_pattern}::text IS NULL
                     OR v.visit_number ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )
                 ORDER BY v.checked_in_at DESC, v.id DESC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT
                    COUNT(*)::bigint AS total,
                    COUNT(*) FILTER (WHERE v.status IN ('registered', 'waiting', 'in_examination', 'in_treatment'))::bigint AS active,
                    COUNT(*) FILTER (WHERE v.status IN ('examined', 'completed'))::bigint AS completed,
                    COUNT(*) FILTER (WHERE v.status = 'cancelled')::bigint AS cancelled
                 FROM visits v
                 LEFT JOIN patients p ON p.id = v.patient_id
                 WHERE ({branch_id}::uuid IS NULL OR v.branch_id = {branch_id})
                   AND ({status_filter}::text IS NULL OR LOWER(v.status) = {status_filter})
                   AND ({start_filter}::text IS NULL OR COALESCE(v.business_date, (v.checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) >= {start_filter}::date)
                   AND ({end_filter}::text IS NULL OR COALESCE(v.business_date, (v.checked_in_at AT TIME ZONE 'Asia/Jakarta')::date) <= {end_filter}::date)
                   AND (
                     {search_pattern}::text IS NULL
                     OR v.visit_number ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        }
    );

    let branch_name = branch_name_res?;
    let visits = visit_rows
        .into_iter()
        .map(|row| {
            let purpose: String = row.try_get("purpose").unwrap_or_default();
            let poli = row.try_get::<Option<String>>("poli_name").ok().flatten();
            let queue_number = row.try_get("queue_number").unwrap_or(0);
            RegistrationHistoryRow {
                id: row.try_get("id").unwrap_or_default(),
                visit_number: row.try_get("visit_number").unwrap_or_default(),
                queue_code: queue_code(poli.as_deref(), queue_number),
                poli_name: poli.unwrap_or_else(|| default_poli_for_purpose(&purpose).to_string()),
                purpose,
                source: row.try_get("source").unwrap_or_default(),
                status: row.try_get("status").unwrap_or_default(),
                checked_in_at: row.try_get("checked_in_at").unwrap_or_default(),
                business_date: row.try_get("business_date").unwrap_or_default(),
                doctor_name: row.try_get::<Option<String>>("doctor_name").ok().flatten(),
                patient_name: row.try_get::<Option<String>>("patient_name").ok().flatten(),
                patient_code: row.try_get::<Option<String>>("patient_code").ok().flatten(),
                planned_deposits: row.try_get::<Option<String>>("planned_deposits").ok().flatten(),
            }
        })
        .collect();

    let summary = match summary_row {
        Some(row) => RegistrationHistorySummary {
            total: row.try_get("total").unwrap_or(0),
            active: row.try_get("active").unwrap_or(0),
            completed: row.try_get("completed").unwrap_or(0),
            cancelled: row.try_get("cancelled").unwrap_or(0),
        },
        None => RegistrationHistorySummary {
            total: 0,
            active: 0,
            completed: 0,
            cancelled: 0,
        },
    };

    Ok(RegistrationHistoryPageData {
        visits,
        summary,
        branch_name,
    })
}

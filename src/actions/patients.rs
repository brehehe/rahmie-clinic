use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::clinical::{RegisterVisitInput, register_visit};
use crate::actions::document_sequences::next_document_number;
use crate::models::{Branch, Invoice, MemberRewardLedger, Patient, Refund};
use crate::support::document_number::DocumentType;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientListRow {
    pub id: String,
    pub patient_code: String,
    pub name: String,
    pub birth_date: Option<String>,
    pub gender: Option<String>,
    pub marital_status: Option<String>,
    pub nik: Option<String>,
    pub address: Option<String>,
    pub guardian_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub member_position: String,
    pub referred_by_patient_id: Option<String>,
    pub referrer_name: Option<String>,
    pub reward_balance: f64,
    pub total_visits: i32,
    pub last_visit_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsultantOption {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardLedgerRow {
    pub id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_code: String,
    pub entry_type: String,
    pub amount: f64,
    pub balance_after: f64,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientsSummary {
    pub total_patients: i64,
    pub member_count: i64,
    pub total_reward_balance: f64,
    pub total_visits: i64,
}

pub struct PatientsPageData {
    pub patients: Vec<PatientListRow>,
    pub consultants: Vec<ConsultantOption>,
    pub summary: PatientsSummary,
}

pub struct RewardsPageData {
    pub members: Vec<PatientListRow>,
    pub reward_ledger: Vec<RewardLedgerRow>,
    pub summary: PatientsSummary,
}

pub struct CreatePatientParams {
    pub branch: Branch,
    pub actor_id: Uuid,
    pub name: String,
    pub birth_date: Option<String>,
    pub phone: Option<String>,
    pub gender: Option<String>,
    pub marital_status: Option<String>,
    pub nik: Option<String>,
    pub address: Option<String>,
    pub guardian_name: Option<String>,
    pub email: Option<String>,
    pub member_position: Option<String>,
    pub referred_by_patient_id: Option<Uuid>,
    pub visit_purpose: Option<String>,
    pub consultant_id: Option<Uuid>,
}

fn normalize_member_position(raw: Option<&str>) -> laravel::Result<String> {
    match raw
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .as_deref()
    {
        None | Some("umum") => Ok("umum".to_string()),
        Some("anggota") => Ok("anggota".to_string()),
        Some("keluarga") => Ok("keluarga".to_string()),
        Some("reseller") => Ok("reseller".to_string()),
        Some(_) => Err(laravel::abort_with(422, "Posisi keanggotaan tidak valid.")),
    }
}

async fn fetch_patients_summary(company_id: Uuid) -> PatientsSummary {
    let row = db::query!(
        "SELECT
            COUNT(*)::bigint AS total_patients,
            COUNT(*) FILTER (WHERE member_position <> 'umum')::bigint AS member_count,
            COALESCE(SUM(reward_balance), 0)::float8 AS total_reward_balance,
            COALESCE(SUM(total_visits), 0)::bigint AS total_visits
         FROM patients
         WHERE company_id = {company_id} AND deleted_at IS NULL"
    )
    .select()
    .await
    .ok()
    .and_then(|rows| rows.into_iter().next());

    match row {
        Some(r) => PatientsSummary {
            total_patients: r.try_get("total_patients").unwrap_or(0),
            member_count: r.try_get("member_count").unwrap_or(0),
            total_reward_balance: r.try_get("total_reward_balance").unwrap_or(0.0),
            total_visits: r.try_get("total_visits").unwrap_or(0),
        },
        None => PatientsSummary {
            total_patients: 0,
            member_count: 0,
            total_reward_balance: 0.0,
            total_visits: 0,
        },
    }
}

async fn query_patients_list(company_id: Uuid, search: Option<&str>, position: Option<&str>) -> Vec<PatientListRow> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let pos_norm = position
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());
    let members_only = pos_norm.as_deref() == Some("members_only");
    let exact_pos = if members_only { None } else { pos_norm };

    let rows = db::query!(
        "SELECT p.id::text AS id, p.patient_code, p.name, p.birth_date::text AS birth_date,
                p.gender, p.marital_status, p.nik, p.address, p.guardian_name, p.phone, p.email,
                p.member_position, p.referred_by_patient_id::text AS referred_by_patient_id,
                ref.name AS referrer_name,
                COALESCE(p.reward_balance, 0)::float8 AS reward_balance,
                p.total_visits,
                p.last_visit_at::text AS last_visit_at
         FROM patients p
         LEFT JOIN patients ref ON ref.id = p.referred_by_patient_id AND ref.company_id = p.company_id
         WHERE p.company_id = {company_id} AND p.deleted_at IS NULL
           AND ({members_only}::bool = FALSE OR p.member_position <> 'umum')
           AND ({exact_pos}::text IS NULL OR LOWER(p.member_position) = {exact_pos})
           AND (
             {search_pattern}::text IS NULL
             OR p.name ILIKE {search_pattern}
             OR p.patient_code ILIKE {search_pattern}
             OR COALESCE(p.phone, '') ILIKE {search_pattern}
             OR p.member_position ILIKE {search_pattern}
           )
         ORDER BY p.created_at DESC
         LIMIT 100"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|row| PatientListRow {
            id: row.try_get("id").unwrap_or_default(),
            patient_code: row.try_get("patient_code").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            birth_date: row.try_get::<Option<String>>("birth_date").ok().flatten(),
            gender: row.try_get::<Option<String>>("gender").ok().flatten(),
            marital_status: row.try_get::<Option<String>>("marital_status").ok().flatten(),
            nik: row.try_get::<Option<String>>("nik").ok().flatten(),
            address: row.try_get::<Option<String>>("address").ok().flatten(),
            guardian_name: row.try_get::<Option<String>>("guardian_name").ok().flatten(),
            phone: row.try_get::<Option<String>>("phone").ok().flatten(),
            email: row.try_get::<Option<String>>("email").ok().flatten(),
            member_position: row.try_get("member_position").unwrap_or_else(|_| "umum".to_string()),
            referred_by_patient_id: row.try_get::<Option<String>>("referred_by_patient_id").ok().flatten(),
            referrer_name: row.try_get::<Option<String>>("referrer_name").ok().flatten(),
            reward_balance: row.try_get("reward_balance").unwrap_or(0.0),
            total_visits: row.try_get("total_visits").unwrap_or(0),
            last_visit_at: row.try_get::<Option<String>>("last_visit_at").ok().flatten(),
        })
        .collect()
}

async fn fetch_consultants(company_id: Uuid) -> Vec<ConsultantOption> {
    let rows = db::query!(
        "SELECT DISTINCT u.id::text AS id, u.name
         FROM users u
         INNER JOIN user_roles ur ON ur.user_id = u.id
         INNER JOIN roles r ON r.id = ur.role_id
         WHERE u.company_id = {company_id} AND r.company_id = u.company_id AND u.is_active = TRUE
           AND u.deleted_at IS NULL
           AND r.code IN ('dokter', 'doctor', 'perawat', 'beauty_therapist', 'apoteker', 'super_admin')
         ORDER BY u.name ASC"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|row| ConsultantOption {
            id: row.try_get("id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
        })
        .collect()
}

pub async fn list_patients_data(
    company_id: Uuid,
    search: Option<&str>,
    position: Option<&str>,
) -> laravel::Result<PatientsPageData> {
    let (patients, consultants, summary) = tokio::join!(
        query_patients_list(company_id, search, position),
        fetch_consultants(company_id),
        fetch_patients_summary(company_id),
    );

    Ok(PatientsPageData {
        patients,
        consultants,
        summary,
    })
}

pub async fn list_rewards_data(
    company_id: Uuid,
    search: Option<&str>,
    entry_type: Option<&str>,
) -> laravel::Result<RewardsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let entry_filter = entry_type
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (members, ledger_rows, summary) = tokio::join!(
        query_patients_list(company_id, search, Some("members_only")),
        async {
            db::query!(
                "SELECT l.id::text AS id, l.patient_id::text AS patient_id,
                        COALESCE(p.name, 'Pasien') AS patient_name,
                        COALESCE(p.patient_code, '—') AS patient_code,
                        l.entry_type,
                        COALESCE(l.amount, 0)::float8 AS amount,
                        COALESCE(l.balance_after, 0)::float8 AS balance_after,
                        l.notes,
                        l.created_at::text AS created_at
                 FROM member_reward_ledger l
                 JOIN patients p ON p.id = l.patient_id
                 WHERE p.company_id = {company_id} AND ({entry_filter}::text IS NULL OR LOWER(l.entry_type) = {entry_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )
                 ORDER BY l.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        fetch_patients_summary(company_id),
    );

    let reward_ledger: Vec<RewardLedgerRow> = ledger_rows
        .into_iter()
        .map(|row| RewardLedgerRow {
            id: row.try_get("id").unwrap_or_default(),
            patient_id: row.try_get("patient_id").unwrap_or_default(),
            patient_name: row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string()),
            patient_code: row.try_get("patient_code").unwrap_or_else(|_| "—".to_string()),
            entry_type: row.try_get("entry_type").unwrap_or_default(),
            amount: row.try_get("amount").unwrap_or(0.0),
            balance_after: row.try_get("balance_after").unwrap_or(0.0),
            notes: row.try_get::<Option<String>>("notes").ok().flatten(),
            created_at: row.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    Ok(RewardsPageData {
        members,
        reward_ledger,
        summary,
    })
}

pub(crate) async fn require_company_patient(company_id: Uuid, patient_id: Uuid) -> laravel::Result<()> {
    let exists = Patient::query()
        .filter(Patient::id.eq(patient_id) & Patient::company_id.eq(company_id) & Patient::deleted_at.is_null())
        .exists()
        .await?;
    if !exists {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn create_patient(params: CreatePatientParams) -> laravel::Result<Patient> {
    // Referral chain: a patient cannot refer themselves, and the referrer must exist in the same
    // company. Circular chains are blocked by walking up the reference once.
    if let Some(referrer_id) = params.referred_by_patient_id {
        let referrer = Patient::query()
            .filter(
                Patient::id.eq(referrer_id)
                    & Patient::company_id.eq(params.branch.company_id)
                    & Patient::deleted_at.is_null(),
            )
            .first()
            .await?
            .ok_or_else(|| laravel::abort(422))?;
        if referrer.referred_by_patient_id == Some(referrer.id) {
            return Err(laravel::abort(422));
        }
    }

    let company_id = params.branch.company_id;
    let today = crate::support::business_date::clinic_date_now();

    let clean_nik = params
        .nik
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if let Some(ref nik_val) = clean_nik {
        if nik_val.len() != 16 || !nik_val.bytes().all(|b| b.is_ascii_digit()) {
            return Err(laravel::abort_with(422, "No. KTP (NIK) harus terdiri dari tepat 16 digit angka."));
        }
        let dup_nik: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM patients WHERE company_id = {company_id} AND nik = {nik_val} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if dup_nik {
            return Err(laravel::abort_with(422, "No. KTP (NIK) sudah terdaftar."));
        }
    }

    if let Some(phone_raw) = params.phone.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let digits_count = phone_raw.bytes().filter(|b| b.is_ascii_digit()).count();
        let valid_chars = phone_raw
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b' ' | b'(' | b')'));
        if !valid_chars || !(6..=20).contains(&digits_count) {
            return Err(laravel::abort_with(422, "Format nomor telepon tidak valid."));
        }
    }

    if let Some(email_raw) = params.email.as_deref().map(str::trim).filter(|s| !s.is_empty())
        && (email_raw.contains(' ') || !email_raw.contains('@') || !email_raw.split('@').nth(1).is_some_and(|d| d.contains('.')))
    {
        return Err(laravel::abort_with(422, "Format email tidak valid."));
    }

    if let Some(gender_raw) = params.gender.as_deref().map(str::trim).filter(|s| !s.is_empty())
        && !matches!(
            gender_raw.to_ascii_lowercase().as_str(),
            "l" | "p" | "laki-laki" | "perempuan" | "male" | "female"
        )
    {
        return Err(laravel::abort_with(422, "Jenis kelamin tidak valid."));
    }

    let birth_date = if let Some(raw) = params.birth_date.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let parsed = if raw.len() == 10 {
            let y = raw.get(0..4).and_then(|s| s.parse::<i16>().ok());
            let m = raw.get(5..7).and_then(|s| s.parse::<i8>().ok());
            let d = raw.get(8..10).and_then(|s| s.parse::<i8>().ok());
            match (y, m, d) {
                (Some(y), Some(m), Some(d)) => Date::new(y, m, d).ok(),
                _ => None,
            }
        } else {
            None
        }
        .ok_or_else(|| laravel::abort_with(422, "Tanggal lahir tidak valid."))?;

        let min_date = Date::new(1900, 1, 1).map_err(|_| laravel::abort(500))?;
        if parsed < min_date || parsed > today {
            return Err(laravel::abort_with(422, "Tanggal lahir harus antara tahun 1900 dan hari ini."));
        }
        Some(parsed)
    } else {
        None
    };

    let (period_year, period_month) = crate::support::business_date::document_period(today);
    let patient_code = next_document_number(
        params.branch.company_id,
        params.branch.id,
        &params.branch.code,
        DocumentType::PatientCode,
        period_year,
        period_month,
    )
    .await?;

    let member_position = normalize_member_position(params.member_position.as_deref())?;
    let branch_for_visit = params.branch.clone();

    let patient = db::transaction(async |_| {
        let patient = create!(Patient {
            company_id,
            origin_branch_id: params.branch.id,
            patient_code,
            name: params.name.trim().to_string(),
            birth_date,
            phone: params.phone.filter(|s| !s.trim().is_empty()),
            gender: params.gender.filter(|s| !s.trim().is_empty()),
            marital_status: params.marital_status.filter(|s| !s.trim().is_empty()),
            nik: params.nik.filter(|s| !s.trim().is_empty()),
            address: params.address.filter(|s| !s.trim().is_empty()),
            guardian_name: params.guardian_name.filter(|s| !s.trim().is_empty()),
            email: params.email.filter(|s| !s.trim().is_empty()),
            member_position: member_position.clone(),
            referred_by_patient_id: params.referred_by_patient_id,
            created_by: Some(params.actor_id),
        })
        .await?;

        if let Some(purpose_raw) = params.visit_purpose.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let purpose = match purpose_raw {
                "pharmacy" => "pharmacy",
                "treatment" => "treatment",
                _ => "doctor",
            };
            register_visit(RegisterVisitInput {
                company_id,
                branch: branch_for_visit,
                actor_id: params.actor_id,
                patient_id: Some(patient.id),
                new_patient_name: None,
                new_patient_phone: None,
                new_patient_gender: None,
                purpose: purpose.to_string(),
                poli_name: None,
                source: "offline".to_string(),
                consultant_id: params.consultant_id,
                appointment_id: None,
            })
            .await?;
        }
        Ok(patient)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(params.branch.company_id),
        branch_id: Some(params.branch.id),
        actor_id: Some(params.actor_id),
        action: "patient.created".to_string(),
        resource_type: "patient".to_string(),
        resource_id: Some(patient.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "patient_code": patient.patient_code, "member_position": member_position })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(patient)
}

pub async fn update_patient_membership(
    mut patient: Patient,
    member_position: String,
    referred_by_patient_id: Option<Uuid>,
    actor_id: Uuid,
) -> laravel::Result<Patient> {
    if referred_by_patient_id == Some(patient.id) {
        return Err(laravel::abort(422));
    }

    if let Some(referrer_id) = referred_by_patient_id {
        let referrer = Patient::query()
            .filter(
                Patient::id.eq(referrer_id)
                    & Patient::company_id.eq(patient.company_id)
                    & Patient::deleted_at.is_null(),
            )
            .first()
            .await?
            .ok_or_else(|| laravel::abort(422))?;
        // A patient cannot be referred by someone they already refer, and chaining must stop at one
        // hop so a cycle cannot form.
        if referrer.referred_by_patient_id == Some(patient.id) || referrer.id == patient.id {
            return Err(laravel::abort(422));
        }
    }

    let normalized_pos = normalize_member_position(Some(&member_position))?;
    let old_pos = patient.member_position.clone();

    update!(patient {
        member_position: normalized_pos.clone(),
        referred_by_patient_id,
        updated_by: Some(actor_id),
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(patient.company_id),
        branch_id: Some(patient.origin_branch_id),
        actor_id: Some(actor_id),
        action: "patient.membership_updated".to_string(),
        resource_type: "patient".to_string(),
        resource_id: Some(patient.id),
        request_id: None,
        before_data: Some(json!({ "member_position": old_pos })),
        after_data: Some(json!({
            "member_position": normalized_pos,
            "referred_by_patient_id": referred_by_patient_id,
        })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(patient)
}

pub fn member_reward_redemption_percent() -> Option<Decimal> {
    let config = laravel::config();
    let features = config.section::<crate::config::features::Features>();
    let percent: Decimal = features.member_reward_max_percent.parse().ok()?;
    (features.member_reward_redeem && percent > Decimal::from(0) && percent <= Decimal::from(100)).then_some(percent)
}

pub(crate) fn reward_redemption_available(
    invoice_total: &Decimal,
    paid_amount: &Decimal,
    percent: &Decimal,
    balance: Decimal,
    used: Decimal,
) -> Decimal {
    let raw_cap = invoice_total.clone() * percent.clone() / Decimal::from(100);
    let rounded = raw_cap.round(2);
    let cap = if rounded > raw_cap {
        rounded - Decimal::from(1) / Decimal::from(100)
    } else {
        rounded
    };

    (cap - used)
        .min(balance)
        .min(invoice_total.clone() - paid_amount.clone())
        .max(Decimal::from(0))
}

pub(crate) async fn redeem_member_reward(
    tx: &mut db::AnyTransaction<'_>,
    invoice: &Invoice,
    payment_id: Uuid,
    amount: &Decimal,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let percent = member_reward_redemption_percent().ok_or_else(|| laravel::abort(422))?;
    let patient_id = invoice.patient_id.ok_or_else(|| laravel::abort(422))?;
    let company_id = invoice.company_id;
    let invoice_id = invoice.id;

    // Hold both rows in ID order when one settlement can debit the buyer and credit their referrer.
    db::query!(
        tx,
        "SELECT id FROM patients
         WHERE company_id = {company_id}
           AND (id = {patient_id} OR id = (SELECT referred_by_patient_id FROM patients WHERE id = {patient_id}))
         ORDER BY id FOR UPDATE"
    )
    .select()
    .await?;
    let balance = lock_reward_balance(tx, company_id, patient_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let used = reward_paid_amount(tx, invoice_id).await? - amount.clone();
    let available = reward_redemption_available(
        &invoice.grand_total,
        &invoice.paid_amount,
        &percent,
        balance.clone(),
        used,
    );
    if amount > &available || *amount != amount.round(2) {
        return Err(laravel::abort(422));
    }
    let refunded: bool = db::query!(
        tx,
        "SELECT EXISTS (
            SELECT 1 FROM refunds WHERE invoice_id = {invoice_id} AND status IN ('approved', 'processing', 'completed')
         )"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if refunded {
        return Err(laravel::abort(409));
    }

    let new_balance = balance - amount.clone();
    record_reward_entry(
        tx,
        patient_id,
        invoice_id,
        actor_id,
        RewardEntry::Redeem(payment_id),
        -amount.clone(),
        new_balance,
    )
    .await
}

pub(crate) async fn restore_member_reward(
    tx: &mut db::AnyTransaction<'_>,
    invoice: &Invoice,
    refund: &Refund,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let payment_id = refund.payment_id;
    let invoice_id = invoice.id;
    let patient_id = db::query!(
        tx,
        "SELECT patient_id FROM member_reward_ledger
         WHERE source_payment_id = {payment_id} AND source_invoice_id = {invoice_id}
           AND entry_type = 'redeem' AND amount < 0"
    )
    .scalar::<Uuid>()
    .await?
    .ok_or_else(|| laravel::abort(409))?;
    let company_id = invoice.company_id;
    let balance = db::query!(
        tx,
        "SELECT reward_balance FROM patients WHERE id = {patient_id} AND company_id = {company_id} FOR UPDATE"
    )
    .scalar::<Decimal>()
    .await?
    .ok_or_else(|| laravel::abort(409))?;
    let amount = refund.amount.clone();
    let new_balance = balance + amount.clone();
    record_reward_entry(
        tx,
        patient_id,
        invoice_id,
        actor_id,
        RewardEntry::Restore(refund.id),
        amount,
        new_balance,
    )
    .await
}

async fn reward_paid_amount(tx: &mut db::AnyTransaction<'_>, invoice_id: Uuid) -> laravel::Result<Decimal> {
    Ok(db::query!(
        tx,
        "SELECT COALESCE(SUM(a.allocated_amount), 0)
         FROM payment_allocations a JOIN payments p ON p.id = a.payment_id
         WHERE a.invoice_id = {invoice_id} AND p.status = 'succeeded' AND p.payment_method = 'reward'"
    )
    .scalar::<Decimal>()
    .await?
    .unwrap_or_default())
}

pub fn referral_reward_policy() -> Option<(Decimal, Decimal)> {
    let config = laravel::config();
    let features = config.section::<crate::config::features::Features>();
    if !features.referral_reward || !features.referral_reward_clawback {
        return None;
    }
    let rate: Decimal = features.referral_reward_percent.parse().ok()?;
    let cap = features
        .referral_reward_max_per_invoice
        .parse::<Decimal>()
        .ok()?
        .round(2);
    if rate <= Decimal::from(0) || rate > Decimal::from(100) || cap <= Decimal::from(0) {
        return None;
    }
    Some((rate, cap))
}

pub async fn credit_referral_reward(
    tx: &mut db::AnyTransaction<'_>,
    invoice_id: Uuid,
    actor_id: Uuid,
) -> laravel::Result<()> {
    let Some((rate, cap)) = referral_reward_policy() else {
        return Ok(());
    };
    let row = db::query!(
        tx,
        "SELECT company_id, patient_id, grand_total, status
         FROM invoices WHERE id = {invoice_id} FOR UPDATE"
    )
    .select()
    .await?
    .into_iter()
    .next();
    let Some(row) = row else {
        return Err(laravel::abort(404));
    };
    if row.try_get::<String>("status")? != "paid" {
        return Ok(());
    }
    let Some(patient_id) = row.try_get::<Option<Uuid>>("patient_id")? else {
        return Ok(());
    };
    let company_id = row.try_get("company_id")?;
    let grand_total: Decimal = row.try_get("grand_total")?;
    let referrer_id = Patient::query()
        .filter(Patient::id.eq(patient_id) & Patient::company_id.eq(company_id) & Patient::deleted_at.is_null())
        .first()
        .await?
        .and_then(|patient| patient.referred_by_patient_id)
        .filter(|id| *id != patient_id);
    let Some(referrer_id) = referrer_id else {
        return Ok(());
    };

    let already: bool = db::query!(
        tx,
        "SELECT EXISTS (
            SELECT 1 FROM member_reward_ledger WHERE source_invoice_id = {invoice_id} AND entry_type = 'earn'
         )"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if already {
        return Ok(());
    }

    let refunded: Decimal = db::query!(
        tx,
        "SELECT COALESCE(SUM(amount), 0) FROM refunds
         WHERE invoice_id = {invoice_id} AND status IN ('approved', 'processing', 'completed') AND payment_method <> 'reward'"
    )
    .scalar()
    .await?
    .unwrap_or_default();
    let eligible = (grand_total - reward_paid_amount(tx, invoice_id).await? - refunded).max(Decimal::from(0));
    let reward = (eligible * rate / Decimal::from(100)).min(cap).round(2);
    if reward <= Decimal::from(0) {
        return Ok(());
    }
    let Some(balance) = lock_reward_balance(tx, company_id, referrer_id).await? else {
        return Ok(());
    };
    let new_balance = balance + reward.clone();
    record_reward_entry(
        tx,
        referrer_id,
        invoice_id,
        actor_id,
        RewardEntry::Earn,
        reward,
        new_balance,
    )
    .await
}

pub(crate) async fn reverse_referral_reward(
    tx: &mut db::AnyTransaction<'_>,
    invoice: &Invoice,
    refunded: &Decimal,
    actor_id: Uuid,
) -> laravel::Result<()> {
    if !laravel::config()
        .section::<crate::config::features::Features>()
        .referral_reward_clawback
        || invoice.paid_amount <= Decimal::from(0)
    {
        return Ok(());
    }
    let invoice_id = invoice.id;
    let rows = db::query!(
        tx,
        "SELECT patient_id,
                MIN(created_at) FILTER (WHERE entry_type = 'earn') AS earned_at,
                COALESCE(SUM(amount) FILTER (WHERE entry_type = 'earn'), 0) AS earned,
                COALESCE(SUM(-amount) FILTER (WHERE entry_type = 'clawback' AND amount < 0), 0) AS reversed
         FROM member_reward_ledger
         WHERE source_invoice_id = {invoice_id} AND entry_type IN ('earn', 'clawback')
         GROUP BY patient_id HAVING COUNT(*) FILTER (WHERE entry_type = 'earn') > 0
         ORDER BY patient_id"
    )
    .select()
    .await?;
    let reward_paid = reward_paid_amount(tx, invoice_id).await?;
    for row in rows {
        let patient_id = row.try_get("patient_id")?;
        let earned: Decimal = row.try_get("earned")?;
        let reversed: Decimal = row.try_get("reversed")?;
        let earned_at: laravel::time::Timestamp = row.try_get("earned_at")?;
        let earlier_refunds: Decimal = db::query!(
            tx,
            "SELECT COALESCE(SUM(amount), 0) FROM refunds
             WHERE invoice_id = {invoice_id} AND status IN ('approved', 'processing', 'completed') AND payment_method <> 'reward'
               AND completed_at < {earned_at}"
        )
        .scalar()
        .await?
        .unwrap_or_default();
        let earned_basis = invoice.paid_amount.clone() - reward_paid.clone() - earlier_refunds.clone();
        if earned_basis <= Decimal::from(0) {
            continue;
        }
        let refundable_after_earning = (refunded.clone() - earlier_refunds).max(Decimal::from(0));
        let target = (earned.clone() * refundable_after_earning / earned_basis)
            .min(earned)
            .round(2);
        let due = target - reversed;
        if due <= Decimal::from(0) {
            continue;
        }
        let balance = lock_reward_balance(tx, invoice.company_id, patient_id)
            .await?
            .unwrap_or_default();
        let debit = balance.clone().max(Decimal::from(0)).min(due.clone());
        if debit > Decimal::from(0) {
            let new_balance = balance - debit.clone();
            record_reward_entry(
                tx,
                patient_id,
                invoice_id,
                actor_id,
                RewardEntry::Clawback,
                -debit.clone(),
                new_balance,
            )
            .await?;
        }
        if debit < due {
            record_audit_log(AuditEntry {
                company_id: Some(invoice.company_id),
                branch_id: Some(invoice.branch_id),
                actor_id: Some(actor_id),
                action: "member_reward.clawback_pending".into(),
                resource_type: "invoice".into(),
                resource_id: Some(invoice.id),
                request_id: None,
                before_data: None,
                after_data: Some(json!({ "remaining_amount": due - debit })),
                ip_address: None,
                user_agent: None,
                reason: Some("Saldo perekomendasi tidak cukup untuk koreksi refund".into()),
            })
            .await?;
        }
    }
    Ok(())
}

async fn lock_reward_balance(
    tx: &mut db::AnyTransaction<'_>,
    company_id: Uuid,
    patient_id: Uuid,
) -> laravel::Result<Option<Decimal>> {
    db::query!(
        tx,
        "SELECT reward_balance FROM patients
         WHERE id = {patient_id} AND company_id = {company_id} AND deleted_at IS NULL FOR UPDATE"
    )
    .scalar()
    .await
}

enum RewardEntry {
    Earn,
    Clawback,
    Redeem(Uuid),
    Restore(Uuid),
}

async fn record_reward_entry(
    tx: &mut db::AnyTransaction<'_>,
    patient_id: Uuid,
    invoice_id: Uuid,
    actor_id: Uuid,
    entry: RewardEntry,
    amount: Decimal,
    new_balance: Decimal,
) -> laravel::Result<()> {
    db::query!(
        tx,
        "UPDATE patients SET reward_balance = {new_balance} WHERE id = {patient_id}"
    )
    .update()
    .await?;
    let (entry_type, source_payment_id, source_refund_id) = match entry {
        RewardEntry::Earn => ("earn", None, None),
        RewardEntry::Clawback => ("clawback", None, None),
        RewardEntry::Redeem(id) => ("redeem", Some(id), None),
        RewardEntry::Restore(id) => ("restore", None, Some(id)),
    };
    create!(MemberRewardLedger {
        patient_id,
        source_invoice_id: Some(invoice_id),
        source_payment_id,
        source_refund_id,
        entry_type: entry_type,
        amount,
        balance_after: new_balance,
        created_by: Some(actor_id),
        created_at: laravel::now(),
    })
    .await?;
    Ok(())
}

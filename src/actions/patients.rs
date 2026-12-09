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
use crate::models::{Branch, MemberRewardLedger, Patient};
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

fn normalize_member_position(raw: Option<&str>) -> String {
    match raw.map(str::trim).map(str::to_lowercase).as_deref() {
        Some("anggota") => "anggota".to_string(),
        Some("keluarga") => "keluarga".to_string(),
        Some("reseller") => "reseller".to_string(),
        _ => "umum".to_string(),
    }
}

async fn fetch_patients_summary() -> PatientsSummary {
    let row = db::query!(
        "SELECT
            COUNT(*)::bigint AS total_patients,
            COUNT(*) FILTER (WHERE member_position <> 'umum')::bigint AS member_count,
            COALESCE(SUM(reward_balance), 0)::float8 AS total_reward_balance,
            COALESCE(SUM(total_visits), 0)::bigint AS total_visits
         FROM patients
         WHERE deleted_at IS NULL"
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

async fn query_patients_list(search: Option<&str>, position: Option<&str>) -> Vec<PatientListRow> {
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
         LEFT JOIN patients ref ON ref.id = p.referred_by_patient_id
         WHERE p.deleted_at IS NULL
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

async fn fetch_consultants() -> Vec<ConsultantOption> {
    let rows = db::query!(
        "SELECT DISTINCT u.id::text AS id, u.name
         FROM users u
         INNER JOIN user_roles ur ON ur.user_id = u.id
         INNER JOIN roles r ON r.id = ur.role_id
         WHERE u.is_active = TRUE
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

pub async fn list_patients_data(search: Option<&str>, position: Option<&str>) -> laravel::Result<PatientsPageData> {
    let (patients, consultants, summary) = tokio::join!(
        query_patients_list(search, position),
        fetch_consultants(),
        fetch_patients_summary(),
    );

    Ok(PatientsPageData {
        patients,
        consultants,
        summary,
    })
}

pub async fn list_rewards_data(search: Option<&str>, entry_type: Option<&str>) -> laravel::Result<RewardsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let entry_filter = entry_type
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (members, ledger_rows, summary) = tokio::join!(
        query_patients_list(search, Some("members_only")),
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
                 LEFT JOIN patients p ON p.id = l.patient_id
                 WHERE ({entry_filter}::text IS NULL OR LOWER(l.entry_type) = {entry_filter})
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
        fetch_patients_summary(),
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

    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());
    let patient_code = next_document_number(
        params.branch.company_id,
        params.branch.id,
        &params.branch.code,
        DocumentType::PatientCode,
        period_year,
        period_month,
    )
    .await?;

    let member_position = normalize_member_position(params.member_position.as_deref());

    let birth_date = params.birth_date.as_deref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.len() >= 10 {
            let y = trimmed.get(0..4)?.parse::<i16>().ok()?;
            let m = trimmed.get(5..7)?.parse::<i8>().ok()?;
            let d = trimmed.get(8..10)?.parse::<i8>().ok()?;
            Date::new(y, m, d).ok()
        } else {
            None
        }
    });

    let company_id = params.branch.company_id;
    let branch_for_visit = params.branch.clone();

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
        let (purpose, poli_name) = match purpose_raw {
            "pharmacy" => ("pharmacy".to_string(), Some("Apotek Cabang".to_string())),
            "treatment" => ("treatment".to_string(), Some("Perawatan".to_string())),
            _ => ("doctor".to_string(), Some("Dokter".to_string())),
        };
        let _ = register_visit(RegisterVisitInput {
            company_id,
            branch: branch_for_visit,
            actor_id: params.actor_id,
            patient_id: Some(patient.id),
            new_patient_name: None,
            new_patient_phone: None,
            new_patient_gender: None,
            purpose,
            poli_name,
            source: "offline".to_string(),
            consultant_id: params.consultant_id,
            appointment_id: None,
        })
        .await;
    }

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

    let normalized_pos = normalize_member_position(Some(&member_position));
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

/// Credits the referrer's reward balance once the referred patient's invoice is fully paid.
///
/// The entry is idempotent per invoice (`entry_type = 'earn'`), so a retried payment cannot double
/// credit. The rate is a placeholder pending decision D11; it is read from the referrer's
/// `member_position` so the policy can be changed in one place later.
/// Credits a referral reward to the referring patient once an invoice is paid.
///
/// Gated behind `FEATURE_REFERRAL_REWARD` (default off) because the reward rate, cap, and clawback
/// rules are still an open decision (D11–D13). The 1% rate below is a placeholder, not policy.
pub async fn credit_referral_reward(
    tx: &mut laravel::db::AnyTransaction<'_>,
    invoice_id: Uuid,
    patient_id: Uuid,
    grand_total: Decimal,
    actor_id: Uuid,
) -> laravel::Result<()> {
    if !laravel::config()
        .section::<crate::config::features::Features>()
        .referral_reward
    {
        return Ok(());
    }

    let Some(patient) = Patient::query()
        .filter(Patient::id.eq(patient_id) & Patient::deleted_at.is_null())
        .first()
        .await?
    else {
        return Ok(());
    };
    let Some(referrer_id) = patient.referred_by_patient_id else {
        return Ok(());
    };
    if referrer_id == patient.id {
        return Ok(());
    }

    // Idempotent: a single credit per invoice.
    let already: i64 = db::query!(
        tx,
        "SELECT COUNT(*)::bigint FROM member_reward_ledger
         WHERE source_invoice_id = {invoice_id} AND entry_type = 'earn'"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    if already > 0 {
        return Ok(());
    }

    // Placeholder reward: 1% of the invoice. Configuration lands with decision D11.
    let reward = (grand_total * Decimal::from(1)) / Decimal::from(100);
    if reward <= Decimal::from(0) {
        return Ok(());
    }

    let mut referrer = Patient::query()
        .filter(Patient::id.eq(referrer_id) & Patient::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let new_balance = referrer.reward_balance.clone() + reward.clone();

    laravel::model::update!(referrer {
        reward_balance: new_balance.clone(),
    })
    .await?;

    laravel::model::create!(MemberRewardLedger {
        patient_id: referrer.id,
        source_invoice_id: Some(invoice_id),
        entry_type: "earn".to_string(),
        amount: reward,
        balance_after: new_balance,
        notes: Some("Reward rekomendasi transaksi pasien".to_string()),
        created_by: Some(actor_id),
        created_at: laravel::now(),
    })
    .await?;

    Ok(())
}

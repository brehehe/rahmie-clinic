use std::str::FromStr;

use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::clinical::{
    ExaminationInput, PhotoUploadLine, PrescriptionIngredient, PrescriptionLine, TreatmentOrderLine,
    add_medical_record_addendum, add_medical_record_photo, add_patient_allergy, clinical_photo_for_view,
    delete_medical_record_photo, delete_patient_allergy, finalized_visit_lock_reason, get_examination_workspace,
    get_visit_billing_summary, list_clinical_followups, list_clinical_history, list_clinical_patients,
    list_clinical_prescriptions, save_examination,
};
use crate::actions::rbac::{require_permission, user_has_branch_access, user_has_permission};
use crate::actions::visits_queue::{default_poli_for_purpose, queue_code};
use crate::http::handlers::patient_visits::{self, PatientVisitFilters};
use crate::models::{Branch, MedicalRecord, Treatment, User, Visit, VisitStatus};
use crate::support::business_date::{clinic_date, clinic_date_now};

#[derive(Serialize)]
struct ClinicalQueueVisit {
    #[serde(flatten)]
    visit: Visit,
    queue_code: String,
    destination: String,
}

#[laravel::query]
pub struct ClinicalQueueQuery {
    pub tab: Option<String>,
    pub q: Option<String>,
    pub patient: Option<String>,
}

#[laravel::input]
pub struct TreatmentLineInput {
    pub treatment_id: Uuid,
    pub qty: i32,
    pub instructions: Option<String>,
}

#[laravel::input]
pub struct PrescriptionIngredientInput {
    pub product_id: Option<Uuid>,
    pub name: String,
    pub strength: Option<String>,
    pub qty: Option<String>,
}

#[laravel::input]
pub struct PrescriptionLineInput {
    pub product_id: Option<Uuid>,
    pub product_name: String,
    pub qty: i32,
    pub dosage_instruction: String,
    pub notes: Option<String>,
    #[serde(default)]
    pub is_compounded: bool,
    pub racikan_group: Option<String>,
    pub dosage_form: Option<String>,
    pub dose_per_unit: Option<String>,
    pub frequency: Option<String>,
    pub route: Option<String>,
    pub duration_days: Option<i32>,
    #[serde(default)]
    pub ingredients: Vec<PrescriptionIngredientInput>,
}

#[laravel::input]
pub struct PhotoLineInput {
    pub photo_type: String,
    pub body_area: Option<String>,
    pub image_data: String,
    pub caption: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveExaminationInput {
    pub chief_complaint: Option<String>,
    pub medical_history: Option<String>,
    pub subjective: Option<String>,
    pub blood_pressure: Option<String>,
    pub heart_rate: Option<i32>,
    pub temperature_c: Option<String>,
    pub weight_kg: Option<String>,
    pub height_cm: Option<String>,
    pub objective: Option<String>,
    pub fitzpatrick_type: Option<String>,
    pub skin_type: Option<String>,
    pub skin_problems: Option<String>,
    pub skin_condition: Option<String>,
    pub icd10_code: Option<String>,
    pub assessment_diagnosis: Option<String>,
    pub differential_diagnosis: Option<String>,
    pub contraindications: Option<String>,
    pub plan: Option<String>,
    pub follow_up_date: Option<String>,
    pub clinical_notes: Option<String>,
    pub prescription_notes: Option<String>,
    #[serde(default)]
    pub treatments: Vec<TreatmentLineInput>,
    #[serde(default)]
    pub prescriptions: Vec<PrescriptionLineInput>,
    #[serde(default)]
    pub photos: Vec<PhotoLineInput>,
    #[serde(default)]
    pub finalize: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddPhotoInput {
    pub photo_type: String,
    pub body_area: Option<String>,
    pub image_data: String,
    pub caption: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeletePhotoInput {
    pub photo_id: Uuid,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddAddendumInput {
    pub reason: String,
    pub content: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddAllergyInput {
    pub allergen: String,
    pub severity: String,
    pub reaction: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAllergyInput {
    pub allergy_id: Uuid,
}

pub(crate) fn parse_opt_decimal(val: Option<&str>) -> Option<Decimal> {
    val.map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| Decimal::from_str(s).ok())
}

fn parse_opt_date(val: Option<&str>) -> Option<Date> {
    val.map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| Date::from_str(s).ok())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(query): Query<ClinicalQueueQuery>,
) -> laravel::Result<Page> {
    require_permission(user.id, "medical_records.view").await?;
    render_clinical_workspace(user, session, query, "queue").await
}

pub async fn history(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(query): Query<ClinicalQueueQuery>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "medical_records.view").await? {
        if query.tab.is_some() || query.patient.as_deref().is_none_or(|code| code.trim().is_empty()) {
            return Err(laravel::abort(403));
        }

        return patient_visits::index(
            Authenticated(user),
            Query(PatientVisitFilters { patient: query.patient }),
        )
        .await;
    }
    render_clinical_workspace(user, session, query, "history").await
}

async fn render_clinical_workspace(
    user: User,
    session: Session,
    query: ClinicalQueueQuery,
    default_tab: &str,
) -> laravel::Result<Page> {
    let tab = match query.tab.as_deref() {
        Some("history") => "history",
        Some("patients") => "patients",
        Some("prescriptions") => "prescriptions",
        Some("followups") => "followups",
        Some("queue") => "queue",
        _ => default_tab,
    }
    .to_string();

    let branch_id = session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id);

    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let today = clinic_date_now();
    let (queue, history, patients, prescriptions, followups) = tokio::join!(
        async {
            if let Some(bid) = branch_id {
                Visit::query()
                    .filter(
                        Visit::branch_id.eq(bid)
                            & Visit::status.is_in([
                                VisitStatus::Registered.as_str(),
                                VisitStatus::Waiting.as_str(),
                                VisitStatus::InExamination.as_str(),
                            ])
                            & (Visit::business_date.eq(today) | Visit::business_date.is_null()),
                    )
                    .with(Visit::patient)
                    .order_by(Visit::queue_number.asc())
                    .get()
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|visit| visit.business_date.unwrap_or_else(|| clinic_date(visit.checked_in_at)) == today)
                    .map(|visit| ClinicalQueueVisit {
                        queue_code: queue_code(visit.poli_name.as_deref(), visit.queue_number),
                        destination: visit
                            .poli_name
                            .clone()
                            .unwrap_or_else(|| default_poli_for_purpose(&visit.purpose).to_string()),
                        visit,
                    })
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        },
        list_clinical_history(branch_id, query.q.as_deref()),
        list_clinical_patients(branch_id, query.q.as_deref()),
        list_clinical_prescriptions(branch_id, query.q.as_deref()),
        list_clinical_followups(branch_id),
    );

    Ok(inertia::render(
        "clinical/Queue",
        props! {
            queue,
            history,
            patients,
            prescriptions,
            followups,
            tab,
            search => query.q.unwrap_or_default(),
            patientFilter => query.patient.unwrap_or_default(),
        },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, visit: Visit) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "medical_records.view").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let (visit_res, record_res, treatments, branch_res) = tokio::join!(
        Visit::query()
            .filter(Visit::id.eq(visit.id))
            .with(Visit::patient)
            .first(),
        MedicalRecord::query()
            .filter(MedicalRecord::visit_id.eq(visit.id))
            .first(),
        async {
            Treatment::query()
                .filter(
                    Treatment::company_id.eq(visit.company_id)
                        & Treatment::is_active.eq(true)
                        & Treatment::deleted_at.is_null(),
                )
                .order_by(Treatment::name.asc())
                .get()
                .await
                .unwrap_or_default()
        },
        Branch::query().filter(Branch::id.eq(visit.branch_id)).first(),
    );

    let visit_with_patient = visit_res?.ok_or_else(|| laravel::abort(404))?;
    let record = record_res?;
    let record_id = record.as_ref().map(|r| r.id);
    let branch_name = branch_res?.map(|b| b.name).unwrap_or_else(|| "Klinik".to_string());

    let branch_ids: Vec<_> = crate::actions::rbac::user_branches(user.id)
        .await?
        .into_iter()
        .map(|branch| branch.id)
        .collect();
    let (workspace, billing) = tokio::try_join!(
        get_examination_workspace(
            visit.company_id,
            visit.id,
            visit.patient_id,
            record_id,
            &branch_ids,
            visit.branch_id
        ),
        get_visit_billing_summary(&visit),
    )?;

    let edit_locked_reason = if record.as_ref().is_some_and(|r| r.status == "finalized") {
        finalized_visit_lock_reason(visit.id, &visit.status).await?
    } else if matches!(visit.status.as_str(), "completed" | "cancelled") {
        Some("Rekam medis terkunci karena kunjungan sudah selesai atau dibatalkan.".to_string())
    } else {
        None
    };
    let can_edit_finalized = edit_locked_reason.is_none();

    Ok(inertia::render(
        "clinical/Examine",
        props! {
            visit => visit_with_patient,
            record,
            can_edit_finalized,
            edit_locked_reason,
            branch_name,
            doctor_name => user.name,
            treatments,
            billing,
            products => workspace.products,
            allergies => workspace.allergies,
            existing_treatments => workspace.existing_treatments,
            existing_prescriptions => workspace.existing_prescriptions,
            photos => workspace.photos,
            addenda => workspace.addenda,
            patient_history => workspace.patient_history,
            patient_deposits => workspace.patient_deposits,
        },
    ))
}

fn validate_opt_f64_range(
    field: &str,
    raw: Option<&str>,
    min: f64,
    max: f64,
    msg: &str,
) -> laravel::Result<()> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    let valid = s.parse::<f64>().is_ok_and(|val| (min..=max).contains(&val));
    if !valid {
        match field {
            "temperature_c" => invalid!(temperature_c => msg),
            "weight_kg" => invalid!(weight_kg => msg),
            "height_cm" => invalid!(height_cm => msg),
            _ => return Err(laravel::abort_with(422, msg)),
        }
    }
    Ok(())
}

fn validate_blood_pressure(raw: Option<&str>) -> laravel::Result<()> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    let msg = "Format tekanan darah tidak valid (gunakan sistolik/diastolik, mis. 120/80).";
    let Some((sys_str, dia_str)) = s.split_once('/') else {
        invalid!(blood_pressure => msg);
    };
    let Ok(sys) = sys_str.trim().parse::<i32>() else {
        invalid!(blood_pressure => msg);
    };
    let Ok(dia) = dia_str.trim().parse::<i32>() else {
        invalid!(blood_pressure => msg);
    };
    if !(50..=260).contains(&sys) || !(30..=160).contains(&dia) || sys <= dia {
        invalid!(blood_pressure => msg);
    }
    Ok(())
}

pub(crate) fn validate_vital_signs(
    blood_pressure: Option<&str>,
    heart_rate: Option<i32>,
    temperature_c: Option<&str>,
    weight_kg: Option<&str>,
    height_cm: Option<&str>,
) -> laravel::Result<()> {
    if let Some(hr) = heart_rate
        && !(30..=220).contains(&hr)
    {
        invalid!(heart_rate => "Detak jantung (nadi) harus antara 30–220 bpm.");
    }
    validate_blood_pressure(blood_pressure)?;
    validate_opt_f64_range(
        "temperature_c",
        temperature_c,
        32.0,
        43.0,
        "Suhu tubuh harus antara 32.0–43.0 °C.",
    )?;
    validate_opt_f64_range(
        "weight_kg",
        weight_kg,
        1.0,
        350.0,
        "Berat badan harus antara 1.0–350.0 kg.",
    )?;
    validate_opt_f64_range(
        "height_cm",
        height_cm,
        30.0,
        250.0,
        "Tinggi badan harus antara 30.0–250.0 cm.",
    )?;
    Ok(())
}

fn validate_examination_input(input: &SaveExaminationInput) -> laravel::Result<()> {
    validate_vital_signs(
        input.blood_pressure.as_deref(),
        input.heart_rate,
        input.temperature_c.as_deref(),
        input.weight_kg.as_deref(),
        input.height_cm.as_deref(),
    )?;
    if let Some(raw_date) = input.follow_up_date.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let parsed = Date::from_str(raw_date)
            .map_err(|_| laravel::abort_with(422, "Format tanggal kontrol ulang tidak valid (YYYY-MM-DD)."))?;
        if parsed < clinic_date_now() {
            return Err(laravel::abort_with(
                422,
                "Tanggal kontrol ulang tidak boleh di masa lalu.",
            ));
        }
    }

    if input.treatments.iter().any(|t| t.qty < 0) || input.prescriptions.iter().any(|p| p.qty < 0) {
        return Err(laravel::abort_with(422, "Jumlah tindakan atau resep tidak boleh negatif."));
    }

    if input.finalize {
        let has_text = |opt: &Option<String>| opt.as_deref().is_some_and(|s| !s.trim().is_empty());
        let has_subjective = has_text(&input.chief_complaint) || has_text(&input.subjective);
        let has_objective = has_text(&input.objective);
        let has_assessment = has_text(&input.assessment_diagnosis) || has_text(&input.icd10_code);
        let has_plan = has_text(&input.plan);
        if !has_subjective || !has_objective || !has_assessment || !has_plan {
            return Err(laravel::abort_with(
                422,
                "Rekam medis tidak dapat difinalisasi: lengkapi SOAP (Keluhan/Subjektif, Objektif, Diagnosa/Asesmen, dan Rencana Terapi).",
            ));
        }

        for p in input.prescriptions.iter().filter(|p| p.qty > 0) {
            let has_name = !p.product_name.trim().is_empty();
            let has_dosage = !p.dosage_instruction.trim().is_empty();
            if p.is_compounded {
                if !has_name || !has_dosage || p.ingredients.is_empty() {
                    return Err(laravel::abort_with(
                        422,
                        "Resep racikan belum lengkap: pastikan nama racikan, aturan pakai, dan minimal 1 bahan terisi.",
                    ));
                }
            } else {
                let has_freq = p.frequency.as_deref().is_some_and(|s| !s.trim().is_empty());
                let has_route = p.route.as_deref().is_some_and(|s| !s.trim().is_empty());
                let has_duration = p.duration_days.unwrap_or(0) > 0;
                if !has_name || !has_dosage || !has_freq || !has_route || !has_duration {
                    return Err(laravel::abort_with(
                        422,
                        "Resep obat belum lengkap: pastikan setiap obat memiliki aturan pakai, frekuensi, rute, dan durasi hari (> 0) sebelum finalisasi.",
                    ));
                }
            }
        }
    }

    Ok(())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    visit: Visit,
    Valid(input): Valid<SaveExaminationInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "medical_records.create").await? {
        return Err(laravel::abort(403));
    }
    if input.finalize && !user_has_permission(user.id, "medical_records.finalize").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(404));
    }
    validate_examination_input(&input)?;

    let branch = Branch::query()
        .filter(Branch::id.eq(visit.branch_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let visit_id = visit.id;
    save_examination(ExaminationInput {
        visit,
        branch_code: branch.code,
        doctor_id: user.id,
        chief_complaint: input.chief_complaint,
        medical_history: input.medical_history,
        subjective: input.subjective,
        blood_pressure: input.blood_pressure,
        heart_rate: input.heart_rate,
        temperature_c: parse_opt_decimal(input.temperature_c.as_deref()),
        weight_kg: parse_opt_decimal(input.weight_kg.as_deref()),
        height_cm: parse_opt_decimal(input.height_cm.as_deref()),
        objective: input.objective,
        fitzpatrick_type: input.fitzpatrick_type,
        skin_type: input.skin_type,
        skin_problems: input.skin_problems,
        skin_condition: input.skin_condition,
        icd10_code: input.icd10_code,
        assessment_diagnosis: input.assessment_diagnosis,
        differential_diagnosis: input.differential_diagnosis,
        contraindications: input.contraindications,
        plan: input.plan,
        follow_up_date: parse_opt_date(input.follow_up_date.as_deref()),
        clinical_notes: input.clinical_notes,
        prescription_notes: input.prescription_notes,
        treatments: input
            .treatments
            .into_iter()
            .map(|t| TreatmentOrderLine {
                treatment_id: t.treatment_id,
                qty: t.qty,
                instructions: t.instructions,
            })
            .collect(),
        prescriptions: input
            .prescriptions
            .into_iter()
            .map(|p| PrescriptionLine {
                product_id: p.product_id,
                product_name: p.product_name,
                qty: p.qty,
                dosage_instruction: p.dosage_instruction,
                notes: p.notes,
                is_compounded: p.is_compounded,
                racikan_group: p.racikan_group,
                dosage_form: p.dosage_form,
                dose_per_unit: p.dose_per_unit,
                frequency: p.frequency,
                route: p.route,
                duration_days: p.duration_days,
                ingredients: p
                    .ingredients
                    .into_iter()
                    .map(|ing| PrescriptionIngredient {
                        product_id: ing.product_id,
                        name: ing.name,
                        strength: ing.strength,
                        qty: ing.qty,
                    })
                    .collect(),
            })
            .collect(),
        photos: input
            .photos
            .into_iter()
            .map(|ph| PhotoUploadLine {
                photo_type: ph.photo_type,
                body_area: ph.body_area,
                image_data: ph.image_data,
                caption: ph.caption,
            })
            .collect(),
        finalize: input.finalize,
    })
    .await?;

    Ok(Redirect::to(format!("/clinical/visits/{visit_id}")))
}

pub async fn store_photo(
    Authenticated(user): Authenticated<User>,
    visit: Visit,
    Valid(input): Valid<AddPhotoInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "medical_records.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(404));
    }
    add_medical_record_photo(
        visit.id,
        user.id,
        &input.photo_type,
        input.body_area,
        &input.image_data,
        input.caption,
    )
    .await?;

    Ok(Redirect::to(format!("/clinical/visits/{}", visit.id)))
}

pub async fn destroy_photo(
    Authenticated(user): Authenticated<User>,
    visit: Visit,
    Valid(input): Valid<DeletePhotoInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "medical_records.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(404));
    }
    delete_medical_record_photo(visit.id, input.photo_id).await?;
    Ok(Redirect::to(format!("/clinical/visits/{}", visit.id)))
}

pub async fn store_addendum(
    Authenticated(user): Authenticated<User>,
    visit: Visit,
    Valid(input): Valid<AddAddendumInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "medical_records.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(404));
    }
    if input.reason.trim().is_empty() || input.content.trim().is_empty() {
        return Err(laravel::abort(422));
    }
    add_medical_record_addendum(
        visit.id,
        user.id,
        input.reason.trim().to_string(),
        input.content.trim().to_string(),
    )
    .await?;

    Ok(Redirect::to(format!("/clinical/visits/{}", visit.id)))
}

pub async fn store_allergy(
    Authenticated(user): Authenticated<User>,
    visit: Visit,
    Valid(input): Valid<AddAllergyInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "medical_records.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(404));
    }

    add_patient_allergy(&visit, user.id, input.allergen, input.severity, input.reaction).await?;
    Ok(Redirect::back())
}

pub async fn destroy_allergy(
    Authenticated(user): Authenticated<User>,
    visit: Visit,
    Valid(input): Valid<DeleteAllergyInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "medical_records.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(404));
    }

    delete_patient_allergy(&visit, user.id, input.allergy_id).await?;
    Ok(Redirect::back())
}

/// Serves a clinical photo only to authorized clinical users of the visit's branch.
pub async fn photo(
    Authenticated(user): Authenticated<User>,
    Params(photo_id): Params<Uuid>,
) -> laravel::Result<laravel::http::Response> {
    if !user_has_permission(user.id, "medical_records.view").await? {
        return Err(laravel::abort(403));
    }

    let (content_type, bytes) = clinical_photo_for_view(photo_id, user.id).await?;
    Ok(bytes.into_response().with_headers([
        ("content-type", content_type),
        ("cache-control", "private, no-store"),
        ("x-content-type-options", "nosniff"),
    ]))
}

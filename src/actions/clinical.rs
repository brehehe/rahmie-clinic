use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::document_sequences::{next_document_number, next_document_number_in_tx};
use crate::actions::visits_queue::{default_poli_for_purpose, next_queue_number, poli_key};
use crate::events::clinical::{PrescriptionCreated, TreatmentOrdered, VisitAssigned};
use crate::models::{
    Branch, MedicalRecord, Patient, Prescription, Product, Treatment, TreatmentOrder, TreatmentOrderItem, Visit,
    VisitStatus,
};
use crate::support::business_date::{clinic_date, clinic_date_now, document_period};
use crate::support::document_number::DocumentType;

pub struct RegisterVisitInput {
    pub company_id: Uuid,
    pub branch: Branch,
    pub actor_id: Uuid,
    pub patient_id: Option<Uuid>,
    pub new_patient_name: Option<String>,
    pub new_patient_phone: Option<String>,
    pub new_patient_gender: Option<String>,
    pub purpose: String,
    pub poli_name: Option<String>,
    pub source: String,
    pub consultant_id: Option<Uuid>,
    pub appointment_id: Option<Uuid>,
}

pub async fn register_visit(input: RegisterVisitInput) -> laravel::Result<Visit> {
    let now = laravel::now();
    let branch_id = input.branch.id;
    let branch_code = input.branch.code.clone();
    let business_date = clinic_date(now.timestamp());
    let (period_year, period_month) = document_period(business_date);
    let poli_name = input
        .poli_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| default_poli_for_purpose(&input.purpose))
        .to_string();

    let (patient_code, visit_number) = (
        if input.patient_id.is_none() {
            Some(
                next_document_number(
                    input.company_id,
                    branch_id,
                    &branch_code,
                    DocumentType::PatientCode,
                    period_year,
                    period_month,
                )
                .await?,
            )
        } else {
            None
        },
        next_document_number(
            input.company_id,
            branch_id,
            &branch_code,
            DocumentType::Visit,
            period_year,
            period_month,
        )
        .await?,
    );

    let visit = db::transaction(async |tx| {
        let mut patient = if let Some(pid) = input.patient_id {
            Patient::query()
                .filter(Patient::id.eq(pid) & Patient::company_id.eq(input.company_id) & Patient::deleted_at.is_null())
                .first()
                .await?
                .ok_or_else(|| laravel::abort(404))?
        } else {
            let name = input
                .new_patient_name
                .clone()
                .unwrap_or_else(|| "Pasien Baru".to_string());
            create!(Patient {
                company_id: input.company_id,
                origin_branch_id: branch_id,
                patient_code: patient_code.unwrap_or_else(|| format!("PL-{branch_code}000001")),
                name,
                phone: input.new_patient_phone.clone(),
                gender: input.new_patient_gender.clone(),
                created_by: Some(input.actor_id),
            })
            .await?
        };

        let queue_key = poli_key(Some(&poli_name));
        let next_queue = next_queue_number(tx, branch_id, &queue_key, business_date).await?;

        let visit = create!(Visit {
            company_id: input.company_id,
            branch_id,
            patient_id: patient.id,
            appointment_id: input.appointment_id,
            visit_number,
            purpose: input.purpose.clone(),
            poli_name: Some(poli_name.clone()),
            source: input.source.clone(),
            consultant_id: input.consultant_id,
            queue_number: next_queue,
            status: VisitStatus::Waiting.as_str(),
            registered_by: Some(input.actor_id),
            checked_in_at: now.clone(),
            business_date: Some(business_date),
        })
        .await?;

        let total_visits = patient.total_visits + 1;
        update!(patient {
            last_visit_at: Some(now),
            total_visits,
        })
        .await?;

        Ok(visit)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(input.company_id),
        branch_id: Some(branch_id),
        actor_id: Some(input.actor_id),
        action: "visit.registered".to_string(),
        resource_type: "visit".to_string(),
        resource_id: Some(visit.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({
            "visit_number": visit.visit_number,
            "queue_number": visit.queue_number,
            "purpose": visit.purpose,
        })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    let event = VisitAssigned {
        branch_id,
        visit_id: visit.id,
        queue_number: visit.queue_number,
    };
    db::after_commit(async move || {
        let _ = event.dispatch().await;
        Ok(())
    })
    .await?;

    Ok(visit)
}

pub struct TreatmentOrderLine {
    pub treatment_id: Uuid,
    pub qty: i32,
    pub instructions: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionIngredient {
    pub product_id: Option<Uuid>,
    pub name: String,
    pub strength: Option<String>,
    pub qty: Option<String>,
}

pub struct PrescriptionLine {
    pub product_id: Option<Uuid>,
    pub product_name: String,
    pub qty: i32,
    pub dosage_instruction: String,
    pub notes: Option<String>,
    pub is_compounded: bool,
    pub racikan_group: Option<String>,
    pub dosage_form: Option<String>,
    pub dose_per_unit: Option<String>,
    pub frequency: Option<String>,
    pub route: Option<String>,
    pub duration_days: Option<i32>,
    pub ingredients: Vec<PrescriptionIngredient>,
}

pub struct PhotoUploadLine {
    pub photo_type: String,
    pub body_area: Option<String>,
    pub image_data: String,
    pub caption: Option<String>,
}

pub struct ExaminationInput {
    pub visit: Visit,
    pub branch_code: String,
    pub doctor_id: Uuid,
    pub chief_complaint: Option<String>,
    pub medical_history: Option<String>,
    pub subjective: Option<String>,
    pub blood_pressure: Option<String>,
    pub heart_rate: Option<i32>,
    pub temperature_c: Option<Decimal>,
    pub weight_kg: Option<Decimal>,
    pub height_cm: Option<Decimal>,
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
    pub follow_up_date: Option<laravel::time::civil::Date>,
    pub clinical_notes: Option<String>,
    pub prescription_notes: Option<String>,
    pub treatments: Vec<TreatmentOrderLine>,
    pub prescriptions: Vec<PrescriptionLine>,
    pub photos: Vec<PhotoUploadLine>,
    pub finalize: bool,
}

const MAX_CLINICAL_PHOTO_BYTES: usize = 8 * 1024 * 1024;

fn decode_clinical_image(image_data: &str) -> laravel::Result<(&'static str, Vec<u8>)> {
    let (mime, payload) = image_data
        .trim()
        .split_once(";base64,")
        .ok_or_else(|| laravel::abort(422))?;
    if payload.len() > MAX_CLINICAL_PHOTO_BYTES.div_ceil(3) * 4 {
        return Err(laravel::abort(422));
    }
    let bytes = STANDARD.decode(payload).map_err(|_| laravel::abort(422))?;
    if bytes.len() > MAX_CLINICAL_PHOTO_BYTES {
        return Err(laravel::abort(422));
    }
    let extension = match mime {
        "data:image/jpeg" | "data:image/jpg" if bytes.starts_with(&[0xff, 0xd8, 0xff]) => "jpg",
        "data:image/png" if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => "png",
        "data:image/webp" if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => "webp",
        _ => return Err(laravel::abort(422)),
    };
    Ok((extension, bytes))
}

pub(crate) fn clinical_photo_filename(stored: &str) -> Option<(&str, &'static str)> {
    let filename = stored
        .strip_prefix("clinical/")
        .or_else(|| stored.strip_prefix("/uploads/clinical/"))?;
    let (id, extension) = filename.split_once('.')?;
    Uuid::parse_str(id).ok()?;
    let content_type = match extension {
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        _ => return None,
    };
    Some((filename, content_type))
}

async fn remove_photo_file(disk: &laravel::storage::Disk, path: &str) {
    if let Err(error) = disk.delete(path).await {
        tracing::warn!(%error, "Failed to remove a clinical photo from private storage");
    }
}

pub struct InitialClinicalDraftInput {
    pub chief_complaint: Option<String>,
    pub medical_history: Option<String>,
    pub subjective: Option<String>,
    pub blood_pressure: Option<String>,
    pub heart_rate: Option<i32>,
    pub temperature_c: Option<Decimal>,
    pub weight_kg: Option<Decimal>,
    pub height_cm: Option<Decimal>,
    pub objective: Option<String>,
    pub icd10_code: Option<String>,
    pub assessment_diagnosis: Option<String>,
    pub plan: Option<String>,
    pub clinical_notes: Option<String>,
}

pub async fn create_initial_clinical_draft(
    visit: &Visit,
    actor_id: Uuid,
    input: InitialClinicalDraftInput,
) -> laravel::Result<MedicalRecord> {
    let doctor_id = visit.consultant_id.unwrap_or(actor_id);
    let record = create!(MedicalRecord {
        company_id: visit.company_id,
        branch_id: visit.branch_id,
        visit_id: visit.id,
        patient_id: visit.patient_id,
        doctor_id,
        chief_complaint: input.chief_complaint,
        medical_history: input.medical_history,
        subjective: input.subjective,
        blood_pressure: input.blood_pressure,
        heart_rate: input.heart_rate,
        temperature_c: input.temperature_c,
        weight_kg: input.weight_kg,
        height_cm: input.height_cm,
        objective: input.objective,
        fitzpatrick_type: None,
        skin_type: None,
        skin_problems: None,
        skin_condition: None,
        icd10_code: input.icd10_code,
        assessment_diagnosis: input.assessment_diagnosis,
        differential_diagnosis: None,
        contraindications: None,
        plan: input.plan,
        follow_up_date: None,
        clinical_notes: input.clinical_notes,
        status: "draft",
        finalized_at: None,
        finalized_by: None,
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(visit.company_id),
        branch_id: Some(visit.branch_id),
        actor_id: Some(actor_id),
        action: "medical_record.initial_draft_from_registration".to_string(),
        resource_type: "medical_record".to_string(),
        resource_id: Some(record.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "status": "draft", "visit_id": visit.id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(record)
}

pub async fn finalized_visit_lock_reason(visit_id: Uuid, visit_status: &str) -> laravel::Result<Option<String>> {
    if matches!(visit_status, "completed" | "cancelled") {
        return Ok(Some(
            "Rekam medis terkunci karena kunjungan sudah selesai atau dibatalkan.".to_string(),
        ));
    }

    let paid_invoice: Option<i32> = db::query!(
        "SELECT 1 FROM invoices
         WHERE visit_id = {visit_id}
           AND status <> 'voided'
           AND (paid_amount > 0 OR status IN ('partially_paid', 'paid', 'refunded', 'partially_refunded'))
         LIMIT 1"
    )
    .scalar()
    .await?;
    if paid_invoice.is_some() {
        return Ok(Some(
            "Rekam medis terkunci karena tagihan kunjungan sudah dibayar atau diproses.".to_string(),
        ));
    }

    let started_treatment: Option<i32> = db::query!(
        "SELECT 1 FROM treatment_orders tord
         LEFT JOIN treatment_order_items toi ON toi.treatment_order_id = tord.id
         WHERE tord.visit_id = {visit_id}
           AND (tord.status IN ('in_progress', 'completed') OR toi.status IN ('in_progress', 'completed'))
         LIMIT 1"
    )
    .scalar()
    .await?;
    if started_treatment.is_some() {
        return Ok(Some(
            "Rekam medis terkunci karena tindakan sudah mulai dikerjakan atau selesai.".to_string(),
        ));
    }

    let processed_pharmacy: Option<i32> = db::query!(
        "SELECT 1 FROM pharmacy_orders
         WHERE visit_id = {visit_id}
           AND handover_status IN ('ready_for_pickup', 'handed_over')
         LIMIT 1"
    )
    .scalar()
    .await?;
    let processed_rx: Option<i32> = db::query!(
        "SELECT 1 FROM prescriptions
         WHERE visit_id = {visit_id}
           AND status IN ('verified', 'dispensed')
         LIMIT 1"
    )
    .scalar()
    .await?;
    if processed_pharmacy.is_some() || processed_rx.is_some() {
        return Ok(Some(
            "Rekam medis terkunci karena resep sudah diproses atau diserahkan oleh apotek.".to_string(),
        ));
    }

    Ok(None)
}

pub async fn save_examination(input: ExaminationInput) -> laravel::Result<MedicalRecord> {
    Box::pin(save_examination_inner(input)).await
}

async fn save_examination_inner(input: ExaminationInput) -> laravel::Result<MedicalRecord> {
    let mut visit = input.visit;
    let branch_id = visit.branch_id;
    let company_id = visit.company_id;

    if matches!(visit.status.as_str(), "registered" | "waiting") {
        invalid!(visit => "Pasien belum dipanggil. Panggil pasien dari antrean terlebih dahulu sebelum memeriksa atau memfinalisasi.");
    }
    if matches!(visit.status.as_str(), "completed" | "cancelled") {
        invalid!(visit => "Kunjungan ini sudah selesai atau dibatalkan dan tidak dapat diperiksa.");
    }

    let mut requested_stock: std::collections::HashMap<Uuid, i32> = std::collections::HashMap::new();
    for line in input
        .prescriptions
        .iter()
        .filter(|line| line.qty > 0 && !line.product_name.trim().is_empty())
    {
        if let Some(pid) = line.product_id {
            *requested_stock.entry(pid).or_insert(0) += line.qty;
        }
        for ingredient in &line.ingredients {
            if let Some(pid) = ingredient.product_id {
                let qty_val = ingredient
                    .qty
                    .as_deref()
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .unwrap_or(1.0);
                let ing_qty = (qty_val.ceil() as i32).max(1);
                *requested_stock.entry(pid).or_insert(0) += ing_qty;
            }
        }
    }
    let product_ids: std::collections::HashSet<_> = requested_stock.keys().copied().collect();
    if !product_ids.is_empty() {
        let pid_list: Vec<_> = product_ids.iter().copied().collect();
        let found = Product::query()
            .filter(
                Product::id.is_in(pid_list.clone())
                    & Product::company_id.eq(company_id)
                    & Product::is_active.eq(true)
                    & Product::deleted_at.is_null(),
            )
            .get()
            .await?;
        if found.len() != product_ids.len() {
            invalid!(prescriptions => "Produk pada resep tidak ditemukan atau sudah tidak aktif.");
        }

        let available = crate::actions::pharmacy_pos::branch_available_stock(branch_id, &pid_list).await?;
        let name_by_id: std::collections::HashMap<Uuid, String> =
            found.into_iter().map(|p| (p.id, p.name)).collect();
        for (pid, wanted) in &requested_stock {
            let have = available.get(pid).copied().unwrap_or(0);
            if *wanted > have {
                let prod_name = name_by_id.get(pid).map(String::as_str).unwrap_or("Produk");
                invalid!(prescriptions => format!("Stok {prod_name} tidak mencukupi (tersedia {have}, diminta {wanted})."));
            }
        }
    }

    let photos = input
        .photos
        .iter()
        .filter(|photo| !photo.image_data.trim().is_empty())
        .map(|photo| Ok((photo, decode_clinical_image(&photo.image_data)?)))
        .collect::<laravel::Result<Vec<_>>>()?;
    let disk = laravel::storage::disk("local")?;
    let mut written_paths = Vec::with_capacity(photos.len());

    let visit_id = visit.id;
    let result = db::transaction(async |tx| {
        lock_visit(visit_id).await?;
        let existing = MedicalRecord::query()
            .filter(MedicalRecord::visit_id.eq(visit.id))
            .first()
            .await?;

        let legacy_draft = existing.as_ref().is_some_and(|record| record.status == "draft");
        let was_finalized = existing.as_ref().is_some_and(|record| record.status == "finalized");
        if was_finalized {
            if let Some(reason) = finalized_visit_lock_reason(visit_id, &visit.status).await? {
                return Err(laravel::abort_with(409, reason));
            }
        }
        let finalize_state = input.finalize || was_finalized;
        let record = if let Some(mut rec) = existing {
            let next_finalized_at = if was_finalized {
                rec.finalized_at.or_else(|| Some(laravel::now().into()))
            } else if finalize_state {
                Some(laravel::now().into())
            } else {
                None
            };
            let next_finalized_by = if was_finalized {
                rec.finalized_by.or(Some(input.doctor_id))
            } else if finalize_state {
                Some(input.doctor_id)
            } else {
                None
            };
            update!(rec {
                chief_complaint: input.chief_complaint.clone(),
                medical_history: input.medical_history.clone(),
                subjective: input.subjective.clone(),
                blood_pressure: input.blood_pressure.clone(),
                heart_rate: input.heart_rate,
                temperature_c: input.temperature_c.clone(),
                weight_kg: input.weight_kg.clone(),
                height_cm: input.height_cm.clone(),
                objective: input.objective.clone(),
                fitzpatrick_type: input.fitzpatrick_type.clone(),
                skin_type: input.skin_type.clone(),
                skin_problems: input.skin_problems.clone(),
                skin_condition: input.skin_condition.clone(),
                icd10_code: input.icd10_code.clone(),
                assessment_diagnosis: input.assessment_diagnosis.clone(),
                differential_diagnosis: input.differential_diagnosis.clone(),
                contraindications: input.contraindications.clone(),
                plan: input.plan.clone(),
                follow_up_date: input.follow_up_date,
                clinical_notes: input.clinical_notes.clone(),
                status: if finalize_state { "finalized" } else { "draft" },
                finalized_at: next_finalized_at,
                finalized_by: next_finalized_by,
            })
            .await?;
            rec
        } else {
            create!(MedicalRecord {
                company_id,
                branch_id,
                visit_id: visit.id,
                patient_id: visit.patient_id,
                doctor_id: input.doctor_id,
                chief_complaint: input.chief_complaint.clone(),
                medical_history: input.medical_history.clone(),
                subjective: input.subjective.clone(),
                blood_pressure: input.blood_pressure.clone(),
                heart_rate: input.heart_rate,
                temperature_c: input.temperature_c.clone(),
                weight_kg: input.weight_kg.clone(),
                height_cm: input.height_cm.clone(),
                objective: input.objective.clone(),
                fitzpatrick_type: input.fitzpatrick_type.clone(),
                skin_type: input.skin_type.clone(),
                skin_problems: input.skin_problems.clone(),
                skin_condition: input.skin_condition.clone(),
                icd10_code: input.icd10_code.clone(),
                assessment_diagnosis: input.assessment_diagnosis.clone(),
                differential_diagnosis: input.differential_diagnosis.clone(),
                contraindications: input.contraindications.clone(),
                plan: input.plan.clone(),
                follow_up_date: input.follow_up_date,
                clinical_notes: input.clinical_notes.clone(),
                status: if input.finalize { "finalized" } else { "draft" },
                finalized_at: if input.finalize { Some(laravel::now()) } else { None },
                finalized_by: if input.finalize { Some(input.doctor_id) } else { None },
            })
            .await?
        };

        let editable_order_statuses = if legacy_draft || was_finalized {
            vec!["draft", "ordered"]
        } else {
            vec!["draft"]
        };
        let existing_order = TreatmentOrder::query()
            .filter(TreatmentOrder::visit_id.eq(visit_id) & TreatmentOrder::status.is_in(editable_order_statuses))
            .order_by(TreatmentOrder::created_at.desc())
            .first()
            .await?;
        let mut order_id = None;
        if input.treatments.iter().any(|line| line.qty > 0) {
            let status = if finalize_state { "ordered" } else { "draft" };
            let order = if let Some(mut order) = existing_order {
                let oid = order.id;
                db::query!(
                    tx,
                    "DELETE FROM invoice_items
                     WHERE item_type = 'treatment'
                       AND source_id IN (SELECT id FROM treatment_order_items WHERE treatment_order_id = {oid})"
                )
                .update()
                .await?;
                db::query!(tx, "DELETE FROM treatment_order_items WHERE treatment_order_id = {oid}")
                    .update()
                    .await?;
                update!(order { status: status }).await?;
                order
            } else {
                let (trt_year, trt_month) = document_period(clinic_date_now());
                let next_trt_number = next_document_number_in_tx(
                    tx,
                    company_id,
                    branch_id,
                    &input.branch_code,
                    DocumentType::TreatmentOrder,
                    trt_year,
                    trt_month,
                )
                .await?;
                create!(TreatmentOrder {
                    branch_id,
                    visit_id: visit.id,
                    patient_id: visit.patient_id,
                    doctor_id: input.doctor_id,
                    order_number: next_trt_number,
                    status: status,
                })
                .await?
            };
            let target_order_id = order.id;
            order_id = finalize_state.then_some(target_order_id);

            for line in &input.treatments {
                if line.qty <= 0 {
                    continue;
                }
                let treatment = Treatment::query()
                    .filter(
                        Treatment::id.eq(line.treatment_id) & Treatment::company_id.eq(company_id)
                            & Treatment::is_active.eq(true) & Treatment::deleted_at.is_null()
                    )
                    .first()
                    .await?
                    .ok_or_else(|| laravel::abort(404))?;

                let qty_dec = Decimal::from(line.qty);
                let subtotal = treatment.base_price.clone() * qty_dec;

                create!(TreatmentOrderItem {
                    treatment_order_id: target_order_id,
                    treatment_id: treatment.id,
                    qty: line.qty,
                    unit_price_snapshot: treatment.base_price,
                    subtotal,
                    instructions: line.instructions.clone(),
                    status: status,
                })
                .await?;
            }
        } else if let Some(mut order) = existing_order {
            let oid = order.id;
            db::query!(
                tx,
                "DELETE FROM invoice_items
                 WHERE item_type = 'treatment'
                   AND source_id IN (SELECT id FROM treatment_order_items WHERE treatment_order_id = {oid})"
            )
            .update()
            .await?;
            update!(order { status: "cancelled" }).await?;
        }

        let mut rx_id = None;
        let editable_rx_statuses = if legacy_draft || was_finalized {
            vec!["draft", "submitted"]
        } else {
            vec!["draft"]
        };
        let existing_rx = Prescription::query()
            .filter(Prescription::visit_id.eq(visit_id) & Prescription::status.is_in(editable_rx_statuses))
            .order_by(Prescription::created_at.desc())
            .first()
            .await?;
        if input.prescriptions.iter().any(|line| line.qty > 0 && !line.product_name.trim().is_empty()) {
            let status = if finalize_state { "submitted" } else { "draft" };
            let target_rx_id = if let Some(mut rx) = existing_rx {
                let rid = rx.id;
                update!(rx { notes: input.prescription_notes.clone(), status: status, submitted_at: laravel::now() })
                    .await?;
                db::query!(tx, "DELETE FROM prescription_items WHERE prescription_id = {rid}")
                    .update()
                    .await?;
                rid
            } else {
                let (year, month) = document_period(clinic_date_now());
                let number = next_document_number_in_tx(
                    tx,
                    company_id,
                    branch_id,
                    &input.branch_code,
                    DocumentType::Prescription,
                    year,
                    month,
                )
                .await?;
                create!(Prescription {
                    branch_id,
                    visit_id: visit.id,
                    patient_id: visit.patient_id,
                    doctor_id: input.doctor_id,
                    prescription_number: number,
                    status: status,
                    notes: input.prescription_notes.clone(),
                    submitted_at: laravel::now(),
                })
                .await?
                .id
            };
            rx_id = finalize_state.then_some(target_rx_id);

            for line in &input.prescriptions {
                if line.qty <= 0 || line.product_name.trim().is_empty() {
                    continue;
                }
                let item_id = laravel::str::uuid7();
                let pname = line.product_name.trim().to_string();
                let dose_instr = line.dosage_instruction.trim().to_string();
                let pid = line.product_id;
                let qty = line.qty;
                let item_notes = line.notes.clone();
                let is_comp = line.is_compounded;
                let r_group = line.racikan_group.clone();
                let d_form = line.dosage_form.clone();
                let d_unit = line.dose_per_unit.clone();
                let freq = line.frequency.clone();
                let route = line.route.clone();
                let dur = line.duration_days;
                let ing_json = if line.ingredients.is_empty() {
                    None
                } else {
                    serde_json::to_string(&line.ingredients).ok()
                };

                db::query!(
                    tx,
                    "INSERT INTO prescription_items
                     (id, prescription_id, product_id, product_name_snapshot, qty, dosage_instruction, notes,
                      is_compounded, racikan_group, dosage_form, dose_per_unit, frequency, route, duration_days, ingredients_json)
                     VALUES ({item_id}, {target_rx_id}, {pid}, {pname}, {qty}, {dose_instr}, {item_notes},
                             {is_comp}, {r_group}, {d_form}, {d_unit}, {freq}, {route}, {dur}, {ing_json}::jsonb)"
                )
                .update()
                .await?;
            }
        } else if let Some(mut rx) = existing_rx {
            let rid = rx.id;
            db::query!(
                tx,
                "DELETE FROM invoice_items
                 WHERE item_type = 'pharmacy'
                   AND source_id IN (
                       SELECT poi.id FROM pharmacy_order_items poi
                       JOIN pharmacy_orders po ON po.id = poi.pharmacy_order_id
                       WHERE po.prescription_id = {rid} AND po.handover_status = 'waiting_payment'
                   )"
            )
            .update()
            .await?;
            db::query!(
                tx,
                "DELETE FROM pharmacy_order_items
                 WHERE pharmacy_order_id IN (
                     SELECT id FROM pharmacy_orders
                     WHERE prescription_id = {rid} AND handover_status = 'waiting_payment'
                 )"
            )
            .update()
            .await?;
            db::query!(
                tx,
                "UPDATE pharmacy_orders
                 SET handover_status = 'cancelled', subtotal = 0, discount_total = 0, grand_total = 0, updated_at = NOW()
                 WHERE prescription_id = {rid} AND handover_status = 'waiting_payment'"
            )
            .update()
            .await?;
            update!(rx { status: "cancelled" }).await?;
        }

        if let Some(prescription_id) = rx_id {
            let branch = Branch::query()
                .filter(Branch::id.eq(branch_id))
                .first()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            Box::pin(crate::actions::pharmacy_pos::sync_prescription_to_pharmacy_and_pos(
                &branch, visit_id, visit.patient_id, prescription_id, input.doctor_id,
            ))
            .await?;
        }

        if let Some(treatment_order_id) = order_id {
            let order = TreatmentOrder::find_or_fail(treatment_order_id).await?;
            Box::pin(crate::actions::pharmacy_pos::bill_treatment_order(
                &order,
                input.doctor_id,
                crate::actions::pharmacy_pos::TreatmentBillingPrice::CurrentPromotions,
            ))
            .await?;
        } else if was_finalized {
            if let Some(mut existing_inv) = crate::models::Invoice::query()
                .filter(
                    crate::models::Invoice::visit_id.eq(visit_id)
                        & crate::models::Invoice::branch_id.eq(branch_id)
                        & crate::models::Invoice::status.eq("issued"),
                )
                .first()
                .await?
            {
                Box::pin(crate::actions::pharmacy_pos::price_visit_invoice(&mut existing_inv, true)).await?;
            }
        }

        for (photo, (extension, bytes)) in photos {
            let photo_id = laravel::str::uuid7();
            let url = format!("clinical/{photo_id}.{extension}");
            written_paths.push(url.clone());
            disk.put(&url, bytes).await?;
            let ptype = photo.photo_type.trim().to_ascii_lowercase();
            let ptype = match ptype.as_str() {
                "after" | "progress" => ptype.as_str(),
                _ => "before",
            };
            let body_area = &photo.body_area;
            let caption = &photo.caption;
            let mr_id = record.id;
            let pid = visit.patient_id;
            let uid = input.doctor_id;
            db::query!(
                tx,
                "INSERT INTO medical_record_photos
                 (id, medical_record_id, patient_id, photo_type, body_area, image_url, caption, created_by)
                 VALUES ({photo_id}, {mr_id}, {pid}, {ptype}, {body_area}, {url}, {caption}, {uid})"
            )
            .update()
            .await?;
        }

        let next_visit_status = if finalize_state {
            VisitStatus::Examined.as_str()
        } else {
            VisitStatus::InExamination.as_str()
        };
        let assigned_consultant_id = visit.consultant_id.or(Some(input.doctor_id));
        update!(visit {
            status: next_visit_status,
            consultant_id: assigned_consultant_id,
        })
        .await?;

        Ok((record, order_id, rx_id, was_finalized))
    })
    .await;

    let (record, created_order_id, created_rx_id, was_finalized) = match result {
        Ok(result) => result,
        Err(error) => {
            for path in written_paths {
                remove_photo_file(&disk, &path).await;
            }
            return Err(error);
        }
    };

    let _ = record_audit_log(AuditEntry {
        company_id: Some(company_id),
        branch_id: Some(branch_id),
        actor_id: Some(input.doctor_id),
        action: if was_finalized {
            "medical_record.updated_before_payment".to_string()
        } else if input.finalize {
            "medical_record.finalized".to_string()
        } else {
            "medical_record.saved".to_string()
        },
        resource_type: "medical_record".to_string(),
        resource_id: Some(record.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "status": record.status, "visit_id": visit.id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    if let Some(treatment_order_id) = created_order_id {
        let _ = TreatmentOrdered {
            branch_id,
            visit_id: visit.id,
            treatment_order_id,
        }
        .dispatch()
        .await;
    }

    if let Some(prescription_id) = created_rx_id {
        let _ = PrescriptionCreated {
            branch_id,
            visit_id: visit.id,
            prescription_id,
        }
        .dispatch()
        .await;
    }

    let visit_id_for_sync = visit.id;
    db::query!(
        "UPDATE visit_planned_deposits vpd
         SET planned_qty = CASE
             WHEN d.remaining_qty > 0 THEN LEAST(matched.total_qty, d.remaining_qty)
             ELSE matched.total_qty
         END
         FROM deposits d,
         LATERAL (
             SELECT COALESCE((
                 SELECT SUM(toi.qty)::int4
                 FROM treatment_order_items toi
                 JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                 JOIN treatments t ON t.id = toi.treatment_id
                 WHERE tord.visit_id = {visit_id_for_sync}
                   AND tord.status <> 'cancelled'
                   AND LOWER(TRIM(t.name)) = LOWER(TRIM(d.label))
             ), 0) + COALESCE((
                 SELECT SUM(pi.qty)::int4
                 FROM prescription_items pi
                 JOIN prescriptions p ON p.id = pi.prescription_id
                 WHERE p.visit_id = {visit_id_for_sync}
                   AND p.status <> 'cancelled'
                   AND LOWER(TRIM(pi.product_name_snapshot)) = LOWER(TRIM(d.label))
             ), 0) AS total_qty
         ) matched
         WHERE vpd.visit_id = {visit_id_for_sync}
           AND vpd.deposit_id = d.id
           AND matched.total_qty > 0"
    )
    .update()
    .await?;

    Ok(record)
}

pub(crate) async fn lock_visit(visit_id: Uuid) -> laravel::Result<()> {
    db::query!("SELECT id FROM visits WHERE id = {visit_id} FOR UPDATE")
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(())
}

pub async fn add_medical_record_photo(
    visit_id: Uuid,
    doctor_id: Uuid,
    photo_type: &str,
    body_area: Option<String>,
    image_data: &str,
    caption: Option<String>,
) -> laravel::Result<()> {
    let (extension, bytes) = decode_clinical_image(image_data)?;
    let ptype = photo_type.trim().to_ascii_lowercase();
    let ptype = match ptype.as_str() {
        "before" | "progress" => ptype.as_str(),
        _ => "after",
    };
    let photo_id = laravel::str::uuid7();
    let url = format!("clinical/{photo_id}.{extension}");
    let disk = laravel::storage::disk("local")?;
    let mut file_started = false;
    let result = db::transaction(async |tx| {
        let (mr_id, patient_id) = lock_draft_photo_record(visit_id).await?;
        file_started = true;
        disk.put(&url, bytes).await?;
        db::query!(
            tx,
            "INSERT INTO medical_record_photos
             (id, medical_record_id, patient_id, photo_type, body_area, image_url, caption, created_by)
             VALUES ({photo_id}, {mr_id}, {patient_id}, {ptype}, {body_area}, {url}, {caption}, {doctor_id})"
        )
        .update()
        .await?;
        Ok(())
    })
    .await;

    if result.is_err() && file_started {
        remove_photo_file(&disk, &url).await;
    }
    result
}

pub async fn delete_medical_record_photo(visit_id: Uuid, photo_id: Uuid) -> laravel::Result<()> {
    let stored_path: Option<String> = db::transaction(async |tx| {
        let (mr_id, _) = lock_draft_photo_record(visit_id).await?;
        db::query!(
            tx,
            "DELETE FROM medical_record_photos
             WHERE id = {photo_id} AND medical_record_id = {mr_id}
             RETURNING image_url"
        )
        .scalar()
        .await
    })
    .await?;

    if let Some((filename, _)) = stored_path.as_deref().and_then(clinical_photo_filename) {
        let disk = laravel::storage::disk("local")?;
        remove_photo_file(&disk, &format!("clinical/{filename}")).await;
    }

    Ok(())
}

async fn lock_draft_photo_record(visit_id: Uuid) -> laravel::Result<(Uuid, Uuid)> {
    let row = db::query!(
        "SELECT mr.id, mr.patient_id, mr.status, v.status AS visit_status
         FROM medical_records mr
         JOIN visits v ON v.id = mr.visit_id
         WHERE mr.visit_id = {visit_id}
         FOR UPDATE"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;
    let mr_status: String = row.try_get("status")?;
    let visit_status: String = row.try_get("visit_status")?;
    if mr_status == "finalized" {
        if let Some(reason) = finalized_visit_lock_reason(visit_id, &visit_status).await? {
            return Err(laravel::abort_with(409, reason));
        }
    } else if mr_status != "draft" {
        return Err(laravel::abort(409));
    }
    Ok((row.try_get("id")?, row.try_get("patient_id")?))
}

pub async fn clinical_photo_for_view(
    photo_id: Uuid,
    user_id: Uuid,
) -> laravel::Result<(&'static str, laravel::storage::Bytes)> {
    let row = db::query!(
        "SELECT mr.branch_id, photo.image_url
         FROM medical_record_photos photo
         INNER JOIN medical_records mr ON mr.id = photo.medical_record_id
         WHERE photo.id = {photo_id}"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;

    crate::actions::rbac::require_branch_access(user_id, row.try_get("branch_id")?).await?;
    let stored: String = row.try_get("image_url")?;
    let (filename, content_type) = clinical_photo_filename(&stored).ok_or_else(|| laravel::abort(404))?;
    let bytes = laravel::storage::disk("local")?
        .get(&format!("clinical/{filename}"))
        .await
        .map_err(|_| laravel::abort(404))?;

    Ok((content_type, bytes))
}

pub async fn add_medical_record_addendum(
    visit_id: Uuid,
    doctor_id: Uuid,
    reason: String,
    content: String,
) -> laravel::Result<()> {
    let record = MedicalRecord::query()
        .filter(MedicalRecord::visit_id.eq(visit_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let id = laravel::str::uuid7();
    let mr_id = record.id;
    db::query!(
        "INSERT INTO medical_record_addenda (id, medical_record_id, doctor_id, reason, content, created_at)
         VALUES ({id}, {mr_id}, {doctor_id}, {reason}, {content}, NOW())"
    )
    .update()
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(record.company_id),
        branch_id: Some(record.branch_id),
        actor_id: Some(doctor_id),
        action: "medical_record.addendum_added".to_string(),
        resource_type: "medical_record".to_string(),
        resource_id: Some(record.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "addendum_id": id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(())
}

pub async fn add_patient_allergy(
    visit: &Visit,
    actor_id: Uuid,
    allergen: String,
    severity: String,
    reaction: Option<String>,
) -> laravel::Result<Uuid> {
    let clean_allergen = allergen.trim().to_string();
    if clean_allergen.is_empty() || clean_allergen.len() > 120 {
        return Err(laravel::abort_with(
            422,
            "Nama alergen wajib diisi (maksimal 120 karakter).",
        ));
    }
    let clean_severity = severity.trim().to_ascii_lowercase();
    if !matches!(clean_severity.as_str(), "mild" | "moderate" | "severe") {
        return Err(laravel::abort_with(
            422,
            "Tingkat alergi harus mild, moderate, atau severe.",
        ));
    }
    let clean_notes = reaction
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if clean_notes.as_ref().is_some_and(|n| n.len() > 500) {
        return Err(laravel::abort_with(
            422,
            "Catatan reaksi alergi maksimal 500 karakter.",
        ));
    }

    let id = laravel::str::uuid7();
    let pid = visit.patient_id;
    db::query!(
        "INSERT INTO patient_allergies (id, patient_id, allergen, severity, notes, recorded_by, created_at)
         VALUES ({id}, {pid}, {clean_allergen}, {clean_severity}, {clean_notes}, {actor_id}, NOW())"
    )
    .update()
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(visit.company_id),
        branch_id: Some(visit.branch_id),
        actor_id: Some(actor_id),
        action: "patient_allergy.added".to_string(),
        resource_type: "patient_allergy".to_string(),
        resource_id: Some(id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "patient_id": pid, "allergen": clean_allergen, "severity": clean_severity })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(id)
}

pub async fn delete_patient_allergy(visit: &Visit, actor_id: Uuid, allergy_id: Uuid) -> laravel::Result<()> {
    let pid = visit.patient_id;
    let deleted = db::query!(
        "DELETE FROM patient_allergies WHERE id = {allergy_id} AND patient_id = {pid}"
    )
    .update()
    .await?;
    if deleted == 0 {
        return Err(laravel::abort(404));
    }

    let _ = record_audit_log(AuditEntry {
        company_id: Some(visit.company_id),
        branch_id: Some(visit.branch_id),
        actor_id: Some(actor_id),
        action: "patient_allergy.removed".to_string(),
        resource_type: "patient_allergy".to_string(),
        resource_id: Some(allergy_id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "patient_id": pid })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(())
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllergyItem {
    pub id: String,
    pub allergen: String,
    pub severity: String,
    pub reaction: Option<String>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductOption {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub unit: String,
    pub selling_price: f64,
    pub available_stock: i32,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitTreatmentItem {
    pub id: String,
    pub treatment_id: String,
    pub treatment_name: String,
    pub qty: i32,
    pub unit_price: f64,
    pub subtotal: f64,
    pub instructions: Option<String>,
    pub status: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitPrescriptionItem {
    pub id: String,
    pub product_id: Option<String>,
    pub product_name: String,
    pub qty: i32,
    pub dosage_instruction: String,
    pub notes: Option<String>,
    pub prescription_number: String,
    pub prescription_status: String,
    pub prescription_notes: Option<String>,
    pub is_compounded: bool,
    pub racikan_group: Option<String>,
    pub dosage_form: Option<String>,
    pub dose_per_unit: Option<String>,
    pub frequency: Option<String>,
    pub route: Option<String>,
    pub duration_days: Option<i32>,
    pub ingredients: Vec<PrescriptionIngredient>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalPhotoItem {
    pub id: String,
    pub medical_record_id: String,
    pub photo_type: String,
    pub body_area: Option<String>,
    pub image_url: String,
    pub caption: Option<String>,
    pub taken_at: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddendumItem {
    pub id: String,
    pub doctor_name: String,
    pub reason: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientHistoryRecord {
    pub id: String,
    pub visit_id: String,
    pub visit_number: String,
    pub branch_name: String,
    pub doctor_name: String,
    pub visited_at: String,
    pub status: String,
    pub chief_complaint: Option<String>,
    pub icd10_code: Option<String>,
    pub assessment_diagnosis: Option<String>,
    pub skin_type: Option<String>,
    pub fitzpatrick_type: Option<String>,
    pub plan: Option<String>,
    pub treatments: Vec<String>,
    pub prescriptions: Vec<String>,
    pub photos: Vec<ClinicalPhotoItem>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientDepositSummary {
    pub id: String,
    pub label: String,
    pub service_type: String,
    pub balance: f64,
    pub remaining_qty: i32,
    pub planned_for_visit: bool,
    pub planned_qty: Option<i32>,
}

pub struct ExaminationWorkspaceData {
    pub allergies: Vec<AllergyItem>,
    pub products: Vec<ProductOption>,
    pub existing_treatments: Vec<VisitTreatmentItem>,
    pub existing_prescriptions: Vec<VisitPrescriptionItem>,
    pub photos: Vec<ClinicalPhotoItem>,
    pub addenda: Vec<AddendumItem>,
    pub patient_history: Vec<PatientHistoryRecord>,
    pub patient_deposits: Vec<PatientDepositSummary>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitBillingSummary {
    pub has_invoice: bool,
    pub invoice_total: f64,
    pub billed_treatment_total: f64,
    pub billed_prescription_total: f64,
    pub other_total: f64,
    pub unbilled_treatment_total: f64,
    pub unbilled_treatment_count: i64,
}

pub async fn get_visit_billing_summary(visit: &Visit) -> laravel::Result<VisitBillingSummary> {
    list_visit_billing_summaries(visit.company_id, Some(visit.branch_id), &[visit.id])
        .await?
        .remove(&visit.id)
        .ok_or_else(|| laravel::abort(404))
}

pub async fn list_visit_billing_summaries(
    company_id: Uuid,
    branch_id: Option<Uuid>,
    visit_ids: &[Uuid],
) -> laravel::Result<std::collections::HashMap<Uuid, VisitBillingSummary>> {
    if visit_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }

    db::query!(
        "WITH target_visits AS (
             SELECT id, branch_id FROM visits
             WHERE company_id = {company_id} AND ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
               AND id IN ({...visit_ids})
         ),
         visit_invoices AS (
             SELECT i.id, i.visit_id, i.status, i.grand_total
             FROM invoices i JOIN target_visits v ON v.id = i.visit_id AND v.branch_id = i.branch_id
             WHERE i.company_id = {company_id}
         ),
         active_invoices AS (
             SELECT id, visit_id, grand_total FROM visit_invoices
             WHERE status IN ('issued', 'partially_paid', 'paid')
         ),
         billed AS (
             SELECT ai.visit_id,
                    COALESCE(SUM(ii.line_total) FILTER (WHERE ii.item_type = 'treatment'), 0) AS treatments,
                    COALESCE(SUM(ii.line_total) FILTER (WHERE ii.item_type = 'pharmacy'), 0) AS prescriptions
             FROM invoice_items ii JOIN active_invoices ai ON ai.id = ii.invoice_id
             GROUP BY ai.visit_id
         ),
         totals AS (
             SELECT visit_id, SUM(grand_total) AS invoice_total
             FROM active_invoices GROUP BY visit_id
         ),
         pending AS (
             SELECT tord.visit_id, COUNT(*)::bigint AS item_count, SUM(toi.subtotal) AS amount
             FROM treatment_order_items toi
             JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
             JOIN target_visits v ON v.id = tord.visit_id AND v.branch_id = tord.branch_id
             WHERE tord.status NOT IN ('draft', 'cancelled') AND toi.status <> 'cancelled'
               AND NOT EXISTS (
                   SELECT 1 FROM invoice_items ii JOIN visit_invoices vi ON vi.id = ii.invoice_id
                   WHERE ii.item_type = 'treatment' AND ii.source_id = toi.id
                     AND vi.visit_id = tord.visit_id AND vi.status NOT IN ('draft', 'voided')
               )
             GROUP BY tord.visit_id
         )
         SELECT v.id AS visit_id, totals.visit_id IS NOT NULL AS has_invoice,
                COALESCE(totals.invoice_total, 0)::float8 AS invoice_total,
                COALESCE(billed.treatments, 0)::float8 AS billed_treatment_total,
                COALESCE(billed.prescriptions, 0)::float8 AS billed_prescription_total,
                (COALESCE(totals.invoice_total, 0) - COALESCE(billed.treatments, 0) -
                 COALESCE(billed.prescriptions, 0))::float8 AS other_total,
                COALESCE(pending.amount, 0)::float8 AS unbilled_treatment_total,
                COALESCE(pending.item_count, 0) AS unbilled_treatment_count
         FROM target_visits v
         LEFT JOIN totals ON totals.visit_id = v.id
         LEFT JOIN billed ON billed.visit_id = v.id
         LEFT JOIN pending ON pending.visit_id = v.id"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| {
        Ok((
            row.try_get("visit_id")?,
            VisitBillingSummary {
                has_invoice: row.try_get("has_invoice")?,
                invoice_total: row.try_get("invoice_total")?,
                billed_treatment_total: row.try_get("billed_treatment_total")?,
                billed_prescription_total: row.try_get("billed_prescription_total")?,
                other_total: row.try_get("other_total")?,
                unbilled_treatment_total: row.try_get("unbilled_treatment_total")?,
                unbilled_treatment_count: row.try_get("unbilled_treatment_count")?,
            },
        ))
    })
    .collect()
}

pub async fn get_examination_workspace(
    company_id: Uuid,
    visit_id: Uuid,
    patient_id: Uuid,
    medical_record_id: Option<Uuid>,
    branch_ids: &[Uuid],
    branch_id: Uuid,
) -> laravel::Result<ExaminationWorkspaceData> {
    let (allergy_rows, product_rows, trt_rows, rx_rows, photo_rows, addendum_rows, hist_rows, deposit_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT id::text AS id, allergen, severity, notes AS reaction
                 FROM patient_allergies WHERE patient_id = {patient_id} ORDER BY allergen ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name, COALESCE(p.unit, 'pcs') AS unit,
                        COALESCE(p.sell_price, 0)::float8 AS selling_price,
                        COALESCE(stock.available, 0)::int4 AS available_stock
                 FROM products p
                 LEFT JOIN (
                     SELECT ps.product_id, SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0)) AS available
                     FROM product_stocks ps JOIN warehouses w ON w.id = ps.warehouse_id
                     LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
                     WHERE w.branch_id = {branch_id} AND w.is_active AND w.deleted_at IS NULL
                       AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)
                     GROUP BY ps.product_id
                 ) stock ON stock.product_id = p.id
                 WHERE p.company_id = {company_id} AND p.is_active AND p.deleted_at IS NULL
                 ORDER BY p.name ASC LIMIT 500"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT toi.id::text AS id, toi.treatment_id::text AS treatment_id,
                        COALESCE(t.name, 'Tindakan') AS treatment_name,
                        toi.qty,
                        COALESCE(toi.unit_price_snapshot, 0)::float8 AS unit_price,
                        COALESCE(toi.subtotal, 0)::float8 AS subtotal,
                        toi.instructions, toi.status
                 FROM treatment_order_items toi
                 INNER JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                 LEFT JOIN treatments t ON t.id = toi.treatment_id
                 WHERE tord.visit_id = {visit_id} AND tord.status <> 'cancelled'
                 ORDER BY tord.created_at ASC, toi.id ASC"
            )
            .select()
            .await
        },
        async {
            db::query!(
                "SELECT pi.id::text AS id, pi.product_id::text AS product_id,
                        pi.product_name_snapshot AS product_name,
                        pi.qty, pi.dosage_instruction, pi.notes,
                        p.prescription_number, p.status AS prescription_status,
                        p.notes AS prescription_notes,
                        COALESCE(pi.is_compounded, FALSE) AS is_compounded,
                        pi.racikan_group, pi.dosage_form, pi.dose_per_unit,
                        pi.frequency, pi.route, pi.duration_days,
                        pi.ingredients_json::text AS ingredients_json
                 FROM prescription_items pi
                 INNER JOIN prescriptions p ON p.id = pi.prescription_id
                 WHERE p.visit_id = {visit_id} AND p.status <> 'cancelled'
                 ORDER BY p.created_at ASC, COALESCE(pi.is_compounded, FALSE) ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            if let Some(mr_id) = medical_record_id {
                db::query!(
                    "SELECT id::text AS id, medical_record_id::text AS medical_record_id,
                            photo_type, body_area, image_url, caption, taken_at::text AS taken_at
                     FROM medical_record_photos
                     WHERE medical_record_id = {mr_id}
                     ORDER BY taken_at ASC"
                )
                .select()
                .await
                .unwrap_or_default()
            } else {
                Vec::new()
            }
        },
        async {
            if let Some(mr_id) = medical_record_id {
                db::query!(
                    "SELECT a.id::text AS id, COALESCE(u.name, 'Dokter') AS doctor_name,
                            a.reason, a.content, a.created_at::text AS created_at
                     FROM medical_record_addenda a
                     LEFT JOIN users u ON u.id = a.doctor_id
                     WHERE a.medical_record_id = {mr_id}
                     ORDER BY a.created_at DESC"
                )
                .select()
                .await
                .unwrap_or_default()
            } else {
                Vec::new()
            }
        },
        async {
            if branch_ids.is_empty() {
                return Ok(Vec::new());
            }
            db::query!(
                "SELECT mr.id, mr.visit_id, v.visit_number,
                        COALESCE(b.name, '-') AS branch_name,
                        COALESCE(u.name, 'Dokter') AS doctor_name,
                        COALESCE(mr.finalized_at, mr.created_at, v.created_at)::text AS visited_at,
                        mr.status, mr.chief_complaint, mr.icd10_code, mr.assessment_diagnosis,
                        mr.skin_type, mr.fitzpatrick_type, mr.plan
                 FROM medical_records mr
                 INNER JOIN visits v ON v.id = mr.visit_id
                 LEFT JOIN branches b ON b.id = mr.branch_id
                 LEFT JOIN users u ON u.id = mr.doctor_id
                 WHERE mr.patient_id = {patient_id} AND mr.branch_id IN ({...branch_ids})
                 ORDER BY COALESCE(mr.created_at, v.created_at) DESC
                 LIMIT 25"
            )
            .select()
            .await
        },
        async {
            db::query!(
                "SELECT d.id::text AS id, d.label, d.service_type,
                        COALESCE(d.balance, 0)::float8 AS balance, d.remaining_qty,
                        (vpd.deposit_id IS NOT NULL) AS planned_for_visit,
                        vpd.planned_qty
                 FROM deposits d
                 LEFT JOIN visit_planned_deposits vpd
                   ON vpd.deposit_id = d.id AND vpd.visit_id = {visit_id}
                 WHERE d.company_id = {company_id} AND d.branch_id = {branch_id}
                   AND d.patient_id = {patient_id} AND d.balance > 0
                 ORDER BY (vpd.deposit_id IS NOT NULL) DESC, d.label ASC, d.id ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );
    let trt_rows = trt_rows?;
    let hist_rows = hist_rows?;

    let hist_mr_ids: Vec<Uuid> = hist_rows.iter().filter_map(|r| r.try_get::<Uuid>("id").ok()).collect();
    let hist_visit_ids: Vec<Uuid> = hist_rows
        .iter()
        .filter_map(|r| r.try_get::<Uuid>("visit_id").ok())
        .collect();

    let (hist_trt_rows, hist_rx_rows, hist_photo_rows) = tokio::join!(
        async {
            if hist_visit_ids.is_empty() {
                return Ok(Vec::new());
            }
            db::query!(
                "SELECT tord.visit_id::text AS visit_id,
                        COALESCE(t.name, 'Tindakan') AS name,
                        toi.qty
                 FROM treatment_order_items toi
                 INNER JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                 LEFT JOIN treatments t ON t.id = toi.treatment_id
                 WHERE tord.visit_id IN ({...hist_visit_ids}) AND tord.status <> 'cancelled'
                 ORDER BY tord.created_at ASC, toi.id ASC"
            )
            .select()
            .await
        },
        async {
            if hist_visit_ids.is_empty() {
                return Vec::new();
            }
            db::query!(
                "SELECT p.visit_id::text AS visit_id, pi.product_name_snapshot AS name,
                        pi.qty, pi.dosage_instruction
                 FROM prescription_items pi
                 INNER JOIN prescriptions p ON p.id = pi.prescription_id
                 WHERE p.visit_id IN ({...hist_visit_ids}) AND p.status <> 'cancelled'"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            if hist_mr_ids.is_empty() {
                return Vec::new();
            }
            db::query!(
                "SELECT id::text AS id, medical_record_id::text AS medical_record_id,
                        photo_type, body_area, image_url, caption, taken_at::text AS taken_at
                 FROM medical_record_photos
                 WHERE medical_record_id IN ({...hist_mr_ids})
                 ORDER BY taken_at ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let mut trt_by_visit: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for r in hist_trt_rows? {
        let vid: String = r.try_get("visit_id")?;
        let name: String = r.try_get("name")?;
        let qty: i32 = r.try_get("qty")?;
        trt_by_visit.entry(vid).or_default().push(format!("{name} ({qty}x)"));
    }

    let mut rx_by_visit: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for r in hist_rx_rows {
        let vid: String = r.try_get("visit_id").unwrap_or_default();
        let name: String = r.try_get("name").unwrap_or_default();
        let qty: i32 = r.try_get("qty").unwrap_or(1);
        let dose: String = r.try_get("dosage_instruction").unwrap_or_default();
        rx_by_visit
            .entry(vid)
            .or_default()
            .push(format!("{name} ({qty}x) — {dose}"));
    }

    let mut photos_by_mr: std::collections::HashMap<String, Vec<ClinicalPhotoItem>> = std::collections::HashMap::new();
    for r in hist_photo_rows {
        let mr_id: String = r.try_get("medical_record_id").unwrap_or_default();
        photos_by_mr.entry(mr_id.clone()).or_default().push(ClinicalPhotoItem {
            id: r.try_get("id").unwrap_or_default(),
            medical_record_id: mr_id,
            photo_type: r.try_get("photo_type").unwrap_or_default(),
            body_area: r.try_get::<Option<String>>("body_area").ok().flatten(),
            image_url: format!("/clinical/photos/{}", r.try_get::<String>("id").unwrap_or_default()),
            caption: r.try_get::<Option<String>>("caption").ok().flatten(),
            taken_at: r.try_get("taken_at").unwrap_or_default(),
        });
    }

    let patient_history: Vec<PatientHistoryRecord> = hist_rows
        .into_iter()
        .map(|r| {
            let mr_id = r.try_get::<Uuid>("id").map(|u| u.to_string()).unwrap_or_default();
            let vid = r.try_get::<Uuid>("visit_id").map(|u| u.to_string()).unwrap_or_default();
            PatientHistoryRecord {
                id: mr_id.clone(),
                visit_id: vid.clone(),
                visit_number: r.try_get("visit_number").unwrap_or_default(),
                branch_name: r.try_get("branch_name").unwrap_or_default(),
                doctor_name: r.try_get("doctor_name").unwrap_or_default(),
                visited_at: r.try_get("visited_at").unwrap_or_default(),
                status: r.try_get("status").unwrap_or_default(),
                chief_complaint: r.try_get::<Option<String>>("chief_complaint").ok().flatten(),
                icd10_code: r.try_get::<Option<String>>("icd10_code").ok().flatten(),
                assessment_diagnosis: r.try_get::<Option<String>>("assessment_diagnosis").ok().flatten(),
                skin_type: r.try_get::<Option<String>>("skin_type").ok().flatten(),
                fitzpatrick_type: r.try_get::<Option<String>>("fitzpatrick_type").ok().flatten(),
                plan: r.try_get::<Option<String>>("plan").ok().flatten(),
                treatments: trt_by_visit.remove(&vid).unwrap_or_default(),
                prescriptions: rx_by_visit.remove(&vid).unwrap_or_default(),
                photos: photos_by_mr.remove(&mr_id).unwrap_or_default(),
            }
        })
        .collect();

    Ok(ExaminationWorkspaceData {
        allergies: allergy_rows
            .into_iter()
            .map(|r| AllergyItem {
                id: r.try_get("id").unwrap_or_default(),
                allergen: r.try_get("allergen").unwrap_or_default(),
                severity: r.try_get("severity").unwrap_or_default(),
                reaction: r.try_get::<Option<String>>("reaction").ok().flatten(),
            })
            .collect(),
        products: product_rows
            .into_iter()
            .map(|r| ProductOption {
                id: r.try_get("id").unwrap_or_default(),
                sku: r.try_get("sku").unwrap_or_default(),
                name: r.try_get("name").unwrap_or_default(),
                unit: r.try_get("unit").unwrap_or_default(),
                selling_price: r.try_get("selling_price").unwrap_or(0.0),
                available_stock: r.try_get("available_stock").unwrap_or(0),
            })
            .collect(),
        existing_treatments: trt_rows
            .into_iter()
            .map(|r| -> laravel::Result<_> {
                Ok(VisitTreatmentItem {
                    id: r.try_get("id")?,
                    treatment_id: r.try_get("treatment_id")?,
                    treatment_name: r.try_get("treatment_name")?,
                    qty: r.try_get("qty")?,
                    unit_price: r.try_get("unit_price")?,
                    subtotal: r.try_get("subtotal")?,
                    instructions: r.try_get("instructions")?,
                    status: r.try_get("status")?,
                })
            })
            .collect::<laravel::Result<Vec<_>>>()?,
        existing_prescriptions: rx_rows
            .into_iter()
            .map(|r| {
                let ing_str: Option<String> = r.try_get("ingredients_json").ok().flatten();
                let ingredients: Vec<PrescriptionIngredient> = ing_str
                    .as_deref()
                    .and_then(|s| serde_json::from_str(s).ok())
                    .unwrap_or_default();
                VisitPrescriptionItem {
                    id: r.try_get("id").unwrap_or_default(),
                    product_id: r.try_get::<Option<String>>("product_id").ok().flatten(),
                    product_name: r.try_get("product_name").unwrap_or_default(),
                    qty: r.try_get("qty").unwrap_or(1),
                    dosage_instruction: r.try_get("dosage_instruction").unwrap_or_default(),
                    notes: r.try_get::<Option<String>>("notes").ok().flatten(),
                    prescription_number: r.try_get("prescription_number").unwrap_or_default(),
                    prescription_status: r.try_get("prescription_status").unwrap_or_default(),
                    prescription_notes: r.try_get::<Option<String>>("prescription_notes").ok().flatten(),
                    is_compounded: r.try_get("is_compounded").unwrap_or(false),
                    racikan_group: r.try_get::<Option<String>>("racikan_group").ok().flatten(),
                    dosage_form: r.try_get::<Option<String>>("dosage_form").ok().flatten(),
                    dose_per_unit: r.try_get::<Option<String>>("dose_per_unit").ok().flatten(),
                    frequency: r.try_get::<Option<String>>("frequency").ok().flatten(),
                    route: r.try_get::<Option<String>>("route").ok().flatten(),
                    duration_days: r.try_get::<Option<i32>>("duration_days").ok().flatten(),
                    ingredients,
                }
            })
            .collect(),
        photos: photo_rows
            .into_iter()
            .map(|r| ClinicalPhotoItem {
                id: r.try_get("id").unwrap_or_default(),
                medical_record_id: r.try_get("medical_record_id").unwrap_or_default(),
                photo_type: r.try_get("photo_type").unwrap_or_default(),
                body_area: r.try_get::<Option<String>>("body_area").ok().flatten(),
                image_url: format!("/clinical/photos/{}", r.try_get::<String>("id").unwrap_or_default()),
                caption: r.try_get::<Option<String>>("caption").ok().flatten(),
                taken_at: r.try_get("taken_at").unwrap_or_default(),
            })
            .collect(),
        addenda: addendum_rows
            .into_iter()
            .map(|r| AddendumItem {
                id: r.try_get("id").unwrap_or_default(),
                doctor_name: r.try_get("doctor_name").unwrap_or_default(),
                reason: r.try_get("reason").unwrap_or_default(),
                content: r.try_get("content").unwrap_or_default(),
                created_at: r.try_get("created_at").unwrap_or_default(),
            })
            .collect(),
        patient_history,
        patient_deposits: deposit_rows
            .into_iter()
            .map(|r| PatientDepositSummary {
                id: r.try_get("id").unwrap_or_default(),
                label: r.try_get("label").unwrap_or_default(),
                service_type: r.try_get("service_type").unwrap_or_default(),
                balance: r.try_get("balance").unwrap_or(0.0),
                remaining_qty: r.try_get("remaining_qty").unwrap_or(0),
                planned_for_visit: r.try_get("planned_for_visit").unwrap_or(false),
                planned_qty: r.try_get::<Option<i32>>("planned_qty").ok().flatten(),
            })
            .collect(),
    })
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalHistoryListItem {
    pub id: String,
    pub visit_id: String,
    pub visit_number: String,
    pub patient_name: String,
    pub patient_code: String,
    pub doctor_name: String,
    pub icd10_code: Option<String>,
    pub assessment_diagnosis: Option<String>,
    pub status: String,
    pub photo_count: i64,
    pub created_at: String,
}

pub async fn list_clinical_history(branch_id: Option<Uuid>, search: Option<&str>) -> Vec<ClinicalHistoryListItem> {
    let q = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let rows = if let Some(bid) = branch_id {
        db::query!(
            "WITH paged_mr AS (
                 SELECT mr.id, mr.visit_id, mr.patient_id, mr.doctor_id,
                        mr.icd10_code, mr.assessment_diagnosis, mr.status,
                        COALESCE(mr.finalized_at, mr.created_at)::text AS created_at
                 FROM medical_records mr
                 INNER JOIN patients p ON p.id = mr.patient_id
                 WHERE mr.branch_id = {bid}
                   AND ({q}::text IS NULL OR p.name ILIKE {q} OR p.patient_code ILIKE {q} OR mr.assessment_diagnosis ILIKE {q} OR mr.icd10_code ILIKE {q})
                 ORDER BY COALESCE(mr.finalized_at, mr.created_at) DESC
                 LIMIT 30
             ),
             photo_counts AS (
                 SELECT medical_record_id, COUNT(*)::bigint AS cnt
                 FROM medical_record_photos
                 WHERE medical_record_id IN (SELECT id FROM paged_mr)
                 GROUP BY medical_record_id
             )
             SELECT pm.id::text AS id, pm.visit_id::text AS visit_id,
                    COALESCE(v.visit_number, '-') AS visit_number,
                    COALESCE(p.name, '-') AS patient_name,
                    COALESCE(p.patient_code, '-') AS patient_code,
                    COALESCE(u.name, 'Dokter') AS doctor_name,
                    pm.icd10_code, pm.assessment_diagnosis, pm.status,
                    COALESCE(pc.cnt, 0)::bigint AS photo_count,
                    pm.created_at
             FROM paged_mr pm
             LEFT JOIN visits v ON v.id = pm.visit_id
             LEFT JOIN patients p ON p.id = pm.patient_id
             LEFT JOIN users u ON u.id = pm.doctor_id
             LEFT JOIN photo_counts pc ON pc.medical_record_id = pm.id
             ORDER BY pm.created_at DESC"
        )
        .select()
        .await
        .unwrap_or_default()
    } else {
        Vec::new()
    };

    rows.into_iter()
        .map(|r| ClinicalHistoryListItem {
            id: r.try_get("id").unwrap_or_default(),
            visit_id: r.try_get("visit_id").unwrap_or_default(),
            visit_number: r.try_get("visit_number").unwrap_or_default(),
            patient_name: r.try_get("patient_name").unwrap_or_default(),
            patient_code: r.try_get("patient_code").unwrap_or_default(),
            doctor_name: r.try_get("doctor_name").unwrap_or_default(),
            icd10_code: r.try_get::<Option<String>>("icd10_code").ok().flatten(),
            assessment_diagnosis: r.try_get::<Option<String>>("assessment_diagnosis").ok().flatten(),
            status: r.try_get("status").unwrap_or_default(),
            photo_count: r.try_get("photo_count").unwrap_or(0),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect()
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalPatientItem {
    pub id: String,
    pub patient_code: String,
    pub name: String,
    pub gender: Option<String>,
    pub phone: Option<String>,
    pub total_visits: i32,
    pub record_count: i64,
    pub latest_visit_id: Option<String>,
    pub last_visit_at: Option<String>,
}

pub async fn list_clinical_patients(branch_id: Option<Uuid>, search: Option<&str>) -> Vec<ClinicalPatientItem> {
    let q = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let Some(bid) = branch_id else {
        return Vec::new();
    };

    let rows = db::query!(
        "WITH paged_pat AS (
             SELECT p.id, p.patient_code, p.name, p.gender, p.phone,
                    p.total_visits, p.last_visit_at::text AS last_visit_at
             FROM patients p
             WHERE p.deleted_at IS NULL
               AND (p.origin_branch_id = {bid} OR EXISTS (
                   SELECT 1 FROM visits v WHERE v.patient_id = p.id AND v.branch_id = {bid}
               ))
               AND ({q}::text IS NULL OR p.name ILIKE {q} OR p.patient_code ILIKE {q} OR p.phone ILIKE {q})
             ORDER BY COALESCE(p.last_visit_at, p.created_at) DESC
             LIMIT 30
         ),
         mr_stats AS (
             SELECT mr.patient_id, COUNT(*)::bigint AS record_count
             FROM medical_records mr
             WHERE mr.branch_id = {bid} AND mr.patient_id IN (SELECT id FROM paged_pat)
             GROUP BY mr.patient_id
         ),
         latest_visits AS (
             SELECT DISTINCT ON (v.patient_id) v.patient_id, v.id::text AS visit_id
             FROM visits v
             WHERE v.branch_id = {bid} AND v.patient_id IN (SELECT id FROM paged_pat)
             ORDER BY v.patient_id, v.created_at DESC
         )
         SELECT pp.id::text AS id, pp.patient_code, pp.name, pp.gender, pp.phone,
                pp.total_visits,
                COALESCE(ms.record_count, 0)::bigint AS record_count,
                lv.visit_id AS latest_visit_id,
                pp.last_visit_at
         FROM paged_pat pp
         LEFT JOIN mr_stats ms ON ms.patient_id = pp.id
         LEFT JOIN latest_visits lv ON lv.patient_id = pp.id
         ORDER BY pp.last_visit_at DESC NULLS LAST, pp.name ASC"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|r| ClinicalPatientItem {
            id: r.try_get("id").unwrap_or_default(),
            patient_code: r.try_get("patient_code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            gender: r.try_get::<Option<String>>("gender").ok().flatten(),
            phone: r.try_get::<Option<String>>("phone").ok().flatten(),
            total_visits: r.try_get("total_visits").unwrap_or(0),
            record_count: r.try_get("record_count").unwrap_or(0),
            latest_visit_id: r.try_get::<Option<String>>("latest_visit_id").ok().flatten(),
            last_visit_at: r.try_get::<Option<String>>("last_visit_at").ok().flatten(),
        })
        .collect()
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalPrescriptionHistoryItem {
    pub id: String,
    pub visit_id: String,
    pub prescription_number: String,
    pub patient_name: String,
    pub patient_code: String,
    pub doctor_name: String,
    pub items_summary: String,
    pub status: String,
    pub submitted_at: String,
}

pub async fn list_clinical_prescriptions(
    branch_id: Option<Uuid>,
    search: Option<&str>,
) -> Vec<ClinicalPrescriptionHistoryItem> {
    let q = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let Some(bid) = branch_id else {
        return Vec::new();
    };

    let rows = db::query!(
        "WITH paged_rx AS (
             SELECT pr.id, pr.visit_id, pr.patient_id, pr.doctor_id,
                    pr.prescription_number, pr.status, pr.submitted_at::text AS submitted_at
             FROM prescriptions pr
             INNER JOIN patients p ON p.id = pr.patient_id
             WHERE pr.branch_id = {bid}
               AND ({q}::text IS NULL OR pr.prescription_number ILIKE {q} OR p.name ILIKE {q} OR p.patient_code ILIKE {q})
             ORDER BY pr.submitted_at DESC
             LIMIT 30
         ),
         item_agg AS (
             SELECT pi.prescription_id,
                    STRING_AGG(pi.product_name_snapshot || ' (' || pi.qty::text || 'x · ' || pi.dosage_instruction || ')', '; ') AS items_summary
             FROM prescription_items pi
             WHERE pi.prescription_id IN (SELECT id FROM paged_rx)
             GROUP BY pi.prescription_id
         )
         SELECT pr.id::text AS id, pr.visit_id::text AS visit_id,
                pr.prescription_number,
                COALESCE(p.name, '-') AS patient_name,
                COALESCE(p.patient_code, '-') AS patient_code,
                COALESCE(u.name, 'Dokter') AS doctor_name,
                COALESCE(ia.items_summary, '-') AS items_summary,
                pr.status, pr.submitted_at
         FROM paged_rx pr
         LEFT JOIN patients p ON p.id = pr.patient_id
         LEFT JOIN users u ON u.id = pr.doctor_id
         LEFT JOIN item_agg ia ON ia.prescription_id = pr.id
         ORDER BY pr.submitted_at DESC"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|r| ClinicalPrescriptionHistoryItem {
            id: r.try_get("id").unwrap_or_default(),
            visit_id: r.try_get("visit_id").unwrap_or_default(),
            prescription_number: r.try_get("prescription_number").unwrap_or_default(),
            patient_name: r.try_get("patient_name").unwrap_or_default(),
            patient_code: r.try_get("patient_code").unwrap_or_default(),
            doctor_name: r.try_get("doctor_name").unwrap_or_default(),
            items_summary: r.try_get("items_summary").unwrap_or_default(),
            status: r.try_get("status").unwrap_or_default(),
            submitted_at: r.try_get("submitted_at").unwrap_or_default(),
        })
        .collect()
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalFollowUpItem {
    pub id: String,
    pub visit_id: String,
    pub patient_name: String,
    pub patient_code: String,
    pub phone: Option<String>,
    pub doctor_name: String,
    pub icd10_code: Option<String>,
    pub assessment_diagnosis: Option<String>,
    pub follow_up_date: String,
}

pub async fn list_clinical_followups(branch_id: Option<Uuid>) -> Vec<ClinicalFollowUpItem> {
    let Some(bid) = branch_id else {
        return Vec::new();
    };

    let rows = db::query!(
        "SELECT mr.id::text AS id, mr.visit_id::text AS visit_id,
                COALESCE(p.name, '-') AS patient_name,
                COALESCE(p.patient_code, '-') AS patient_code,
                p.phone,
                COALESCE(u.name, 'Dokter') AS doctor_name,
                mr.icd10_code, mr.assessment_diagnosis,
                mr.follow_up_date::text AS follow_up_date
         FROM medical_records mr
         INNER JOIN patients p ON p.id = mr.patient_id
         LEFT JOIN users u ON u.id = mr.doctor_id
         WHERE mr.branch_id = {bid}
           AND mr.follow_up_date IS NOT NULL
         ORDER BY mr.follow_up_date ASC
         LIMIT 30"
    )
    .select()
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|r| ClinicalFollowUpItem {
            id: r.try_get("id").unwrap_or_default(),
            visit_id: r.try_get("visit_id").unwrap_or_default(),
            patient_name: r.try_get("patient_name").unwrap_or_default(),
            patient_code: r.try_get("patient_code").unwrap_or_default(),
            phone: r.try_get::<Option<String>>("phone").ok().flatten(),
            doctor_name: r.try_get("doctor_name").unwrap_or_default(),
            icd10_code: r.try_get::<Option<String>>("icd10_code").ok().flatten(),
            assessment_diagnosis: r.try_get::<Option<String>>("assessment_diagnosis").ok().flatten(),
            follow_up_date: r.try_get("follow_up_date").unwrap_or_default(),
        })
        .collect()
}

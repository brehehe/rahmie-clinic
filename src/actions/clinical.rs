use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::document_sequences::next_document_number;
use crate::actions::visits_queue::{next_queue_number, poli_key};
use crate::events::clinical::{PrescriptionCreated, TreatmentOrdered, VisitAssigned};
use crate::models::{
    Branch, MedicalRecord, Patient, Prescription, Treatment, TreatmentOrder, TreatmentOrderItem, Visit, VisitStatus,
};
use crate::support::business_date::{clinic_date_now, document_period};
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
    let business_date = clinic_date_now();
    let (period_year, period_month) = document_period(business_date);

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
        // UUIDv7 prefixes share the millisecond timestamp, so a short prefix collides when visits
        // are created in the same millisecond. The full hex keeps `visit_number` unique.
        format!(
            "VST-{}-{}",
            branch_code,
            laravel::str::uuid7().simple().to_string().to_uppercase()
        ),
    );

    let visit = db::transaction(async |tx| {
        let mut patient = if let Some(pid) = input.patient_id {
            Patient::query()
                .filter(Patient::id.eq(pid) & Patient::deleted_at.is_null())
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

        let queue_key = poli_key(input.poli_name.as_deref());
        let next_queue = next_queue_number(tx, branch_id, &queue_key, business_date).await?;

        let visit = create!(Visit {
            company_id: input.company_id,
            branch_id,
            patient_id: patient.id,
            appointment_id: input.appointment_id,
            visit_number,
            purpose: input.purpose.clone(),
            poli_name: input.poli_name.clone(),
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

    let _ = VisitAssigned {
        branch_id,
        visit_id: visit.id,
        queue_number: visit.queue_number,
    }
    .dispatch()
    .await;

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

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((input.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for &b in input.as_bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

async fn persist_clinical_image(image_data: &str) -> laravel::Result<String> {
    let trimmed = image_data.trim();
    if let Some(rest) = trimmed.strip_prefix("data:image/") {
        let (mime, b64) = rest.split_once(";base64,").ok_or_else(|| laravel::abort(422))?;
        let ext = match mime.to_ascii_lowercase().as_str() {
            "jpeg" | "jpg" => "jpg",
            "png" => "png",
            "webp" => "webp",
            _ => return Err(laravel::abort(422)),
        };
        let bytes = decode_base64(b64).ok_or_else(|| laravel::abort(422))?;
        if bytes.is_empty() || bytes.len() > 8 * 1024 * 1024 {
            return Err(laravel::abort(422));
        }
        // Clinical photos are private: keep them off the public directory and serve them
        // through the authorized `/clinical/photos/{id}` route.
        let rel_path = format!("clinical/{}.{ext}", laravel::str::uuid7());
        laravel::storage::disk("local")?
            .put(&rel_path, bytes)
            .await
            .map_err(|_| laravel::abort(500))?;
        return Ok(rel_path);
    }

    if trimmed.is_empty() {
        return Err(laravel::abort(422));
    }
    Ok(trimmed.to_string())
}

pub async fn save_examination(input: ExaminationInput) -> laravel::Result<MedicalRecord> {
    let mut visit = input.visit;
    let branch_id = visit.branch_id;
    let company_id = visit.company_id;

    let mut persisted_photos: Vec<(String, Option<String>, String, Option<String>)> =
        Vec::with_capacity(input.photos.len());
    for ph in &input.photos {
        if ph.image_data.trim().is_empty() {
            continue;
        }
        let ptype = match ph.photo_type.trim().to_ascii_lowercase().as_str() {
            "before" | "after" | "progress" => ph.photo_type.trim().to_ascii_lowercase(),
            _ => "before".to_string(),
        };
        let url = persist_clinical_image(&ph.image_data).await?;
        persisted_photos.push((ptype, ph.body_area.clone(), url, ph.caption.clone()));
    }

    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());
    let rx_number = if !input.prescriptions.is_empty() {
        Some(
            next_document_number(
                company_id,
                branch_id,
                &input.branch_code,
                DocumentType::Prescription,
                period_year,
                period_month,
            )
            .await?,
        )
    } else {
        None
    };

    let (record, created_order_id, created_rx_id) = db::transaction(async |tx| {
        let existing = MedicalRecord::query()
            .filter(MedicalRecord::visit_id.eq(visit.id))
            .first()
            .await?;

        let record = if let Some(mut rec) = existing {
            if rec.status == "finalized" {
                return Err(laravel::abort(409));
            }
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
                status: if input.finalize { "finalized" } else { "draft" },
                finalized_at: if input.finalize { Some(laravel::now()) } else { None },
                finalized_by: if input.finalize { Some(input.doctor_id) } else { None },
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

        let mut order_id = None;
        if !input.treatments.is_empty() {
            let existing_order = TreatmentOrder::query()
                .filter(TreatmentOrder::visit_id.eq(visit.id) & TreatmentOrder::status.eq("ordered"))
                .first()
                .await?;

            let target_order_id = if let Some(ord) = existing_order {
                let oid = ord.id;
                db::query!(tx, "DELETE FROM treatment_order_items WHERE treatment_order_id = {oid}")
                    .update()
                    .await?;
                oid
            } else {
                let order = create!(TreatmentOrder {
                    branch_id,
                    visit_id: visit.id,
                    patient_id: visit.patient_id,
                    doctor_id: input.doctor_id,
                    order_number: format!("TRT-{}", &laravel::str::uuid7().to_string()[..8].to_uppercase()),
                    status: "ordered",
                })
                .await?;
                order_id = Some(order.id);
                order.id
            };

            for line in &input.treatments {
                if line.qty <= 0 {
                    continue;
                }
                let treatment = Treatment::query()
                    .filter(Treatment::id.eq(line.treatment_id) & Treatment::deleted_at.is_null())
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
                    status: "ordered",
                })
                .await?;
            }
        }

        let mut rx_id = None;
        if let Some(rx_num) = rx_number {
            let existing_rx = Prescription::query()
                .filter(Prescription::visit_id.eq(visit.id) & Prescription::status.eq("submitted"))
                .first()
                .await?;

            let target_rx_id = if let Some(rx) = existing_rx {
                let rid = rx.id;
                let rx_notes = input.prescription_notes.clone();
                db::query!(tx, "UPDATE prescriptions SET notes = {rx_notes} WHERE id = {rid}")
                    .update()
                    .await?;
                db::query!(tx, "DELETE FROM prescription_items WHERE prescription_id = {rid}")
                    .update()
                    .await?;
                rx_id = Some(rid);
                rid
            } else {
                let rx = create!(Prescription {
                    branch_id,
                    visit_id: visit.id,
                    patient_id: visit.patient_id,
                    doctor_id: input.doctor_id,
                    prescription_number: rx_num,
                    status: "submitted",
                    notes: input.prescription_notes.clone(),
                    submitted_at: laravel::now(),
                })
                .await?;
                rx_id = Some(rx.id);
                rx.id
            };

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
        }

        for (ptype, body_area, url, caption) in &persisted_photos {
            let photo_id = laravel::str::uuid7();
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

        let next_visit_status = if input.finalize {
            VisitStatus::Examined.as_str()
        } else {
            VisitStatus::InExamination.as_str()
        };
        update!(visit {
            status: next_visit_status,
        })
        .await?;

        Ok((record, order_id, rx_id))
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(company_id),
        branch_id: Some(branch_id),
        actor_id: Some(input.doctor_id),
        action: if input.finalize {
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
        if input.finalize
            && let Some(branch) = Branch::query().filter(Branch::id.eq(branch_id)).first().await?
        {
            let _ = crate::actions::pharmacy_pos::sync_prescription_to_pharmacy_and_pos(
                &branch,
                visit.id,
                visit.patient_id,
                prescription_id,
                input.doctor_id,
            )
            .await;
        }
        let _ = PrescriptionCreated {
            branch_id,
            visit_id: visit.id,
            prescription_id,
        }
        .dispatch()
        .await;
    }

    Ok(record)
}

pub async fn add_medical_record_photo(
    visit_id: Uuid,
    doctor_id: Uuid,
    photo_type: &str,
    body_area: Option<String>,
    image_data: &str,
    caption: Option<String>,
) -> laravel::Result<()> {
    let record = MedicalRecord::query()
        .filter(MedicalRecord::visit_id.eq(visit_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let ptype = match photo_type.trim().to_ascii_lowercase().as_str() {
        "before" | "after" | "progress" => photo_type.trim().to_ascii_lowercase(),
        _ => "after".to_string(),
    };
    let url = persist_clinical_image(image_data).await?;
    let photo_id = laravel::str::uuid7();
    let mr_id = record.id;
    let pid = record.patient_id;

    db::query!(
        "INSERT INTO medical_record_photos
         (id, medical_record_id, patient_id, photo_type, body_area, image_url, caption, created_by)
         VALUES ({photo_id}, {mr_id}, {pid}, {ptype}, {body_area}, {url}, {caption}, {doctor_id})"
    )
    .update()
    .await?;

    Ok(())
}

pub async fn delete_medical_record_photo(visit_id: Uuid, photo_id: Uuid) -> laravel::Result<()> {
    let record = MedicalRecord::query()
        .filter(MedicalRecord::visit_id.eq(visit_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let mr_id = record.id;
    let stored_path: Option<String> = db::query!(
        "DELETE FROM medical_record_photos
         WHERE id = {photo_id} AND medical_record_id = {mr_id}
         RETURNING image_url"
    )
    .scalar()
    .await?;

    if let Some(path) = stored_path
        && path.starts_with("clinical/")
    {
        let _ = laravel::storage::disk("local")?.delete(&path).await;
    }

    Ok(())
}

/// Loads a photo for an authorized viewer. Legacy public uploads are moved into private storage
/// on first read, because the public directory is no longer served for clinical images.
pub async fn clinical_photo_for_view(photo_id: Uuid) -> laravel::Result<(Uuid, String, Vec<u8>)> {
    let row = db::query!(
        "SELECT mr.branch_id, photo.image_url
         FROM medical_record_photos photo
         INNER JOIN medical_records mr ON mr.id = photo.medical_record_id
         WHERE photo.id = {photo_id}
         LIMIT 1"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;

    let branch_id: Uuid = row.try_get("branch_id")?;
    let stored: String = row.try_get("image_url")?;

    let relative = if let Some(legacy) = stored.strip_prefix("/uploads/clinical/") {
        let private_path = format!("clinical/{legacy}");
        let legacy_bytes =
            laravel::storage::build(laravel::config::filesystems::LocalDisk::new("public/uploads/clinical"))?
                .get(legacy)
                .await
                .map_err(|_| laravel::abort(404))?;
        laravel::storage::disk("local")?
            .put(&private_path, legacy_bytes.clone())
            .await
            .map_err(|_| laravel::abort(500))?;
        db::query!("UPDATE medical_record_photos SET image_url = {private_path} WHERE id = {photo_id}")
            .update()
            .await?;
        private_path
    } else {
        stored
    };

    let bytes = laravel::storage::disk("local")?
        .get(&relative)
        .await
        .map_err(|_| laravel::abort(404))?;
    let content_type = match relative.rsplit('.').next() {
        Some("jpg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        _ => "application/octet-stream",
    };

    Ok((branch_id, content_type.to_string(), bytes.to_vec()))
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

pub struct ExaminationWorkspaceData {
    pub allergies: Vec<AllergyItem>,
    pub products: Vec<ProductOption>,
    pub existing_treatments: Vec<VisitTreatmentItem>,
    pub existing_prescriptions: Vec<VisitPrescriptionItem>,
    pub photos: Vec<ClinicalPhotoItem>,
    pub addenda: Vec<AddendumItem>,
    pub patient_history: Vec<PatientHistoryRecord>,
}

pub async fn get_examination_workspace(
    visit_id: Uuid,
    patient_id: Uuid,
    medical_record_id: Option<Uuid>,
) -> ExaminationWorkspaceData {
    let (allergy_rows, product_rows, trt_rows, rx_rows, photo_rows, addendum_rows, hist_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT id::text AS id, allergen, severity, reaction
                 FROM patient_allergies WHERE patient_id = {patient_id} ORDER BY allergen ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, sku, name, COALESCE(unit, 'pcs') AS unit,
                        COALESCE(sell_price, 0)::float8 AS selling_price
                 FROM products
                 WHERE is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC
                 LIMIT 500"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT toi.id::text AS id, toi.treatment_id::text AS treatment_id,
                        COALESCE(t.name, toi.treatment_name_snapshot, '-') AS treatment_name,
                        toi.qty,
                        COALESCE(toi.unit_price_snapshot, 0)::float8 AS unit_price,
                        COALESCE(toi.subtotal, 0)::float8 AS subtotal,
                        toi.instructions, toi.status
                 FROM treatment_order_items toi
                 INNER JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                 LEFT JOIN treatments t ON t.id = toi.treatment_id
                 WHERE tord.visit_id = {visit_id} AND tord.status <> 'cancelled'
                 ORDER BY tord.created_at ASC"
            )
            .select()
            .await
            .unwrap_or_default()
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
                 WHERE p.visit_id = {visit_id}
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
                 WHERE mr.patient_id = {patient_id}
                 ORDER BY COALESCE(mr.created_at, v.created_at) DESC
                 LIMIT 25"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let hist_mr_ids: Vec<Uuid> = hist_rows.iter().filter_map(|r| r.try_get::<Uuid>("id").ok()).collect();
    let hist_visit_ids: Vec<Uuid> = hist_rows
        .iter()
        .filter_map(|r| r.try_get::<Uuid>("visit_id").ok())
        .collect();

    let (hist_trt_rows, hist_rx_rows, hist_photo_rows) = tokio::join!(
        async {
            if hist_visit_ids.is_empty() {
                return Vec::new();
            }
            db::query!(
                "SELECT tord.visit_id::text AS visit_id,
                        COALESCE(t.name, toi.treatment_name_snapshot, '-') AS name,
                        toi.qty
                 FROM treatment_order_items toi
                 INNER JOIN treatment_orders tord ON tord.id = toi.treatment_order_id
                 LEFT JOIN treatments t ON t.id = toi.treatment_id
                 WHERE tord.visit_id IN ({...hist_visit_ids}) AND tord.status <> 'cancelled'"
            )
            .select()
            .await
            .unwrap_or_default()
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
                 WHERE p.visit_id IN ({...hist_visit_ids})"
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
    for r in hist_trt_rows {
        let vid: String = r.try_get("visit_id").unwrap_or_default();
        let name: String = r.try_get("name").unwrap_or_default();
        let qty: i32 = r.try_get("qty").unwrap_or(1);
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

    ExaminationWorkspaceData {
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
            })
            .collect(),
        existing_treatments: trt_rows
            .into_iter()
            .map(|r| VisitTreatmentItem {
                id: r.try_get("id").unwrap_or_default(),
                treatment_id: r.try_get("treatment_id").unwrap_or_default(),
                treatment_name: r.try_get("treatment_name").unwrap_or_default(),
                qty: r.try_get("qty").unwrap_or(1),
                unit_price: r.try_get("unit_price").unwrap_or(0.0),
                subtotal: r.try_get("subtotal").unwrap_or(0.0),
                instructions: r.try_get::<Option<String>>("instructions").ok().flatten(),
                status: r.try_get("status").unwrap_or_default(),
            })
            .collect(),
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
    }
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
             WHERE mr.patient_id IN (SELECT id FROM paged_pat)
             GROUP BY mr.patient_id
         ),
         latest_visits AS (
             SELECT DISTINCT ON (v.patient_id) v.patient_id, v.id::text AS visit_id
             FROM visits v
             WHERE v.patient_id IN (SELECT id FROM paged_pat)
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

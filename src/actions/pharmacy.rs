use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::models::{
    Branch, HandoverStatus, Invoice, InvoiceItem, InvoiceStatus, Patient, PharmacyOrder, PharmacyOrderItem, Product,
    User,
};
use crate::support::promotions::{
    active_member_discount_rules, active_promotion_rules, resolve_discount, resolve_member_discount,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyOrderRow {
    pub id: String,
    pub bill_number: String,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub sale_type: String,
    pub grand_total: f64,
    pub handover_status: String,
    pub can_edit: bool,
    pub recommended_by_name: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacySummary {
    pub waiting_payment: i64,
    pub ready_for_pickup: i64,
    pub handed_over: i64,
    pub total_amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductCatalogOption {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub unit: String,
    pub sell_price: f64,
    pub available_stock: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommenderOption {
    pub id: String,
    pub name: String,
    pub role_label: String,
}

pub struct PharmacyOrdersPageData {
    pub orders: Vec<PharmacyOrderRow>,
    pub summary: PharmacySummary,
    pub branch_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectSaleCatalogData {
    pub products: Vec<ProductCatalogOption>,
    pub patients: Vec<Patient>,
    pub recommenders: Vec<RecommenderOption>,
}

fn decimal_to_f64(val: impl std::fmt::Display) -> f64 {
    val.to_string().parse::<f64>().unwrap_or(0.0)
}

pub async fn list_pharmacy_orders_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    status_filter: Option<&str>,
    sale_type_filter: Option<&str>,
) -> laravel::Result<PharmacyOrdersPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let st_filter = status_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());
    let type_filter = sale_type_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (branch_name_res, order_rows, summary_row) = tokio::join!(
        async {
            if let Some(bid) = branch_id {
                Ok(Branch::query()
                    .filter(Branch::id.eq(bid) & Branch::deleted_at.is_null())
                    .first()
                    .await?
                    .map(|b| format!("{} — {}", b.code, b.name))
                    .unwrap_or_else(|| "Cabang Aktif".to_string()))
            } else {
                Ok::<_, laravel::Error>("Semua Cabang".to_string())
            }
        },
        async {
            db::query!(
                "SELECT po.id::text AS id, po.bill_number, po.customer_name, po.customer_phone,
                        po.sale_type, COALESCE(po.grand_total, 0)::float8 AS grand_total,
                        po.handover_status, rec.name AS recommended_by_name,
                        (po.handover_status = 'waiting_payment' AND NOT EXISTS (
                            SELECT 1 FROM pharmacy_order_items item
                            JOIN invoice_items line ON line.item_type = 'pharmacy' AND line.source_id = item.id
                            JOIN invoices bill ON bill.id = line.invoice_id
                            WHERE item.pharmacy_order_id = po.id AND (bill.status <> 'issued' OR bill.paid_amount > 0)
                        )) AS can_edit,
                        po.created_at::text AS created_at
                 FROM pharmacy_orders po
                 LEFT JOIN users rec ON rec.id = po.recommended_by_employee_id
                 WHERE ({branch_id}::uuid IS NULL OR po.branch_id = {branch_id})
                   AND (
                     {type_filter}::text IS NULL
                     OR ({type_filter} = 'direct' AND LOWER(po.sale_type) IN ('direct', 'direct_sale'))
                     OR LOWER(po.sale_type) = {type_filter}
                   )
                   AND ({st_filter}::text IS NULL OR LOWER(po.handover_status) = {st_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR po.bill_number ILIKE {search_pattern}
                     OR po.customer_name ILIKE {search_pattern}
                     OR COALESCE(po.customer_phone, '') ILIKE {search_pattern}
                   )
                 ORDER BY po.created_at DESC
                 LIMIT 80"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT
                    COUNT(*) FILTER (WHERE handover_status = 'waiting_payment')::bigint AS waiting_payment,
                    COUNT(*) FILTER (WHERE handover_status = 'ready_for_pickup')::bigint AS ready_for_pickup,
                    COUNT(*) FILTER (WHERE handover_status = 'handed_over')::bigint AS handed_over,
                    COALESCE(SUM(grand_total), 0)::float8 AS total_amount
                 FROM pharmacy_orders
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})
                   AND (
                     {type_filter}::text IS NULL
                     OR ({type_filter} = 'direct' AND LOWER(sale_type) IN ('direct', 'direct_sale'))
                     OR LOWER(sale_type) = {type_filter}
                   )"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
    );

    let branch_name = branch_name_res?;
    let orders: Vec<PharmacyOrderRow> = order_rows
        .into_iter()
        .map(|row| PharmacyOrderRow {
            id: row.try_get("id").unwrap_or_default(),
            bill_number: row.try_get("bill_number").unwrap_or_default(),
            customer_name: row.try_get("customer_name").unwrap_or_default(),
            customer_phone: row.try_get::<Option<String>>("customer_phone").ok().flatten(),
            sale_type: row.try_get("sale_type").unwrap_or_default(),
            grand_total: row.try_get("grand_total").unwrap_or(0.0),
            handover_status: row.try_get("handover_status").unwrap_or_default(),
            can_edit: row.try_get("can_edit").unwrap_or(false),
            recommended_by_name: row.try_get::<Option<String>>("recommended_by_name").ok().flatten(),
            created_at: row.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let (waiting_payment, ready_for_pickup, handed_over, total_amount) = match summary_row {
        Some(r) => (
            r.try_get("waiting_payment").unwrap_or(0),
            r.try_get("ready_for_pickup").unwrap_or(0),
            r.try_get("handed_over").unwrap_or(0),
            r.try_get("total_amount").unwrap_or(0.0),
        ),
        None => (0, 0, 0, 0.0),
    };

    Ok(PharmacyOrdersPageData {
        orders,
        summary: PharmacySummary {
            waiting_payment,
            ready_for_pickup,
            handed_over,
            total_amount,
        },
        branch_name,
    })
}

pub async fn list_sale_catalog(
    company_id: Uuid,
    branch_id: Uuid,
    include_prescription: bool,
) -> laravel::Result<DirectSaleCatalogData> {
    let (raw_products, patients, recommender_rows) = tokio::join!(
        async {
            let active =
                Product::company_id.eq(company_id) & Product::is_active.eq(true) & Product::deleted_at.is_null();
            let filter = if include_prescription {
                active
            } else {
                active & Product::requires_prescription.eq(false)
            };
            Product::query()
                .filter(filter)
                .order_by(Product::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
        },
        async {
            Patient::query()
                .filter(Patient::company_id.eq(company_id) & Patient::deleted_at.is_null())
                .order_by(Patient::name.asc())
                .limit(80)
                .get()
                .await
                .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT DISTINCT u.id::text AS id, u.name, r.name AS role_name
                 FROM users u
                 INNER JOIN user_roles ur ON ur.user_id = u.id
                 INNER JOIN roles r ON r.id = ur.role_id
                 WHERE u.company_id = {company_id} AND r.company_id = u.company_id AND u.is_active = TRUE
                   AND u.deleted_at IS NULL
                   AND r.code IN ('perawat', 'beauty_therapist', 'dokter', 'doctor', 'apoteker')
                 ORDER BY u.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let product_ids: Vec<Uuid> = raw_products.iter().map(|p| p.id).collect();
    let stock = crate::actions::pharmacy_pos::branch_available_stock(branch_id, &product_ids).await?;
    let products = raw_products
        .into_iter()
        .map(|p| ProductCatalogOption {
            id: p.id.to_string(),
            sku: p.sku,
            name: p.name,
            unit: p.unit,
            sell_price: decimal_to_f64(&p.sell_price),
            available_stock: stock.get(&p.id).copied().unwrap_or(0),
        })
        .collect();

    let recommenders = recommender_rows
        .into_iter()
        .map(|row| RecommenderOption {
            id: row.try_get("id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            role_label: row.try_get("role_name").unwrap_or_default(),
        })
        .collect();

    Ok(DirectSaleCatalogData {
        products,
        patients,
        recommenders,
    })
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompoundIngredientPlanLine {
    pub product_id: Uuid,
    pub name: String,
    pub qty: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompoundIngredientPlan {
    pub ingredients: Vec<CompoundIngredientPlanLine>,
    pub approved: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompoundPreparationDetails {
    pub dosage_form: String,
    pub dosage_instruction: String,
    pub notes: Option<String>,
}

pub struct CompoundPreparationChange {
    pub ingredients: Option<Vec<CompoundPreparationIngredient>>,
    pub details: Option<CompoundPreparationDetails>,
}

#[derive(Clone)]
pub struct CompoundPreparationIngredient {
    pub product_id: Uuid,
    pub qty: i32,
    pub strength: Option<String>,
}

pub(crate) async fn save_compound_ingredient_plan(
    tx: &mut db::AnyTransaction<'_>,
    source_id: Uuid,
    company_id: Uuid,
    substitutions: Vec<CompoundPreparationIngredient>,
) -> laravel::Result<()> {
    if substitutions.len() > 30 || substitutions.iter().any(|item| item.qty <= 0) {
        return Err(laravel::abort(422));
    }
    let plan = if substitutions.is_empty() {
        None
    } else {
        let ids: Vec<Uuid> = substitutions.iter().map(|item| item.product_id).collect();
        let products: HashMap<Uuid, String> = Product::query()
            .filter(
                Product::id.is_in(ids)
                    & Product::company_id.eq(company_id)
                    & Product::is_active.eq(true)
                    & Product::deleted_at.is_null(),
            )
            .get()
            .await?
            .into_iter()
            .map(|product| (product.id, product.name))
            .collect();
        let ingredients: Vec<_> = substitutions
            .into_iter()
            .map(|item| {
                let name = products
                    .get(&item.product_id)
                    .cloned()
                    .ok_or_else(|| laravel::abort(422))?;
                Ok(CompoundIngredientPlanLine {
                    product_id: item.product_id,
                    name,
                    qty: item.qty,
                    strength: item.strength,
                })
            })
            .collect::<laravel::Result<_>>()?;
        Some(serde_json::to_string(&ingredients).map_err(|error| laravel::Error::msg(error.to_string()))?)
    };
    db::query!(
        tx,
        "UPDATE pharmacy_order_items SET ingredient_plan = {plan}::jsonb,
                 ingredient_approved_by = NULL WHERE id = {source_id}
                   AND ingredient_plan IS DISTINCT FROM {plan}::jsonb"
    )
    .update()
    .await?;
    Ok(())
}

pub async fn confirm_prescription_billing(order: &PharmacyOrder, actor_id: Uuid) -> laravel::Result<()> {
    let order_id = order.id;
    let visit_id = order.visit_id.ok_or_else(|| laravel::abort(404))?;
    let updated = db::transaction(async |tx| {
        crate::actions::clinical::lock_visit(visit_id).await?;
        let eligible = db::query!(
            tx,
            "SELECT po.id FROM pharmacy_orders po WHERE po.id = {order_id}
               AND po.prescription_id IS NOT NULL AND po.handover_status = 'waiting_payment'
               AND EXISTS (
                   SELECT 1 FROM pharmacy_order_items poi JOIN invoice_items ii ON ii.source_id = poi.id AND ii.item_type = 'pharmacy'
                   JOIN invoices i ON i.id = ii.invoice_id
                   WHERE poi.pharmacy_order_id = po.id AND i.status = 'issued' AND i.paid_amount = 0
               ) FOR UPDATE"
        ).scalar::<Uuid>().await?;
        if eligible.is_none() { return Err(laravel::abort(409)); }
        db::query!(
            tx,
            "UPDATE pharmacy_order_items SET ingredient_approved_by = {actor_id}
             WHERE pharmacy_order_id = {order_id} AND ingredient_plan IS NOT NULL AND ingredient_approved_by IS NULL"
        ).update().await?;
        db::query!(
            tx,
            "UPDATE pharmacy_orders SET prescription_verified_by = {actor_id}
             WHERE id = {order_id} AND prescription_verified_by IS NULL"
        ).update().await?;
        Ok(true)
    }).await?;

    if updated {
        let _ = record_audit_log(AuditEntry {
            branch_id: Some(order.branch_id),
            actor_id: Some(actor_id),
            action: "pharmacy.prescription_billing.confirmed".into(),
            resource_type: "pharmacy_order".into(),
            resource_id: Some(order_id),
            company_id: None,
            request_id: None,
            before_data: None,
            after_data: None,
            ip_address: None,
            user_agent: None,
            reason: None,
        })
        .await;
    }
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyOrderItemDetail {
    pub id: String,
    pub product_id: String,
    pub product_name: String,
    pub qty: i32,
    pub unit_price: f64,
    pub subtotal: f64,
    pub available_stock: Option<i32>,
    pub ingredient_plan: Option<CompoundIngredientPlan>,
    pub preparation_details: Option<CompoundPreparationDetails>,
    pub prescription_item_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyInvoiceInfo {
    pub id: String,
    pub invoice_number: String,
    pub status: String,
    pub grand_total: f64,
    pub paid_amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyHandoverInfo {
    pub handed_over_by_name: String,
    pub received_by_name: String,
    pub handed_over_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyPrescriptionIngredient {
    pub product_id: Option<String>,
    pub name: String,
    pub strength: Option<String>,
    pub qty: Option<String>,
    pub available_stock: Option<i32>,
    pub catalog_price: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyPrescriptionDetail {
    pub id: String,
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
    pub ingredients: Vec<PharmacyPrescriptionIngredient>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyTreatmentDetail {
    pub id: String,
    pub treatment_name: String,
    pub qty: i32,
    pub unit_price: f64,
    pub subtotal: f64,
    pub status: String,
    pub billed: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyOrderDetailData {
    pub id: String,
    pub bill_number: String,
    pub sale_type: String,
    pub patient_id: Option<String>,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub recommended_by_employee_id: Option<String>,
    pub recommended_by_name: Option<String>,
    pub subtotal: f64,
    pub discount_total: f64,
    pub grand_total: f64,
    pub handover_status: String,
    pub created_at: String,
    pub can_edit: bool,
    pub can_handover: bool,
    pub prescription_confirmed: bool,
    pub items: Vec<PharmacyOrderItemDetail>,
    pub invoice: Option<PharmacyInvoiceInfo>,
    pub handover: Option<PharmacyHandoverInfo>,
    pub prescription_number: Option<String>,
    pub doctor_name: Option<String>,
    pub prescription_notes: Option<String>,
    pub prescription_items: Vec<PharmacyPrescriptionDetail>,
    pub visit_treatments: Vec<PharmacyTreatmentDetail>,
    pub visit_billing: Option<crate::actions::clinical::VisitBillingSummary>,
}

pub async fn get_pharmacy_order_detail(order_id: Uuid, branch_id: Uuid) -> laravel::Result<PharmacyOrderDetailData> {
    let order = PharmacyOrder::query()
        .filter(PharmacyOrder::id.eq(order_id) & PharmacyOrder::branch_id.eq(branch_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let oid = order.id;
    let rx_id = order.prescription_id;
    let visit_id = order.visit_id;
    let (order_items_res, recommended_by_name, handover_row, rx_header_row, rx_item_rows, treatment_rows) = tokio::join!(
        PharmacyOrderItem::query()
            .filter(PharmacyOrderItem::pharmacy_order_id.eq(oid))
            .get(),
        async {
            if let Some(emp_id) = order.recommended_by_employee_id {
                User::query()
                    .filter(User::id.eq(emp_id))
                    .first()
                    .await
                    .ok()
                    .flatten()
                    .map(|u| u.name)
            } else {
                None
            }
        },
        async {
            db::query!(
                "SELECT COALESCE(u.name, '-') AS handed_over_by_name,
                            COALESCE(h.received_by_name, '-') AS received_by_name,
                            h.handed_over_at::text AS handed_over_at
                     FROM handovers h
                     LEFT JOIN users u ON u.id = h.handed_over_by
                     WHERE h.pharmacy_order_id = {oid}
                     LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            if let Some(rid) = rx_id {
                db::query!(
                    "SELECT pr.prescription_number, pr.notes, COALESCE(u.name, '-') AS doctor_name
                         FROM prescriptions pr
                         LEFT JOIN users u ON u.id = pr.doctor_id
                         WHERE pr.id = {rid}
                         LIMIT 1"
                )
                .select()
                .await
                .ok()
                .and_then(|rows| rows.into_iter().next())
            } else {
                None
            }
        },
        async {
            if let Some(rid) = rx_id {
                db::query!(
                    "SELECT id::text AS id, product_name_snapshot, qty, dosage_instruction, notes,
                                is_compounded, racikan_group, dosage_form, dose_per_unit, frequency,
                                route, duration_days, ingredients_json::text AS ingredients_json
                         FROM prescription_items
                         WHERE prescription_id = {rid}
                         ORDER BY is_compounded ASC, racikan_group ASC NULLS LAST, id ASC"
                )
                .select()
                .await
                .unwrap_or_default()
            } else {
                Vec::new()
            }
        },
        async {
            if let Some(vid) = visit_id {
                db::query!(
                    "SELECT toi.id::text AS id, t.name AS treatment_name,
                                COALESCE(billed.qty, toi.qty) AS qty,
                                COALESCE(billed.unit_price, toi.unit_price_snapshot)::float8 AS unit_price,
                                COALESCE(billed.line_total, toi.subtotal, 0)::float8 AS subtotal,
                                toi.status, billed.qty IS NOT NULL AS billed
                         FROM treatment_orders tord
                         INNER JOIN treatment_order_items toi ON toi.treatment_order_id = tord.id
                         INNER JOIN treatments t ON t.id = toi.treatment_id
                         LEFT JOIN LATERAL (
                             SELECT ii.qty, ii.unit_price, ii.line_total
                             FROM invoice_items ii JOIN invoices i ON i.id = ii.invoice_id
                             WHERE ii.item_type = 'treatment' AND ii.source_id = toi.id
                               AND i.visit_id = tord.visit_id AND i.branch_id = tord.branch_id
                               AND i.status IN ('issued', 'partially_paid', 'paid')
                             ORDER BY i.created_at DESC, i.id DESC
                             LIMIT 1
                         ) billed ON TRUE
                         WHERE tord.visit_id = {vid} AND tord.branch_id = {branch_id}
                           AND tord.status NOT IN ('draft', 'cancelled') AND toi.status <> 'cancelled'
                         ORDER BY tord.created_at ASC, toi.id ASC"
                )
                .select()
                .await
            } else {
                Ok(Vec::new())
            }
        },
    );

    let order_items = order_items_res?;
    let item_ids: Vec<Uuid> = order_items.iter().map(|i| i.id).collect();
    let invoice_info = if !item_ids.is_empty() {
        db::query!(
            "SELECT inv.id::text AS id, inv.invoice_number, inv.status,
                    COALESCE(inv.grand_total, 0)::float8 AS grand_total,
                    COALESCE(inv.paid_amount, 0)::float8 AS paid_amount
             FROM invoice_items ii
             INNER JOIN invoices inv ON inv.id = ii.invoice_id
             WHERE ii.item_type = 'pharmacy' AND ii.source_id IN ({...item_ids})
             LIMIT 1"
        )
        .select()
        .await
        .ok()
        .and_then(|rows| rows.into_iter().next())
        .map(|row| PharmacyInvoiceInfo {
            id: row.try_get("id").unwrap_or_default(),
            invoice_number: row.try_get("invoice_number").unwrap_or_default(),
            status: row.try_get("status").unwrap_or_default(),
            grand_total: row.try_get("grand_total").unwrap_or(0.0),
            paid_amount: row.try_get("paid_amount").unwrap_or(0.0),
        })
    } else {
        None
    };

    let handover_info = handover_row.map(|row| PharmacyHandoverInfo {
        handed_over_by_name: row.try_get("handed_over_by_name").unwrap_or_else(|_| "-".to_string()),
        received_by_name: row.try_get("received_by_name").unwrap_or_else(|_| "-".to_string()),
        handed_over_at: row.try_get("handed_over_at").unwrap_or_default(),
    });

    let can_edit = order.handover_status == HandoverStatus::WaitingPayment.as_str()
        && invoice_info
            .as_ref()
            .is_none_or(|bill| bill.status == InvoiceStatus::Issued.as_str() && bill.paid_amount == 0.0);
    let can_handover = invoice_info
        .as_ref()
        .is_some_and(|bill| HandoverStatus::can_handover(&bill.status, &order.handover_status));

    let product_ids: Vec<Uuid> = order_items.iter().filter_map(|item| item.product_id).collect();
    let stock = crate::actions::pharmacy_pos::branch_available_stock(branch_id, &product_ids).await?;
    let prescription_confirmed =
        db::query!("SELECT prescription_verified_by IS NOT NULL FROM pharmacy_orders WHERE id = {oid}")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
    let plan_rows = db::query!(
        "SELECT id, prescription_item_id, ingredient_plan::text AS ingredients, ingredient_approved_by IS NOT NULL AS approved,
                preparation_details::text AS preparation_details
         FROM pharmacy_order_items WHERE pharmacy_order_id = {oid} AND product_id IS NULL"
    ).select().await?;
    let mut plans = HashMap::new();
    let mut preparation_details = HashMap::new();
    let mut prescription_links = HashMap::new();
    for row in plan_rows {
        let id: Uuid = row.try_get("id")?;
        if let Some(prescription_item) = row.try_get::<Option<Uuid>>("prescription_item_id")? {
            prescription_links.insert(id, prescription_item);
        }
        if let Some(ingredients) = row.try_get::<Option<String>>("ingredients")? {
            plans.insert(
                id,
                CompoundIngredientPlan {
                    ingredients: serde_json::from_str(&ingredients)
                        .map_err(|error| laravel::Error::msg(error.to_string()))?,
                    approved: row.try_get("approved")?,
                },
            );
        }
        if let Some(details) = row.try_get::<Option<String>>("preparation_details")? {
            preparation_details.insert(
                id,
                serde_json::from_str(&details).map_err(|error| laravel::Error::msg(error.to_string()))?,
            );
        }
    }
    let items = order_items
        .into_iter()
        .map(|item| PharmacyOrderItemDetail {
            id: item.id.to_string(),
            product_id: item.product_id.map(|id| id.to_string()).unwrap_or_default(),
            product_name: item.product_name_snapshot,
            qty: item.qty,
            unit_price: item.unit_price_snapshot.to_string().parse().unwrap_or(0.0),
            subtotal: item.subtotal.to_string().parse().unwrap_or(0.0),
            available_stock: item.product_id.map(|id| stock.get(&id).copied().unwrap_or(0)),
            ingredient_plan: plans.remove(&item.id),
            preparation_details: preparation_details.remove(&item.id),
            prescription_item_id: prescription_links.remove(&item.id),
        })
        .collect();

    let prescription_number = rx_header_row
        .as_ref()
        .and_then(|r| r.try_get::<String>("prescription_number").ok());
    let doctor_name = rx_header_row
        .as_ref()
        .and_then(|r| r.try_get::<String>("doctor_name").ok());
    let prescription_notes = rx_header_row
        .as_ref()
        .and_then(|r| r.try_get::<Option<String>>("notes").ok().flatten());

    let mut prescription_items: Vec<_> = rx_item_rows
        .into_iter()
        .map(|r| {
            let ing_str: Option<String> = r.try_get("ingredients_json").ok().flatten();
            let ingredients: Vec<PharmacyPrescriptionIngredient> = ing_str
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            PharmacyPrescriptionDetail {
                id: r.try_get("id").unwrap_or_default(),
                product_name: r.try_get("product_name_snapshot").unwrap_or_default(),
                qty: r.try_get("qty").unwrap_or(1),
                dosage_instruction: r.try_get("dosage_instruction").unwrap_or_default(),
                notes: r.try_get::<Option<String>>("notes").ok().flatten(),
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
        .collect();

    let ingredient_ids: Vec<Uuid> = prescription_items
        .iter()
        .flat_map(|item| &item.ingredients)
        .filter_map(|ingredient| ingredient.product_id.as_deref()?.parse().ok())
        .collect();
    if !ingredient_ids.is_empty() {
        let ingredient_stock = crate::actions::pharmacy_pos::branch_available_stock(branch_id, &ingredient_ids).await?;
        let ingredient_prices: HashMap<Uuid, f64> = Product::query()
            .filter(Product::id.is_in(ingredient_ids))
            .get()
            .await?
            .into_iter()
            .map(|product| (product.id, decimal_to_f64(&product.sell_price)))
            .collect();
        for ingredient in prescription_items.iter_mut().flat_map(|item| &mut item.ingredients) {
            if let Some(id) = ingredient.product_id.as_deref().and_then(|id| id.parse::<Uuid>().ok()) {
                ingredient.available_stock = Some(ingredient_stock.get(&id).copied().unwrap_or(0));
                ingredient.catalog_price = ingredient_prices.get(&id).copied();
            }
        }
    }

    let visit_treatments = treatment_rows?
        .into_iter()
        .map(|r| {
            Ok(PharmacyTreatmentDetail {
                id: r.try_get("id")?,
                treatment_name: r.try_get("treatment_name")?,
                qty: r.try_get("qty")?,
                unit_price: r.try_get("unit_price")?,
                subtotal: r.try_get("subtotal")?,
                status: r.try_get("status")?,
                billed: r.try_get("billed")?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    let visit_billing = if let Some(visit_id) = order.visit_id {
        let company_id = Branch::find_or_fail(branch_id).await?.company_id;
        crate::actions::clinical::list_visit_billing_summaries(company_id, Some(branch_id), &[visit_id])
            .await?
            .remove(&visit_id)
    } else {
        None
    };

    Ok(PharmacyOrderDetailData {
        id: order.id.to_string(),
        bill_number: order.bill_number,
        sale_type: order.sale_type,
        patient_id: order.patient_id.map(|id| id.to_string()),
        customer_name: order.customer_name,
        customer_phone: order.customer_phone,
        recommended_by_employee_id: order.recommended_by_employee_id.map(|id| id.to_string()),
        recommended_by_name,
        subtotal: order.subtotal.to_string().parse().unwrap_or(0.0),
        discount_total: order.discount_total.to_string().parse().unwrap_or(0.0),
        grand_total: order.grand_total.to_string().parse().unwrap_or(0.0),
        handover_status: order.handover_status,
        created_at: order.created_at.to_string(),
        can_edit,
        can_handover,
        prescription_confirmed,
        items,
        invoice: invoice_info,
        handover: handover_info,
        prescription_number,
        doctor_name,
        prescription_notes,
        prescription_items,
        visit_treatments,
        visit_billing,
    })
}

pub struct UpdatePharmacyOrderLine {
    pub product_id: Uuid,
    pub qty: i32,
    pub unit_price: Option<Decimal>,
    pub description: Option<String>,
    pub billing_note: Option<Option<String>>,
}

pub struct UpdatePharmacyOrderInput {
    pub order_id: Uuid,
    pub branch_id: Uuid,
    pub actor_id: Uuid,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub recommended_by_employee_id: Option<Uuid>,
    pub items: Vec<UpdatePharmacyOrderLine>,
}

pub async fn update_pharmacy_order(input: UpdatePharmacyOrderInput) -> laravel::Result<PharmacyOrder> {
    revise_pharmacy_order(input, None, true).await
}

pub async fn revise_pharmacy_order(
    input: UpdatePharmacyOrderInput,
    expected_invoice_id: Option<Uuid>,
    can_change_prescribed_products: bool,
) -> laravel::Result<PharmacyOrder> {
    let order_id = input.order_id;
    let customer_name = input.customer_name.trim().to_string();
    if customer_name.is_empty()
        || input
            .items
            .iter()
            .any(|item| item.qty <= 0 || item.description.as_ref().is_some_and(|name| name.chars().count() > 255))
    {
        return Err(laravel::abort(422));
    }

    let product_ids: Vec<Uuid> = input.items.iter().map(|i| i.product_id).collect();
    let products = if product_ids.is_empty() {
        Vec::new()
    } else {
        Product::query()
            .filter(Product::id.is_in(product_ids) & Product::is_active.eq(true) & Product::deleted_at.is_null())
            .get()
            .await?
    };
    let product_map: HashMap<Uuid, Product> = products.into_iter().map(|p| (p.id, p)).collect();

    for line in &input.items {
        if !product_map.contains_key(&line.product_id) {
            return Err(laravel::abort(422));
        }
    }

    // `pharmacy_orders` has no company column; the company comes from the branch that owns it.
    let company_id: Uuid = db::query!(
        "SELECT b.company_id FROM pharmacy_orders po
         INNER JOIN branches b ON b.id = po.branch_id
         WHERE po.id = {order_id} LIMIT 1"
    )
    .scalar()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    if product_map.values().any(|product| product.company_id != company_id) {
        return Err(laravel::abort(422));
    }

    let mut requested_by_product: HashMap<Uuid, i32> = HashMap::new();
    for line in &input.items {
        *requested_by_product.entry(line.product_id).or_insert(0) += line.qty;
    }
    for (pid, req_qty) in requested_by_product {
        let product = product_map.get(&pid).expect("validated product");
        let branch_id = input.branch_id;
        let available: i32 = db::query!(
            "SELECT COALESCE(SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0)), 0)::int4
             FROM product_stocks ps
             INNER JOIN warehouses w ON w.id = ps.warehouse_id
             LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
             WHERE ps.product_id = {pid}
               AND w.branch_id = {branch_id}
               AND w.is_active = TRUE
               AND w.deleted_at IS NULL
               AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)"
        )
        .scalar()
        .await?
        .unwrap_or(0);
        if req_qty > available {
            invalid!(
                items => format!(
                    "Stok tidak mencukupi untuk {}: diminta {req_qty} pcs, tersedia {available} pcs.",
                    product.name
                )
            );
        }
    }

    let promotions = active_promotion_rules(company_id).await?;

    let updated = db::transaction(async |tx| {
        let oid = input.order_id;
        let branch_id = input.branch_id;
        let visit_id: Option<Option<Uuid>> = db::query!(
            tx,
            "SELECT visit_id FROM pharmacy_orders WHERE id = {oid} AND branch_id = {branch_id}"
        )
        .scalar()
        .await?;
        let visit_id = visit_id.ok_or_else(|| laravel::abort(404))?;
        if let Some(visit_id) = visit_id {
            crate::actions::clinical::lock_visit(visit_id).await?;
        }

        let linked_invoice_id: Option<Uuid> = db::query!(
            tx,
            "SELECT i.id
             FROM invoices i
             WHERE EXISTS (
                 SELECT 1 FROM invoice_items ii
                 JOIN pharmacy_order_items poi ON ii.source_id = poi.id
                 WHERE ii.invoice_id = i.id AND ii.item_type = 'pharmacy' AND poi.pharmacy_order_id = {oid}
             )
             ORDER BY i.id LIMIT 1 FOR UPDATE"
        )
        .scalar()
        .await?;
        if let Some(expected) = expected_invoice_id
            && linked_invoice_id != Some(expected)
        {
            return Err(laravel::abort(404));
        }

        db::query!(tx, "SELECT id FROM pharmacy_orders WHERE id = {oid} FOR UPDATE")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let order = PharmacyOrder::query()
            .filter(PharmacyOrder::id.eq(oid) & PharmacyOrder::branch_id.eq(input.branch_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if order.handover_status != HandoverStatus::WaitingPayment.as_str() {
            return Err(laravel::abort_with(409, "Order tidak dapat diubah karena sudah dibayar atau diproses."));
        }

        if !can_change_prescribed_products {
            let mut allowed_qty: HashMap<Uuid, i64> = HashMap::new();
            let protected = db::query!(
                tx,
                "SELECT poi.product_id, SUM(poi.qty)::bigint AS qty
                 FROM pharmacy_order_items poi JOIN products p ON p.id = poi.product_id
                 WHERE poi.pharmacy_order_id = {oid} AND p.requires_prescription
                 GROUP BY poi.product_id"
            )
            .select()
            .await?;
            for row in protected {
                allowed_qty.insert(row.try_get::<Uuid>("product_id")?, row.try_get::<i64>("qty")?);
            }
            let mut prescribed_ids = std::collections::HashSet::new();
            let prescribed = db::query!(
                tx,
                "SELECT product_id, SUM(qty)::bigint AS qty FROM prescription_items
                 WHERE prescription_id = {order.prescription_id}::uuid AND product_id IS NOT NULL AND NOT is_compounded
                 GROUP BY product_id"
            )
            .select()
            .await?;
            for row in prescribed {
                let pid = row.try_get::<Uuid>("product_id")?;
                prescribed_ids.insert(pid);
                let qty = row.try_get::<i64>("qty")?;
                allowed_qty.insert(pid, qty);
            }
            let mut submitted = HashMap::new();
            for line in &input.items {
                if prescribed_ids.contains(&line.product_id)
                    || product_map
                        .get(&line.product_id)
                        .is_some_and(|product| product.requires_prescription)
                {
                    *submitted.entry(line.product_id).or_insert(0_i64) += i64::from(line.qty);
                }
            }
            if let Some((pid, qty)) = submitted
                .iter()
                .find(|(product_id, qty)| **qty > allowed_qty.get(product_id).copied().unwrap_or(0))
            {
                let max_qty = allowed_qty.get(pid).copied().unwrap_or(0);
                let prod_name = product_map
                    .get(pid)
                    .map(|p| p.name.as_str())
                    .unwrap_or("Produk resep");
                invalid!(
                    items => format!(
                        "Jumlah {prod_name} ({qty} pcs) tidak boleh melebihi resep dokter ({max_qty} pcs) tanpa persetujuan dokter."
                    )
                );
            }
        }

        let fixed = db::query!(
            tx,
            "SELECT COUNT(*)::bigint AS item_count,
                    COALESCE(SUM(COALESCE(ii.line_total, poi.subtotal)), 0) AS net,
                    COALESCE(SUM(ii.discount_amount), 0) AS discount
             FROM pharmacy_order_items poi
             LEFT JOIN invoice_items ii ON ii.item_type = 'pharmacy' AND ii.source_id = poi.id
                                       AND ii.invoice_id = {linked_invoice_id}::uuid
             WHERE poi.pharmacy_order_id = {oid} AND poi.product_id IS NULL"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::Error::msg("Missing pharmacy order totals"))?;
        if input.items.is_empty() && fixed.try_get::<i64>("item_count")? == 0 {
            return Err(laravel::abort(422));
        }
        let fixed_net: Decimal = fixed.try_get("net")?;
        let fixed_discount: Decimal = fixed.try_get("discount")?;

        if order.sale_type == "direct_sale" {
            for line in &input.items {
                if product_map
                    .get(&line.product_id)
                    .is_some_and(|p| p.requires_prescription)
                {
                    return Err(laravel::abort(422));
                }
            }
        }

        let mut linked_invoice = None;
        let mut billing_names = HashMap::new();
        let mut billing_notes = HashMap::new();
        if let Some(inv_id) = linked_invoice_id {
            let invoice = Invoice::query()
                .filter(Invoice::id.eq(inv_id) & Invoice::branch_id.eq(branch_id))
                .first()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            if invoice.status != InvoiceStatus::Issued.as_str() || invoice.paid_amount > Decimal::from(0) {
                return Err(laravel::abort(409));
            }

            let names = db::query!(
                tx,
                "SELECT poi.product_id,
                        CASE WHEN COUNT(DISTINCT ii.description) = 1 THEN MIN(ii.description) END AS description,
                        CASE WHEN COUNT(*) = 1 THEN MIN(ii.billing_note) END AS note
                 FROM invoice_items ii JOIN pharmacy_order_items poi ON poi.id = ii.source_id
                 WHERE ii.invoice_id = {inv_id} AND ii.item_type = 'pharmacy'
                   AND poi.pharmacy_order_id = {oid} AND poi.product_id IS NOT NULL
                 GROUP BY poi.product_id"
            )
            .select()
            .await?;
            for row in names {
                let product_id = row.try_get::<Uuid>("product_id")?;
                if let Some(description) = row.try_get::<Option<String>>("description")? {
                    billing_names.insert(product_id, description);
                }
                billing_notes.insert(product_id, row.try_get::<Option<String>>("note")?);
            }

            db::query!(
                tx,
                "DELETE FROM invoice_items
                 WHERE invoice_id = {inv_id} AND item_type = 'pharmacy'
                   AND source_id IN (
                       SELECT id FROM pharmacy_order_items WHERE pharmacy_order_id = {oid} AND product_id IS NOT NULL
                   )"
            )
            .update()
            .await?;
            linked_invoice = Some(invoice);
        }

        db::query!(
            tx,
            "DELETE FROM pharmacy_order_items WHERE pharmacy_order_id = {oid} AND product_id IS NOT NULL"
        )
        .update()
        .await?;

        let priced: Vec<_> = input
            .items
            .iter()
            .map(|line| {
                let product = product_map.get(&line.product_id).expect("validated product");
                let unit_price = line
                    .unit_price
                    .clone()
                    .filter(|price| price >= &Decimal::from(0))
                    .unwrap_or_else(|| product.sell_price.clone());
                let line_total = unit_price.clone() * Decimal::from(line.qty);
                (line, product, unit_price, line_total)
            })
            .collect();
        let product_subtotal: Decimal = priced.iter().map(|(_, _, _, total)| total.clone()).sum();
        let subtotal = product_subtotal + fixed_net + fixed_discount.clone();
        let member_rules = if order.visit_id.is_none() && order.prescription_id.is_none() {
            active_member_discount_rules(company_id, order.patient_id, &subtotal).await?
        } else {
            Vec::new()
        };
        let mut discount_total = fixed_discount;
        let mut has_member_discount = false;
        for (line, product, effective_price, line_total) in priced {
            let (mut discount, promotion) =
                resolve_discount(&promotions, "product", product.id, &line_total, &Decimal::from(0));
            let (promotion_item_id, member_discount_id, promotion_name) = if let Some((rule, amount)) =
                resolve_member_discount(&member_rules, "product", line.qty, &line_total, &discount)
            {
                discount = amount;
                has_member_discount = true;
                let (id, label) = rule.snapshot();
                (None, Some(id), Some(label))
            } else {
                (
                    promotion.as_ref().map(|p| p.promotion_item_id),
                    None,
                    promotion.map(|p| p.promotion_name),
                )
            };
            discount_total += discount.clone();
            let net_total = line_total - discount.clone();

            let order_item = create!(PharmacyOrderItem {
                pharmacy_order_id: order.id,
                product_id: Some(product.id),
                product_name_snapshot: product.name.clone(),
                qty: line.qty,
                unit_price_snapshot: effective_price.clone(),
                subtotal: net_total.clone(),
            })
            .await?;

            if let Some(inv_id) = linked_invoice_id {
                let invoice_item = create!(InvoiceItem {
                    invoice_id: inv_id,
                    item_type: "pharmacy",
                    source_id: order_item.id,
                    description: line
                        .description
                        .as_deref()
                        .map(str::trim)
                        .filter(|name| !name.is_empty())
                        .or_else(|| billing_names.get(&product.id).map(String::as_str))
                        .unwrap_or(&product.name)
                        .to_string(),
                    qty: line.qty,
                    unit_price: effective_price,
                    discount_amount: discount,
                    line_total: net_total,
                    promotion_item_id,
                    member_discount_id,
                    promotion_name,
                })
                .await?;
                let note = line
                    .billing_note
                    .as_ref()
                    .or_else(|| billing_notes.get(&product.id))
                    .and_then(Option::as_deref)
                    .map(str::trim)
                    .filter(|note| !note.is_empty());
                if let Some(note) = note {
                    db::query!(
                        tx,
                        "UPDATE invoice_items SET billing_note = {note} WHERE id = {invoice_item.id}"
                    )
                    .update()
                    .await?;
                }
            }
        }

        let grand_total = subtotal.clone() - discount_total.clone();
        if grand_total == Decimal::from(0) && has_member_discount {
            return Err(laravel::abort(422));
        }

        let (customer_name, clean_phone, rec_emp_id) = if expected_invoice_id.is_some() {
            (
                order.customer_name,
                order.customer_phone,
                order.recommended_by_employee_id,
            )
        } else {
            (
                customer_name,
                input.customer_phone.filter(|p| !p.trim().is_empty()),
                input.recommended_by_employee_id,
            )
        };
        let now = Timestamp::now();

        db::query!(
            tx,
            "UPDATE pharmacy_orders
             SET customer_name = {customer_name},
                 customer_phone = {clean_phone},
                 recommended_by_employee_id = {rec_emp_id},
                 subtotal = {subtotal},
                 prescription_verified_by = NULL,
                 discount_total = {discount_total},
                 grand_total = {grand_total},
                 updated_at = {now}
             WHERE id = {oid}"
        )
        .update()
        .await?;

        if let Some(invoice) = linked_invoice.as_mut().filter(|invoice| invoice.visit_id.is_some()) {
            Box::pin(crate::actions::pharmacy_pos::price_visit_invoice(invoice, true)).await?;
        } else if let Some(inv_id) = linked_invoice_id {
            db::query!(
                tx,
                "UPDATE invoices
                 SET subtotal = totals.net + totals.discount,
                     discount_total = totals.discount,
                     grand_total = totals.net + COALESCE(invoices.tax_total, 0),
                     updated_at = {now}
                 FROM (
                     SELECT COALESCE(SUM(line_total), 0) AS net, COALESCE(SUM(discount_amount), 0) AS discount
                     FROM invoice_items WHERE invoice_id = {inv_id}
                 ) totals
                 WHERE invoices.id = {inv_id}"
            )
            .update()
            .await?;
        }

        let reloaded = PharmacyOrder::query()
            .filter(PharmacyOrder::id.eq(oid))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        Ok(reloaded)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(input.branch_id),
        actor_id: Some(input.actor_id),
        action: "pharmacy_order.updated".to_string(),
        resource_type: "pharmacy_order".to_string(),
        resource_id: Some(updated.id),
        request_id: None,
        before_data: None,
        after_data: None,
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(updated)
}

use std::collections::HashMap;
use std::str::FromStr;

use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::models::{
    Branch, HandoverStatus, Invoice, InvoiceItem, InvoiceStatus, Patient, PharmacyOrder, PharmacyOrderItem, Product,
    User,
};
use crate::support::promotions::{active_promotion_rules, resolve_discount};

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
                        po.created_at::text AS created_at
                 FROM pharmacy_orders po
                 LEFT JOIN users rec ON rec.id = po.recommended_by_employee_id
                 WHERE ({branch_id}::uuid IS NULL OR po.branch_id = {branch_id})
                   AND ({type_filter}::text IS NULL OR LOWER(po.sale_type) = {type_filter})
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
                   AND ({type_filter}::text IS NULL OR LOWER(sale_type) = {type_filter})"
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

pub async fn list_direct_sale_catalog() -> laravel::Result<DirectSaleCatalogData> {
    let (raw_products, patients, recommender_rows) = tokio::join!(
        async {
            Product::query()
                .filter(
                    Product::is_active.eq(true)
                        & Product::requires_prescription.eq(false)
                        & Product::deleted_at.is_null(),
                )
                .order_by(Product::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
        },
        async {
            Patient::query()
                .filter(Patient::deleted_at.is_null())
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
                 WHERE u.is_active = TRUE
                   AND u.deleted_at IS NULL
                   AND r.code IN ('perawat', 'beauty_therapist', 'dokter', 'doctor', 'apoteker')
                 ORDER BY u.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let products = raw_products
        .into_iter()
        .map(|p| ProductCatalogOption {
            id: p.id.to_string(),
            sku: p.sku,
            name: p.name,
            unit: p.unit,
            sell_price: decimal_to_f64(&p.sell_price),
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PharmacyOrderItemDetail {
    pub id: String,
    pub product_id: String,
    pub product_name: String,
    pub qty: i32,
    pub unit_price: f64,
    pub subtotal: f64,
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
    pub subtotal: f64,
    pub status: String,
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
    pub items: Vec<PharmacyOrderItemDetail>,
    pub invoice: Option<PharmacyInvoiceInfo>,
    pub handover: Option<PharmacyHandoverInfo>,
    pub prescription_number: Option<String>,
    pub doctor_name: Option<String>,
    pub prescription_notes: Option<String>,
    pub prescription_items: Vec<PharmacyPrescriptionDetail>,
    pub visit_treatments: Vec<PharmacyTreatmentDetail>,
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
                    "SELECT toi.id::text AS id, t.name AS treatment_name, toi.qty,
                                COALESCE(toi.subtotal, 0)::float8 AS subtotal, toi.status
                         FROM treatment_orders tord
                         INNER JOIN treatment_order_items toi ON toi.treatment_order_id = tord.id
                         INNER JOIN treatments t ON t.id = toi.treatment_id
                         WHERE tord.visit_id = {vid}
                         ORDER BY tord.created_at ASC, toi.id ASC"
                )
                .select()
                .await
                .unwrap_or_default()
            } else {
                Vec::new()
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

    let can_edit = order.handover_status == HandoverStatus::WaitingPayment.as_str();
    let can_handover = order.handover_status == HandoverStatus::ReadyForPickup.as_str();

    let items = order_items
        .into_iter()
        .map(|item| PharmacyOrderItemDetail {
            id: item.id.to_string(),
            product_id: item.product_id.map(|id| id.to_string()).unwrap_or_default(),
            product_name: item.product_name_snapshot,
            qty: item.qty,
            unit_price: item.unit_price_snapshot.to_string().parse().unwrap_or(0.0),
            subtotal: item.subtotal.to_string().parse().unwrap_or(0.0),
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

    let prescription_items = rx_item_rows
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

    let visit_treatments = treatment_rows
        .into_iter()
        .map(|r| PharmacyTreatmentDetail {
            id: r.try_get("id").unwrap_or_default(),
            treatment_name: r.try_get("treatment_name").unwrap_or_default(),
            qty: r.try_get("qty").unwrap_or(1),
            subtotal: r.try_get("subtotal").unwrap_or(0.0),
            status: r.try_get("status").unwrap_or_default(),
        })
        .collect();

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
        items,
        invoice: invoice_info,
        handover: handover_info,
        prescription_number,
        doctor_name,
        prescription_notes,
        prescription_items,
        visit_treatments,
    })
}

pub struct UpdatePharmacyOrderLine {
    pub product_id: Uuid,
    pub qty: i32,
    pub unit_price: Option<Decimal>,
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
    let order_id = input.order_id;
    let customer_name = input.customer_name.trim().to_string();
    if customer_name.is_empty() || input.items.is_empty() || input.items.iter().any(|i| i.qty <= 0) {
        return Err(laravel::abort(422));
    }

    let product_ids: Vec<Uuid> = input.items.iter().map(|i| i.product_id).collect();
    let products = Product::query()
        .filter(Product::id.is_in(product_ids) & Product::is_active.eq(true) & Product::deleted_at.is_null())
        .get()
        .await?;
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
    let promotions = active_promotion_rules(company_id).await?;

    let updated = db::transaction(async |tx| {
        let oid = input.order_id;
        let _locked: Option<Uuid> = db::query!(tx, "SELECT id FROM pharmacy_orders WHERE id = {oid} FOR UPDATE")
            .scalar()
            .await?;

        let order = PharmacyOrder::query()
            .filter(PharmacyOrder::id.eq(oid) & PharmacyOrder::branch_id.eq(input.branch_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if order.handover_status != HandoverStatus::WaitingPayment.as_str() {
            return Err(laravel::abort(409));
        }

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

        let old_items = PharmacyOrderItem::query()
            .filter(PharmacyOrderItem::pharmacy_order_id.eq(order.id))
            .get()
            .await?;
        let old_item_ids: Vec<Uuid> = old_items.iter().map(|i| i.id).collect();

        let linked_invoice_id = if !old_item_ids.is_empty() {
            InvoiceItem::query()
                .filter(InvoiceItem::item_type.eq("pharmacy") & InvoiceItem::source_id.is_in(old_item_ids.clone()))
                .first()
                .await?
                .map(|ii| ii.invoice_id)
        } else {
            None
        };

        if let Some(inv_id) = linked_invoice_id
            && let Some(inv) = Invoice::query().filter(Invoice::id.eq(inv_id)).first().await?
            && inv.status == InvoiceStatus::Paid.as_str()
        {
            return Err(laravel::abort(409));
        }
        if let Some(inv_id) = linked_invoice_id {
            db::query!(
                tx,
                "DELETE FROM invoice_items WHERE invoice_id = {inv_id} AND item_type = 'pharmacy'"
            )
            .update()
            .await?;
        }

        db::query!(tx, "DELETE FROM pharmacy_order_items WHERE pharmacy_order_id = {oid}")
            .update()
            .await?;

        let mut subtotal = Decimal::from(0);
        let mut discount_total = Decimal::from(0);
        for line in &input.items {
            let product = product_map.get(&line.product_id).expect("validated product");
            let effective_price = line
                .unit_price
                .clone()
                .filter(|p| p >= &Decimal::from(0))
                .unwrap_or_else(|| product.sell_price.clone());
            let unit_price_num: f64 = effective_price.to_string().parse().unwrap_or(0.0);
            let line_total_num = unit_price_num * f64::from(line.qty);
            let line_total = Decimal::from_str(&format!("{line_total_num:.2}")).unwrap_or_else(|_| Decimal::from(0));
            let subtotal_num: f64 = subtotal.to_string().parse().unwrap_or(0.0);
            subtotal = Decimal::from_str(&format!("{:.2}", subtotal_num + line_total_num)).unwrap_or(subtotal);

            // Editing the order re-runs the promotion engine so the customer keeps the discount
            // they would have received at checkout, and loses it when the event has ended.
            let (discount, promotion) =
                resolve_discount(&promotions, "product", product.id, &line_total, &Decimal::from(0));
            let discount_num: f64 = discount.to_string().parse().unwrap_or(0.0);
            let discount_running: f64 = discount_total.to_string().parse().unwrap_or(0.0);
            discount_total = Decimal::from_str(&format!("{:.2}", discount_running + discount_num))
                .unwrap_or_else(|_| discount.clone());
            let net_total = line_total.clone() - discount.clone();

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
                create!(InvoiceItem {
                    invoice_id: inv_id,
                    item_type: "pharmacy",
                    source_id: order_item.id,
                    description: product.name.clone(),
                    qty: line.qty,
                    unit_price: effective_price,
                    discount_amount: discount,
                    line_total: net_total,
                    promotion_item_id: promotion.as_ref().map(|p| p.promotion_item_id),
                    promotion_name: promotion.map(|p| p.promotion_name),
                })
                .await?;
            }
        }

        let sub_f: f64 = subtotal.to_string().parse().unwrap_or(0.0);
        let disc_f: f64 = discount_total.to_string().parse().unwrap_or(0.0);
        let grand_total =
            Decimal::from_str(&format!("{:.2}", (sub_f - disc_f).max(0.0))).unwrap_or_else(|_| subtotal.clone());

        let clean_phone = input.customer_phone.filter(|p| !p.trim().is_empty());
        let rec_emp_id = input.recommended_by_employee_id;
        let now = Timestamp::now();

        db::query!(
            tx,
            "UPDATE pharmacy_orders
             SET customer_name = {customer_name},
                 customer_phone = {clean_phone},
                 recommended_by_employee_id = {rec_emp_id},
                 subtotal = {subtotal},
                 discount_total = {discount_total},
                 grand_total = {grand_total},
                 updated_at = {now}
             WHERE id = {oid}"
        )
        .update()
        .await?;

        if let Some(inv_id) = linked_invoice_id {
            db::query!(
                tx,
                "UPDATE invoices
                 SET subtotal = {subtotal},
                     discount_total = {discount_total},
                     grand_total = {grand_total},
                     updated_at = {now}
                 WHERE id = {inv_id}"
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

use std::str::FromStr;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::document_sequences::next_document_number;
use crate::models::{
    OpnameStatus, Product, ProductBatch, ProductStock, StockMovement, StockOpname, StockOpnameItem, StockTransfer,
    StockTransferItem, Supplier, TransferStatus, Warehouse,
};
use crate::support::business_date::{clinic_date_now, document_period};
use crate::support::document_number::DocumentType;

pub async fn dispatch_stock_transfer(transfer_id: Uuid, actor_id: Uuid) -> laravel::Result<StockTransfer> {
    let transfer = db::transaction(async |tx| {
        let mut transfer = StockTransfer::query()
            .filter(StockTransfer::id.eq(transfer_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        // Dispatch requires approval first.
        if transfer.status != TransferStatus::Approved.as_str() {
            return Err(laravel::abort(409));
        }

        let items = StockTransferItem::query()
            .filter(StockTransferItem::stock_transfer_id.eq(transfer.id))
            .get()
            .await?;

        for item in items {
            let src_wh = transfer.source_warehouse_id;
            let prod_id = item.product_id;

            let _locked: Option<Uuid> = db::query!(
                tx,
                "SELECT id FROM product_stocks
                 WHERE warehouse_id = {src_wh} AND product_id = {prod_id}
                 FOR UPDATE"
            )
            .scalar()
            .await?;

            let mut src_stock = ProductStock::query()
                .filter(
                    ProductStock::warehouse_id.eq(src_wh)
                        & ProductStock::product_id.eq(prod_id)
                        & ProductStock::product_batch_id.eq(item.product_batch_id),
                )
                .first()
                .await?
                .ok_or_else(|| laravel::abort(409))?;

            if src_stock.available_qty() < item.qty_sent {
                return Err(laravel::abort(409));
            }

            let new_on_hand = src_stock.on_hand_qty - item.qty_sent;
            update!(src_stock {
                on_hand_qty: new_on_hand,
                updated_at: laravel::now(),
            })
            .await?;

            create!(StockMovement {
                warehouse_id: src_wh,
                product_id: prod_id,
                product_batch_id: item.product_batch_id,
                movement_type: "transfer_out",
                qty_delta: -item.qty_sent,
                balance_after: new_on_hand,
                document_number: transfer.document_number.clone(),
                reference_type: Some("stock_transfer".to_string()),
                reference_id: Some(transfer.id),
                actor_id: Some(actor_id),
                created_at: laravel::now(),
            })
            .await?;

            let dst_wh = transfer.destination_warehouse_id;
            if let Some(mut dst_stock) = ProductStock::query()
                .filter(
                    ProductStock::warehouse_id.eq(dst_wh)
                        & ProductStock::product_id.eq(prod_id)
                        & ProductStock::product_batch_id.eq(item.product_batch_id),
                )
                .first()
                .await?
            {
                let in_transit_qty = dst_stock.in_transit_qty + item.qty_sent;
                update!(dst_stock {
                    in_transit_qty,
                    updated_at: laravel::now(),
                })
                .await?;
            } else {
                create!(ProductStock {
                    warehouse_id: dst_wh,
                    product_id: prod_id,
                    product_batch_id: item.product_batch_id,
                    in_transit_qty: item.qty_sent,
                    updated_at: laravel::now(),
                })
                .await?;
            }
        }

        update!(transfer {
            status: TransferStatus::Dispatched.as_str(),
            dispatched_by: Some(actor_id),
            dispatched_at: Some(laravel::now()),
        })
        .await?;

        Ok(transfer)
    })
    .await?;

    Ok(transfer)
}

pub async fn receive_stock_transfer(transfer_id: Uuid, actor_id: Uuid) -> laravel::Result<StockTransfer> {
    let transfer = db::transaction(async |tx| {
        let mut transfer = StockTransfer::query()
            .filter(StockTransfer::id.eq(transfer_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if transfer.status != TransferStatus::Dispatched.as_str() {
            return Err(laravel::abort(409));
        }

        let items = StockTransferItem::query()
            .filter(StockTransferItem::stock_transfer_id.eq(transfer.id))
            .get()
            .await?;

        for mut item in items {
            let dst_wh = transfer.destination_warehouse_id;
            let prod_id = item.product_id;

            let _locked: Option<Uuid> = db::query!(
                tx,
                "SELECT id FROM product_stocks
                 WHERE warehouse_id = {dst_wh} AND product_id = {prod_id}
                 FOR UPDATE"
            )
            .scalar()
            .await?;

            let mut dst_stock = ProductStock::query()
                .filter(
                    ProductStock::warehouse_id.eq(dst_wh)
                        & ProductStock::product_id.eq(prod_id)
                        & ProductStock::product_batch_id.eq(item.product_batch_id),
                )
                .first()
                .await?
                .ok_or_else(|| laravel::abort(409))?;

            let in_transit_qty = (dst_stock.in_transit_qty - item.qty_sent).max(0);
            let new_on_hand = dst_stock.on_hand_qty + item.qty_sent;

            update!(dst_stock {
                in_transit_qty,
                on_hand_qty: new_on_hand,
                updated_at: laravel::now(),
            })
            .await?;

            update!(item {
                qty_received: item.qty_sent,
            })
            .await?;

            create!(StockMovement {
                warehouse_id: dst_wh,
                product_id: prod_id,
                product_batch_id: item.product_batch_id,
                movement_type: "transfer_in",
                qty_delta: item.qty_sent,
                balance_after: new_on_hand,
                document_number: transfer.document_number.clone(),
                reference_type: Some("stock_transfer".to_string()),
                reference_id: Some(transfer.id),
                actor_id: Some(actor_id),
                created_at: laravel::now(),
            })
            .await?;
        }

        update!(transfer {
            status: TransferStatus::Received.as_str(),
            received_by: Some(actor_id),
            received_at: Some(laravel::now()),
        })
        .await?;

        Ok(transfer)
    })
    .await?;

    Ok(transfer)
}

pub async fn approve_stock_opname(opname_id: Uuid, approver_id: Uuid) -> laravel::Result<StockOpname> {
    let opname = db::transaction(async |tx| {
        db::query!(tx, "SELECT id FROM stock_opnames WHERE id = {opname_id} FOR UPDATE")
            .scalar::<Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let mut opname = StockOpname::query()
            .filter(StockOpname::id.eq(opname_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if !OpnameStatus::can_approve(opname.created_by, approver_id, &opname.status) {
            return Err(laravel::abort(403));
        }

        let items = StockOpnameItem::query()
            .filter(StockOpnameItem::stock_opname_id.eq(opname.id))
            .get()
            .await?;

        for item in items {
            if item.variance_qty == 0 {
                continue;
            }
            // Adjust the exact batch that was counted; older rows without a batch fall back to the
            // product-level stock row.
            let mut stock_query = ProductStock::query().filter(
                ProductStock::warehouse_id.eq(opname.warehouse_id) & ProductStock::product_id.eq(item.product_id),
            );
            match item.product_batch_id {
                Some(batch_id) => stock_query = stock_query.filter(ProductStock::product_batch_id.eq(batch_id)),
                None => stock_query = stock_query.filter(ProductStock::product_batch_id.is_null()),
            }
            if let Some(mut stock) = stock_query.first().await? {
                let min_allowed = stock.reserved_qty + stock.quarantined_qty;
                let new_on_hand = (stock.on_hand_qty + item.variance_qty).max(min_allowed);
                let applied_delta = new_on_hand - stock.on_hand_qty;
                update!(stock {
                    on_hand_qty: new_on_hand,
                    updated_at: laravel::now(),
                })
                .await?;

                if applied_delta != 0 {
                    create!(StockMovement {
                        warehouse_id: opname.warehouse_id,
                        product_id: item.product_id,
                        product_batch_id: item.product_batch_id,
                        movement_type: "adjustment",
                        qty_delta: applied_delta,
                        balance_after: new_on_hand,
                        document_number: opname.document_number.clone(),
                        reference_type: Some("stock_opname".to_string()),
                        reference_id: Some(opname.id),
                        actor_id: Some(approver_id),
                        created_at: laravel::now(),
                    })
                    .await?;
                }
            } else if item.variance_qty > 0 {
                create!(ProductStock {
                    warehouse_id: opname.warehouse_id,
                    product_id: item.product_id,
                    product_batch_id: item.product_batch_id,
                    on_hand_qty: item.variance_qty,
                    reserved_qty: 0,
                    quarantined_qty: 0,
                })
                .await?;

                create!(StockMovement {
                    warehouse_id: opname.warehouse_id,
                    product_id: item.product_id,
                    product_batch_id: item.product_batch_id,
                    movement_type: "adjustment",
                    qty_delta: item.variance_qty,
                    balance_after: item.variance_qty,
                    document_number: opname.document_number.clone(),
                    reference_type: Some("stock_opname".to_string()),
                    reference_id: Some(opname.id),
                    actor_id: Some(approver_id),
                    created_at: laravel::now(),
                })
                .await?;
            }
        }

        update!(opname {
            status: OpnameStatus::Done.as_str(),
            approved_by: Some(approver_id),
        })
        .await?;

        Ok(opname)
    })
    .await?;

    if let Some(warehouse) = Warehouse::query()
        .filter(Warehouse::id.eq(opname.warehouse_id))
        .first()
        .await?
    {
        let _ = record_audit_log(AuditEntry {
            company_id: Some(warehouse.company_id),
            branch_id: warehouse.branch_id,
            actor_id: Some(approver_id),
            action: "stock_opname.approved".to_string(),
            resource_type: "stock_opname".to_string(),
            resource_id: Some(opname.id),
            request_id: None,
            before_data: None,
            after_data: Some(json!({ "document_number": opname.document_number, "status": opname.status })),
            ip_address: None,
            user_agent: None,
            reason: None,
        })
        .await;
    }

    Ok(opname)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryStockRow {
    pub id: String,
    pub warehouse_id: String,
    pub warehouse_name: String,
    pub product_id: String,
    pub sku: String,
    pub product_name: String,
    pub unit: String,
    pub min_stock: i32,
    pub on_hand_qty: i32,
    pub reserved_qty: i32,
    pub in_transit_qty: i32,
    pub quarantined_qty: i32,
    pub available_qty: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryPurchaseRow {
    pub id: String,
    pub po_number: String,
    pub warehouse_name: String,
    pub supplier_name: String,
    pub status: String,
    pub total_amount: f64,
    pub ordered_by_name: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryProductRow {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub category_name: String,
    pub unit: String,
    pub purchase_price: f64,
    pub sell_price: f64,
    pub min_stock: i32,
    pub requires_prescription: bool,
    pub track_expiry: bool,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventorySupplierRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub payment_terms_days: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementRow {
    pub id: String,
    pub document_number: String,
    pub warehouse_name: String,
    pub product_name: String,
    pub sku: String,
    pub movement_type: String,
    pub qty_delta: i32,
    pub balance_after: i32,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryOption {
    pub id: String,
    pub name: String,
    pub extra: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventorySummary {
    pub total_stock_rows: i64,
    pub low_stock_count: i64,
    pub in_transit_qty: i64,
    pub po_count: i64,
}

pub struct StocksPageData {
    pub stocks: Vec<InventoryStockRow>,
    pub purchases: Vec<InventoryPurchaseRow>,
    pub products: Vec<InventoryProductRow>,
    pub suppliers: Vec<InventorySupplierRow>,
    pub movements: Vec<StockMovementRow>,
    pub warehouses: Vec<InventoryOption>,
    pub categories: Vec<InventoryOption>,
    pub summary: InventorySummary,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MutationListRow {
    pub id: String,
    pub document_number: String,
    pub source_warehouse_name: String,
    pub destination_warehouse_name: String,
    pub status: String,
    pub items_count: i64,
    pub created_by_name: String,
    pub created_at: String,
}

pub struct MutationsPageData {
    pub transfers: Vec<MutationListRow>,
    pub warehouses: Vec<InventoryOption>,
    pub products: Vec<InventoryProductRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpnameListRow {
    pub id: String,
    pub document_number: String,
    pub warehouse_name: String,
    pub pic_name: String,
    pub status: String,
    pub items_count: i64,
    pub total_variance: i64,
    pub created_at: String,
}

pub struct OpnamesPageData {
    pub opnames: Vec<OpnameListRow>,
    pub warehouses: Vec<InventoryOption>,
    pub products: Vec<InventoryProductRow>,
}

fn parse_optional_date(raw: Option<&str>) -> Option<Date> {
    let trimmed = raw?.trim();
    if trimmed.len() < 10 {
        return None;
    }
    let y = trimmed.get(0..4)?.parse::<i16>().ok()?;
    let m = trimmed.get(5..7)?.parse::<i8>().ok()?;
    let d = trimmed.get(8..10)?.parse::<i8>().ok()?;
    Date::new(y, m, d).ok()
}

pub async fn list_stocks_workspace(
    allowed_warehouses: &[Uuid],
    warehouse_id: Option<Uuid>,
    search: Option<&str>,
) -> laravel::Result<StocksPageData> {
    let scope_all = allowed_warehouses.is_empty();
    let filter_warehouses = if scope_all {
        vec![Uuid::nil()]
    } else {
        allowed_warehouses.to_vec()
    };
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let (
        stock_rows,
        purchase_rows,
        product_rows,
        supplier_rows,
        movement_rows,
        warehouse_rows,
        category_rows,
        summary_row,
        po_count_opt,
    ) = tokio::join!(
        async {
            db::query!(
                "SELECT ps.id::text AS id, ps.warehouse_id::text AS warehouse_id,
                        COALESCE(w.name, '-') AS warehouse_name,
                        ps.product_id::text AS product_id,
                        COALESCE(p.sku, '-') AS sku,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.unit, 'pcs') AS unit,
                        COALESCE(p.min_stock, 0) AS min_stock,
                        ps.on_hand_qty, ps.reserved_qty, ps.in_transit_qty, ps.quarantined_qty,
                        GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0)::int4 AS available_qty
                 FROM product_stocks ps
                 LEFT JOIN warehouses w ON w.id = ps.warehouse_id
                 LEFT JOIN products p ON p.id = ps.product_id
                 WHERE ({warehouse_id}::uuid IS NULL OR ps.warehouse_id = {warehouse_id})
                   AND ({scope_all} OR ps.warehouse_id IN ({...filter_warehouses}))
                   AND (
                     {search_pattern}::text IS NULL
                     OR p.name ILIKE {search_pattern}
                     OR p.sku ILIKE {search_pattern}
                     OR w.name ILIKE {search_pattern}
                   )
                 ORDER BY available_qty ASC, p.name ASC
                 LIMIT 80"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT po.id::text AS id, po.po_number,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(s.name, '-') AS supplier_name,
                        po.status,
                        COALESCE(po.total_amount, 0)::float8 AS total_amount,
                        COALESCE(u.name, 'Sistem') AS ordered_by_name,
                        po.created_at::text AS created_at
                 FROM purchase_orders po
                 LEFT JOIN warehouses w ON w.id = po.warehouse_id
                 LEFT JOIN suppliers s ON s.id = po.supplier_id
                 LEFT JOIN users u ON u.id = po.ordered_by
                 WHERE ({warehouse_id}::uuid IS NULL OR po.warehouse_id = {warehouse_id})
                   AND ({scope_all} OR po.warehouse_id IN ({...filter_warehouses}))
                   AND (
                     {search_pattern}::text IS NULL
                     OR po.po_number ILIKE {search_pattern}
                     OR s.name ILIKE {search_pattern}
                   )
                 ORDER BY po.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name,
                        COALESCE(pc.name, 'Umum') AS category_name,
                        p.unit,
                        COALESCE(p.purchase_price, 0)::float8 AS purchase_price,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        p.min_stock, p.requires_prescription, p.track_expiry, p.is_active
                 FROM products p
                 LEFT JOIN product_categories pc ON pc.id = p.category_id
                 WHERE p.deleted_at IS NULL
                   AND (
                     {search_pattern}::text IS NULL
                     OR p.name ILIKE {search_pattern}
                     OR p.sku ILIKE {search_pattern}
                   )
                 ORDER BY p.name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, code, name, contact_name, phone, email, payment_terms_days
                 FROM suppliers
                 WHERE deleted_at IS NULL
                   AND (
                     {search_pattern}::text IS NULL
                     OR name ILIKE {search_pattern}
                     OR code ILIKE {search_pattern}
                   )
                 ORDER BY name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT sm.id::text AS id, sm.document_number,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.sku, '-') AS sku,
                        sm.movement_type, sm.qty_delta, sm.balance_after,
                        sm.created_at::text AS created_at
                 FROM stock_movements sm
                 LEFT JOIN warehouses w ON w.id = sm.warehouse_id
                 LEFT JOIN products p ON p.id = sm.product_id
                 WHERE ({warehouse_id}::uuid IS NULL OR sm.warehouse_id = {warehouse_id})
                   AND ({scope_all} OR sm.warehouse_id IN ({...filter_warehouses}))
                   AND (
                     {search_pattern}::text IS NULL
                     OR sm.document_number ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                   )
                 ORDER BY sm.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, warehouse_type AS extra
                 FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                   AND ({scope_all} OR id IN ({...filter_warehouses}))
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, prefix_code AS extra
                 FROM product_categories
                 WHERE deleted_at IS NULL
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_stock_rows,
                        COUNT(*) FILTER (WHERE GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0) <= COALESCE(p.min_stock, 0))::bigint AS low_stock_count,
                        COALESCE(SUM(ps.in_transit_qty), 0)::bigint AS in_transit_qty
                 FROM product_stocks ps
                 LEFT JOIN products p ON p.id = ps.product_id
                 WHERE ({warehouse_id}::uuid IS NULL OR ps.warehouse_id = {warehouse_id})
                   AND ({scope_all} OR ps.warehouse_id IN ({...filter_warehouses}))"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint
                 FROM purchase_orders
                 WHERE ({warehouse_id}::uuid IS NULL OR warehouse_id = {warehouse_id})
                   AND ({scope_all} OR warehouse_id IN ({...filter_warehouses}))"
            )
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
        },
    );

    let stocks = stock_rows
        .into_iter()
        .map(|r| InventoryStockRow {
            id: r.try_get("id").unwrap_or_default(),
            warehouse_id: r.try_get("warehouse_id").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
            product_id: r.try_get("product_id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            min_stock: r.try_get("min_stock").unwrap_or(0),
            on_hand_qty: r.try_get("on_hand_qty").unwrap_or(0),
            reserved_qty: r.try_get("reserved_qty").unwrap_or(0),
            in_transit_qty: r.try_get("in_transit_qty").unwrap_or(0),
            quarantined_qty: r.try_get("quarantined_qty").unwrap_or(0),
            available_qty: r.try_get("available_qty").unwrap_or(0),
        })
        .collect();

    let purchases = purchase_rows
        .into_iter()
        .map(|r| InventoryPurchaseRow {
            id: r.try_get("id").unwrap_or_default(),
            po_number: r.try_get("po_number").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
            supplier_name: r.try_get("supplier_name").unwrap_or_default(),
            status: r.try_get("status").unwrap_or_default(),
            total_amount: r.try_get("total_amount").unwrap_or(0.0),
            ordered_by_name: r.try_get("ordered_by_name").unwrap_or_else(|_| "Sistem".to_string()),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let products = product_rows
        .into_iter()
        .map(|r| InventoryProductRow {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            category_name: r.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            purchase_price: r.try_get("purchase_price").unwrap_or(0.0),
            sell_price: r.try_get("sell_price").unwrap_or(0.0),
            min_stock: r.try_get("min_stock").unwrap_or(0),
            requires_prescription: r.try_get("requires_prescription").unwrap_or(false),
            track_expiry: r.try_get("track_expiry").unwrap_or(false),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect();

    let suppliers = supplier_rows
        .into_iter()
        .map(|r| InventorySupplierRow {
            id: r.try_get("id").unwrap_or_default(),
            code: r.try_get("code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            contact_name: r.try_get::<Option<String>>("contact_name").ok().flatten(),
            phone: r.try_get::<Option<String>>("phone").ok().flatten(),
            email: r.try_get::<Option<String>>("email").ok().flatten(),
            payment_terms_days: r.try_get("payment_terms_days").unwrap_or(0),
        })
        .collect();

    let movements = movement_rows
        .into_iter()
        .map(|r| StockMovementRow {
            id: r.try_get("id").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            movement_type: r.try_get("movement_type").unwrap_or_default(),
            qty_delta: r.try_get("qty_delta").unwrap_or(0),
            balance_after: r.try_get("balance_after").unwrap_or(0),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let warehouses = warehouse_rows
        .into_iter()
        .map(|r| InventoryOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    let categories = category_rows
        .into_iter()
        .map(|r| InventoryOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    let summary = match summary_row {
        Some(r) => InventorySummary {
            total_stock_rows: r.try_get("total_stock_rows").unwrap_or(0),
            low_stock_count: r.try_get("low_stock_count").unwrap_or(0),
            in_transit_qty: r.try_get("in_transit_qty").unwrap_or(0),
            po_count: po_count_opt.unwrap_or(0),
        },
        None => InventorySummary {
            total_stock_rows: 0,
            low_stock_count: 0,
            in_transit_qty: 0,
            po_count: po_count_opt.unwrap_or(0),
        },
    };

    Ok(StocksPageData {
        stocks,
        purchases,
        products,
        suppliers,
        movements,
        warehouses,
        categories,
        summary,
    })
}

pub struct CreateProductInput {
    pub company_id: Uuid,
    pub category_id: Option<Uuid>,
    pub sku: String,
    pub name: String,
    pub unit: String,
    pub purchase_price: Decimal,
    pub sell_price: Decimal,
    pub min_stock: i32,
    pub requires_prescription: bool,
    pub track_expiry: bool,
}

pub async fn create_inventory_product(input: CreateProductInput) -> laravel::Result<Product> {
    let sku = input.sku.trim().to_uppercase();
    let name = input.name.trim().to_string();
    let company_id = input.company_id;
    let max_price = Decimal::from(999_999_999_999_i64);
    if sku.is_empty()
        || name.is_empty()
        || input.purchase_price < Decimal::from(0)
        || input.sell_price <= Decimal::from(0)
        || input.purchase_price > max_price
        || input.sell_price > max_price
        || input.min_stock < 0
    {
        return Err(laravel::abort_with(422, "Periksa SKU, nama produk, harga beli, dan harga jual (> 0)."));
    }

    if let Some(cat_id) = input.category_id {
        let cat_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM product_categories WHERE id = {cat_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !cat_exists {
            return Err(laravel::abort_with(422, "Kategori produk tidak ditemukan."));
        }
    }

    let duplicate_sku: bool = db::query!(
        "SELECT EXISTS(SELECT 1 FROM products WHERE company_id = {company_id} AND UPPER(sku) = {sku} AND deleted_at IS NULL)"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if duplicate_sku {
        return Err(laravel::abort_with(422, "SKU produk sudah digunakan."));
    }

    create!(Product {
        company_id: input.company_id,
        category_id: input.category_id,
        sku,
        name,
        unit: input.unit.trim().to_string(),
        purchase_price: input.purchase_price,
        sell_price: input.sell_price,
        min_stock: input.min_stock.max(0),
        requires_prescription: input.requires_prescription,
        track_expiry: input.track_expiry,
        is_active: true,
    })
    .await
}

pub struct CreateSupplierInput {
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub payment_terms_days: i32,
}

async fn validate_supplier_code(company_id: Uuid, code: &str, except_id: Option<Uuid>) -> laravel::Result<()> {
    let duplicate: bool = db::query!(
        "SELECT EXISTS(SELECT 1 FROM suppliers
         WHERE company_id = {company_id} AND UPPER(code) = {code} AND id IS DISTINCT FROM {except_id}::uuid)"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if duplicate {
        laravel::validation::invalid!(code => "Kode supplier sudah digunakan.");
    }
    Ok(())
}

fn validate_supplier_contact(phone: Option<&str>, email: Option<&str>) -> laravel::Result<()> {
    if let Some(p) = phone {
        let digits = p.chars().filter(|c| c.is_ascii_digit()).count();
        let valid_chars = p
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')'));
        if !valid_chars || !(8..=15).contains(&digits) {
            return Err(laravel::abort_with(422, "Format nomor telepon supplier tidak valid."));
        }
    }
    if let Some(em) = email {
        let parts: Vec<&str> = em.split('@').collect();
        if parts.len() != 2
            || parts[0].is_empty()
            || !parts[1].contains('.')
            || em.chars().any(char::is_whitespace)
        {
            return Err(laravel::abort_with(422, "Format email supplier tidak valid."));
        }
    }
    Ok(())
}

pub async fn create_inventory_supplier(input: CreateSupplierInput) -> laravel::Result<Supplier> {
    let code = input.code.trim().to_uppercase();
    let name = input.name.trim().to_string();
    let company_id = input.company_id;
    if code.is_empty() || name.is_empty() || input.payment_terms_days < 0 {
        return Err(laravel::abort_with(422, "Periksa kode, nama supplier, dan termin pembayaran (>= 0)."));
    }

    let phone = input.phone.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let email = input.email.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    validate_supplier_contact(phone.as_deref(), email.as_deref())?;
    validate_supplier_code(company_id, &code, None).await?;

    create!(Supplier {
        company_id,
        code,
        name,
        contact_name: input.contact_name.filter(|s| !s.trim().is_empty()),
        phone,
        email,
        address: input.address.filter(|s| !s.trim().is_empty()),
        payment_terms_days: input.payment_terms_days,
        is_active: true,
    })
    .await
}

pub struct PurchaseLineInput {
    pub product_id: Uuid,
    pub qty: i32,
    pub unit_cost: Decimal,
    pub discount_amount: Decimal,
    pub batch_number: Option<String>,
    pub expired_date: Option<String>,
}

pub struct CreatePurchaseInput {
    pub warehouse_id: Uuid,
    pub supplier_id: Uuid,
    pub actor_id: Uuid,
    pub delivery_note_no: Option<String>,
    pub discount_type: String,
    pub discount_value: Decimal,
    pub tax_percent: Decimal,
    pub shipping_cost: Decimal,
    pub payment_terms: Option<String>,
    pub expected_date: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<PurchaseLineInput>,
}

pub async fn list_mutations_data(allowed_warehouses: &[Uuid]) -> laravel::Result<MutationsPageData> {
    let scope_all = allowed_warehouses.is_empty();
    let filter_warehouses = if scope_all {
        vec![Uuid::nil()]
    } else {
        allowed_warehouses.to_vec()
    };
    let (transfer_rows, warehouse_rows, product_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT st.id::text AS id, st.document_number, st.status, st.created_at::text AS created_at,
                        COALESCE(src.name, '-') AS source_warehouse_name,
                        COALESCE(dst.name, '-') AS destination_warehouse_name,
                        COALESCE(u.name, 'Sistem') AS created_by_name,
                        (SELECT COUNT(*)::bigint FROM stock_transfer_items sti WHERE sti.stock_transfer_id = st.id) AS items_count
                 FROM stock_transfers st
                 LEFT JOIN warehouses src ON src.id = st.source_warehouse_id
                 LEFT JOIN warehouses dst ON dst.id = st.destination_warehouse_id
                 LEFT JOIN users u ON u.id = st.created_by
                 WHERE ({scope_all}
                        OR st.source_warehouse_id IN ({...filter_warehouses})
                        OR st.destination_warehouse_id IN ({...filter_warehouses}))
                 ORDER BY st.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, warehouse_type AS extra
                 FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name,
                        COALESCE(pc.name, 'Umum') AS category_name,
                        p.unit,
                        COALESCE(p.purchase_price, 0)::float8 AS purchase_price,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        p.min_stock, p.requires_prescription, p.track_expiry, p.is_active
                 FROM products p
                 LEFT JOIN product_categories pc ON pc.id = p.category_id
                 WHERE p.is_active = TRUE AND p.deleted_at IS NULL
                 ORDER BY p.name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let transfers = transfer_rows
        .into_iter()
        .map(|r| MutationListRow {
            id: r.try_get("id").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            source_warehouse_name: r.try_get("source_warehouse_name").unwrap_or_default(),
            destination_warehouse_name: r.try_get("destination_warehouse_name").unwrap_or_default(),
            status: r.try_get("status").unwrap_or_default(),
            items_count: r.try_get("items_count").unwrap_or(0),
            created_by_name: r.try_get("created_by_name").unwrap_or_else(|_| "Sistem".to_string()),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let warehouses = warehouse_rows
        .into_iter()
        .map(|r| InventoryOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    let products = product_rows
        .into_iter()
        .map(|r| InventoryProductRow {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            category_name: r.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            purchase_price: r.try_get("purchase_price").unwrap_or(0.0),
            sell_price: r.try_get("sell_price").unwrap_or(0.0),
            min_stock: r.try_get("min_stock").unwrap_or(0),
            requires_prescription: r.try_get("requires_prescription").unwrap_or(false),
            track_expiry: r.try_get("track_expiry").unwrap_or(false),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect();

    Ok(MutationsPageData {
        transfers,
        warehouses,
        products,
    })
}

pub async fn create_stock_transfer(
    source_warehouse_id: Uuid,
    destination_warehouse_id: Uuid,
    actor_id: Uuid,
    items: Vec<(Uuid, i32)>,
) -> laravel::Result<StockTransfer> {
    if source_warehouse_id == destination_warehouse_id || items.is_empty() || items.iter().any(|(_, q)| *q <= 0) {
        return Err(laravel::abort_with(
            422,
            "Gudang tujuan harus berbeda dan jumlah mutasi harus lebih dari 0.",
        ));
    }

    let mut requested_by_product: std::collections::HashMap<Uuid, i64> = std::collections::HashMap::new();
    for (product_id, qty) in &items {
        *requested_by_product.entry(*product_id).or_insert(0) += i64::from(*qty);
    }

    for (product_id, total_requested) in requested_by_product {
        let avail_row = db::query!(
            "SELECT COALESCE(SUM(GREATEST(on_hand_qty - reserved_qty - quarantined_qty, 0)), 0)::bigint AS available_qty
             FROM product_stocks
             WHERE warehouse_id = {source_warehouse_id}
               AND product_id = {product_id}"
        )
        .select()
        .await?
        .into_iter()
        .next();
        let available_qty: i64 = avail_row
            .and_then(|r| r.try_get("available_qty").ok())
            .unwrap_or(0);
        if total_requested > available_qty {
            return Err(laravel::abort_with(
                422,
                "Stok tersedia di gudang asal tidak mencukupi untuk mutasi.",
            ));
        }
    }

    let doc_no = db::transaction(async |tx| {
        next_inventory_document(tx, source_warehouse_id, DocumentType::StockTransferOut).await
    })
    .await?;

    db::transaction(async |_| {
        // New transfers start as draft; a separate approver must approve before dispatch so the
        // person who creates the document is not also the one who releases stock.
        let transfer = create!(StockTransfer {
            source_warehouse_id,
            destination_warehouse_id,
            document_number: doc_no.clone(),
            status: TransferStatus::Draft.as_str(),
            created_by: actor_id,
            approved_by: None,
        })
        .await?;

        for (product_id, qty_sent) in items {
            create!(StockTransferItem {
                stock_transfer_id: transfer.id,
                product_id,
                product_batch_id: None,
                qty_sent,
            })
            .await?;
        }

        Ok(transfer)
    })
    .await
}

/// Approves a draft stock transfer. Maker ≠ checker.
pub async fn approve_stock_transfer(transfer_id: Uuid, approver_id: Uuid) -> laravel::Result<StockTransfer> {
    let now = laravel::now();
    db::transaction(async |_tx| {
        let mut transfer = StockTransfer::query()
            .filter(StockTransfer::id.eq(transfer_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if transfer.status != TransferStatus::Draft.as_str() {
            return Err(laravel::abort(409));
        }
        if transfer.created_by == approver_id {
            return Err(laravel::abort(403));
        }

        update!(transfer {
            status: TransferStatus::Approved.as_str(),
            approved_by: Some(approver_id),
            updated_at: now,
        })
        .await?;

        Ok(transfer)
    })
    .await
}

pub async fn list_opnames_data(allowed_warehouses: &[Uuid]) -> laravel::Result<OpnamesPageData> {
    let scope_all = allowed_warehouses.is_empty();
    let filter_warehouses = if scope_all {
        vec![Uuid::nil()]
    } else {
        allowed_warehouses.to_vec()
    };
    let (opname_rows, warehouse_rows, product_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT so.id::text AS id, so.document_number, so.pic_name, so.status,
                        so.created_at::text AS created_at,
                        COALESCE(w.name, '-') AS warehouse_name,
                        (SELECT COUNT(*)::bigint FROM stock_opname_items soi WHERE soi.stock_opname_id = so.id) AS items_count,
                        COALESCE((SELECT SUM(soi.variance_qty)::bigint FROM stock_opname_items soi WHERE soi.stock_opname_id = so.id), 0) AS total_variance
                 FROM stock_opnames so
                 LEFT JOIN warehouses w ON w.id = so.warehouse_id
                 WHERE ({scope_all} OR so.warehouse_id IN ({...filter_warehouses}))
                 ORDER BY so.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, warehouse_type AS extra
                 FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name,
                        COALESCE(pc.name, 'Umum') AS category_name,
                        p.unit,
                        COALESCE(p.purchase_price, 0)::float8 AS purchase_price,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        p.min_stock, p.requires_prescription, p.track_expiry, p.is_active
                 FROM products p
                 LEFT JOIN product_categories pc ON pc.id = p.category_id
                 WHERE p.is_active = TRUE AND p.deleted_at IS NULL
                 ORDER BY p.name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let opnames = opname_rows
        .into_iter()
        .map(|r| OpnameListRow {
            id: r.try_get("id").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
            pic_name: r.try_get("pic_name").unwrap_or_default(),
            status: r.try_get("status").unwrap_or_default(),
            items_count: r.try_get("items_count").unwrap_or(0),
            total_variance: r.try_get("total_variance").unwrap_or(0),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let warehouses = warehouse_rows
        .into_iter()
        .map(|r| InventoryOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    let products = product_rows
        .into_iter()
        .map(|r| InventoryProductRow {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            category_name: r.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            purchase_price: r.try_get("purchase_price").unwrap_or(0.0),
            sell_price: r.try_get("sell_price").unwrap_or(0.0),
            min_stock: r.try_get("min_stock").unwrap_or(0),
            requires_prescription: r.try_get("requires_prescription").unwrap_or(false),
            track_expiry: r.try_get("track_expiry").unwrap_or(false),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect();

    Ok(OpnamesPageData {
        opnames,
        warehouses,
        products,
    })
}

pub async fn create_stock_opname(
    warehouse_id: Uuid,
    pic_name: String,
    notes: Option<String>,
    actor_id: Uuid,
    items: Vec<(Uuid, i32)>,
) -> laravel::Result<StockOpname> {
    let clean_pic = pic_name.trim().to_string();
    if clean_pic.is_empty() || items.is_empty() || items.iter().any(|(_, q)| *q < 0) {
        return Err(laravel::abort_with(422, "Nama PIC dan daftar produk opname wajib diisi dengan jumlah fisik >= 0."));
    }
    let mut seen_products = std::collections::HashSet::new();
    for (pid, _) in &items {
        if !seen_products.insert(*pid) {
            return Err(laravel::abort_with(422, "Produk yang sama tidak boleh dimasukkan dua kali dalam satu opname."));
        }
    }
    let warehouse_company_id: Uuid = db::query!(
        "SELECT company_id FROM warehouses WHERE id = {warehouse_id} AND deleted_at IS NULL LIMIT 1"
    )
    .scalar()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    let pids: Vec<Uuid> = seen_products.iter().copied().collect();
    let valid_count: i64 = db::query!(
        "SELECT COUNT(*)::bigint FROM products
         WHERE id IN ({...pids}) AND company_id = {warehouse_company_id} AND deleted_at IS NULL"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    if valid_count != pids.len() as i64 {
        return Err(laravel::abort_with(422, "Terdapat produk yang tidak valid atau sudah dihapus."));
    }

    let doc_no =
        db::transaction(async |tx| next_inventory_document(tx, warehouse_id, DocumentType::StockOpname).await).await?;

    db::transaction(async |_| {
        let opname = create!(StockOpname {
            warehouse_id,
            document_number: doc_no.clone(),
            pic_name: clean_pic,
            status: OpnameStatus::InReview.as_str(),
            created_by: actor_id,
            notes: notes.filter(|s| !s.trim().is_empty()),
        })
        .await?;

        for (product_id, physical_qty) in items {
            let system_qty: i32 = db::query!(
                "SELECT COALESCE(SUM(on_hand_qty), 0)::int4
                 FROM product_stocks
                 WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
            )
            .scalar::<i32>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0);

            create!(StockOpnameItem {
                stock_opname_id: opname.id,
                product_id,
                product_batch_id: None,
                system_qty,
                physical_qty,
                variance_qty: physical_qty - system_qty,
                reason: None,
            })
            .await?;
        }

        Ok(opname)
    })
    .await
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseItemDetail {
    pub id: String,
    pub product_id: String,
    pub sku: String,
    pub product_name: String,
    pub unit: String,
    pub qty: i32,
    pub unit_cost: f64,
    pub discount_amount: f64,
    pub subtotal: f64,
    pub batch_number: Option<String>,
    pub expired_date: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseReceiptInfo {
    pub id: String,
    pub document_number: String,
    pub status: String,
    pub delivery_note_no: Option<String>,
    pub received_by_name: String,
    pub received_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseDetailData {
    pub id: String,
    pub po_number: String,
    pub warehouse_id: String,
    pub warehouse_name: String,
    pub supplier_id: String,
    pub supplier_name: String,
    pub supplier_phone: Option<String>,
    pub supplier_address: Option<String>,
    pub status: String,
    pub subtotal: f64,
    pub discount_type: String,
    pub discount_value: f64,
    pub discount_amount: f64,
    pub tax_percent: f64,
    pub tax_amount: f64,
    pub shipping_cost: f64,
    pub total_amount: f64,
    pub payment_terms: Option<String>,
    pub expected_date: Option<String>,
    pub notes: Option<String>,
    pub ordered_by_name: String,
    pub created_at: String,
    pub can_edit: bool,
    pub can_order: bool,
    pub can_cancel: bool,
    pub items: Vec<PurchaseItemDetail>,
    pub receipt: Option<PurchaseReceiptInfo>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchasesSummary {
    pub total_count: i64,
    pub draft_count: i64,
    pub received_count: i64,
    pub total_amount: f64,
}

pub struct PurchasesPageData {
    pub purchases: Vec<InventoryPurchaseRow>,
    pub warehouses: Vec<InventoryOption>,
    pub suppliers: Vec<InventorySupplierRow>,
    pub summary: PurchasesSummary,
}

pub struct PurchaseCatalogData {
    pub warehouses: Vec<InventoryOption>,
    pub suppliers: Vec<InventorySupplierRow>,
    pub products: Vec<InventoryProductRow>,
}

pub async fn list_purchases_data(
    allowed_warehouses: &[Uuid],
    warehouse_id: Option<Uuid>,
    status: Option<&str>,
    search: Option<&str>,
) -> laravel::Result<PurchasesPageData> {
    let scope_all = allowed_warehouses.is_empty();
    let filter_warehouses = if scope_all {
        vec![Uuid::nil()]
    } else {
        allowed_warehouses.to_vec()
    };
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let st_filter = status
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (purchase_rows, summary_row, warehouse_rows, supplier_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT po.id::text AS id, po.po_number,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(s.name, '-') AS supplier_name,
                        po.status,
                        COALESCE(po.total_amount, 0)::float8 AS total_amount,
                        COALESCE(u.name, 'Sistem') AS ordered_by_name,
                        po.created_at::text AS created_at
                 FROM purchase_orders po
                 LEFT JOIN warehouses w ON w.id = po.warehouse_id
                 LEFT JOIN suppliers s ON s.id = po.supplier_id
                 LEFT JOIN users u ON u.id = po.ordered_by
                 WHERE ({warehouse_id}::uuid IS NULL OR po.warehouse_id = {warehouse_id})
                   AND ({scope_all} OR po.warehouse_id IN ({...filter_warehouses}))
                   AND ({st_filter}::text IS NULL OR LOWER(po.status) = {st_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR po.po_number ILIKE {search_pattern}
                     OR s.name ILIKE {search_pattern}
                     OR w.name ILIKE {search_pattern}
                   )
                 ORDER BY po.created_at DESC
                 LIMIT 60"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_count,
                        COUNT(*) FILTER (WHERE status = 'draft')::bigint AS draft_count,
                        COUNT(*) FILTER (WHERE status = 'received')::bigint AS received_count,
                        COALESCE(SUM(total_amount) FILTER (WHERE status <> 'cancelled'), 0)::float8 AS total_amount
                 FROM purchase_orders
                 WHERE ({warehouse_id}::uuid IS NULL OR warehouse_id = {warehouse_id})
                   AND ({scope_all} OR warehouse_id IN ({...filter_warehouses}))"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, warehouse_type AS extra
                 FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                   AND ({scope_all} OR id IN ({...filter_warehouses}))
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, code, name, contact_name, phone, email, payment_terms_days
                 FROM suppliers WHERE deleted_at IS NULL ORDER BY name ASC LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let purchases = purchase_rows
        .into_iter()
        .map(|r| InventoryPurchaseRow {
            id: r.try_get("id").unwrap_or_default(),
            po_number: r.try_get("po_number").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
            supplier_name: r.try_get("supplier_name").unwrap_or_default(),
            status: r.try_get("status").unwrap_or_default(),
            total_amount: r.try_get("total_amount").unwrap_or(0.0),
            ordered_by_name: r.try_get("ordered_by_name").unwrap_or_else(|_| "Sistem".to_string()),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let summary = match summary_row {
        Some(r) => PurchasesSummary {
            total_count: r.try_get("total_count").unwrap_or(0),
            draft_count: r.try_get("draft_count").unwrap_or(0),
            received_count: r.try_get("received_count").unwrap_or(0),
            total_amount: r.try_get("total_amount").unwrap_or(0.0),
        },
        None => PurchasesSummary {
            total_count: 0,
            draft_count: 0,
            received_count: 0,
            total_amount: 0.0,
        },
    };

    let warehouses = warehouse_rows
        .into_iter()
        .map(|r| InventoryOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    let suppliers = supplier_rows
        .into_iter()
        .map(|r| InventorySupplierRow {
            id: r.try_get("id").unwrap_or_default(),
            code: r.try_get("code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            contact_name: r.try_get::<Option<String>>("contact_name").ok().flatten(),
            phone: r.try_get::<Option<String>>("phone").ok().flatten(),
            email: r.try_get::<Option<String>>("email").ok().flatten(),
            payment_terms_days: r.try_get("payment_terms_days").unwrap_or(0),
        })
        .collect();

    Ok(PurchasesPageData {
        purchases,
        warehouses,
        suppliers,
        summary,
    })
}

pub async fn get_purchase_catalog(allowed_warehouses: &[Uuid]) -> laravel::Result<PurchaseCatalogData> {
    let scope_all = allowed_warehouses.is_empty();
    let filter_warehouses = if scope_all {
        vec![Uuid::nil()]
    } else {
        allowed_warehouses.to_vec()
    };
    let (warehouse_rows, supplier_rows, product_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT id::text AS id, name, warehouse_type AS extra
                 FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                   AND ({scope_all} OR id IN ({...filter_warehouses}))
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, code, name, contact_name, phone, email, payment_terms_days
                 FROM suppliers WHERE deleted_at IS NULL ORDER BY name ASC LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name,
                        COALESCE(pc.name, 'Umum') AS category_name,
                        p.unit,
                        COALESCE(p.purchase_price, 0)::float8 AS purchase_price,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        p.min_stock, p.requires_prescription, p.track_expiry, p.is_active
                 FROM products p
                 LEFT JOIN product_categories pc ON pc.id = p.category_id
                 WHERE p.is_active = TRUE AND p.deleted_at IS NULL
                 ORDER BY p.name ASC LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    Ok(PurchaseCatalogData {
        warehouses: warehouse_rows
            .into_iter()
            .map(|r| InventoryOption {
                id: r.try_get("id").unwrap_or_default(),
                name: r.try_get("name").unwrap_or_default(),
                extra: r.try_get::<Option<String>>("extra").ok().flatten(),
            })
            .collect(),
        suppliers: supplier_rows
            .into_iter()
            .map(|r| InventorySupplierRow {
                id: r.try_get("id").unwrap_or_default(),
                code: r.try_get("code").unwrap_or_default(),
                name: r.try_get("name").unwrap_or_default(),
                contact_name: r.try_get::<Option<String>>("contact_name").ok().flatten(),
                phone: r.try_get::<Option<String>>("phone").ok().flatten(),
                email: r.try_get::<Option<String>>("email").ok().flatten(),
                payment_terms_days: r.try_get("payment_terms_days").unwrap_or(0),
            })
            .collect(),
        products: product_rows
            .into_iter()
            .map(|r| InventoryProductRow {
                id: r.try_get("id").unwrap_or_default(),
                sku: r.try_get("sku").unwrap_or_default(),
                name: r.try_get("name").unwrap_or_default(),
                category_name: r.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
                unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
                purchase_price: r.try_get("purchase_price").unwrap_or(0.0),
                sell_price: r.try_get("sell_price").unwrap_or(0.0),
                min_stock: r.try_get("min_stock").unwrap_or(0),
                requires_prescription: r.try_get("requires_prescription").unwrap_or(false),
                track_expiry: r.try_get("track_expiry").unwrap_or(false),
                is_active: r.try_get("is_active").unwrap_or(true),
            })
            .collect(),
    })
}

pub async fn get_purchase_detail(po_id: Uuid) -> laravel::Result<PurchaseDetailData> {
    let (po_row_opt, item_rows, receipt_row_opt) = tokio::join!(
        async {
            db::query!(
                "SELECT po.id::text AS id, po.po_number, po.warehouse_id::text AS warehouse_id,
                        COALESCE(w.name, '-') AS warehouse_name,
                        po.supplier_id::text AS supplier_id,
                        COALESCE(s.name, '-') AS supplier_name,
                        s.phone AS supplier_phone,
                        s.address AS supplier_address,
                        po.status,
                        COALESCE(po.subtotal, po.total_amount, 0)::float8 AS subtotal,
                        COALESCE(po.discount_type, 'nominal') AS discount_type,
                        COALESCE(po.discount_value, 0)::float8 AS discount_value,
                        COALESCE(po.discount_amount, 0)::float8 AS discount_amount,
                        COALESCE(po.tax_percent, 0)::float8 AS tax_percent,
                        COALESCE(po.tax_amount, 0)::float8 AS tax_amount,
                        COALESCE(po.shipping_cost, 0)::float8 AS shipping_cost,
                        COALESCE(po.total_amount, 0)::float8 AS total_amount,
                        po.payment_terms,
                        po.expected_date::text AS expected_date,
                        po.notes,
                        COALESCE(u.name, 'Sistem') AS ordered_by_name,
                        po.created_at::text AS created_at
                 FROM purchase_orders po
                 LEFT JOIN warehouses w ON w.id = po.warehouse_id
                 LEFT JOIN suppliers s ON s.id = po.supplier_id
                 LEFT JOIN users u ON u.id = po.ordered_by
                 WHERE po.id = {po_id}
                 LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT poi.id::text AS id, poi.product_id::text AS product_id,
                        COALESCE(p.sku, '-') AS sku,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.unit, 'pcs') AS unit,
                        poi.qty,
                        COALESCE(poi.unit_cost, 0)::float8 AS unit_cost,
                        COALESCE(poi.discount_amount, 0)::float8 AS discount_amount,
                        COALESCE(poi.subtotal, 0)::float8 AS subtotal,
                        poi.batch_number, poi.expired_date::text AS expired_date
                 FROM purchase_order_items poi
                 LEFT JOIN products p ON p.id = poi.product_id
                 WHERE poi.purchase_order_id = {po_id}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT gr.id::text AS id, gr.document_number, gr.status, gr.delivery_note_no,
                        COALESCE(u.name, 'Sistem') AS received_by_name,
                        gr.received_at::text AS received_at
                 FROM goods_receipts gr
                 LEFT JOIN users u ON u.id = gr.received_by
                 WHERE gr.purchase_order_id = {po_id}
                 ORDER BY gr.received_at DESC
                 LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
    );

    let po = po_row_opt.ok_or_else(|| laravel::abort(404))?;
    let status: String = po.try_get("status").unwrap_or_default();
    let is_draft = status == "draft";

    let items = item_rows
        .into_iter()
        .map(|r| PurchaseItemDetail {
            id: r.try_get("id").unwrap_or_default(),
            product_id: r.try_get("product_id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            qty: r.try_get("qty").unwrap_or(0),
            unit_cost: r.try_get("unit_cost").unwrap_or(0.0),
            discount_amount: r.try_get("discount_amount").unwrap_or(0.0),
            subtotal: r.try_get("subtotal").unwrap_or(0.0),
            batch_number: r.try_get::<Option<String>>("batch_number").ok().flatten(),
            expired_date: r.try_get::<Option<String>>("expired_date").ok().flatten(),
        })
        .collect();

    let receipt = receipt_row_opt.map(|r| PurchaseReceiptInfo {
        id: r.try_get("id").unwrap_or_default(),
        document_number: r.try_get("document_number").unwrap_or_default(),
        status: r.try_get("status").unwrap_or_else(|_| "pending".to_string()),
        delivery_note_no: r.try_get::<Option<String>>("delivery_note_no").ok().flatten(),
        received_by_name: r.try_get("received_by_name").unwrap_or_else(|_| "Sistem".to_string()),
        received_at: r.try_get("received_at").unwrap_or_default(),
    });

    Ok(PurchaseDetailData {
        id: po.try_get("id").unwrap_or_default(),
        po_number: po.try_get("po_number").unwrap_or_default(),
        warehouse_id: po.try_get("warehouse_id").unwrap_or_default(),
        warehouse_name: po.try_get("warehouse_name").unwrap_or_default(),
        supplier_id: po.try_get("supplier_id").unwrap_or_default(),
        supplier_name: po.try_get("supplier_name").unwrap_or_default(),
        supplier_phone: po.try_get::<Option<String>>("supplier_phone").ok().flatten(),
        supplier_address: po.try_get::<Option<String>>("supplier_address").ok().flatten(),
        status: status.clone(),
        subtotal: po.try_get("subtotal").unwrap_or(0.0),
        discount_type: po.try_get("discount_type").unwrap_or_else(|_| "nominal".to_string()),
        discount_value: po.try_get("discount_value").unwrap_or(0.0),
        discount_amount: po.try_get("discount_amount").unwrap_or(0.0),
        tax_percent: po.try_get("tax_percent").unwrap_or(0.0),
        tax_amount: po.try_get("tax_amount").unwrap_or(0.0),
        shipping_cost: po.try_get("shipping_cost").unwrap_or(0.0),
        total_amount: po.try_get("total_amount").unwrap_or(0.0),
        payment_terms: po.try_get::<Option<String>>("payment_terms").ok().flatten(),
        expected_date: po.try_get::<Option<String>>("expected_date").ok().flatten(),
        notes: po.try_get::<Option<String>>("notes").ok().flatten(),
        ordered_by_name: po.try_get("ordered_by_name").unwrap_or_else(|_| "Sistem".to_string()),
        created_at: po.try_get("created_at").unwrap_or_default(),
        can_edit: is_draft,
        can_order: is_draft,
        can_cancel: status == "draft" || status == "pending",
        items,
        receipt,
    })
}

fn compute_po_totals(input: &CreatePurchaseInput) -> (f64, Decimal, Decimal, Decimal, Decimal, Decimal, Decimal) {
    let mut subtotal_f = 0.0_f64;
    for line in &input.items {
        let cost_f: f64 = line.unit_cost.to_string().parse().unwrap_or(0.0);
        let item_disc_f: f64 = line.discount_amount.to_string().parse::<f64>().unwrap_or(0.0).max(0.0);
        subtotal_f += (cost_f * f64::from(line.qty) - item_disc_f).max(0.0);
    }

    let disc_val_f: f64 = input.discount_value.to_string().parse::<f64>().unwrap_or(0.0).max(0.0);
    let disc_amt_f = if input.discount_type == "percent" {
        (subtotal_f * disc_val_f.min(100.0) / 100.0).min(subtotal_f)
    } else {
        disc_val_f.min(subtotal_f)
    };
    let after_disc_f = (subtotal_f - disc_amt_f).max(0.0);
    let tax_pct_f: f64 = input
        .tax_percent
        .to_string()
        .parse::<f64>()
        .unwrap_or(0.0)
        .clamp(0.0, 100.0);
    let tax_amt_f = after_disc_f * tax_pct_f / 100.0;
    let ship_f: f64 = input.shipping_cost.to_string().parse::<f64>().unwrap_or(0.0).max(0.0);
    let total_f = after_disc_f + tax_amt_f + ship_f;

    let dec = |v: f64| Decimal::from_str(&format!("{v:.2}")).unwrap_or_else(|_| Decimal::from(0));
    (
        total_f,
        dec(subtotal_f),
        dec(disc_val_f),
        dec(disc_amt_f),
        dec(tax_pct_f),
        dec(tax_amt_f),
        dec(ship_f),
    )
}

async fn validate_purchase(input: &CreatePurchaseInput) -> laravel::Result<Warehouse> {
    let zero = Decimal::from(0);
    let hundred = Decimal::from(100);
    if input.items.is_empty()
        || input
            .items
            .iter()
            .any(|i| i.qty <= 0 || i.unit_cost < zero || i.discount_amount < zero)
    {
        return Err(laravel::abort_with(422, "Periksa daftar item PO: qty harus > 0 dan harga/diskon tidak boleh negatif."));
    }
    if input.discount_type == "percent" && (input.discount_value < zero || input.discount_value > hundred) {
        return Err(laravel::abort_with(422, "Diskon persen PO harus antara 0% sampai 100%."));
    }
    if input.discount_value < zero || input.tax_percent < zero || input.tax_percent > hundred || input.shipping_cost < zero {
        return Err(laravel::abort_with(422, "Nilai diskon, pajak (0-100%), atau ongkos kirim tidak valid."));
    }

    let warehouse = Warehouse::query()
        .filter(Warehouse::id.eq(input.warehouse_id) & Warehouse::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let company_id = warehouse.company_id;
    let supplier_id = input.supplier_id;
    let supplier_exists: bool = db::query!(
        "SELECT EXISTS(SELECT 1 FROM suppliers
         WHERE id = {supplier_id} AND company_id = {company_id} AND deleted_at IS NULL)"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if !supplier_exists {
        laravel::validation::invalid!(supplier_id => "Supplier tidak tersedia. Pilih supplier lain.");
    }

    let mut product_ids: Vec<_> = input.items.iter().map(|item| item.product_id).collect();
    product_ids.sort_unstable();
    product_ids.dedup();
    let count: i64 = db::query!(
        "SELECT COUNT(*) FROM products
         WHERE company_id = {company_id} AND deleted_at IS NULL AND id IN ({...product_ids})"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    if count != product_ids.len() as i64 {
        laravel::validation::invalid!(items => "Ada produk yang tidak tersedia. Periksa daftar produk.");
    }
    Ok(warehouse)
}

pub async fn create_purchase_order_full(input: CreatePurchaseInput, submit_order: bool) -> laravel::Result<Uuid> {
    let warehouse = validate_purchase(&input).await?;
    let po_number =
        db::transaction(async |tx| next_inventory_document(tx, input.warehouse_id, DocumentType::PurchaseOrder).await)
            .await?;

    let (total_f, subtotal_dec, disc_val_dec, disc_amt_dec, tax_pct_dec, tax_amt_dec, ship_dec) =
        compute_po_totals(&input);
    let total_dec = Decimal::from_str(&format!("{total_f:.2}")).unwrap_or_else(|_| Decimal::from(0));
    let po_id = laravel::str::uuid7();
    let now = laravel::now();
    let company_id = warehouse.company_id;
    let warehouse_id = input.warehouse_id;
    let supplier_id = input.supplier_id;
    let actor_id = input.actor_id;
    let status_str = if submit_order { "pending" } else { "draft" };
    let delivery_note = input.delivery_note_no.filter(|s| !s.trim().is_empty());
    let discount_type = if input.discount_type == "percent" {
        "percent".to_string()
    } else {
        "nominal".to_string()
    };
    let payment_terms = input.payment_terms.filter(|s| !s.trim().is_empty());
    let expected_date = parse_optional_date(input.expected_date.as_deref());
    let notes = input.notes.filter(|s| !s.trim().is_empty());

    db::transaction(async |tx| {
        db::query!(
            tx,
            "INSERT INTO purchase_orders (
                id, company_id, warehouse_id, supplier_id, po_number, status,
                subtotal, discount_type, discount_value, discount_amount,
                tax_percent, tax_amount, shipping_cost, total_amount,
                payment_terms, expected_date, notes,
                ordered_by, created_at, updated_at
             )
             VALUES (
                {po_id}, {company_id}, {warehouse_id}, {supplier_id}, {po_number}, {status_str},
                {subtotal_dec}, {discount_type}, {disc_val_dec}, {disc_amt_dec},
                {tax_pct_dec}, {tax_amt_dec}, {ship_dec}, {total_dec},
                {payment_terms}, {expected_date}, {notes},
                {actor_id}, {now}, {now}
             )"
        )
        .update()
        .await?;

        for line in input.items {
            let item_id = laravel::str::uuid7();
            let cost_f: f64 = line.unit_cost.to_string().parse().unwrap_or(0.0);
            let item_disc_f: f64 = line.discount_amount.to_string().parse::<f64>().unwrap_or(0.0).max(0.0);
            let sub_dec = Decimal::from_str(&format!(
                "{:.2}",
                (cost_f * f64::from(line.qty) - item_disc_f).max(0.0)
            ))
            .unwrap_or_else(|_| Decimal::from(0));
            let item_disc_dec =
                Decimal::from_str(&format!("{item_disc_f:.2}")).unwrap_or_else(|_| Decimal::from(0));
            let exp_date = parse_optional_date(line.expired_date.as_deref());
            let clean_batch = line
                .batch_number
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let prod_id = line.product_id;
            let qty = line.qty;
            let unit_cost = line.unit_cost.clone();

            db::query!(
                tx,
                "INSERT INTO purchase_order_items (
                    id, purchase_order_id, product_id, qty, unit_cost, discount_amount, subtotal, batch_number, expired_date
                 )
                 VALUES ({item_id}, {po_id}, {prod_id}, {qty}, {unit_cost}, {item_disc_dec}, {sub_dec}, {clean_batch}, {exp_date})"
            )
            .update()
            .await?;
        }

        if submit_order {
            let gr_id = laravel::str::uuid7();
            let gr_number = next_inventory_document(tx, warehouse_id, DocumentType::GoodsReceipt).await?;
            db::query!(
                tx,
                "INSERT INTO goods_receipts (
                    id, purchase_order_id, warehouse_id, supplier_id, document_number, delivery_note_no, status, received_by, received_at, created_at, updated_at
                 )
                 VALUES ({gr_id}, {po_id}, {warehouse_id}, {supplier_id}, {gr_number}, {delivery_note}, 'pending', {actor_id}, {now}, {now}, {now})"
            )
            .update()
            .await?;

            db::query!(
                tx,
                "INSERT INTO goods_receipt_items
                    (id, goods_receipt_id, purchase_order_item_id, product_id, qty_ordered, qty_received, qty_damaged, batch_number, expired_date, unit_cost, created_at)
                 SELECT gen_random_uuid(), {gr_id}, poi.id, poi.product_id, poi.qty, poi.qty, 0, poi.batch_number, poi.expired_date, poi.unit_cost, {now}
                 FROM purchase_order_items poi
                 WHERE poi.purchase_order_id = {po_id}"
            )
            .update()
            .await?;
        }

        Ok(())
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(company_id),
        branch_id: warehouse.branch_id,
        actor_id: Some(actor_id),
        action: format!("purchase_order.{status_str}"),
        resource_type: "purchase_order".to_string(),
        resource_id: Some(po_id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "po_number": po_number, "status": status_str, "total": total_f })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(po_id)
}

pub async fn submit_purchase_order(po_id: Uuid, actor_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    db::transaction(async |tx| {
        let status: Option<String> = db::query!(tx, "SELECT status FROM purchase_orders WHERE id = {po_id} FOR UPDATE")
            .scalar()
            .await?;
        if status.as_deref() != Some("draft") {
            return Err(laravel::abort(409));
        }

        // Submitting a PO only moves the document forward. Stock is booked exclusively through an
        // approved goods receipt, so no receipt is created here.
        db::query!(
            tx,
            "UPDATE purchase_orders SET status = 'approved', approved_by = {actor_id}, updated_at = {now}
             WHERE id = {po_id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}

pub async fn update_purchase_order(po_id: Uuid, input: CreatePurchaseInput) -> laravel::Result<()> {
    validate_purchase(&input).await?;

    let (total_f, subtotal_dec, disc_val_dec, disc_amt_dec, tax_pct_dec, tax_amt_dec, ship_dec) =
        compute_po_totals(&input);
    let total_dec = Decimal::from_str(&format!("{total_f:.2}")).unwrap_or_else(|_| Decimal::from(0));
    let now = laravel::now();
    let warehouse_id = input.warehouse_id;
    let supplier_id = input.supplier_id;
    let discount_type = if input.discount_type == "percent" {
        "percent".to_string()
    } else {
        "nominal".to_string()
    };
    let payment_terms = input.payment_terms.filter(|s| !s.trim().is_empty());
    let expected_date = parse_optional_date(input.expected_date.as_deref());
    let notes = input.notes.filter(|s| !s.trim().is_empty());

    db::transaction(async |tx| {
        let status: Option<String> = db::query!(
            tx,
            "SELECT status FROM purchase_orders WHERE id = {po_id} FOR UPDATE"
        )
        .scalar()
        .await?;

        if status.as_deref() != Some("draft") {
            return Err(laravel::abort(409));
        }

        db::query!(
            tx,
            "UPDATE purchase_orders
             SET warehouse_id = {warehouse_id},
                 supplier_id = {supplier_id},
                 subtotal = {subtotal_dec},
                 discount_type = {discount_type},
                 discount_value = {disc_val_dec},
                 discount_amount = {disc_amt_dec},
                 tax_percent = {tax_pct_dec},
                 tax_amount = {tax_amt_dec},
                 shipping_cost = {ship_dec},
                 total_amount = {total_dec},
                 payment_terms = {payment_terms},
                 expected_date = {expected_date},
                 notes = {notes},
                 updated_at = {now}
             WHERE id = {po_id}"
        )
        .update()
        .await?;

        db::query!(
            tx,
            "DELETE FROM purchase_order_items WHERE purchase_order_id = {po_id}"
        )
        .update()
        .await?;

        for line in input.items {
            let item_id = laravel::str::uuid7();
            let cost_f: f64 = line.unit_cost.to_string().parse().unwrap_or(0.0);
            let item_disc_f: f64 = line.discount_amount.to_string().parse::<f64>().unwrap_or(0.0).max(0.0);
            let sub_dec = Decimal::from_str(&format!(
                "{:.2}",
                (cost_f * f64::from(line.qty) - item_disc_f).max(0.0)
            ))
            .unwrap_or_else(|_| Decimal::from(0));
            let item_disc_dec =
                Decimal::from_str(&format!("{item_disc_f:.2}")).unwrap_or_else(|_| Decimal::from(0));
            let exp_date = parse_optional_date(line.expired_date.as_deref());
            let clean_batch = line
                .batch_number
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let prod_id = line.product_id;
            let qty = line.qty;
            let unit_cost = line.unit_cost;

            db::query!(
                tx,
                "INSERT INTO purchase_order_items (
                    id, purchase_order_id, product_id, qty, unit_cost, discount_amount, subtotal, batch_number, expired_date
                 )
                 VALUES ({item_id}, {po_id}, {prod_id}, {qty}, {unit_cost}, {item_disc_dec}, {sub_dec}, {clean_batch}, {exp_date})"
            )
            .update()
            .await?;
        }

        Ok(())
    })
    .await
}

/// "Terima" on a PO creates a pending goods receipt. Stock is booked by `approve_goods_receipt`;
/// this function never adds stock on its own.
pub async fn receive_purchase_order(
    po_id: Uuid,
    actor_id: Uuid,
    delivery_note_no: Option<String>,
) -> laravel::Result<Uuid> {
    create_goods_receipt_from_po(po_id, actor_id, delivery_note_no).await
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivablePoOption {
    pub id: String,
    pub po_number: String,
    pub warehouse_name: String,
    pub supplier_name: String,
    pub total_amount: f64,
    pub created_at: String,
    pub items: Vec<PurchaseItemDetail>,
}

pub async fn list_receivable_pos_data(allowed_warehouses: &[Uuid]) -> laravel::Result<Vec<ReceivablePoOption>> {
    let scope_all = allowed_warehouses.is_empty();
    let filter_warehouses = if scope_all {
        vec![Uuid::nil()]
    } else {
        allowed_warehouses.to_vec()
    };
    let po_rows = db::query!(
        "SELECT po.id::text AS id, po.po_number,
                COALESCE(w.name, '-') AS warehouse_name,
                COALESCE(s.name, '-') AS supplier_name,
                COALESCE(po.total_amount, 0)::float8 AS total_amount,
                po.created_at::text AS created_at
         FROM purchase_orders po
         LEFT JOIN warehouses w ON w.id = po.warehouse_id
         LEFT JOIN suppliers s ON s.id = po.supplier_id
         WHERE po.status IN ('approved', 'sent', 'partially_received')
           AND ({scope_all} OR po.warehouse_id IN ({...filter_warehouses}))
           AND NOT EXISTS (
               SELECT 1 FROM goods_receipts gr
               WHERE gr.purchase_order_id = po.id AND gr.status = 'pending'
           )
         ORDER BY po.created_at DESC
         LIMIT 100"
    )
    .select()
    .await?;

    if po_rows.is_empty() {
        return Ok(Vec::new());
    }

    let po_ids = po_rows
        .iter()
        .map(|row| row.try_get::<String>("id"))
        .collect::<Result<Vec<_>, _>>()?;
    let item_rows = db::query!(
        "SELECT poi.purchase_order_id::text AS po_id,
                poi.id::text AS id, poi.product_id::text AS product_id,
                COALESCE(p.sku, '-') AS sku,
                COALESCE(p.name, '-') AS product_name,
                COALESCE(p.unit, 'pcs') AS unit,
                poi.qty,
                COALESCE(poi.unit_cost, 0)::float8 AS unit_cost,
                COALESCE(poi.subtotal, 0)::float8 AS subtotal,
                poi.batch_number, poi.expired_date::text AS expired_date
         FROM purchase_order_items poi
         LEFT JOIN products p ON p.id = poi.product_id
         WHERE poi.purchase_order_id::text IN ({...po_ids})
         ORDER BY p.name ASC"
    )
    .select()
    .await?;

    let mut items_by_po: std::collections::HashMap<String, Vec<PurchaseItemDetail>> = std::collections::HashMap::new();
    for r in item_rows {
        let po_id: String = r.try_get("po_id").unwrap_or_default();
        items_by_po.entry(po_id).or_default().push(PurchaseItemDetail {
            id: r.try_get("id").unwrap_or_default(),
            product_id: r.try_get("product_id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            qty: r.try_get("qty").unwrap_or(0),
            unit_cost: r.try_get("unit_cost").unwrap_or(0.0),
            discount_amount: r.try_get("discount_amount").unwrap_or(0.0),
            subtotal: r.try_get("subtotal").unwrap_or(0.0),
            batch_number: r.try_get::<Option<String>>("batch_number").ok().flatten(),
            expired_date: r.try_get::<Option<String>>("expired_date").ok().flatten(),
        });
    }

    Ok(po_rows
        .into_iter()
        .map(|r| {
            let id: String = r.try_get("id").unwrap_or_default();
            let items = items_by_po.remove(&id).unwrap_or_default();
            ReceivablePoOption {
                id,
                po_number: r.try_get("po_number").unwrap_or_default(),
                warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
                supplier_name: r.try_get("supplier_name").unwrap_or_default(),
                total_amount: r.try_get("total_amount").unwrap_or(0.0),
                created_at: r.try_get("created_at").unwrap_or_default(),
                items,
            }
        })
        .collect())
}

pub async fn create_goods_receipt_from_po(
    po_id: Uuid,
    actor_id: Uuid,
    delivery_note_no: Option<String>,
) -> laravel::Result<Uuid> {
    let gr_id = laravel::str::uuid7();
    let now = laravel::now();
    let delivery_note = delivery_note_no.filter(|s| !s.trim().is_empty());

    db::transaction(async |tx| {
        let po_row = db::query!(
            tx,
            "SELECT warehouse_id, supplier_id, status FROM purchase_orders WHERE id = {po_id} FOR UPDATE"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;

        let status: String = po_row.try_get("status").unwrap_or_default();
        // Only an approved PO may be received; draft receiving was the source of the double path.
        if !matches!(status.as_str(), "approved" | "sent" | "partially_received") {
            return Err(laravel::abort(409));
        }

        let active_receipt_exists: bool = db::query!(
            tx,
            "SELECT EXISTS(
                SELECT 1 FROM goods_receipts
                WHERE purchase_order_id = {po_id} AND status = 'pending'
            )"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if active_receipt_exists {
            return Err(laravel::abort(409));
        }

        let has_items: bool = db::query!(
            tx,
            "SELECT EXISTS(SELECT 1 FROM purchase_order_items WHERE purchase_order_id = {po_id})"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !has_items {
            return Err(laravel::abort(422));
        }

        let warehouse_id: Uuid = po_row.try_get("warehouse_id")?;
        let supplier_id: Uuid = po_row.try_get("supplier_id")?;

        let gr_number = next_inventory_document(tx, warehouse_id, DocumentType::GoodsReceipt).await?;
        db::query!(
            tx,
            "INSERT INTO goods_receipts (id, purchase_order_id, warehouse_id, supplier_id, document_number, delivery_note_no, status, received_by, received_at, created_at, updated_at)
             VALUES ({gr_id}, {po_id}, {warehouse_id}, {supplier_id}, {gr_number}, {delivery_note}, 'pending', {actor_id}, {now}, {now}, {now})"
        )
        .update()
        .await?;

        // Freeze the remaining quantity per PO line into the receipt so approval books exactly what
        // was expected, even if the PO is edited later.
        db::query!(
            tx,
            "INSERT INTO goods_receipt_items
                (id, goods_receipt_id, purchase_order_item_id, product_id, qty_ordered, qty_received, qty_damaged, batch_number, expired_date, unit_cost, created_at)
             SELECT gen_random_uuid(), {gr_id}, poi.id, poi.product_id,
                    GREATEST(poi.qty - COALESCE((
                        SELECT SUM(gri.qty_received)
                        FROM goods_receipt_items gri
                        INNER JOIN goods_receipts gr2 ON gr2.id = gri.goods_receipt_id
                        WHERE gri.purchase_order_item_id = poi.id AND gr2.status = 'approved'
                    ), 0), 0),
                    GREATEST(poi.qty - COALESCE((
                        SELECT SUM(gri.qty_received)
                        FROM goods_receipt_items gri
                        INNER JOIN goods_receipts gr2 ON gr2.id = gri.goods_receipt_id
                        WHERE gri.purchase_order_item_id = poi.id AND gr2.status = 'approved'
                    ), 0), 0),
                    0, poi.batch_number, poi.expired_date, poi.unit_cost, {now}
             FROM purchase_order_items poi
             WHERE poi.purchase_order_id = {po_id}"
        )
        .update()
        .await?;

        Ok(gr_id)
    })
    .await
}

pub async fn approve_goods_receipt(receipt_id: Uuid, approver_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();

    db::transaction(async |tx| {
        let gr_row = db::query!(
            tx,
            "SELECT purchase_order_id, warehouse_id, document_number, status
             FROM goods_receipts
             WHERE id = {receipt_id}
             FOR UPDATE"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;

        let status: String = gr_row.try_get("status").unwrap_or_default();
        if status != "pending" {
            return Err(laravel::abort(409));
        }

        let po_id: Uuid = gr_row
            .try_get::<Option<Uuid>>("purchase_order_id")
            .ok()
            .flatten()
            .ok_or_else(|| laravel::abort(422))?;
        let warehouse_id: Uuid = gr_row.try_get("warehouse_id")?;
        let gr_number: String = gr_row.try_get("document_number")?;

        let _po_locked: Option<String> = db::query!(
            tx,
            "SELECT status FROM purchase_orders WHERE id = {po_id} FOR UPDATE"
        )
        .scalar()
        .await?;

        // Receipt lines were frozen when the receipt was created. Approving books exactly those
        // quantities; the PO is never re-read here, so a later PO edit cannot change what arrived.
        let items = db::query!(
            tx,
            "SELECT id, product_id, qty_ordered, qty_received, qty_damaged, batch_number, expired_date, unit_cost
             FROM goods_receipt_items
             WHERE goods_receipt_id = {receipt_id}
             ORDER BY id"
        )
        .select()
        .await?;

        if items.is_empty() {
            return Err(laravel::abort(422));
        }

        for row in items {
            let prod_id: Uuid = row.try_get("product_id")?;
            let accepted: i32 = row.try_get("qty_received")?;
            let damaged: i32 = row.try_get("qty_damaged")?;
            let unit_cost: Decimal = row.try_get("unit_cost")?;
            let batch_number: Option<String> = row.try_get::<Option<String>>("batch_number").ok().flatten();
            let expired_date: Option<Date> = row.try_get::<Option<Date>>("expired_date").ok().flatten();

            if accepted < 0 || damaged < 0 {
                return Err(laravel::abort(422));
            }
            if accepted == 0 && damaged == 0 {
                continue;
            }

            let batch_id = if let Some(bn) = batch_number {
                let existing_batch = ProductBatch::query()
                    .filter(ProductBatch::product_id.eq(prod_id) & ProductBatch::batch_number.eq(&bn))
                    .first()
                    .await?;
                match existing_batch {
                    Some(batch) => Some(batch.id),
                    None => {
                        let batch = create!(ProductBatch {
                            product_id: prod_id,
                            batch_number: bn,
                            expired_date,
                            cost_price: unit_cost,
                        })
                        .await?;
                        Some(batch.id)
                    }
                }
            } else {
                None
            };

            let _locked: Option<Uuid> = db::query!(
                tx,
                "SELECT id FROM product_stocks WHERE warehouse_id = {warehouse_id} AND product_id = {prod_id} FOR UPDATE"
            )
            .scalar()
            .await?;

            let existing_stock = ProductStock::query()
                .filter(
                    ProductStock::warehouse_id.eq(warehouse_id)
                        & ProductStock::product_id.eq(prod_id)
                        & ProductStock::product_batch_id.eq(batch_id),
                )
                .first()
                .await?;

            let (mut on_hand, mut quarantined) = match existing_stock {
                Some(st) => (st.on_hand_qty, st.quarantined_qty),
                None => (0, 0),
            };

            // Accepted units go to on-hand; damaged units go to quarantine (never sellable).
            on_hand += accepted;
            quarantined += damaged;

            if let Some(mut st) = ProductStock::query()
                .filter(
                    ProductStock::warehouse_id.eq(warehouse_id)
                        & ProductStock::product_id.eq(prod_id)
                        & ProductStock::product_batch_id.eq(batch_id),
                )
                .first()
                .await?
            {
                update!(st {
                    on_hand_qty: on_hand,
                    quarantined_qty: quarantined,
                    updated_at: now.clone(),
                })
                .await?;
            } else {
                create!(ProductStock {
                    warehouse_id,
                    product_id: prod_id,
                    product_batch_id: batch_id,
                    on_hand_qty: on_hand,
                    quarantined_qty: quarantined,
                    updated_at: now.clone(),
                })
                .await?;
            }

            if accepted > 0 {
                create!(StockMovement {
                    warehouse_id,
                    product_id: prod_id,
                    product_batch_id: batch_id,
                    movement_type: "purchase_in",
                    qty_delta: accepted,
                    balance_after: on_hand,
                    document_number: gr_number.clone(),
                    reference_type: Some("goods_receipt".to_string()),
                    reference_id: Some(receipt_id),
                    actor_id: Some(approver_id),
                    created_at: now.clone(),
                })
                .await?;
            }

            if damaged > 0 {
                create!(StockMovement {
                    warehouse_id,
                    product_id: prod_id,
                    product_batch_id: batch_id,
                    movement_type: "purchase_damaged",
                    qty_delta: damaged,
                    balance_after: quarantined,
                    document_number: gr_number.clone(),
                    reference_type: Some("goods_receipt_damaged".to_string()),
                    reference_id: Some(receipt_id),
                    actor_id: Some(approver_id),
                    created_at: now.clone(),
                })
                .await?;
            }
        }

        db::query!(
            tx,
            "UPDATE goods_receipts
             SET status = 'approved', approved_by = {approver_id}, approved_at = {now}, updated_at = {now}
             WHERE id = {receipt_id}"
        )
        .update()
        .await?;

        // PO is only fully received when every line has been satisfied across all receipts.
        let outstanding: i64 = db::query!(
            tx,
            "SELECT COALESCE(SUM(GREATEST(poi.qty - COALESCE((
                        SELECT SUM(gri.qty_received)
                        FROM goods_receipt_items gri
                        INNER JOIN goods_receipts gr2 ON gr2.id = gri.goods_receipt_id
                        WHERE gri.purchase_order_item_id = poi.id
                          AND gr2.status IN ('approved')
                    ), 0), 0)), 0)::bigint
             FROM purchase_order_items poi
             WHERE poi.purchase_order_id = {po_id}"
        )
        .scalar()
        .await?
        .unwrap_or(0);

        let next_po_status = if outstanding > 0 { "partially_received" } else { "received" };
        db::query!(
            tx,
            "UPDATE purchase_orders
             SET status = {next_po_status}, approved_by = {approver_id}, updated_at = {now}
             WHERE id = {po_id}"
        )
        .update()
        .await?;

        Ok(())
    })
    .await
}

pub async fn reject_goods_receipt(receipt_id: Uuid, actor_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    db::transaction(async |tx| {
        let po_id: Option<Uuid> = db::query!(
            tx,
            "UPDATE goods_receipts
             SET status = 'rejected', approved_by = {actor_id}, approved_at = {now}, updated_at = {now}
             WHERE id = {receipt_id} AND status = 'pending'
             RETURNING purchase_order_id"
        )
        .scalar()
        .await?
        .ok_or_else(|| laravel::abort(409))?;

        // Only the combined order-and-receipt path leaves the PO pending.
        if let Some(po_id) = po_id {
            db::query!(
                tx,
                "UPDATE purchase_orders SET status = 'approved', updated_at = {now}
                 WHERE id = {po_id} AND status = 'pending'"
            )
            .update()
            .await?;
        }
        Ok(())
    })
    .await
}

pub async fn cancel_purchase_order(po_id: Uuid, actor_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    let updated = db::query!(
        // A purchase order may be cancelled until goods have actually been received. `pending` was
        // never a PO status, so the previous filter made every submitted PO impossible to cancel.
        "UPDATE purchase_orders
         SET status = 'cancelled', updated_at = {now}
         WHERE id = {po_id} AND status IN ('draft', 'approved')"
    )
    .update()
    .await?;

    if updated == 0 {
        return Err(laravel::abort(409));
    }

    let _ = db::query!(
        "UPDATE goods_receipts
         SET status = 'rejected', approved_by = {actor_id}, approved_at = {now}, updated_at = {now}
         WHERE purchase_order_id = {po_id} AND status = 'pending'"
    )
    .update()
    .await;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: None,
        actor_id: Some(actor_id),
        action: "purchase_order.cancelled".to_string(),
        resource_type: "purchase_order".to_string(),
        resource_id: Some(po_id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "status": "cancelled" })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductDetailData {
    pub id: String,
    pub category_id: Option<String>,
    pub category_name: String,
    pub sku: String,
    pub name: String,
    pub unit: String,
    pub purchase_price: f64,
    pub sell_price: f64,
    pub min_stock: i32,
    pub requires_prescription: bool,
    pub track_expiry: bool,
    pub is_active: bool,
    pub total_stock: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierDetailData {
    pub id: String,
    pub code: String,
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub payment_terms_days: i32,
    pub is_active: bool,
    pub po_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptItemRow {
    pub id: String,
    pub sku: String,
    pub product_name: String,
    pub unit: String,
    pub qty_ordered: i32,
    pub qty_received: i32,
    pub qty_damaged: i32,
    pub batch_number: Option<String>,
    pub expired_date: Option<String>,
}

pub struct ReceiptDetailData {
    pub receipt: ReceiptListRow,
    pub items: Vec<ReceiptItemRow>,
    pub movements: Vec<StockMovementRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptListRow {
    pub id: String,
    pub document_number: String,
    pub po_id: Option<String>,
    pub po_number: Option<String>,
    pub warehouse_id: String,
    pub warehouse_name: String,
    pub supplier_name: String,
    pub delivery_note_no: Option<String>,
    pub status: String,
    pub received_by_name: String,
    pub received_at: String,
    pub approved_by_name: Option<String>,
    pub approved_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferItemDetail {
    pub id: String,
    pub sku: String,
    pub product_name: String,
    pub unit: String,
    pub qty_sent: i32,
    pub qty_received: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferDetailData {
    pub id: String,
    pub document_number: String,
    pub source_warehouse_id: String,
    pub destination_warehouse_id: String,
    pub source_warehouse_name: String,
    pub destination_warehouse_name: String,
    pub status: String,
    pub created_by_name: String,
    pub created_at: String,
    pub dispatched_at: Option<String>,
    pub received_at: Option<String>,
    pub items: Vec<TransferItemDetail>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpnameItemDetail {
    pub id: String,
    pub sku: String,
    pub product_name: String,
    pub unit: String,
    pub system_qty: i32,
    pub physical_qty: i32,
    pub variance_qty: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpnameDetailData {
    pub id: String,
    pub document_number: String,
    pub warehouse_id: String,
    pub warehouse_name: String,
    pub pic_name: String,
    pub status: String,
    pub notes: Option<String>,
    pub created_by_name: String,
    pub created_at: String,
    pub items: Vec<OpnameItemDetail>,
}

pub async fn list_products_and_categories(
    search: Option<&str>,
) -> laravel::Result<(Vec<InventoryProductRow>, Vec<InventoryOption>)> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let (product_rows, category_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name,
                        COALESCE(pc.name, 'Umum') AS category_name,
                        p.unit,
                        COALESCE(p.purchase_price, 0)::float8 AS purchase_price,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        p.min_stock, p.requires_prescription, p.track_expiry, p.is_active
                 FROM products p
                 LEFT JOIN product_categories pc ON pc.id = p.category_id
                 WHERE p.deleted_at IS NULL
                   AND (
                     {search_pattern}::text IS NULL
                     OR p.name ILIKE {search_pattern}
                     OR p.sku ILIKE {search_pattern}
                   )
                 ORDER BY p.name ASC
                 LIMIT 120"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, prefix_code AS extra
                 FROM product_categories WHERE deleted_at IS NULL ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let products = product_rows
        .into_iter()
        .map(|r| InventoryProductRow {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            category_name: r.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            purchase_price: r.try_get("purchase_price").unwrap_or(0.0),
            sell_price: r.try_get("sell_price").unwrap_or(0.0),
            min_stock: r.try_get("min_stock").unwrap_or(0),
            requires_prescription: r.try_get("requires_prescription").unwrap_or(false),
            track_expiry: r.try_get("track_expiry").unwrap_or(false),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect();

    let categories = category_rows
        .into_iter()
        .map(|r| InventoryOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    Ok((products, categories))
}

pub async fn get_product_detail(product_id: Uuid) -> laravel::Result<ProductDetailData> {
    let row = db::query!(
        "SELECT p.id::text AS id, p.category_id::text AS category_id,
                COALESCE(pc.name, 'Umum') AS category_name,
                p.sku, p.name, p.unit,
                COALESCE(p.purchase_price, 0)::float8 AS purchase_price,
                COALESCE(p.sell_price, 0)::float8 AS sell_price,
                p.min_stock, p.requires_prescription, p.track_expiry, p.is_active,
                COALESCE((SELECT SUM(on_hand_qty)::bigint FROM product_stocks ps WHERE ps.product_id = p.id), 0) AS total_stock
         FROM products p
         LEFT JOIN product_categories pc ON pc.id = p.category_id
         WHERE p.id = {product_id} AND p.deleted_at IS NULL
         LIMIT 1"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;

    Ok(ProductDetailData {
        id: row.try_get("id").unwrap_or_default(),
        category_id: row.try_get::<Option<String>>("category_id").ok().flatten(),
        category_name: row.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
        sku: row.try_get("sku").unwrap_or_default(),
        name: row.try_get("name").unwrap_or_default(),
        unit: row.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
        purchase_price: row.try_get("purchase_price").unwrap_or(0.0),
        sell_price: row.try_get("sell_price").unwrap_or(0.0),
        min_stock: row.try_get("min_stock").unwrap_or(0),
        requires_prescription: row.try_get("requires_prescription").unwrap_or(false),
        track_expiry: row.try_get("track_expiry").unwrap_or(false),
        is_active: row.try_get("is_active").unwrap_or(true),
        total_stock: row.try_get("total_stock").unwrap_or(0),
    })
}

pub async fn update_inventory_product(product_id: Uuid, input: CreateProductInput) -> laravel::Result<()> {
    let sku = input.sku.trim().to_uppercase();
    let name = input.name.trim().to_string();
    let unit = input.unit.trim().to_string();
    if sku.is_empty() || name.is_empty() {
        return Err(laravel::abort(422));
    }
    let cat_id = input.category_id;
    let buy = input.purchase_price;
    let sell = input.sell_price;
    let min_stock = input.min_stock.max(0);
    let req_rx = input.requires_prescription;
    let track_exp = input.track_expiry;
    let now = laravel::now();

    let updated = db::query!(
        "UPDATE products
         SET category_id = {cat_id}, sku = {sku}, name = {name}, unit = {unit},
             purchase_price = {buy}, sell_price = {sell}, min_stock = {min_stock},
             requires_prescription = {req_rx}, track_expiry = {track_exp}, updated_at = {now}
         WHERE id = {product_id} AND deleted_at IS NULL"
    )
    .update()
    .await?;

    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn update_product_prices_only(
    product_id: Uuid,
    purchase_price: Decimal,
    sell_price: Decimal,
) -> laravel::Result<()> {
    let max_price = Decimal::from(999_999_999_999_i64);
    if purchase_price < Decimal::from(0)
        || sell_price <= Decimal::from(0)
        || purchase_price > max_price
        || sell_price > max_price
    {
        return Err(laravel::abort_with(422, "Harga beli minimal 0 dan harga jual harus > 0."));
    }
    let now = laravel::now();
    let updated = db::query!(
        "UPDATE products
         SET purchase_price = {purchase_price}, sell_price = {sell_price}, updated_at = {now}
         WHERE id = {product_id} AND deleted_at IS NULL"
    )
    .update()
    .await?;
    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn list_suppliers_data(search: Option<&str>) -> laravel::Result<Vec<InventorySupplierRow>> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = db::query!(
        "SELECT id::text AS id, code, name, contact_name, phone, email, payment_terms_days
         FROM suppliers
         WHERE deleted_at IS NULL
           AND ({search_pattern}::text IS NULL OR name ILIKE {search_pattern} OR code ILIKE {search_pattern})
         ORDER BY name ASC
         LIMIT 120"
    )
    .select()
    .await
    .unwrap_or_default();

    Ok(rows
        .into_iter()
        .map(|r| InventorySupplierRow {
            id: r.try_get("id").unwrap_or_default(),
            code: r.try_get("code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            contact_name: r.try_get::<Option<String>>("contact_name").ok().flatten(),
            phone: r.try_get::<Option<String>>("phone").ok().flatten(),
            email: r.try_get::<Option<String>>("email").ok().flatten(),
            payment_terms_days: r.try_get("payment_terms_days").unwrap_or(0),
        })
        .collect())
}

pub async fn get_supplier_detail(supplier_id: Uuid) -> laravel::Result<SupplierDetailData> {
    let row = db::query!(
        "SELECT s.id::text AS id, s.code, s.name, s.contact_name, s.phone, s.email, s.address,
                s.payment_terms_days, s.is_active,
                (SELECT COUNT(*)::bigint FROM purchase_orders po WHERE po.supplier_id = s.id) AS po_count
         FROM suppliers s
         WHERE s.id = {supplier_id} AND s.deleted_at IS NULL
         LIMIT 1"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;

    Ok(SupplierDetailData {
        id: row.try_get("id").unwrap_or_default(),
        code: row.try_get("code").unwrap_or_default(),
        name: row.try_get("name").unwrap_or_default(),
        contact_name: row.try_get::<Option<String>>("contact_name").ok().flatten(),
        phone: row.try_get::<Option<String>>("phone").ok().flatten(),
        email: row.try_get::<Option<String>>("email").ok().flatten(),
        address: row.try_get::<Option<String>>("address").ok().flatten(),
        payment_terms_days: row.try_get("payment_terms_days").unwrap_or(0),
        is_active: row.try_get("is_active").unwrap_or(true),
        po_count: row.try_get("po_count").unwrap_or(0),
    })
}

pub async fn update_inventory_supplier(supplier_id: Uuid, input: CreateSupplierInput) -> laravel::Result<()> {
    let code = input.code.trim().to_uppercase();
    let name = input.name.trim().to_string();
    if code.is_empty() || name.is_empty() || input.payment_terms_days < 0 {
        return Err(laravel::abort_with(422, "Periksa kode, nama supplier, dan termin pembayaran (>= 0)."));
    }
    let company_id = input.company_id;
    let contact = input.contact_name.filter(|s| !s.trim().is_empty());
    let phone = input.phone.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let email = input.email.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let address = input.address.filter(|s| !s.trim().is_empty());
    validate_supplier_contact(phone.as_deref(), email.as_deref())?;
    validate_supplier_code(company_id, &code, Some(supplier_id)).await?;
    let terms = input.payment_terms_days;
    let now = laravel::now();

    let updated = db::query!(
        "UPDATE suppliers
         SET code = {code}, name = {name}, contact_name = {contact}, phone = {phone},
             email = {email}, address = {address}, payment_terms_days = {terms}, updated_at = {now}
         WHERE id = {supplier_id} AND company_id = {company_id} AND deleted_at IS NULL"
    )
    .update()
    .await?;

    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn list_receipts_data(search: Option<&str>) -> laravel::Result<Vec<ReceiptListRow>> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = db::query!(
        "SELECT gr.id::text AS id, gr.document_number,
                gr.purchase_order_id::text AS po_id,
                po.po_number,
                gr.warehouse_id::text AS warehouse_id,
                COALESCE(w.name, '-') AS warehouse_name,
                COALESCE(s.name, '-') AS supplier_name,
                gr.delivery_note_no,
                gr.status,
                COALESCE(u.name, 'Sistem') AS received_by_name,
                gr.received_at::text AS received_at,
                ua.name AS approved_by_name,
                gr.approved_at::text AS approved_at
         FROM goods_receipts gr
         LEFT JOIN purchase_orders po ON po.id = gr.purchase_order_id
         LEFT JOIN warehouses w ON w.id = gr.warehouse_id
         LEFT JOIN suppliers s ON s.id = gr.supplier_id
         LEFT JOIN users u ON u.id = gr.received_by
         LEFT JOIN users ua ON ua.id = gr.approved_by
         WHERE (
           {search_pattern}::text IS NULL
           OR gr.document_number ILIKE {search_pattern}
           OR COALESCE(po.po_number, '') ILIKE {search_pattern}
           OR COALESCE(s.name, '') ILIKE {search_pattern}
         )
         ORDER BY gr.received_at DESC
         LIMIT 60"
    )
    .select()
    .await
    .unwrap_or_default();

    Ok(rows
        .into_iter()
        .map(|r| ReceiptListRow {
            id: r.try_get("id").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            po_id: r.try_get::<Option<String>>("po_id").ok().flatten(),
            po_number: r.try_get::<Option<String>>("po_number").ok().flatten(),
            warehouse_id: r.try_get("warehouse_id").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
            supplier_name: r.try_get("supplier_name").unwrap_or_default(),
            delivery_note_no: r.try_get::<Option<String>>("delivery_note_no").ok().flatten(),
            status: r.try_get("status").unwrap_or_else(|_| "approved".to_string()),
            received_by_name: r.try_get("received_by_name").unwrap_or_else(|_| "Sistem".to_string()),
            received_at: r.try_get("received_at").unwrap_or_default(),
            approved_by_name: r.try_get::<Option<String>>("approved_by_name").ok().flatten(),
            approved_at: r.try_get::<Option<String>>("approved_at").ok().flatten(),
        })
        .collect())
}

pub async fn get_receipt_detail(receipt_id: Uuid) -> laravel::Result<ReceiptDetailData> {
    let (rec_opt, move_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT gr.id::text AS id, gr.document_number,
                        gr.purchase_order_id::text AS po_id,
                        po.po_number,
                        gr.warehouse_id::text AS warehouse_id,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(s.name, '-') AS supplier_name,
                        gr.delivery_note_no,
                        gr.status,
                        COALESCE(u.name, 'Sistem') AS received_by_name,
                        gr.received_at::text AS received_at,
                        ua.name AS approved_by_name,
                        gr.approved_at::text AS approved_at
                 FROM goods_receipts gr
                 LEFT JOIN purchase_orders po ON po.id = gr.purchase_order_id
                 LEFT JOIN warehouses w ON w.id = gr.warehouse_id
                 LEFT JOIN suppliers s ON s.id = gr.supplier_id
                 LEFT JOIN users u ON u.id = gr.received_by
                 LEFT JOIN users ua ON ua.id = gr.approved_by
                 WHERE gr.id = {receipt_id}
                 LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT sm.id::text AS id, sm.document_number,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.sku, '-') AS sku,
                        sm.movement_type, sm.qty_delta, sm.balance_after,
                        sm.created_at::text AS created_at
                 FROM stock_movements sm
                 LEFT JOIN warehouses w ON w.id = sm.warehouse_id
                 LEFT JOIN products p ON p.id = sm.product_id
                 WHERE sm.reference_type = 'goods_receipt' AND sm.reference_id = {receipt_id}
                 ORDER BY p.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let r = rec_opt.ok_or_else(|| laravel::abort(404))?;
    let receipt = ReceiptListRow {
        id: r.try_get("id").unwrap_or_default(),
        document_number: r.try_get("document_number").unwrap_or_default(),
        po_id: r.try_get::<Option<String>>("po_id").ok().flatten(),
        po_number: r.try_get::<Option<String>>("po_number").ok().flatten(),
        warehouse_id: r.try_get("warehouse_id").unwrap_or_default(),
        warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
        supplier_name: r.try_get("supplier_name").unwrap_or_default(),
        delivery_note_no: r.try_get::<Option<String>>("delivery_note_no").ok().flatten(),
        status: r.try_get("status").unwrap_or_else(|_| "approved".to_string()),
        received_by_name: r.try_get("received_by_name").unwrap_or_else(|_| "Sistem".to_string()),
        received_at: r.try_get("received_at").unwrap_or_default(),
        approved_by_name: r.try_get::<Option<String>>("approved_by_name").ok().flatten(),
        approved_at: r.try_get::<Option<String>>("approved_at").ok().flatten(),
    };

    let mut movements: Vec<StockMovementRow> = move_rows
        .into_iter()
        .map(|m| StockMovementRow {
            id: m.try_get("id").unwrap_or_default(),
            document_number: m.try_get("document_number").unwrap_or_default(),
            warehouse_name: m.try_get("warehouse_name").unwrap_or_default(),
            product_name: m.try_get("product_name").unwrap_or_default(),
            sku: m.try_get("sku").unwrap_or_default(),
            movement_type: m.try_get("movement_type").unwrap_or_default(),
            qty_delta: m.try_get("qty_delta").unwrap_or(0),
            balance_after: m.try_get("balance_after").unwrap_or(0),
            created_at: m.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    if movements.is_empty() && receipt.status != "approved" {
        let po_item_rows = db::query!(
            "SELECT gri.id::text AS id, gr.document_number,
                    COALESCE(w.name, '-') AS warehouse_name,
                    COALESCE(p.name, '-') AS product_name,
                    COALESCE(p.sku, '-') AS sku,
                    gri.qty_received AS qty_delta,
                    COALESCE((
                        SELECT SUM(ps.on_hand_qty)::int4
                        FROM product_stocks ps
                        WHERE ps.warehouse_id = gr.warehouse_id AND ps.product_id = gri.product_id
                    ), 0) AS current_stock,
                    gr.received_at::text AS created_at
             FROM goods_receipts gr
             INNER JOIN goods_receipt_items gri ON gri.goods_receipt_id = gr.id
             LEFT JOIN warehouses w ON w.id = gr.warehouse_id
             LEFT JOIN products p ON p.id = gri.product_id
             WHERE gr.id = {receipt_id}
             ORDER BY p.name ASC"
        )
        .select()
        .await
        .unwrap_or_default();

        movements = po_item_rows
            .into_iter()
            .map(|m| {
                let qty_delta: i32 = m.try_get("qty_delta").unwrap_or(0);
                let current_stock: i32 = m.try_get("current_stock").unwrap_or(0);
                StockMovementRow {
                    id: m.try_get("id").unwrap_or_default(),
                    document_number: m.try_get("document_number").unwrap_or_default(),
                    warehouse_name: m.try_get("warehouse_name").unwrap_or_default(),
                    product_name: m.try_get("product_name").unwrap_or_default(),
                    sku: m.try_get("sku").unwrap_or_default(),
                    movement_type: "pending_approval".to_string(),
                    qty_delta,
                    balance_after: current_stock + qty_delta,
                    created_at: m.try_get("created_at").unwrap_or_default(),
                }
            })
            .collect();
    }

    // Line quantities frozen on the receipt, used by the pending preview and the approve screen.
    let item_rows = db::query!(
        "SELECT gri.id::text AS id, COALESCE(p.sku, '-') AS sku,
                COALESCE(p.name, '-') AS product_name,
                COALESCE(p.unit, 'pcs') AS unit,
                gri.qty_ordered, gri.qty_received, gri.qty_damaged,
                gri.batch_number, gri.expired_date::text AS expired_date
         FROM goods_receipt_items gri
         LEFT JOIN products p ON p.id = gri.product_id
         WHERE gri.goods_receipt_id = {receipt_id}
         ORDER BY p.name ASC"
    )
    .select()
    .await
    .unwrap_or_default();

    let items: Vec<ReceiptItemRow> = item_rows
        .into_iter()
        .map(|r| ReceiptItemRow {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            unit: r.try_get("unit").unwrap_or_default(),
            qty_ordered: r.try_get("qty_ordered").unwrap_or(0),
            qty_received: r.try_get("qty_received").unwrap_or(0),
            qty_damaged: r.try_get("qty_damaged").unwrap_or(0),
            batch_number: r.try_get::<Option<String>>("batch_number").ok().flatten(),
            expired_date: r.try_get::<Option<String>>("expired_date").ok().flatten(),
        })
        .collect();

    Ok(ReceiptDetailData {
        receipt,
        items,
        movements,
    })
}

pub async fn get_transfer_detail(transfer_id: Uuid) -> laravel::Result<TransferDetailData> {
    let (hdr_opt, item_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT st.id::text AS id, st.document_number, st.status,
                        st.source_warehouse_id::text AS source_warehouse_id,
                        st.destination_warehouse_id::text AS destination_warehouse_id,
                        COALESCE(src.name, '-') AS source_warehouse_name,
                        COALESCE(dst.name, '-') AS destination_warehouse_name,
                        COALESCE(u.name, 'Sistem') AS created_by_name,
                        st.created_at::text AS created_at,
                        st.dispatched_at::text AS dispatched_at,
                        st.received_at::text AS received_at
                 FROM stock_transfers st
                 LEFT JOIN warehouses src ON src.id = st.source_warehouse_id
                 LEFT JOIN warehouses dst ON dst.id = st.destination_warehouse_id
                 LEFT JOIN users u ON u.id = st.created_by
                 WHERE st.id = {transfer_id}
                 LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT sti.id::text AS id, COALESCE(p.sku, '-') AS sku,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.unit, 'pcs') AS unit,
                        sti.qty_sent, sti.qty_received
                 FROM stock_transfer_items sti
                 LEFT JOIN products p ON p.id = sti.product_id
                 WHERE sti.stock_transfer_id = {transfer_id}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let r = hdr_opt.ok_or_else(|| laravel::abort(404))?;
    Ok(TransferDetailData {
        id: r.try_get("id").unwrap_or_default(),
        document_number: r.try_get("document_number").unwrap_or_default(),
        source_warehouse_id: r.try_get("source_warehouse_id").unwrap_or_default(),
        destination_warehouse_id: r.try_get("destination_warehouse_id").unwrap_or_default(),
        source_warehouse_name: r.try_get("source_warehouse_name").unwrap_or_default(),
        destination_warehouse_name: r.try_get("destination_warehouse_name").unwrap_or_default(),
        status: r.try_get("status").unwrap_or_default(),
        created_by_name: r.try_get("created_by_name").unwrap_or_else(|_| "Sistem".to_string()),
        created_at: r.try_get("created_at").unwrap_or_default(),
        dispatched_at: r.try_get::<Option<String>>("dispatched_at").ok().flatten(),
        received_at: r.try_get::<Option<String>>("received_at").ok().flatten(),
        items: item_rows
            .into_iter()
            .map(|it| TransferItemDetail {
                id: it.try_get("id").unwrap_or_default(),
                sku: it.try_get("sku").unwrap_or_default(),
                product_name: it.try_get("product_name").unwrap_or_default(),
                unit: it.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
                qty_sent: it.try_get("qty_sent").unwrap_or(0),
                qty_received: it.try_get("qty_received").unwrap_or(0),
            })
            .collect(),
    })
}

pub async fn get_opname_detail(opname_id: Uuid) -> laravel::Result<OpnameDetailData> {
    let (hdr_opt, item_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT so.id::text AS id, so.document_number, so.pic_name, so.status, so.notes,
                        so.warehouse_id::text AS warehouse_id,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(u.name, 'Sistem') AS created_by_name,
                        so.created_at::text AS created_at
                 FROM stock_opnames so
                 LEFT JOIN warehouses w ON w.id = so.warehouse_id
                 LEFT JOIN users u ON u.id = so.created_by
                 WHERE so.id = {opname_id}
                 LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT soi.id::text AS id, COALESCE(p.sku, '-') AS sku,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.unit, 'pcs') AS unit,
                        soi.system_qty, soi.physical_qty, soi.variance_qty
                 FROM stock_opname_items soi
                 LEFT JOIN products p ON p.id = soi.product_id
                 WHERE soi.stock_opname_id = {opname_id}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let r = hdr_opt.ok_or_else(|| laravel::abort(404))?;
    Ok(OpnameDetailData {
        id: r.try_get("id").unwrap_or_default(),
        document_number: r.try_get("document_number").unwrap_or_default(),
        warehouse_id: r.try_get("warehouse_id").unwrap_or_default(),
        warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
        pic_name: r.try_get("pic_name").unwrap_or_default(),
        status: r.try_get("status").unwrap_or_default(),
        notes: r.try_get::<Option<String>>("notes").ok().flatten(),
        created_by_name: r.try_get("created_by_name").unwrap_or_else(|_| "Sistem".to_string()),
        created_at: r.try_get("created_at").unwrap_or_default(),
        items: item_rows
            .into_iter()
            .map(|it| OpnameItemDetail {
                id: it.try_get("id").unwrap_or_default(),
                sku: it.try_get("sku").unwrap_or_default(),
                product_name: it.try_get("product_name").unwrap_or_default(),
                unit: it.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
                system_qty: it.try_get("system_qty").unwrap_or(0),
                physical_qty: it.try_get("physical_qty").unwrap_or(0),
                variance_qty: it.try_get("variance_qty").unwrap_or(0),
            })
            .collect(),
    })
}

pub async fn list_stock_movements_filtered(
    allowed_warehouses: &[Uuid],
    direction: &str,
    warehouse_id: Option<Uuid>,
    search: Option<&str>,
) -> laravel::Result<(Vec<StockMovementRow>, Vec<InventoryOption>, Vec<InventoryProductRow>)> {
    let scope_all = allowed_warehouses.is_empty();
    let filter_warehouses = if scope_all {
        vec![Uuid::nil()]
    } else {
        allowed_warehouses.to_vec()
    };
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let is_in = direction == "in";

    let (move_rows, warehouse_rows, product_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT sm.id::text AS id, sm.document_number,
                        COALESCE(w.name, '-') AS warehouse_name,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.sku, '-') AS sku,
                        sm.movement_type, sm.qty_delta, sm.balance_after,
                        sm.created_at::text AS created_at
                 FROM stock_movements sm
                 LEFT JOIN warehouses w ON w.id = sm.warehouse_id
                 LEFT JOIN products p ON p.id = sm.product_id
                 WHERE ({is_in}::bool = TRUE AND sm.qty_delta > 0 OR {is_in}::bool = FALSE AND sm.qty_delta < 0)
                   AND ({warehouse_id}::uuid IS NULL OR sm.warehouse_id = {warehouse_id})
                   AND ({scope_all} OR sm.warehouse_id IN ({...filter_warehouses}))
                   AND (
                     {search_pattern}::text IS NULL
                     OR sm.document_number ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                     OR p.sku ILIKE {search_pattern}
                   )
                 ORDER BY sm.created_at DESC
                 LIMIT 80"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, warehouse_type AS extra
                 FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                   AND ({scope_all} OR id IN ({...filter_warehouses}))
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT p.id::text AS id, p.sku, p.name,
                        COALESCE(pc.name, 'Umum') AS category_name,
                        p.unit,
                        COALESCE(p.purchase_price, 0)::float8 AS purchase_price,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        p.min_stock, p.requires_prescription, p.track_expiry, p.is_active
                 FROM products p
                 LEFT JOIN product_categories pc ON pc.id = p.category_id
                 WHERE p.is_active = TRUE AND p.deleted_at IS NULL
                 ORDER BY p.name ASC LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let movements = move_rows
        .into_iter()
        .map(|r| StockMovementRow {
            id: r.try_get("id").unwrap_or_default(),
            document_number: r.try_get("document_number").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            movement_type: r.try_get("movement_type").unwrap_or_default(),
            qty_delta: r.try_get("qty_delta").unwrap_or(0),
            balance_after: r.try_get("balance_after").unwrap_or(0),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let warehouses = warehouse_rows
        .into_iter()
        .map(|r| InventoryOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    let products = product_rows
        .into_iter()
        .map(|r| InventoryProductRow {
            id: r.try_get("id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            category_name: r.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
            unit: r.try_get("unit").unwrap_or_else(|_| "pcs".to_string()),
            purchase_price: r.try_get("purchase_price").unwrap_or(0.0),
            sell_price: r.try_get("sell_price").unwrap_or(0.0),
            min_stock: r.try_get("min_stock").unwrap_or(0),
            requires_prescription: r.try_get("requires_prescription").unwrap_or(false),
            track_expiry: r.try_get("track_expiry").unwrap_or(false),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect();

    Ok((movements, warehouses, products))
}

pub async fn record_manual_stock_movement(
    warehouse_id: Uuid,
    product_id: Uuid,
    direction: &str,
    qty: i32,
    movement_type: String,
    actor_id: Uuid,
) -> laravel::Result<()> {
    if qty <= 0 {
        return Err(laravel::abort(422));
    }

    let delta = if direction == "in" { qty } else { -qty };
    let ts = Timestamp::now().to_string();
    let suffix: String = ts.chars().filter(|c| c.is_ascii_digit()).rev().take(6).collect();
    let doc_no = if direction == "in" {
        format!("IN-{suffix}")
    } else {
        format!("OUT-{suffix}")
    };
    let now = laravel::now();

    db::transaction(async |tx| {
        let _locked: Option<Uuid> = db::query!(
            tx,
            "SELECT id FROM product_stocks WHERE warehouse_id = {warehouse_id} AND product_id = {product_id} FOR UPDATE"
        )
        .scalar()
        .await?;

        let existing = ProductStock::query()
            .filter(
                ProductStock::warehouse_id.eq(warehouse_id)
                    & ProductStock::product_id.eq(product_id)
                    & ProductStock::product_batch_id.is_null(),
            )
            .first()
            .await?;

        let new_on_hand = if let Some(mut st) = existing {
            if delta < 0 && st.available_qty() < qty {
                return Err(laravel::abort(409));
            }
            let next = st.on_hand_qty + delta;
            update!(st {
                on_hand_qty: next,
                updated_at: now.clone(),
            })
            .await?;
            next
        } else {
            if delta < 0 {
                return Err(laravel::abort(409));
            }
            create!(ProductStock {
                warehouse_id,
                product_id,
                product_batch_id: None,
                on_hand_qty: delta,
                updated_at: now.clone(),
            })
            .await?;
            delta
        };

        create!(StockMovement {
            warehouse_id,
            product_id,
            product_batch_id: None,
            movement_type,
            qty_delta: delta,
            balance_after: new_on_hand,
            document_number: doc_no,
            reference_type: Some("manual".to_string()),
            reference_id: None,
            actor_id: Some(actor_id),
            created_at: now.clone(),
        })
        .await?;

        Ok(())
    })
    .await
}

/// Document numbers come from the shared transactional sequence, so they match the
/// `NNNNN/BRANCH/TYPE/ROMAN/YEAR` format used by the rest of the clinic.
async fn next_inventory_document(
    tx: &mut db::AnyTransaction<'_>,
    warehouse_id: Uuid,
    doc_type: DocumentType,
) -> laravel::Result<String> {
    let row = db::query!(
        tx,
        "SELECT w.company_id, w.branch_id, b.code AS branch_code
         FROM warehouses w
         LEFT JOIN branches b ON b.id = w.branch_id
         WHERE w.id = {warehouse_id}"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;

    let company_id: Uuid = row.try_get("company_id")?;
    let branch_id: Option<Uuid> = row.try_get("branch_id").ok().flatten();
    let branch_code: Option<String> = row.try_get("branch_code").ok().flatten();
    let (branch_id, branch_code) = match (branch_id, branch_code) {
        (Some(id), Some(code)) => (id, code),
        _ => return Err(laravel::abort(422)),
    };

    let (year, month) = document_period(clinic_date_now());
    next_document_number(company_id, branch_id, &branch_code, doc_type, year, month).await
}

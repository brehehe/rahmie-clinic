use laravel::db;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcommerceOption {
    pub id: String,
    pub name: String,
    pub extra: Option<String>,
    pub price: f64,
    pub available_stock: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocationRow {
    pub id: String,
    pub warehouse_id: String,
    pub warehouse_name: String,
    pub product_id: String,
    pub sku: String,
    pub product_name: String,
    pub sell_price: f64,
    pub physical_stock: i32,
    pub allocated_qty: i32,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocationsSummary {
    pub total_skus: i64,
    pub total_allocated: i64,
    pub total_warehouses: i64,
}

pub struct AllocationsPageData {
    pub allocations: Vec<AllocationRow>,
    pub summary: AllocationsSummary,
    pub warehouses: Vec<EcommerceOption>,
    pub products: Vec<EcommerceOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineOrderRow {
    pub id: String,
    pub order_number: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub grand_total: f64,
    pub payment_status: String,
    pub fulfillment_status: String,
    pub tracking_number: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineOrderItemRow {
    pub id: String,
    pub product_id: String,
    pub product_name: String,
    pub qty: i32,
    pub unit_price: f64,
    pub subtotal: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineOrdersSummary {
    pub total_count: i64,
    pub pending_payment_count: i64,
    pub packing_or_pending_count: i64,
    pub total_revenue: f64,
}

pub struct OnlineOrdersPageData {
    pub orders: Vec<OnlineOrderRow>,
    pub summary: OnlineOrdersSummary,
}

pub struct OnlineOrderDetailData {
    pub order: OnlineOrderRow,
    pub items: Vec<OnlineOrderItemRow>,
}

pub struct CreateOnlineOrderLine {
    pub product_id: Uuid,
    pub qty: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CmsContentRow {
    pub id: String,
    pub content_type: String,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub body: Option<String>,
    pub image_url: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub updated_at: String,
}

pub async fn list_allocations_data(
    company_id: Uuid,
    allowed_warehouses: &[Uuid],
    warehouse_id: Option<Uuid>,
    search: Option<&str>,
) -> laravel::Result<AllocationsPageData> {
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

    let (rows, sum_row, wh_rows, prod_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT osa.id::text AS id,
                        osa.warehouse_id::text AS warehouse_id,
                        COALESCE(w.name, '-') AS warehouse_name,
                        osa.product_id::text AS product_id,
                        COALESCE(p.sku, '-') AS sku,
                        COALESCE(p.name, '-') AS product_name,
                        COALESCE(p.sell_price, 0)::float8 AS sell_price,
                        COALESCE((
                            SELECT SUM(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty)::int4
                            FROM product_stocks ps
                            WHERE ps.warehouse_id = osa.warehouse_id AND ps.product_id = osa.product_id
                        ), 0) AS physical_stock,
                        osa.allocated_qty,
                        osa.updated_at::text AS updated_at
                 FROM online_stock_allocations osa
                 INNER JOIN warehouses w ON w.id = osa.warehouse_id
                 INNER JOIN products p ON p.id = osa.product_id
                 WHERE w.company_id = {company_id}
                   AND ({warehouse_id}::uuid IS NULL OR osa.warehouse_id = {warehouse_id})
                   AND (
                     {scope_all}
                     OR osa.warehouse_id IN ({...filter_warehouses})
                   )
                   AND (
                     {search_pattern}::text IS NULL
                     OR p.name ILIKE {search_pattern}
                     OR p.sku ILIKE {search_pattern}
                     OR w.name ILIKE {search_pattern}
                   )
                 ORDER BY p.name ASC, w.name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_skus,
                        COALESCE(SUM(allocated_qty), 0)::bigint AS total_allocated,
                        COUNT(DISTINCT osa.warehouse_id)::bigint AS total_warehouses
                 FROM online_stock_allocations osa
                 INNER JOIN warehouses w ON w.id = osa.warehouse_id
                 WHERE w.company_id = {company_id}
                   AND (
                     {scope_all}
                     OR osa.warehouse_id IN ({...filter_warehouses})
                   )"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, warehouse_type AS extra, 0.0::float8 AS price
                 FROM warehouses
                 WHERE is_active = TRUE AND deleted_at IS NULL
                   AND company_id = {company_id}
                   AND ({scope_all} OR id IN ({...filter_warehouses}))
                 ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, sku AS extra, COALESCE(sell_price, 0)::float8 AS price
                 FROM products
                 WHERE is_active = TRUE AND deleted_at IS NULL AND company_id = {company_id}
                 ORDER BY name ASC LIMIT 120"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let allocations = rows
        .into_iter()
        .map(|r| AllocationRow {
            id: r.try_get("id").unwrap_or_default(),
            warehouse_id: r.try_get("warehouse_id").unwrap_or_default(),
            warehouse_name: r.try_get("warehouse_name").unwrap_or_else(|_| "-".to_string()),
            product_id: r.try_get("product_id").unwrap_or_default(),
            sku: r.try_get("sku").unwrap_or_default(),
            product_name: r.try_get("product_name").unwrap_or_default(),
            sell_price: r.try_get("sell_price").unwrap_or(0.0),
            physical_stock: r.try_get("physical_stock").unwrap_or(0),
            allocated_qty: r.try_get("allocated_qty").unwrap_or(0),
            updated_at: r.try_get("updated_at").unwrap_or_default(),
        })
        .collect();

    let summary = match sum_row {
        Some(r) => AllocationsSummary {
            total_skus: r.try_get("total_skus").unwrap_or(0),
            total_allocated: r.try_get("total_allocated").unwrap_or(0),
            total_warehouses: r.try_get("total_warehouses").unwrap_or(0),
        },
        None => AllocationsSummary {
            total_skus: 0,
            total_allocated: 0,
            total_warehouses: 0,
        },
    };

    macro_rules! map_opts {
        ($rows:expr) => {
            $rows
                .into_iter()
                .map(|r| EcommerceOption {
                    id: r.try_get("id").unwrap_or_default(),
                    name: r.try_get("name").unwrap_or_default(),
                    extra: r.try_get::<Option<String>>("extra").ok().flatten(),
                    price: r.try_get("price").unwrap_or(0.0),
                    available_stock: r.try_get("available_stock").unwrap_or(0),
                })
                .collect()
        };
    }

    Ok(AllocationsPageData {
        allocations,
        summary,
        warehouses: map_opts!(wh_rows),
        products: map_opts!(prod_rows),
    })
}

pub async fn upsert_online_allocation(
    company_id: Uuid,
    warehouse_id: Uuid,
    product_id: Uuid,
    allocated_qty: i32,
) -> laravel::Result<()> {
    if allocated_qty < 0 {
        return Err(laravel::abort(422));
    }

    let owns_warehouse: bool =
        db::query!("SELECT EXISTS(SELECT 1 FROM warehouses WHERE id = {warehouse_id} AND company_id = {company_id})")
            .scalar()
            .await?
            .unwrap_or(false);
    let owns_product: bool =
        db::query!("SELECT EXISTS(SELECT 1 FROM products WHERE id = {product_id} AND company_id = {company_id})")
            .scalar()
            .await?
            .unwrap_or(false);
    if !owns_warehouse || !owns_product {
        return Err(laravel::abort(404));
    }

    let available_stock: i64 = db::query!(
        "SELECT COALESCE(SUM(GREATEST(on_hand_qty - reserved_qty - quarantined_qty, 0)), 0)::bigint
         FROM product_stocks
         WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
    )
    .scalar()
    .await?
    .unwrap_or(0);
    if i64::from(allocated_qty) > available_stock {
        return Err(laravel::abort_with(
            422,
            "Jumlah alokasi e-commerce melebihi stok tersedia di gudang.",
        ));
    }

    let id = laravel::str::uuid7();
    let now = laravel::now();
    db::query!(
        "INSERT INTO online_stock_allocations (id, warehouse_id, product_id, allocated_qty, created_at, updated_at)
         VALUES ({id}, {warehouse_id}, {product_id}, {allocated_qty}, {now}, {now})
         ON CONFLICT (warehouse_id, product_id)
         DO UPDATE SET allocated_qty = {allocated_qty}, updated_at = {now}"
    )
    .update()
    .await?;

    Ok(())
}

pub async fn delete_online_allocation(allocation_id: Uuid, company_id: Uuid) -> laravel::Result<()> {
    let deleted = db::query!(
        "DELETE FROM online_stock_allocations osa
         USING warehouses w
         WHERE osa.id = {allocation_id}
           AND w.id = osa.warehouse_id
           AND w.company_id = {company_id}"
    )
    .update()
    .await?;
    if deleted == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn list_online_orders_data(
    company_id: Uuid,
    payment_status: Option<&str>,
    fulfillment_status: Option<&str>,
    search: Option<&str>,
) -> laravel::Result<OnlineOrdersPageData> {
    let ps_filter = payment_status
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_lowercase);
    let fs_filter = fulfillment_status
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_lowercase);
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let (rows, sum_row) = tokio::join!(
        async {
            db::query!(
                "SELECT id::text AS id, order_number, customer_name, customer_phone,
                        COALESCE(grand_total, 0)::float8 AS grand_total,
                        payment_status, fulfillment_status, tracking_number,
                        created_at::text AS created_at
                 FROM online_orders
                 WHERE company_id = {company_id}
                   AND ({ps_filter}::text IS NULL OR LOWER(payment_status) = {ps_filter})
                   AND ({fs_filter}::text IS NULL OR LOWER(fulfillment_status) = {fs_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR order_number ILIKE {search_pattern}
                     OR customer_name ILIKE {search_pattern}
                     OR customer_phone ILIKE {search_pattern}
                   )
                 ORDER BY created_at DESC
                 LIMIT 80"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_count,
                        COUNT(*) FILTER (WHERE payment_status = 'pending')::bigint AS pending_payment_count,
                        COUNT(*) FILTER (WHERE fulfillment_status IN ('pending', 'packing'))::bigint AS packing_or_pending_count,
                        COALESCE(SUM(grand_total) FILTER (WHERE payment_status = 'paid'), 0)::float8 AS total_revenue
                 FROM online_orders
                 WHERE company_id = {company_id}"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
    );

    let orders = rows
        .into_iter()
        .map(|r| OnlineOrderRow {
            id: r.try_get("id").unwrap_or_default(),
            order_number: r.try_get("order_number").unwrap_or_default(),
            customer_name: r.try_get("customer_name").unwrap_or_default(),
            customer_phone: r.try_get("customer_phone").unwrap_or_default(),
            grand_total: r.try_get("grand_total").unwrap_or(0.0),
            payment_status: r.try_get("payment_status").unwrap_or_default(),
            fulfillment_status: r.try_get("fulfillment_status").unwrap_or_default(),
            tracking_number: r.try_get::<Option<String>>("tracking_number").ok().flatten(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let summary = match sum_row {
        Some(r) => OnlineOrdersSummary {
            total_count: r.try_get("total_count").unwrap_or(0),
            pending_payment_count: r.try_get("pending_payment_count").unwrap_or(0),
            packing_or_pending_count: r.try_get("packing_or_pending_count").unwrap_or(0),
            total_revenue: r.try_get("total_revenue").unwrap_or(0.0),
        },
        None => OnlineOrdersSummary {
            total_count: 0,
            pending_payment_count: 0,
            packing_or_pending_count: 0,
            total_revenue: 0.0,
        },
    };

    Ok(OnlineOrdersPageData { orders, summary })
}

pub async fn list_online_order_products(company_id: Uuid) -> laravel::Result<Vec<EcommerceOption>> {
    let rows = db::query!(
        "SELECT p.id::text AS id, p.name, p.sku AS extra, COALESCE(p.sell_price, 0)::float8 AS price,
                COALESCE((
                    SELECT SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0))::int4
                    FROM product_stocks ps
                    INNER JOIN warehouses w ON w.id = ps.warehouse_id
                    LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
                    WHERE ps.product_id = p.id
                      AND w.company_id = {company_id}
                      AND w.is_active = TRUE
                      AND w.deleted_at IS NULL
                      AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)
                ), 0) AS available_stock
         FROM products p
         WHERE p.is_active = TRUE AND p.deleted_at IS NULL AND p.company_id = {company_id}
         ORDER BY p.name ASC LIMIT 120"
    )
    .select()
    .await
    .unwrap_or_default();

    Ok(rows
        .into_iter()
        .map(|r| EcommerceOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            extra: r.try_get::<Option<String>>("extra").ok().flatten(),
            price: r.try_get("price").unwrap_or(0.0),
            available_stock: r.try_get("available_stock").unwrap_or(0),
        })
        .collect())
}

pub async fn create_online_order(
    company_id: Uuid,
    customer_name: String,
    customer_phone: String,
    items: Vec<CreateOnlineOrderLine>,
) -> laravel::Result<Uuid> {
    let clean_name = customer_name.trim().to_string();
    let clean_phone = customer_phone.trim().to_string();
    if clean_name.is_empty() || clean_phone.is_empty() || items.is_empty() || items.iter().any(|i| i.qty <= 0) {
        return Err(laravel::abort_with(
            422,
            "Nama pelanggan, nomor HP, dan daftar produk (qty > 0) wajib diisi.",
        ));
    }

    let order_id = laravel::str::uuid7();
    let order_number = format!("OL-{:X}", order_id.simple());
    let now = laravel::now();

    db::transaction(async |tx| {
        let product_ids: Vec<_> = items.iter().map(|line| line.product_id).collect();
        let products = crate::models::Product::query()
            .filter(crate::models::Product::id.is_in(product_ids) & crate::models::Product::company_id.eq(company_id)
                & crate::models::Product::is_active.eq(true) & crate::models::Product::deleted_at.is_null())
            .get()
            .await?
            .into_iter()
            .map(|product| (product.id, product))
            .collect::<std::collections::HashMap<_, _>>();
        let mut requested_by_product: std::collections::HashMap<Uuid, i32> = std::collections::HashMap::new();
        for line in &items {
            *requested_by_product.entry(line.product_id).or_insert(0) += line.qty;
        }
        for (pid, req_qty) in requested_by_product {
            let product = products
                .get(&pid)
                .ok_or_else(|| laravel::abort(404))?;
            let available: i32 = db::query!(
                tx,
                "SELECT COALESCE(SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0)), 0)::int4
                 FROM product_stocks ps
                 INNER JOIN warehouses w ON w.id = ps.warehouse_id
                 LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
                 WHERE ps.product_id = {pid}
                   AND w.company_id = {company_id}
                   AND w.is_active = TRUE
                   AND w.deleted_at IS NULL
                   AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)"
            )
            .scalar()
            .await?
            .unwrap_or(0);
            if req_qty > available {
                return Err(laravel::abort_with(
                    422,
                    format!(
                        "Stok global tidak mencukupi untuk {}: diminta {} pcs, tersedia {} pcs.",
                        product.name, req_qty, available
                    ),
                ));
            }
        }
        let mut priced = Vec::with_capacity(items.len());
        let mut grand_total = Decimal::from(0);
        for line in items {
            let product = products.get(&line.product_id).ok_or_else(|| laravel::abort(404))?;
            let subtotal = product.sell_price.clone() * Decimal::from(line.qty);
            grand_total += subtotal.clone();
            priced.push((product, line.qty, subtotal));
        }

        db::query!(
            tx,
            "INSERT INTO online_orders (
                id, company_id, order_number, customer_name, customer_phone, grand_total,
                payment_status, fulfillment_status, created_at, updated_at
             )
             VALUES (
                {order_id}, {company_id}, {order_number}, {clean_name}, {clean_phone}, {grand_total},
                'pending', 'pending', {now}, {now}
             )"
        )
        .update()
        .await?;

        for (product, qty, subtotal) in priced {
            let item_id = laravel::str::uuid7();
            db::query!(
                tx,
                "INSERT INTO online_order_items (id, online_order_id, product_id, product_name, qty, unit_price, subtotal)
                 VALUES ({item_id}, {order_id}, {product.id}, {product.name}, {qty}, {product.sell_price}, {subtotal})"
            )
            .update()
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(order_id)
}

pub async fn get_online_order_detail(order_id: Uuid, company_id: Uuid) -> laravel::Result<OnlineOrderDetailData> {
    let (order_opt, item_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT id::text AS id, order_number, customer_name, customer_phone,
                        COALESCE(grand_total, 0)::float8 AS grand_total,
                        payment_status, fulfillment_status, tracking_number,
                        created_at::text AS created_at
                 FROM online_orders WHERE id = {order_id} AND company_id = {company_id} LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
        async {
            db::query!(
                "SELECT id::text AS id, product_id::text AS product_id, product_name, qty,
                        COALESCE(unit_price, 0)::float8 AS unit_price,
                        COALESCE(subtotal, 0)::float8 AS subtotal
                 FROM online_order_items WHERE online_order_id = {order_id} ORDER BY product_name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let r = order_opt.ok_or_else(|| laravel::abort(404))?;
    let order = OnlineOrderRow {
        id: r.try_get("id").unwrap_or_default(),
        order_number: r.try_get("order_number").unwrap_or_default(),
        customer_name: r.try_get("customer_name").unwrap_or_default(),
        customer_phone: r.try_get("customer_phone").unwrap_or_default(),
        grand_total: r.try_get("grand_total").unwrap_or(0.0),
        payment_status: r.try_get("payment_status").unwrap_or_default(),
        fulfillment_status: r.try_get("fulfillment_status").unwrap_or_default(),
        tracking_number: r.try_get::<Option<String>>("tracking_number").ok().flatten(),
        created_at: r.try_get("created_at").unwrap_or_default(),
    };

    let items = item_rows
        .into_iter()
        .map(|it| OnlineOrderItemRow {
            id: it.try_get("id").unwrap_or_default(),
            product_id: it.try_get("product_id").unwrap_or_default(),
            product_name: it.try_get("product_name").unwrap_or_default(),
            qty: it.try_get("qty").unwrap_or(0),
            unit_price: it.try_get("unit_price").unwrap_or(0.0),
            subtotal: it.try_get("subtotal").unwrap_or(0.0),
        })
        .collect();

    Ok(OnlineOrderDetailData { order, items })
}

pub async fn update_online_order_status(
    order_id: Uuid,
    company_id: Uuid,
    payment_status: Option<String>,
    fulfillment_status: Option<String>,
    tracking_number: Option<String>,
) -> laravel::Result<()> {
    let clean_resi = tracking_number.as_deref().map(str::trim).filter(|s| !s.is_empty());

    db::transaction(async |tx| {
        let order = db::query!(
            tx,
            "SELECT payment_status, fulfillment_status, tracking_number
             FROM online_orders WHERE id = {order_id} AND company_id = {company_id} FOR UPDATE"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;
        let current_payment: String = order.try_get("payment_status")?;
        let current_fulfillment: String = order.try_get("fulfillment_status")?;
        let current_tracking: Option<String> = order.try_get("tracking_number")?;
        let payment = payment_status.as_deref().unwrap_or(&current_payment);
        let fulfillment = fulfillment_status.as_deref().unwrap_or(&current_fulfillment);

        if !matches!(payment, "pending" | "paid" | "cancelled")
            || !matches!(fulfillment, "pending" | "packing" | "shipped" | "delivered")
        {
            return Err(laravel::abort(422));
        }
        if current_payment != payment && current_payment != "pending" {
            return Err(laravel::abort(409));
        }
        if current_fulfillment != fulfillment
            && !matches!(
                (current_fulfillment.as_str(), fulfillment),
                ("pending", "packing") | ("packing", "shipped") | ("shipped", "delivered")
            )
        {
            return Err(laravel::abort(409));
        }
        if fulfillment != "pending" && payment != "paid" {
            return Err(laravel::abort(409));
        }

        let tracking = clean_resi
            .or(current_tracking.as_deref())
            .filter(|tracking| !tracking.trim().is_empty());
        if matches!(fulfillment, "shipped" | "delivered") && tracking.is_none() {
            return Err(laravel::abort(422));
        }
        if payment == "cancelled" && clean_resi.is_some() {
            return Err(laravel::abort(409));
        }

        let now = laravel::now();
        db::query!(
            tx,
            "UPDATE online_orders
             SET payment_status = {payment}, fulfillment_status = {fulfillment}, tracking_number = {tracking},
                 updated_at = {now}
             WHERE id = {order_id} AND company_id = {company_id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}

pub async fn list_cms_contents_data(
    company_id: Uuid,
    content_type: Option<&str>,
) -> laravel::Result<Vec<CmsContentRow>> {
    let ct_filter = content_type
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_lowercase);

    let rows = db::query!(
        "SELECT id::text AS id, content_type, title, slug, summary, body, image_url,
                sort_order, is_published, updated_at::text AS updated_at
         FROM cms_contents
         WHERE company_id = {company_id}
           AND ({ct_filter}::text IS NULL OR LOWER(content_type) = {ct_filter})
         ORDER BY sort_order ASC, updated_at DESC
         LIMIT 100"
    )
    .select()
    .await
    .unwrap_or_default();

    Ok(rows
        .into_iter()
        .map(|r| CmsContentRow {
            id: r.try_get("id").unwrap_or_default(),
            content_type: r.try_get("content_type").unwrap_or_else(|_| "banner".to_string()),
            title: r.try_get("title").unwrap_or_default(),
            slug: r.try_get("slug").unwrap_or_default(),
            summary: r.try_get::<Option<String>>("summary").ok().flatten(),
            body: r.try_get::<Option<String>>("body").ok().flatten(),
            image_url: r.try_get::<Option<String>>("image_url").ok().flatten(),
            sort_order: r.try_get("sort_order").unwrap_or(0),
            is_published: r.try_get("is_published").unwrap_or(true),
            updated_at: r.try_get("updated_at").unwrap_or_default(),
        })
        .collect())
}

#[allow(clippy::too_many_arguments)]
pub async fn create_cms_content(
    company_id: Uuid,
    content_type: String,
    title: String,
    slug: Option<String>,
    summary: Option<String>,
    body: Option<String>,
    image_url: Option<String>,
    sort_order: i32,
    is_published: bool,
) -> laravel::Result<Uuid> {
    let clean_title = title.trim().to_string();
    if clean_title.is_empty() {
        return Err(laravel::abort_with(422, "Judul konten wajib diisi."));
    }
    let clean_type = content_type.trim().to_lowercase();
    if !matches!(
        clean_type.as_str(),
        "banner" | "artikel" | "article" | "promo_halaman" | "promo" | "faq" | "page"
    ) {
        return Err(laravel::abort_with(422, "Tipe konten CMS tidak valid."));
    }
    for text in [summary.as_deref(), body.as_deref()].into_iter().flatten() {
        let lower = text.to_ascii_lowercase();
        if lower.contains("<script") || lower.contains("javascript:") || lower.contains("onerror=") || lower.contains("onload=") {
            return Err(laravel::abort_with(422, "Konten tidak boleh mengandung skrip berbahaya."));
        }
    }
    let clean_slug = slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .unwrap_or_else(|| {
            clean_title
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect::<String>()
        });
    let clean_summary = summary
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let clean_body = body
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let clean_img = image_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if let Some(ref url) = clean_img {
        let lower = url.to_ascii_lowercase();
        if !lower.starts_with("https://") && !lower.starts_with("http://") && !lower.starts_with('/') {
            return Err(laravel::abort_with(422, "URL gambar harus diawali https://, http://, atau /."));
        }
    }
    let dup_slug: bool = db::query!(
        "SELECT EXISTS(SELECT 1 FROM cms_contents WHERE company_id = {company_id} AND LOWER(slug) = {clean_slug})"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if dup_slug {
        return Err(laravel::abort_with(422, "Slug konten sudah digunakan."));
    }
    let id = laravel::str::uuid7();
    let now = laravel::now();

    db::query!(
        "INSERT INTO cms_contents (
            id, company_id, content_type, title, slug, summary, body, image_url, sort_order, is_published, created_at, updated_at
         )
         VALUES (
            {id}, {company_id}, {clean_type}, {clean_title}, {clean_slug}, {clean_summary}, {clean_body}, {clean_img}, {sort_order}, {is_published}, {now}, {now}
         )"
    )
    .update()
    .await?;

    Ok(id)
}

pub async fn toggle_cms_content(content_id: Uuid, company_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    let updated = db::query!(
        "UPDATE cms_contents
         SET is_published = NOT is_published, updated_at = {now}
         WHERE id = {content_id} AND company_id = {company_id}"
    )
    .update()
    .await?;
    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn delete_cms_content(content_id: Uuid, company_id: Uuid) -> laravel::Result<()> {
    let deleted = db::query!("DELETE FROM cms_contents WHERE id = {content_id} AND company_id = {company_id}")
        .update()
        .await?;
    if deleted == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

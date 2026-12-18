use laravel::db;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketingOption {
    pub id: String,
    pub name: String,
    pub extra: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromotionRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub start_at: String,
    pub end_at: String,
    pub is_active: bool,
    pub item_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromotionSummary {
    pub total_count: i64,
    pub active_count: i64,
    pub total_items: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromotionItemRow {
    pub id: String,
    pub promotion_id: String,
    pub promotion_name: String,
    pub target_type: String,
    pub target_id: String,
    pub target_name: String,
    pub discount_type: String,
    pub discount_amount: f64,
}

pub struct EventsPageData {
    pub promotions: Vec<PromotionRow>,
    pub summary: PromotionSummary,
}

pub struct PromotionDetailData {
    pub promotion: PromotionRow,
    pub items: Vec<PromotionItemRow>,
    pub products: Vec<MarketingOption>,
    pub treatments: Vec<MarketingOption>,
}

pub struct EventDiscountsPageData {
    pub items: Vec<PromotionItemRow>,
    pub promotions: Vec<MarketingOption>,
    pub products: Vec<MarketingOption>,
    pub treatments: Vec<MarketingOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberDiscountRow {
    pub id: String,
    pub membership_tier: String,
    pub target_type: String,
    pub discount_type: String,
    pub discount_value: f64,
    pub min_spend: f64,
    pub is_active: bool,
}

pub async fn list_events_data(
    company_id: Uuid,
    status: Option<&str>,
    search: Option<&str>,
) -> laravel::Result<EventsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let active_filter: Option<bool> = match status.map(str::trim) {
        Some("active") => Some(true),
        Some("inactive") => Some(false),
        _ => None,
    };

    let (rows, sum_row) = tokio::join!(
        async {
            db::query!(
                "SELECT p.id::text AS id, p.name, p.description,
                        p.start_at::text AS start_at, p.end_at::text AS end_at, p.is_active,
                        (SELECT COUNT(*)::bigint FROM promotion_items pi WHERE pi.promotion_id = p.id) AS item_count
                 FROM promotions p
                 WHERE p.company_id = {company_id}
                   AND ({active_filter}::bool IS NULL OR p.is_active = {active_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR p.name ILIKE {search_pattern}
                     OR COALESCE(p.description, '') ILIKE {search_pattern}
                   )
                 ORDER BY p.start_at DESC
                 LIMIT 80"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_count,
                        COUNT(*) FILTER (WHERE is_active = TRUE)::bigint AS active_count,
                        (SELECT COUNT(*)::bigint FROM promotion_items) AS total_items
                 FROM promotions
                 WHERE company_id = {company_id}"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
    );

    let promotions = rows
        .into_iter()
        .map(|r| PromotionRow {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            description: r.try_get::<Option<String>>("description").ok().flatten(),
            start_at: r.try_get("start_at").unwrap_or_default(),
            end_at: r.try_get("end_at").unwrap_or_default(),
            is_active: r.try_get("is_active").unwrap_or(true),
            item_count: r.try_get("item_count").unwrap_or(0),
        })
        .collect();

    let summary = match sum_row {
        Some(r) => PromotionSummary {
            total_count: r.try_get("total_count").unwrap_or(0),
            active_count: r.try_get("active_count").unwrap_or(0),
            total_items: r.try_get("total_items").unwrap_or(0),
        },
        None => PromotionSummary {
            total_count: 0,
            active_count: 0,
            total_items: 0,
        },
    };

    Ok(EventsPageData { promotions, summary })
}

pub async fn get_event_detail(promotion_id: Uuid, company_id: Uuid) -> laravel::Result<PromotionDetailData> {
    let (promo_opt, item_rows, prod_rows, treat_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT p.id::text AS id, p.name, p.description,
                        p.start_at::text AS start_at, p.end_at::text AS end_at, p.is_active,
                        (SELECT COUNT(*)::bigint FROM promotion_items pi WHERE pi.promotion_id = p.id) AS item_count
                 FROM promotions p
                 WHERE p.id = {promotion_id}
                   AND p.company_id = {company_id}
                 LIMIT 1"
            )
            .select()
            .await
            .ok()
            .and_then(|r| r.into_iter().next())
        },
        async {
            db::query!(
                "SELECT pi.id::text AS id, pi.promotion_id::text AS promotion_id,
                        p.name AS promotion_name,
                        pi.target_type, pi.target_id::text AS target_id,
                        COALESCE(pr.name, tr.name, '-') AS target_name,
                        COALESCE(pi.discount_type, 'nominal') AS discount_type,
                        COALESCE(pi.discount_amount, 0)::float8 AS discount_amount
                 FROM promotion_items pi
                 INNER JOIN promotions p ON p.id = pi.promotion_id
                 LEFT JOIN products pr ON pi.target_type = 'product' AND pr.id = pi.target_id
                 LEFT JOIN treatments tr ON pi.target_type = 'treatment' AND tr.id = pi.target_id
                 WHERE pi.promotion_id = {promotion_id}
                   AND p.company_id = {company_id}
                 ORDER BY pi.target_type ASC, target_name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, sku AS extra
                 FROM products WHERE is_active = TRUE AND deleted_at IS NULL ORDER BY name ASC LIMIT 120"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, code AS extra
                 FROM treatments WHERE is_active = TRUE AND deleted_at IS NULL ORDER BY name ASC LIMIT 120"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let pr = promo_opt.ok_or_else(|| laravel::abort(404))?;
    let promotion = PromotionRow {
        id: pr.try_get("id").unwrap_or_default(),
        name: pr.try_get("name").unwrap_or_default(),
        description: pr.try_get::<Option<String>>("description").ok().flatten(),
        start_at: pr.try_get("start_at").unwrap_or_default(),
        end_at: pr.try_get("end_at").unwrap_or_default(),
        is_active: pr.try_get("is_active").unwrap_or(true),
        item_count: pr.try_get("item_count").unwrap_or(0),
    };

    let items = item_rows
        .into_iter()
        .map(|r| PromotionItemRow {
            id: r.try_get("id").unwrap_or_default(),
            promotion_id: r.try_get("promotion_id").unwrap_or_default(),
            promotion_name: r.try_get("promotion_name").unwrap_or_default(),
            target_type: r.try_get("target_type").unwrap_or_default(),
            target_id: r.try_get("target_id").unwrap_or_default(),
            target_name: r.try_get("target_name").unwrap_or_default(),
            discount_type: r.try_get("discount_type").unwrap_or_else(|_| "nominal".to_string()),
            discount_amount: r.try_get("discount_amount").unwrap_or(0.0),
        })
        .collect();

    macro_rules! map_opts {
        ($rows:expr) => {
            $rows
                .into_iter()
                .map(|r| MarketingOption {
                    id: r.try_get("id").unwrap_or_default(),
                    name: r.try_get("name").unwrap_or_default(),
                    extra: r.try_get::<Option<String>>("extra").ok().flatten(),
                })
                .collect()
        };
    }

    Ok(PromotionDetailData {
        promotion,
        items,
        products: map_opts!(prod_rows),
        treatments: map_opts!(treat_rows),
    })
}

pub async fn create_promotion_event(
    company_id: Uuid,
    name: String,
    description: Option<String>,
    start_at: String,
    end_at: String,
    is_active: bool,
) -> laravel::Result<Uuid> {
    let clean_name = name.trim().to_string();
    if clean_name.is_empty() {
        return Err(laravel::abort(422));
    }
    let valid_range: bool = db::query!("SELECT ({end_at}::timestamptz >= {start_at}::timestamptz)")
        .scalar()
        .await?
        .unwrap_or(false);
    if !valid_range {
        return Err(laravel::abort_with(
            422,
            "Tanggal selesai event tidak boleh lebih awal dari tanggal mulai.",
        ));
    }

    let id = laravel::str::uuid7();
    let now = laravel::now();
    let clean_desc = description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    db::query!(
        "INSERT INTO promotions (id, company_id, name, description, start_at, end_at, is_active, created_at, updated_at)
         VALUES ({id}, {company_id}, {clean_name}, {clean_desc}, {start_at}::timestamptz, {end_at}::timestamptz, {is_active}, {now}, {now})"
    )
    .update()
    .await?;

    Ok(id)
}

pub async fn update_promotion_event(
    promotion_id: Uuid,
    company_id: Uuid,
    name: String,
    description: Option<String>,
    start_at: String,
    end_at: String,
    is_active: bool,
) -> laravel::Result<()> {
    let clean_name = name.trim().to_string();
    if clean_name.is_empty() {
        return Err(laravel::abort(422));
    }
    let valid_range: bool = db::query!("SELECT ({end_at}::timestamptz >= {start_at}::timestamptz)")
        .scalar()
        .await?
        .unwrap_or(false);
    if !valid_range {
        return Err(laravel::abort_with(
            422,
            "Tanggal selesai event tidak boleh lebih awal dari tanggal mulai.",
        ));
    }

    let now = laravel::now();
    let clean_desc = description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let updated = db::query!(
        "UPDATE promotions
         SET name = {clean_name},
             description = {clean_desc},
             start_at = {start_at}::timestamptz,
             end_at = {end_at}::timestamptz,
             is_active = {is_active},
             updated_at = {now}
         WHERE id = {promotion_id}
           AND company_id = {company_id}"
    )
    .update()
    .await?;

    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn toggle_promotion_event(promotion_id: Uuid, company_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    let updated = db::query!(
        "UPDATE promotions
         SET is_active = NOT is_active, updated_at = {now}
         WHERE id = {promotion_id} AND company_id = {company_id}"
    )
    .update()
    .await?;

    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn list_event_discounts_data(
    company_id: Uuid,
    promotion_id: Option<Uuid>,
    target_type: Option<&str>,
) -> laravel::Result<EventDiscountsPageData> {
    let tt_filter = target_type
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_lowercase);

    let (item_rows, promo_rows, prod_rows, treat_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT pi.id::text AS id, pi.promotion_id::text AS promotion_id,
                        p.name AS promotion_name,
                        pi.target_type, pi.target_id::text AS target_id,
                        COALESCE(pr.name, tr.name, '-') AS target_name,
                        COALESCE(pi.discount_type, 'nominal') AS discount_type,
                        COALESCE(pi.discount_amount, 0)::float8 AS discount_amount
                 FROM promotion_items pi
                 INNER JOIN promotions p ON p.id = pi.promotion_id
                 LEFT JOIN products pr ON pi.target_type = 'product' AND pr.id = pi.target_id
                 LEFT JOIN treatments tr ON pi.target_type = 'treatment' AND tr.id = pi.target_id
                 WHERE p.company_id = {company_id}
                   AND ({promotion_id}::uuid IS NULL OR pi.promotion_id = {promotion_id})
                   AND ({tt_filter}::text IS NULL OR LOWER(pi.target_type) = {tt_filter})
                 ORDER BY p.start_at DESC, target_name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, NULL::text AS extra
                 FROM promotions
                 WHERE company_id = {company_id}
                 ORDER BY start_at DESC
                 LIMIT 80"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, sku AS extra
                 FROM products WHERE is_active = TRUE AND deleted_at IS NULL ORDER BY name ASC LIMIT 120"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, code AS extra
                 FROM treatments WHERE is_active = TRUE AND deleted_at IS NULL ORDER BY name ASC LIMIT 120"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let items = item_rows
        .into_iter()
        .map(|r| PromotionItemRow {
            id: r.try_get("id").unwrap_or_default(),
            promotion_id: r.try_get("promotion_id").unwrap_or_default(),
            promotion_name: r.try_get("promotion_name").unwrap_or_default(),
            target_type: r.try_get("target_type").unwrap_or_default(),
            target_id: r.try_get("target_id").unwrap_or_default(),
            target_name: r.try_get("target_name").unwrap_or_default(),
            discount_type: r.try_get("discount_type").unwrap_or_else(|_| "nominal".to_string()),
            discount_amount: r.try_get("discount_amount").unwrap_or(0.0),
        })
        .collect();

    macro_rules! map_opts {
        ($rows:expr) => {
            $rows
                .into_iter()
                .map(|r| MarketingOption {
                    id: r.try_get("id").unwrap_or_default(),
                    name: r.try_get("name").unwrap_or_default(),
                    extra: r.try_get::<Option<String>>("extra").ok().flatten(),
                })
                .collect()
        };
    }

    Ok(EventDiscountsPageData {
        items,
        promotions: map_opts!(promo_rows),
        products: map_opts!(prod_rows),
        treatments: map_opts!(treat_rows),
    })
}

pub async fn create_promotion_item(
    company_id: Uuid,
    promotion_id: Uuid,
    target_type: String,
    target_id: Uuid,
    discount_type: String,
    discount_amount: Decimal,
) -> laravel::Result<Uuid> {
    if !matches!(target_type.as_str(), "product" | "treatment")
        || !matches!(discount_type.as_str(), "percent" | "nominal")
        || discount_amount <= Decimal::from(0)
        || (discount_type == "percent" && discount_amount > Decimal::from(100))
    {
        return Err(laravel::abort_with(422, "Nilai atau tipe diskon tidak valid."));
    }

    let owns_promotion: bool =
        db::query!("SELECT EXISTS(SELECT 1 FROM promotions WHERE id = {promotion_id} AND company_id = {company_id})")
            .scalar()
            .await?
            .unwrap_or(false);
    if !owns_promotion {
        return Err(laravel::abort(404));
    }

    let duplicate: bool = db::query!(
        "SELECT EXISTS(
            SELECT 1 FROM promotion_items
            WHERE promotion_id = {promotion_id} AND target_type = {target_type} AND target_id = {target_id}
        )"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if duplicate {
        return Err(laravel::abort_with(422, "Item promo untuk target ini sudah terdaftar."));
    }

    let id = laravel::str::uuid7();
    let dtype = discount_type.as_str();
    db::query!(
        "INSERT INTO promotion_items (id, promotion_id, target_type, target_id, discount_type, discount_amount)
         VALUES ({id}, {promotion_id}, {target_type}, {target_id}, {dtype}, {discount_amount})"
    )
    .update()
    .await?;

    Ok(id)
}

pub async fn delete_promotion_item(item_id: Uuid, company_id: Uuid) -> laravel::Result<()> {
    let deleted = db::query!(
        "DELETE FROM promotion_items pi
         USING promotions p
         WHERE pi.id = {item_id}
           AND p.id = pi.promotion_id
           AND p.company_id = {company_id}"
    )
    .update()
    .await?;
    if deleted == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn list_member_discounts_data(company_id: Uuid) -> laravel::Result<Vec<MemberDiscountRow>> {
    let rows = db::query!(
        "SELECT id::text AS id, membership_tier, target_type, discount_type,
                COALESCE(discount_value, 0)::float8 AS discount_value,
                COALESCE(min_spend, 0)::float8 AS min_spend,
                is_active
         FROM member_tier_discounts
         WHERE company_id = {company_id}
         ORDER BY membership_tier ASC, target_type ASC, created_at DESC"
    )
    .select()
    .await
    .unwrap_or_default();

    Ok(rows
        .into_iter()
        .map(|r| MemberDiscountRow {
            id: r.try_get("id").unwrap_or_default(),
            membership_tier: r.try_get("membership_tier").unwrap_or_default(),
            target_type: r.try_get("target_type").unwrap_or_else(|_| "all".to_string()),
            discount_type: r.try_get("discount_type").unwrap_or_else(|_| "percent".to_string()),
            discount_value: r.try_get("discount_value").unwrap_or(0.0),
            min_spend: r.try_get("min_spend").unwrap_or(0.0),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect())
}

pub async fn create_member_discount(
    company_id: Uuid,
    membership_tier: String,
    target_type: String,
    discount_type: String,
    discount_value: Decimal,
    min_spend: Decimal,
) -> laravel::Result<Uuid> {
    let clean_tier = membership_tier.trim().to_ascii_lowercase();
    let ttype = target_type.as_str();
    let dtype = discount_type.as_str();
    if !matches!(clean_tier.as_str(), "anggota" | "keluarga" | "reseller")
        || !matches!(ttype, "all" | "product" | "treatment")
        || !matches!(dtype, "nominal" | "percent")
        || min_spend < Decimal::from(0)
        || discount_value <= Decimal::from(0)
        || (dtype == "percent" && discount_value > Decimal::from(100))
    {
        return Err(laravel::abort(422));
    }

    let id = laravel::str::uuid7();
    let now = laravel::now();

    db::query!(
        "INSERT INTO member_tier_discounts (
            id, company_id, membership_tier, target_type, discount_type, discount_value, min_spend, is_active, created_at, updated_at
         )
         VALUES ({id}, {company_id}, {clean_tier}, {ttype}, {dtype}, {discount_value}, {min_spend}, TRUE, {now}, {now})"
    )
    .update()
    .await?;

    Ok(id)
}

pub async fn toggle_member_discount(discount_id: Uuid, company_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    let updated = db::query!(
        "UPDATE member_tier_discounts
         SET is_active = NOT is_active, updated_at = {now}
         WHERE id = {discount_id} AND company_id = {company_id}"
    )
    .update()
    .await?;
    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn delete_member_discount(discount_id: Uuid, company_id: Uuid) -> laravel::Result<()> {
    let deleted =
        db::query!("DELETE FROM member_tier_discounts WHERE id = {discount_id} AND company_id = {company_id}")
            .update()
            .await?;
    if deleted == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

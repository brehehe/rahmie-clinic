use laravel::db;
use laravel::numeric::Decimal;
use laravel::str::Uuid;

pub async fn seed_member_discounts(company_id: Uuid) -> laravel::Result<()> {
    let rows: [(&str, &str, &str, &str, &str); 12] = [
        ("reseller", "all", "percent", "0.00", "1.00"),
        ("reseller", "all", "percent", "25.00", "750000.00"),
        ("reseller", "all", "percent", "27.50", "2000000.00"),
        ("reseller", "all", "percent", "30.00", "5000000.00"),
        ("reseller", "all", "percent", "32.50", "10000000.00"),
        ("reseller", "all", "percent", "35.00", "20000000.00"),
        ("reseller", "all", "percent", "37.50", "30000000.00"),
        ("reseller", "all", "percent", "40.00", "50000000.00"),
        ("reseller", "all", "percent", "40.00", "100000000.00"),
        ("reseller", "all", "percent", "40.00", "200000000.00"),
        ("anggota", "product", "nominal", "5000.00", "0.00"),
        ("keluarga", "product", "nominal", "15000.00", "0.00"),
    ];

    let now = laravel::now();
    for (tier, target_type, discount_type, value_str, min_spend_str) in rows {
        let discount_value: Decimal = value_str.parse().map_err(|_| laravel::abort(500))?;
        let min_spend: Decimal = min_spend_str.parse().map_err(|_| laravel::abort(500))?;
        let exists = db::query!(
            "SELECT 1 FROM member_tier_discounts
             WHERE company_id = {company_id}
               AND membership_tier = {tier}
               AND target_type = {target_type}
               AND discount_type = {discount_type}
               AND discount_value = {discount_value}
               AND min_spend = {min_spend}
             LIMIT 1"
        )
        .scalar::<i32>()
        .await?
        .is_some();

        if !exists {
            let id = laravel::str::uuid7();
            db::query!(
                "INSERT INTO member_tier_discounts (
                    id, company_id, membership_tier, target_type, discount_type, discount_value, min_spend, is_active, created_at, updated_at
                 )
                 VALUES ({id}, {company_id}, {tier}, {target_type}, {discount_type}, {discount_value}, {min_spend}, TRUE, {now}, {now})"
            )
            .update()
            .await?;
        }
    }

    Ok(())
}

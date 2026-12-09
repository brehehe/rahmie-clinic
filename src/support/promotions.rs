//! Promotion engine: turns the active promotion events configured in Marketing into rupiah
//! discounts on a priced line.
//!
//! This lives here, not inside `actions::pos`, because both the POS checkout and the pharmacy
//! module sell products and must apply the same rules. Two copies of "which promotion wins" would
//! drift apart the first time one of them changed.
//!
//! The rules are deliberately narrow: a promotion applies only while its event is active and the
//! current time is inside the event window, and overlapping promotions never stack.

use laravel::db;
use laravel::numeric::Decimal;
use laravel::str::Uuid;

/// One active promotion rule that can apply to a product or treatment.
pub struct PromotionRule {
    pub promotion_item_id: Uuid,
    pub promotion_name: String,
    pub target_type: String,
    pub target_id: Uuid,
    pub discount_type: String,
    pub discount_value: Decimal,
}

impl PromotionRule {
    /// The rupiah value of this rule on a line, capped at the line total.
    ///
    /// Rules are compared in rupiah, not by their raw value: "10%" and "Rp 5.000" are not
    /// comparable until they are applied to the same line.
    pub fn amount_for(&self, line_total: &Decimal) -> Decimal {
        let raw = if self.discount_type == "percent" {
            // Never let a misconfigured 150% discount turn a line negative or exceed it.
            let percent = self.discount_value.clone().clamp(Decimal::from(0), Decimal::from(100));
            (line_total.clone() * percent) / Decimal::from(100)
        } else {
            self.discount_value.clone().max(Decimal::from(0))
        };
        raw.clamp(Decimal::from(0), line_total.clone())
    }
}

/// What a promotion decided for one line.
pub struct AppliedDiscount {
    pub amount: Decimal,
    pub promotion_item_id: Uuid,
    pub promotion_name: String,
}

/// Loads every promotion that is running right now for this company.
///
/// A rule is live when its event is active and `now` falls inside the event window. Filtering here,
/// in the database, keeps checkout from trusting a date the browser sent. Call this once per
/// invoice, not once per line.
pub async fn active_promotion_rules(company_id: Uuid) -> laravel::Result<Vec<PromotionRule>> {
    let rows = db::query!(
        "SELECT pi.id, p.name AS promotion_name, pi.target_type, pi.target_id,
                pi.discount_type, pi.discount_amount
         FROM promotion_items pi
         INNER JOIN promotions p ON p.id = pi.promotion_id
         WHERE p.company_id = {company_id}
           AND p.is_active = TRUE
           AND p.start_at <= NOW()
           AND p.end_at >= NOW()
           AND pi.target_type IN ('product', 'treatment')
           AND pi.discount_amount > 0"
    )
    .select()
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| PromotionRule {
            promotion_item_id: r.try_get("id").unwrap_or_default(),
            promotion_name: r.try_get("promotion_name").unwrap_or_default(),
            target_type: r.try_get("target_type").unwrap_or_default(),
            target_id: r.try_get("target_id").unwrap_or_default(),
            discount_type: r.try_get("discount_type").unwrap_or_else(|_| "nominal".to_string()),
            discount_value: r.try_get("discount_amount").unwrap_or_else(|_| Decimal::from(0)),
        })
        .collect())
}

/// The best live rule for a line: the one that discounts the most rupiah.
///
/// Overlapping events never stack. Two active events on the same product would otherwise let a
/// customer collect both, which is not a decision anyone made — so the larger discount wins.
///
/// `item_type` is the line's type (`product`, `pharmacy`, or `treatment`); everything that is not a
/// treatment is treated as a product, so a pharmacy sale picks up product promotions.
pub fn best_rule<'a>(
    rules: &'a [PromotionRule],
    item_type: &str,
    source_id: Uuid,
    line_total: &Decimal,
) -> Option<(&'a PromotionRule, Decimal)> {
    let target_type = if item_type == "treatment" {
        "treatment"
    } else {
        "product"
    };
    rules
        .iter()
        .filter(|rule| rule.target_type == target_type && rule.target_id == source_id)
        .map(|rule| (rule, rule.amount_for(line_total)))
        .filter(|(_, amount)| *amount > Decimal::from(0))
        .max_by(|(_, left), (_, right)| left.cmp(right))
}

/// Resolves the promotion discount for a line, keeping the cashier's manual discount in the picture.
///
/// The manual discount and the promotion are alternatives, not additions: stacking them could
/// discount a line twice for the same reason. The larger one wins, so a promotion can never leave
/// the customer worse off than the manual entry would have. The returned promotion is `None` when
/// the manual discount wins (or is equal), because the invoice must not credit a promotion that did
/// not produce the price.
pub fn resolve_discount(
    rules: &[PromotionRule],
    item_type: &str,
    source_id: Uuid,
    line_total: &Decimal,
    manual_discount: &Decimal,
) -> (Decimal, Option<AppliedDiscount>) {
    let manual = manual_discount.clone().clamp(Decimal::from(0), line_total.clone());

    match best_rule(rules, item_type, source_id, line_total) {
        Some((rule, amount)) if amount > manual => (
            amount.clone(),
            Some(AppliedDiscount {
                amount,
                promotion_item_id: rule.promotion_item_id,
                promotion_name: rule.promotion_name.clone(),
            }),
        ),
        _ => (manual, None),
    }
}

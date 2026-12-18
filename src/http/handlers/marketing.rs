use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::marketing::{
    create_member_discount, create_promotion_event, create_promotion_item, delete_member_discount,
    delete_promotion_item, get_event_detail, list_event_discounts_data, list_events_data, list_member_discounts_data,
    toggle_member_discount, toggle_promotion_event, update_promotion_event,
};
use crate::actions::rbac::require_permission;
use crate::models::User;

#[laravel::query]
pub struct EventFilters {
    pub status: Option<String>,
    pub search: Option<String>,
}

#[laravel::query]
pub struct EventDiscountFilters {
    pub promotion_id: Option<Uuid>,
    pub target_type: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreEventForm {
    #[validate(required, max_length(255))]
    pub name: String,
    pub description: Option<String>,
    #[validate(required)]
    pub start_at: String,
    #[validate(required)]
    pub end_at: String,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreEventDiscountForm {
    #[validate(required)]
    pub promotion_id: Uuid,
    #[validate(required)]
    pub target_type: String,
    #[validate(required)]
    pub target_id: Uuid,
    #[serde(default = "default_nominal")]
    pub discount_type: String,
    pub discount_amount: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMemberDiscountForm {
    #[validate(required, max_length(32))]
    pub membership_tier: String,
    #[serde(default = "default_all")]
    pub target_type: String,
    #[serde(default = "default_percent")]
    pub discount_type: String,
    pub discount_value: Decimal,
    #[serde(default)]
    pub min_spend: Decimal,
}

fn default_true() -> bool {
    true
}

fn default_nominal() -> String {
    "nominal".to_string()
}

fn default_percent() -> String {
    "percent".to_string()
}

fn default_all() -> String {
    "all".to_string()
}

async fn resolve_company_id(user: &User) -> laravel::Result<Uuid> {
    if let Some(cid) = user.company_id {
        return Ok(cid);
    }
    let cid: Option<Uuid> = db::query!("SELECT id FROM companies ORDER BY created_at ASC LIMIT 1")
        .scalar()
        .await?;
    cid.ok_or_else(|| laravel::abort(404))
}

pub async fn events(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<EventFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let data = list_events_data(company_id, filters.status.as_deref(), filters.search.as_deref()).await?;
    Ok(inertia::render(
        "marketing/Events",
        props! {
            promotions => data.promotions,
            summary => data.summary,
            filters => props! {
                status => filters.status,
                search => filters.search,
            },
        },
    ))
}

pub async fn create_event(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "marketing.manage").await?;
    Ok(inertia::render("marketing/EventCreate", props! {}))
}

pub async fn store_event(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreEventForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let id = create_promotion_event(
        company_id,
        input.name,
        input.description,
        input.start_at,
        input.end_at,
        input.is_active,
    )
    .await?;

    Ok(Redirect::to(format!("/marketing/events/{id}")))
}

pub async fn show_event(
    Authenticated(user): Authenticated<User>,
    Params(event): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let data = get_event_detail(event, company_id).await?;
    Ok(inertia::render(
        "marketing/EventDetail",
        props! {
            promotion => data.promotion,
            items => data.items,
            products => data.products,
            treatments => data.treatments,
        },
    ))
}

pub async fn edit_event(
    Authenticated(user): Authenticated<User>,
    Params(event): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let data = get_event_detail(event, company_id).await?;
    Ok(inertia::render(
        "marketing/EventEdit",
        props! { promotion => data.promotion },
    ))
}

pub async fn update_event(
    Authenticated(user): Authenticated<User>,
    Params(event): Params<Uuid>,
    Valid(input): Valid<StoreEventForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    update_promotion_event(
        event,
        company_id,
        input.name,
        input.description,
        input.start_at,
        input.end_at,
        input.is_active,
    )
    .await?;

    Ok(Redirect::to(format!("/marketing/events/{event}")))
}

pub async fn toggle_event(
    Authenticated(user): Authenticated<User>,
    Params(event): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    toggle_promotion_event(event, company_id).await?;
    Ok(Redirect::back())
}

pub async fn event_discounts(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<EventDiscountFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let data = list_event_discounts_data(company_id, filters.promotion_id, filters.target_type.as_deref()).await?;
    Ok(inertia::render(
        "marketing/EventDiscounts",
        props! {
            items => data.items,
            promotions => data.promotions,
            products => data.products,
            treatments => data.treatments,
            filters => props! {
                promotion_id => filters.promotion_id,
                target_type => filters.target_type,
            },
        },
    ))
}

pub async fn store_event_discount(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreEventDiscountForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    if input.discount_type == "nominal" {
        let target_id = input.target_id;
        let target_price: Option<Decimal> = if input.target_type == "product" {
            laravel::db::query!(
                "SELECT sell_price FROM products WHERE id = {target_id} AND company_id = {company_id} AND deleted_at IS NULL"
            )
            .scalar()
            .await?
        } else if input.target_type == "treatment" {
            laravel::db::query!(
                "SELECT base_price FROM treatments WHERE id = {target_id} AND company_id = {company_id} AND deleted_at IS NULL"
            )
            .scalar()
            .await?
        } else {
            return Err(laravel::abort_with(422, "Tipe target promo tidak valid."));
        };
        let Some(price) = target_price else {
            return Err(laravel::abort_with(404, "Produk atau tindakan target tidak ditemukan."));
        };
        if input.discount_amount > price {
            return Err(laravel::abort_with(
                422,
                "Nominal diskon tidak boleh melebihi harga produk/tindakan.",
            ));
        }
    }
    let _ = create_promotion_item(
        company_id,
        input.promotion_id,
        input.target_type,
        input.target_id,
        input.discount_type,
        input.discount_amount,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn delete_event_discount(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    delete_promotion_item(item, company_id).await?;
    Ok(Redirect::back())
}

pub async fn member_discounts(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let discounts = list_member_discounts_data(company_id).await?;
    Ok(inertia::render(
        "marketing/MemberDiscounts",
        props! { discounts, checkoutEnabled => crate::support::promotions::member_discounts_enabled() },
    ))
}

pub async fn store_member_discount(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreMemberDiscountForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let _ = create_member_discount(
        company_id,
        input.membership_tier,
        input.target_type,
        input.discount_type,
        input.discount_value,
        input.min_spend,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn toggle_member_discount_handler(
    Authenticated(user): Authenticated<User>,
    Params(discount): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    toggle_member_discount(discount, company_id).await?;
    Ok(Redirect::back())
}

pub async fn delete_member_discount_handler(
    Authenticated(user): Authenticated<User>,
    Params(discount): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "marketing.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    delete_member_discount(discount, company_id).await?;
    Ok(Redirect::back())
}

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::ecommerce::{
    CreateOnlineOrderLine, create_cms_content, create_online_order, delete_cms_content, delete_online_allocation,
    get_online_order_detail, list_allocations_data, list_cms_contents_data, list_online_order_products,
    list_online_orders_data, toggle_cms_content, update_online_order_status, upsert_online_allocation,
};
use crate::actions::rbac::{require_permission, require_warehouse_access, warehouse_ids_for_user};
use crate::models::User;

#[laravel::query]
pub struct AllocationFilters {
    pub warehouse_id: Option<Uuid>,
    pub search: Option<String>,
}

#[laravel::query]
pub struct OnlineOrderFilters {
    pub payment_status: Option<String>,
    pub fulfillment_status: Option<String>,
    pub search: Option<String>,
}

#[laravel::query]
pub struct CmsFilters {
    pub content_type: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpsertAllocationForm {
    #[validate(required)]
    pub warehouse_id: Uuid,
    #[validate(required)]
    pub product_id: Uuid,
    pub allocated_qty: i32,
}

#[laravel::input]
pub struct OnlineOrderLineForm {
    pub product_id: Uuid,
    pub qty: i32,
    pub unit_price: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreOnlineOrderForm {
    #[validate(required, max_length(255))]
    pub customer_name: String,
    #[validate(required, max_length(64))]
    pub customer_phone: String,
    pub items: Vec<OnlineOrderLineForm>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOnlineOrderStatusForm {
    pub payment_status: Option<String>,
    pub fulfillment_status: Option<String>,
    pub tracking_number: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCmsForm {
    #[serde(default = "default_banner")]
    pub content_type: String,
    #[validate(required, max_length(255))]
    pub title: String,
    pub slug: Option<String>,
    pub summary: Option<String>,
    pub body: Option<String>,
    pub image_url: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_published: bool,
}

fn default_banner() -> String {
    "banner".to_string()
}

fn default_true() -> bool {
    true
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

pub async fn allocations(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AllocationFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    if let Some(warehouse_id) = filters.warehouse_id {
        require_warehouse_access(user.id, warehouse_id).await?;
    }
    let allowed = warehouse_ids_for_user(user.id, Some(company_id)).await?;
    let data = list_allocations_data(company_id, &allowed, filters.warehouse_id, filters.search.as_deref()).await?;
    Ok(inertia::render(
        "ecommerce/Allocations",
        props! {
            allocations => data.allocations,
            summary => data.summary,
            warehouses => data.warehouses,
            products => data.products,
            filters => props! {
                warehouse_id => filters.warehouse_id,
                search => filters.search,
            },
        },
    ))
}

pub async fn store_allocation(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<UpsertAllocationForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    require_warehouse_access(user.id, input.warehouse_id).await?;
    upsert_online_allocation(company_id, input.warehouse_id, input.product_id, input.allocated_qty).await?;
    Ok(Redirect::back())
}

pub async fn delete_allocation(
    Authenticated(user): Authenticated<User>,
    Params(allocation): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    delete_online_allocation(allocation, company_id).await?;
    Ok(Redirect::back())
}

pub async fn orders(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OnlineOrderFilters>,
) -> laravel::Result<Page> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let data = list_online_orders_data(
        company_id,
        filters.payment_status.as_deref(),
        filters.fulfillment_status.as_deref(),
        filters.search.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "ecommerce/Orders",
        props! {
            orders => data.orders,
            summary => data.summary,
            filters => props! {
                payment_status => filters.payment_status,
                fulfillment_status => filters.fulfillment_status,
                search => filters.search,
            },
        },
    ))
}

pub async fn create_order(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let products = list_online_order_products(company_id).await?;
    Ok(inertia::render("ecommerce/OrderCreate", props! { products }))
}

pub async fn store_order(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreOnlineOrderForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let order_id = create_online_order(
        company_id,
        input.customer_name,
        input.customer_phone,
        input
            .items
            .into_iter()
            .map(|l| CreateOnlineOrderLine {
                product_id: l.product_id,
                qty: l.qty,
                unit_price: l.unit_price,
            })
            .collect(),
    )
    .await?;

    Ok(Redirect::to(format!("/ecommerce/orders/{order_id}")))
}

pub async fn show_order(
    Authenticated(user): Authenticated<User>,
    Params(order): Params<Uuid>,
) -> laravel::Result<Page> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let data = get_online_order_detail(order, company_id).await?;
    Ok(inertia::render(
        "ecommerce/OrderDetail",
        props! {
            order => data.order,
            items => data.items,
        },
    ))
}

pub async fn update_order_status(
    Authenticated(user): Authenticated<User>,
    Params(order): Params<Uuid>,
    Valid(input): Valid<UpdateOnlineOrderStatusForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    update_online_order_status(
        order,
        company_id,
        input.payment_status,
        input.fulfillment_status,
        input.tracking_number,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn cms(Authenticated(user): Authenticated<User>, Query(filters): Query<CmsFilters>) -> laravel::Result<Page> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let contents = list_cms_contents_data(company_id, filters.content_type.as_deref()).await?;
    Ok(inertia::render(
        "ecommerce/Cms",
        props! {
            contents,
            filters => props! { content_type => filters.content_type },
        },
    ))
}

pub async fn store_cms(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreCmsForm>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    let _ = create_cms_content(
        company_id,
        input.content_type,
        input.title,
        input.slug,
        input.summary,
        input.body,
        input.image_url,
        input.sort_order,
        input.is_published,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn toggle_cms(
    Authenticated(user): Authenticated<User>,
    Params(content): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    toggle_cms_content(content, company_id).await?;
    Ok(Redirect::back())
}

pub async fn delete_cms(
    Authenticated(user): Authenticated<User>,
    Params(content): Params<Uuid>,
) -> laravel::Result<Redirect> {
    require_permission(user.id, "ecommerce.manage").await?;

    let company_id = resolve_company_id(&user).await?;
    delete_cms_content(content, company_id).await?;
    Ok(Redirect::back())
}

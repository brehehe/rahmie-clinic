use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::pharmacy::{
    UpdatePharmacyOrderInput, UpdatePharmacyOrderLine, get_pharmacy_order_detail,
    list_direct_sale_catalog, list_pharmacy_orders_data, update_pharmacy_order,
};
use crate::actions::pharmacy_pos::{
    DirectSaleInput, DirectSaleLine, create_direct_pharmacy_sale, handover_pharmacy_order,
};
use crate::actions::rbac::{user_has_branch_access, user_has_permission};
use crate::models::{Branch, PharmacyOrder, User};

#[laravel::query]
pub struct PharmacyFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub sale_type: Option<String>,
}

#[laravel::input]
pub struct DirectSaleLineInput {
    pub product_id: Option<Uuid>,
    #[validate(required, max_length(255))]
    pub product_name: String,
    pub qty: i32,
    pub unit_price: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateDirectSaleInput {
    pub patient_id: Option<Uuid>,
    pub recommended_by_employee_id: Option<Uuid>,
    #[validate(required, max_length(255))]
    pub customer_name: String,
    #[validate(required, max_length(64))]
    pub customer_phone: String,
    pub items: Vec<DirectSaleLineInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct HandoverInput {
    pub received_by_name: Option<String>,
}

fn active_branch_for_user(session: &Session, user: &User) -> Option<Uuid> {
    session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<PharmacyFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user);
    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let data = list_pharmacy_orders_data(
        branch_id,
        filters.search.as_deref(),
        filters.status.as_deref(),
        filters.sale_type.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "pharmacy/Index",
        props! {
            orders => data.orders,
            summary => data.summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
                saleType => filters.sale_type,
            },
        },
    ))
}

pub async fn direct_sales(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<PharmacyFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user);
    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let (data_res, catalog_res) = tokio::join!(
        list_pharmacy_orders_data(
            branch_id,
            filters.search.as_deref(),
            filters.status.as_deref(),
            Some("direct"),
        ),
        list_direct_sale_catalog(),
    );
    let data = data_res?;
    let catalog = catalog_res?;

    Ok(inertia::render(
        "pharmacy/DirectSales",
        props! {
            orders => data.orders,
            summary => data.summary,
            branchName => data.branch_name,
            products => catalog.products,
            patients => catalog.patients,
            recommenders => catalog.recommenders,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

pub async fn handovers(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<PharmacyFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await?
        && !user_has_permission(user.id, "prescriptions.dispense").await?
    {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user);
    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let data = list_pharmacy_orders_data(
        branch_id,
        filters.search.as_deref(),
        filters.status.as_deref(),
        None,
    )
    .await?;

    Ok(inertia::render(
        "pharmacy/Handovers",
        props! {
            orders => data.orders,
            summary => data.summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

pub async fn store_direct_sale(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<CreateDirectSaleInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let (order, _invoice) = create_direct_pharmacy_sale(DirectSaleInput {
        branch,
        pharmacist_id: user.id,
        patient_id: input.patient_id,
        recommended_by_employee_id: input.recommended_by_employee_id,
        customer_name: input.customer_name,
        customer_phone: input.customer_phone,
        items: input
            .items
            .into_iter()
            .map(|i| DirectSaleLine {
                product_id: i.product_id,
                product_name: i.product_name,
                qty: i.qty,
                unit_price: i.unit_price,
            })
            .collect(),
    })
    .await?;

    Ok(Redirect::to(format!("/pharmacy/direct-sales/{}", order.id)))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOrderLineInput {
    pub product_id: Uuid,
    pub qty: i32,
    pub unit_price: Option<Decimal>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePharmacyOrderRequest {
    pub recommended_by_employee_id: Option<Uuid>,
    #[validate(required, max_length(255))]
    pub customer_name: String,
    #[validate(max_length(50))]
    pub customer_phone: Option<String>,
    pub items: Vec<UpdateOrderLineInput>,
}

pub async fn create_direct_sale(
    Authenticated(user): Authenticated<User>,
    session: Session,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let catalog = list_direct_sale_catalog().await?;
    let branch_name = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .map(|b| format!("{} — {}", b.code, b.name))
        .unwrap_or_else(|| "-".to_string());

    Ok(inertia::render(
        "pharmacy/DirectSaleCreate",
        props! {
            catalog => catalog,
            branchName => branch_name,
        },
    ))
}

pub async fn show_order(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let detail = get_pharmacy_order_detail(order.id, order.branch_id).await?;
    Ok(inertia::render(
        "pharmacy/OrderDetail",
        props! {
            order => detail,
        },
    ))
}

pub async fn edit_order(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let detail = get_pharmacy_order_detail(order.id, order.branch_id).await?;
    let catalog = list_direct_sale_catalog().await?;
    Ok(inertia::render(
        "pharmacy/OrderEdit",
        props! {
            order => detail,
            catalog => catalog,
        },
    ))
}

pub async fn show_direct_sale(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let detail = get_pharmacy_order_detail(order.id, order.branch_id).await?;
    Ok(inertia::render(
        "pharmacy/DirectSaleDetail",
        props! {
            order => detail,
        },
    ))
}

pub async fn edit_direct_sale(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let detail = get_pharmacy_order_detail(order.id, order.branch_id).await?;
    let catalog = list_direct_sale_catalog().await?;
    Ok(inertia::render(
        "pharmacy/DirectSaleEdit",
        props! {
            order => detail,
            catalog => catalog,
        },
    ))
}

pub async fn update_order(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
    Valid(input): Valid<UpdatePharmacyOrderRequest>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let updated = update_pharmacy_order(UpdatePharmacyOrderInput {
        order_id: order.id,
        branch_id: order.branch_id,
        actor_id: user.id,
        customer_name: input.customer_name,
        customer_phone: input.customer_phone,
        recommended_by_employee_id: input.recommended_by_employee_id,
        items: input
            .items
            .into_iter()
            .map(|i| UpdatePharmacyOrderLine {
                product_id: i.product_id,
                qty: i.qty,
                unit_price: i.unit_price,
            })
            .collect(),
    })
    .await?;

    let target = if updated.sale_type == "direct_sale" {
        format!("/pharmacy/direct-sales/{}", updated.id)
    } else {
        format!("/pharmacy/orders/{}", updated.id)
    };
    Ok(Redirect::to(target))
}

pub async fn show_handover(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.dispense").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let detail = get_pharmacy_order_detail(order.id, order.branch_id).await?;
    Ok(inertia::render(
        "pharmacy/HandoverDetail",
        props! {
            order => detail,
        },
    ))
}

pub async fn store_handover(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
    Valid(input): Valid<HandoverInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "prescriptions.dispense").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    handover_pharmacy_order(order.id, order.branch_id, user.id, input.received_by_name).await?;

    Ok(Redirect::back())
}

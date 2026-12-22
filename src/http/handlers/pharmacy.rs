use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::actions::pharmacy::{
    UpdatePharmacyOrderInput, UpdatePharmacyOrderLine, get_pharmacy_order_detail, list_pharmacy_orders_data,
    list_sale_catalog, revise_pharmacy_order, update_pharmacy_order,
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

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data = list_pharmacy_orders_data(
        Some(branch_id),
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

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let (data_res, catalog_res) = tokio::join!(
        list_pharmacy_orders_data(
            Some(branch_id),
            filters.search.as_deref(),
            filters.status.as_deref(),
            Some("direct"),
        ),
        list_sale_catalog(company_id, branch_id, false),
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

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let data = list_pharmacy_orders_data(
        Some(branch_id),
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

pub async fn create_direct_sale(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let catalog = list_sale_catalog(company_id, branch_id, false).await?;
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

pub async fn show_order(Authenticated(user): Authenticated<User>, order: PharmacyOrder) -> laravel::Result<Page> {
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

pub async fn edit_order(Authenticated(user): Authenticated<User>, order: PharmacyOrder) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let detail = get_pharmacy_order_detail(order.id, order.branch_id).await?;
    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let catalog = list_sale_catalog(company_id, order.branch_id, order.prescription_id.is_some()).await?;
    Ok(inertia::render(
        "pharmacy/OrderEdit",
        props! {
            order => detail,
            catalog => catalog,
        },
    ))
}

pub async fn show_direct_sale(Authenticated(user): Authenticated<User>, order: PharmacyOrder) -> laravel::Result<Page> {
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

pub async fn edit_direct_sale(Authenticated(user): Authenticated<User>, order: PharmacyOrder) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "prescriptions.verify").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, order.branch_id).await? {
        return Err(laravel::abort(404));
    }

    let detail = get_pharmacy_order_detail(order.id, order.branch_id).await?;
    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let catalog = list_sale_catalog(company_id, order.branch_id, false).await?;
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

    let mut requested_by_product: std::collections::HashMap<Uuid, i32> = std::collections::HashMap::new();
    for line in &input.items {
        if line.qty <= 0 {
            invalid!(items => "Jumlah produk minimal 1 pcs.");
        }
        *requested_by_product.entry(line.product_id).or_insert(0) += line.qty;
    }

    for (pid, req_qty) in requested_by_product {
        let row = laravel::db::query!(
            "SELECT p.name,
                    COALESCE((
                        SELECT SUM(GREATEST(ps.on_hand_qty - ps.reserved_qty - ps.quarantined_qty, 0))::int4
                        FROM product_stocks ps
                        INNER JOIN warehouses w ON w.id = ps.warehouse_id
                        LEFT JOIN product_batches pb ON pb.id = ps.product_batch_id
                        WHERE ps.product_id = p.id
                          AND w.branch_id = {order.branch_id}
                          AND w.is_active = TRUE
                          AND w.deleted_at IS NULL
                          AND (pb.expired_date IS NULL OR pb.expired_date >= CURRENT_DATE)
                    ), 0) AS available_stock
             FROM products p
             WHERE p.id = {pid} AND p.deleted_at IS NULL"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort_with(422, "Produk tidak ditemukan atau tidak aktif."))?;
        let prod_name: String = row.try_get("name").unwrap_or_else(|_| "Produk".to_string());
        let available: i32 = row.try_get("available_stock").unwrap_or(0);
        if req_qty > available {
            invalid!(
                items => format!("Stok tidak mencukupi untuk {prod_name}: diminta {req_qty} pcs, tersedia {available} pcs.")
            );
        }
    }

    let update_input = UpdatePharmacyOrderInput {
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
                unit_price: None,
                description: None,
                billing_note: None,
            })
            .collect(),
    };
    let updated = if order.prescription_id.is_some() {
        revise_pharmacy_order(update_input, None, false).await?
    } else {
        update_pharmacy_order(update_input).await?
    };

    let target = if updated.sale_type == "direct_sale" {
        format!("/pharmacy/direct-sales/{}", updated.id)
    } else {
        format!("/pharmacy/orders/{}", updated.id)
    };
    Ok(Redirect::to(target))
}

pub async fn show_handover(Authenticated(user): Authenticated<User>, order: PharmacyOrder) -> laravel::Result<Page> {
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

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCompoundInput {
    pub item_id: Uuid,
    #[validate(min_value(1))]
    pub qty: i32,
    #[validate(max_items(30))]
    pub ingredients: Option<Vec<CompoundIngredientInput>>,
    pub details: Option<CompoundDetailsInput>,
}

#[laravel::input]
pub struct CompoundIngredientInput {
    pub product_id: Uuid,
    #[validate(min_value(1))]
    pub qty: i32,
    #[validate(max_length(100))]
    pub strength: Option<String>,
}

#[laravel::input]
pub struct CompoundDetailsInput {
    #[validate(required, max_length(100))]
    pub dosage_form: String,
    #[validate(required, max_length(500))]
    pub dosage_instruction: String,
    #[validate(max_length(1000))]
    pub notes: Option<String>,
}

pub async fn update_compound(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
    Valid(input): Valid<UpdateCompoundInput>,
) -> laravel::Result<Redirect> {
    crate::actions::rbac::require_permission(user.id, "prescriptions.verify").await?;
    crate::actions::rbac::require_branch_access(user.id, order.branch_id).await?;
    let line = laravel::db::query!(
        "SELECT ii.id, ii.invoice_id, ii.unit_price FROM invoice_items ii
         JOIN pharmacy_order_items poi ON poi.id = ii.source_id JOIN invoices i ON i.id = ii.invoice_id
         WHERE poi.id = {input.item_id} AND poi.pharmacy_order_id = {order.id}
           AND poi.product_id IS NULL AND poi.prescription_item_id IS NOT NULL AND ii.item_type = 'pharmacy'
           AND i.branch_id = {order.branch_id} AND i.status = 'issued' AND i.paid_amount = 0"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;
    let invoice = crate::models::Invoice::find_or_fail(line.try_get::<Uuid>("invoice_id")?).await?;
    use crate::actions::pharmacy::{
        CompoundPreparationChange, CompoundPreparationDetails, CompoundPreparationIngredient,
    };
    Box::pin(crate::actions::pos::revise_invoice_line(
        &invoice,
        Some(line.try_get("id")?),
        None,
        input.qty,
        line.try_get("unit_price")?,
        None,
        None,
        Some(CompoundPreparationChange {
            ingredients: input.ingredients.map(|items| {
                items
                    .into_iter()
                    .map(|item| CompoundPreparationIngredient {
                        product_id: item.product_id,
                        qty: item.qty,
                        strength: item.strength,
                    })
                    .collect()
            }),
            details: input.details.map(|details| CompoundPreparationDetails {
                dosage_form: details.dosage_form,
                dosage_instruction: details.dosage_instruction,
                notes: details.notes,
            }),
        }),
        user.id,
    ))
    .await?;
    Ok(Redirect::back())
}

pub async fn store_ingredient_approval(
    Authenticated(user): Authenticated<User>,
    order: PharmacyOrder,
) -> laravel::Result<Redirect> {
    crate::actions::rbac::require_permission(user.id, "prescriptions.verify").await?;
    crate::actions::rbac::require_branch_access(user.id, order.branch_id).await?;
    crate::actions::pharmacy::confirm_prescription_billing(&order, user.id).await?;
    Ok(Redirect::back())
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
    if input
        .received_by_name
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        return Err(laravel::abort_with(422, "Nama penerima obat wajib diisi."));
    }

    handover_pharmacy_order(order.id, order.branch_id, user.id, input.received_by_name).await?;

    Ok(Redirect::back())
}

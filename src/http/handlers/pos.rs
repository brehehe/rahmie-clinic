use laravel::http::File;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::pharmacy::{UpdatePharmacyOrderInput, UpdatePharmacyOrderLine, revise_pharmacy_order};
use crate::actions::pharmacy_pos::{
    ProcessPaymentInput, process_invoice_payment_with_deposit_qty,
};
use crate::actions::pos::{
    PosFilters, PosInvoiceLineInput, close_cashier_session, create_pos_invoice, get_pos_workspace_data,
    open_cashier_session, query_pos_report_data, revise_invoice_line, revise_pending_visit_treatment,
    update_pos_invoice_with_prices, void_pos_invoice,
};
use crate::actions::rbac::{user_has_branch_access, user_has_permission};
use crate::jobs::pos_report_export::{
    ExportJobStatus, GeneratePosReportPdf, export_pdf_path, export_status_path, write_export_status,
};
use crate::models::{CashierSession, Invoice, PharmacyOrder, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ReviseCashierLineInput {
    pub item_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub pending_treatment_id: Option<Uuid>,
    pub qty: i32,
    pub unit_price: Option<Decimal>,
    #[validate(max_length(255))]
    pub description: Option<String>,
    pub billing_detail: Option<CashierBillingDetailInput>,
    pub ingredient_plan: Option<Vec<CashierCompoundIngredientInput>>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CashierCompoundIngredientInput {
    pub product_id: Uuid,
    #[validate(min_value(1))]
    pub qty: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReviseCashierOrderInput {
    pub items: Vec<ReviseCashierOrderLineInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReviseCashierOrderLineInput {
    pub product_id: Uuid,
    pub qty: i32,
    pub unit_price: Option<Decimal>,
    #[validate(max_length(255))]
    pub description: Option<String>,
    pub billing_detail: Option<CashierBillingDetailInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CashierBillingDetailInput {
    #[validate(max_length(500))]
    pub note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PayInvoiceInput {
    #[validate(required)]
    pub payment_method: String,
    pub amount: Decimal,
    pub cash_received: Option<Decimal>,
    pub reference_no: Option<String>,
    #[validate(required, max_length(128))]
    pub idempotency_key: String,
    pub deposit_id: Option<Uuid>,
    pub deposit_qty_used: Option<i32>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OpenSessionInput {
    pub opening_cash: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CloseSessionInput {
    pub actual_cash: Decimal,
    #[validate(max_length(500))]
    pub variance_reason: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PosInvoiceItemInput {
    #[validate(required)]
    pub item_type: String,
    pub source_id: Uuid,
    #[validate(required, max_length(255))]
    pub description: String,
    pub qty: i32,
    pub unit_price: Decimal,
    #[serde(default)]
    pub discount_amount: Option<Decimal>,
    /// Optional because the policy that would make it mandatory is still open (D10).
    #[validate(max_length(255))]
    #[serde(default)]
    pub discount_reason: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreatePosInvoiceInput {
    pub patient_id: Option<Uuid>,
    pub items: Vec<PosInvoiceItemInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePosInvoiceInput {
    pub items: Vec<PosInvoiceItemInput>,
}

fn active_branch_id(session: &Session, user: &User) -> Option<Uuid> {
    session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id)
}

async fn authorized_pos_branch(session: &Session, user: &User) -> laravel::Result<Uuid> {
    let branch_id = active_branch_id(session, user).ok_or_else(|| laravel::abort(403))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }
    Ok(branch_id)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<PosFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = Some(authorized_pos_branch(&session, &user).await?);

    let workspace = get_pos_workspace_data(branch_id, user.id, &filters).await?;

    Ok(inertia::render(
        "pos/Index",
        props! {
            invoices => workspace.invoices,
            pagination => workspace.pagination,
            activeSession => workspace.active_session,
            sessionsHistory => workspace.sessions_history,
            catalogItems => workspace.catalog_items,
            patients => workspace.patients,
            billingPolis => workspace.billing_polis,
            methodRecap => workspace.method_recap,
            productSales => workspace.product_sales,
            commissions => workspace.commissions,
            summary => workspace.summary,
            branchName => workspace.branch_name,
            cashierName => user.name,
            filters => props! {
                search => filters.search,
                status => filters.status,
                start_date => filters.start_date.map(|date| date.to_string()),
                end_date => filters.end_date.map(|date| date.to_string()),
                poli => filters.poli,
                source => filters.source,
            },
        },
    ))
}

pub async fn store_payment(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    Valid(input): Valid<PayInvoiceInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, invoice.branch_id).await? {
        return Err(laravel::abort(404));
    }

    process_invoice_payment_with_deposit_qty(
        ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: invoice.branch_id,
            cashier_id: user.id,
            payment_method: input.payment_method,
            amount: input.amount,
            cash_received: input.cash_received,
            reference_no: input.reference_no,
            idempotency_key: input.idempotency_key,
            deposit_id: input.deposit_id,
        },
        input.deposit_qty_used,
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn open_session(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<OpenSessionInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    let branch_id = active_branch_id(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    open_cashier_session(branch_id, user.id, input.opening_cash).await?;
    Ok(Redirect::back())
}

pub async fn close_session(
    Authenticated(user): Authenticated<User>,
    cashier_session: CashierSession,
    Valid(input): Valid<CloseSessionInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, cashier_session.branch_id).await? {
        return Err(laravel::abort(404));
    }

    close_cashier_session(
        cashier_session.id,
        cashier_session.branch_id,
        user.id,
        input.actual_cash,
        input.variance_reason,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn store_invoice(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<CreatePosInvoiceInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    let branch_id = active_branch_id(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    create_pos_invoice(
        branch_id,
        user.id,
        input.patient_id,
        input
            .items
            .into_iter()
            .map(|i| PosInvoiceLineInput {
                item_type: i.item_type,
                source_id: i.source_id,
                description: i.description,
                qty: i.qty,
                discount_amount: i.discount_amount,
                discount_reason: i.discount_reason,
            })
            .collect(),
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn update_invoice(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    Valid(input): Valid<UpdatePosInvoiceInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, invoice.branch_id).await? {
        return Err(laravel::abort(404));
    }

    crate::actions::rbac::require_permission(user.id, "payments.approve").await?;
    let unit_prices: Vec<_> = input.items.iter().map(|item| item.unit_price.clone()).collect();
    update_pos_invoice_with_prices(
        invoice.id,
        invoice.branch_id,
        user.id,
        input
            .items
            .into_iter()
            .map(|i| PosInvoiceLineInput {
                item_type: i.item_type,
                source_id: i.source_id,
                description: i.description,
                qty: i.qty,
                discount_amount: i.discount_amount,
                discount_reason: i.discount_reason,
            })
            .collect(),
        &unit_prices,
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn store_visit_treatments(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    request: Request,
) -> laravel::Result<laravel::http::Response> {
    crate::actions::rbac::require_permission(user.id, "payments.collect").await?;
    crate::actions::rbac::require_branch_access(user.id, invoice.branch_id).await?;
    crate::actions::pos::include_visit_treatments(&invoice, user.id).await?;
    if request.wants_json() {
        return Ok(Json(serde_json::json!({ "invoiceId": invoice.id })).into_response());
    }
    Ok(Redirect::back().into_response())
}

pub async fn revise_line(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    Valid(input): Valid<ReviseCashierLineInput>,
) -> laravel::Result<Redirect> {
    crate::actions::rbac::require_permission(user.id, "payments.collect").await?;
    crate::actions::rbac::require_branch_access(user.id, invoice.branch_id).await?;
    if input.item_id.is_none() && input.pending_treatment_id.is_none() {
        let product_id = input.product_id.ok_or_else(|| laravel::abort(422))?;
        let product = crate::models::Product::query()
            .filter(
                crate::models::Product::id.eq(product_id)
                    & crate::models::Product::company_id.eq(invoice.company_id)
                    & crate::models::Product::is_active.eq(true)
                    & crate::models::Product::deleted_at.is_null()
                    & crate::models::Product::requires_prescription.eq(false),
            )
            .first()
            .await?
            .ok_or_else(|| laravel::abort(422))?;
        Box::pin(revise_invoice_line(
            &invoice,
            None,
            Some(product.id),
            input.qty,
            product.sell_price,
            None,
            None,
            None,
            user.id,
        ))
        .await?;
        return Ok(Redirect::back());
    }

    crate::actions::rbac::require_permission(user.id, "payments.approve").await?;
    let unit_price = input.unit_price.ok_or_else(|| laravel::abort(422))?;
    if let Some(item_id) = input.pending_treatment_id {
        if input.item_id.is_some()
            || input.product_id.is_some()
            || input.billing_detail.is_some()
            || input.ingredient_plan.is_some()
        {
            return Err(laravel::abort(422));
        }
        let can_change_qty = user_has_permission(user.id, "treatments.order").await?;
        revise_pending_visit_treatment(&invoice, item_id, input.qty, unit_price, can_change_qty, user.id).await?;
    } else {
        if input.ingredient_plan.is_some() {
            return Err(laravel::abort(403));
        }
        Box::pin(revise_invoice_line(
            &invoice,
            input.item_id,
            input.product_id,
            input.qty,
            unit_price,
            input.description,
            input.billing_detail.map(|detail| detail.note),
            None,
            user.id,
        ))
        .await?;
    }
    Ok(Redirect::back())
}

pub async fn revise_order_items(
    Authenticated(user): Authenticated<User>,
    invoice: Invoice,
    pharmacy_order: PharmacyOrder,
    Valid(input): Valid<ReviseCashierOrderInput>,
) -> laravel::Result<Redirect> {
    crate::actions::rbac::require_permission(user.id, "prescriptions.verify").await?;
    crate::actions::rbac::require_branch_access(user.id, invoice.branch_id).await?;
    if invoice.branch_id != pharmacy_order.branch_id {
        return Err(laravel::abort(404));
    }
    let can_change_prescribed_products = user_has_permission(user.id, "prescriptions.verify").await?;
    revise_pharmacy_order(
        UpdatePharmacyOrderInput {
            order_id: pharmacy_order.id,
            branch_id: invoice.branch_id,
            actor_id: user.id,
            customer_name: pharmacy_order.customer_name,
            customer_phone: None,
            recommended_by_employee_id: None,
            items: input
                .items
                .into_iter()
                .map(|line| UpdatePharmacyOrderLine {
                    product_id: line.product_id,
                    qty: line.qty,
                    unit_price: line.unit_price,
                    description: line.description,
                    billing_note: line.billing_detail.map(|detail| detail.note),
                })
                .collect(),
        },
        Some(invoice.id),
        can_change_prescribed_products,
    )
    .await?;
    Ok(Redirect::back())
}

pub async fn void_invoice(Authenticated(user): Authenticated<User>, invoice: Invoice) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, invoice.branch_id).await? {
        return Err(laravel::abort(404));
    }

    void_pos_invoice(invoice.id, invoice.branch_id, user.id).await?;
    Ok(Redirect::back())
}

#[laravel::query]
pub struct PosReportQuery {
    pub report: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub dir: Option<String>,
}

#[laravel::query]
pub struct DailyCashierReportQuery {
    pub date: Option<String>,
}

pub async fn daily_report(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(query): Query<DailyCashierReportQuery>,
) -> laravel::Result<Json<crate::actions::pos_daily_report::DailyCashierReport>> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    let branch_id = authorized_pos_branch(&session, &user).await?;
    let date = match query.date {
        Some(date) => date.parse().map_err(|_| laravel::abort(422))?,
        None => crate::support::business_date::clinic_date_now(),
    };
    Ok(Json(
        crate::actions::pos_daily_report::daily_cashier_report(branch_id, date).await?,
    ))
}

pub async fn report_data(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(query): Query<PosReportQuery>,
) -> laravel::Result<Json<crate::actions::pos::PosReportPageData>> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    let branch_id = Some(authorized_pos_branch(&session, &user).await?);

    let data = query_pos_report_data(
        branch_id,
        query.report.as_deref().unwrap_or("report-sales"),
        query.start.as_deref(),
        query.end.as_deref(),
        query.page.unwrap_or(1),
        query.per_page.unwrap_or(25),
        query.dir.as_deref(),
    )
    .await?;

    Ok(Json(data))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DispatchReportPdfInput {
    pub report: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
}

pub async fn dispatch_report_pdf(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<DispatchReportPdfInput>,
) -> laravel::Result<Json<ExportJobStatus>> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    let branch_id = Some(authorized_pos_branch(&session, &user).await?);

    let report_key = input.report.unwrap_or_else(|| "report-sales".to_string());
    let export_id = laravel::str::uuid7().to_string();
    let filename = format!("{report_key}-export.pdf");

    let initial = ExportJobStatus {
        export_id: export_id.clone(),
        status: "queued".to_string(),
        filename: filename.clone(),
        rows: 0,
        error: None,
        owner_id: Some(user.id.to_string()),
        branch_id: branch_id.map(|id| id.to_string()),
    };
    write_export_status(&initial)?;

    GeneratePosReportPdf {
        export_id: export_id.clone(),
        owner_id: user.id.to_string(),
        branch_id,
        report_key,
        title: input.title.unwrap_or_else(|| "SALES REPORT".to_string()),
        subtitle: input.subtitle.unwrap_or_default(),
        start_date: input.start,
        end_date: input.end,
        filename,
    }
    .dispatch()
    .await?;

    Ok(Json(initial))
}

pub async fn report_pdf_status(
    Authenticated(user): Authenticated<User>,
    Params(export_id): Params<String>,
) -> laravel::Result<Json<ExportJobStatus>> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    let safe_id: String = export_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let content = std::fs::read_to_string(export_status_path(&safe_id)).map_err(|_| laravel::abort(404))?;
    let status: ExportJobStatus = serde_json::from_str(&content).map_err(|_| laravel::abort(500))?;
    if !status.is_owned_by(&user.id.to_string()) {
        return Err(laravel::abort(404));
    }
    Ok(Json(status))
}

pub async fn download_report_pdf(
    Authenticated(user): Authenticated<User>,
    Params(export_id): Params<String>,
) -> laravel::Result<File> {
    if !user_has_permission(user.id, "payments.collect").await? {
        return Err(laravel::abort(403));
    }
    let safe_id: String = export_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let status_content: Option<String> = std::fs::read_to_string(export_status_path(&safe_id)).ok();
    let owned = status_content
        .and_then(|content| serde_json::from_str::<ExportJobStatus>(&content).ok())
        .is_some_and(|status| status.is_owned_by(&user.id.to_string()));
    if !owned {
        return Err(laravel::abort(404));
    }

    let pdf_path = export_pdf_path(&safe_id);
    if !pdf_path.exists() {
        return Err(laravel::abort(404));
    }
    Ok(File::download(pdf_path))
}

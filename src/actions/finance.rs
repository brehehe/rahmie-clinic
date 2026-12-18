use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::document_sequences::next_document_number;
use crate::models::{Branch, Deposit, DepositTransaction, Expense, Income, Patient, Payment};
use crate::support::document_number::DocumentType;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepositListRow {
    pub id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub patient_code: String,
    pub service_type: String,
    pub label: String,
    pub balance: f64,
    pub remaining_qty: i32,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepositTxRow {
    pub id: String,
    pub document_number: String,
    pub patient_name: String,
    pub patient_code: String,
    pub deposit_label: String,
    pub invoice_number: Option<String>,
    pub payment_method: Option<String>,
    pub tx_type: String,
    pub amount: f64,
    pub qty_delta: i32,
    pub balance_after: f64,
    pub created_by_name: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepositsSummary {
    pub total_accounts: i64,
    pub total_balance: f64,
    pub active_patients: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinancePatientOption {
    pub id: String,
    pub name: String,
    pub patient_code: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceCatalogOption {
    pub id: String,
    pub name: String,
    pub price: f64,
}

pub struct DepositsPageData {
    pub deposits: Vec<DepositListRow>,
    pub transactions: Vec<DepositTxRow>,
    pub summary: DepositsSummary,
    pub patients: Vec<FinancePatientOption>,
    pub treatments: Vec<FinanceCatalogOption>,
    pub products: Vec<FinanceCatalogOption>,
    pub branch_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceCategoryOption {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomeListRow {
    pub id: String,
    pub invoice_number: String,
    pub title: String,
    pub category_name: String,
    pub recorded_on: String,
    pub amount: f64,
    pub notes: Option<String>,
    pub created_by_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomesSummary {
    pub total_records: i64,
    pub total_amount: f64,
    pub month_amount: f64,
}

pub struct IncomesPageData {
    pub incomes: Vec<IncomeListRow>,
    pub categories: Vec<FinanceCategoryOption>,
    pub summary: IncomesSummary,
    pub branch_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseListRow {
    pub id: String,
    pub invoice_number: String,
    pub title: String,
    pub category_name: String,
    pub recorded_on: String,
    pub amount: f64,
    pub status: String,
    pub created_by_name: String,
    pub approved_by_name: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpensesSummary {
    pub pending_count: i64,
    pub approved_count: i64,
    pub rejected_count: i64,
    pub approved_amount: f64,
}

pub struct ExpensesPageData {
    pub expenses: Vec<ExpenseListRow>,
    pub categories: Vec<FinanceCategoryOption>,
    pub summary: ExpensesSummary,
    pub branch_name: String,
}

async fn resolve_branch_label(branch_id: Option<Uuid>) -> laravel::Result<String> {
    if let Some(bid) = branch_id {
        Ok(Branch::query()
            .filter(Branch::id.eq(bid) & Branch::deleted_at.is_null())
            .first()
            .await?
            .map(|b| format!("{} — {}", b.code, b.name))
            .unwrap_or_else(|| "Cabang Aktif".to_string()))
    } else {
        Ok("Semua Cabang".to_string())
    }
}

fn validate_finance_amount(amount: &Decimal) -> laravel::Result<f64> {
    let amount_f: f64 = amount.to_string().parse().unwrap_or(0.0);
    if !amount_f.is_finite() || amount_f <= 0.0 || amount_f > 9_999_999_999_999.99 {
        invalid!(amount => "Nominal harus lebih dari 0 dan maksimal Rp 9.999.999.999.999,99.");
    }
    Ok(amount_f)
}

fn parse_strict_transaction_date(raw: &str) -> laravel::Result<Date> {
    let trimmed = raw.trim();
    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() != 3 {
        invalid!(recorded_on => "Format tanggal transaksi tidak valid (YYYY-MM-DD).");
    }
    let Ok(y) = parts[0].parse::<i16>() else {
        invalid!(recorded_on => "Tanggal transaksi tidak valid.");
    };
    let Ok(m) = parts[1].parse::<i8>() else {
        invalid!(recorded_on => "Tanggal transaksi tidak valid.");
    };
    let Ok(d) = parts[2].parse::<i8>() else {
        invalid!(recorded_on => "Tanggal transaksi tidak valid.");
    };
    let Ok(date) = Date::new(y, m, d) else {
        invalid!(recorded_on => "Tanggal transaksi tidak valid.");
    };
    let today = crate::support::business_date::clinic_date_now();
    let min_date = Date::constant(2000, 1, 1);
    if date < min_date || date > today {
        invalid!(recorded_on => "Tanggal transaksi tidak boleh di masa depan atau sebelum tahun 2000.");
    }
    Ok(date)
}

pub async fn list_deposits_data(
    company_id: Uuid,
    branch_id: Option<Uuid>,
    search: Option<&str>,
    service_type: Option<&str>,
) -> laravel::Result<DepositsPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let svc_filter = service_type
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());

    let (branch_name_res, deposit_rows, tx_rows, summary_row, patient_rows, treatment_rows, product_rows) = tokio::join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT d.id::text AS id, d.patient_id::text AS patient_id,
                        COALESCE(p.name, 'Pasien') AS patient_name,
                        COALESCE(p.patient_code, '—') AS patient_code,
                        d.service_type, d.label,
                        COALESCE(d.balance, 0)::float8 AS balance,
                        d.remaining_qty,
                        d.updated_at::text AS updated_at
                 FROM deposits d
                 LEFT JOIN patients p ON p.id = d.patient_id
                 WHERE ({branch_id}::uuid IS NULL OR d.branch_id = {branch_id})
                   AND ({svc_filter}::text IS NULL OR LOWER(d.service_type) = {svc_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR d.label ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )
                 ORDER BY d.updated_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT dt.id::text AS id, dt.document_number, dt.tx_type,
                        COALESCE(dt.amount, 0)::float8 AS amount,
                        dt.qty_delta,
                        COALESCE(dt.balance_after, 0)::float8 AS balance_after,
                        dt.created_at::text AS created_at,
                        COALESCE(d.label, '-') AS deposit_label,
                        i.invoice_number, pay.payment_method,
                        COALESCE(p.name, 'Pasien') AS patient_name,
                        COALESCE(p.patient_code, '—') AS patient_code,
                        COALESCE(u.name, 'Sistem') AS created_by_name
                 FROM deposit_transactions dt
                 LEFT JOIN deposits d ON d.id = dt.deposit_id
                 LEFT JOIN patients p ON p.id = d.patient_id
                 LEFT JOIN users u ON u.id = dt.created_by
                 LEFT JOIN invoices i ON i.id = dt.invoice_id AND i.branch_id = dt.branch_id
                 LEFT JOIN payments pay ON pay.id = dt.payment_id AND pay.branch_id = dt.branch_id
                 WHERE ({branch_id}::uuid IS NULL OR dt.branch_id = {branch_id})
                   AND ({svc_filter}::text IS NULL OR LOWER(d.service_type) = {svc_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR dt.document_number ILIKE {search_pattern}
                     OR i.invoice_number ILIKE {search_pattern}
                     OR d.label ILIKE {search_pattern}
                     OR p.name ILIKE {search_pattern}
                     OR p.patient_code ILIKE {search_pattern}
                   )
                 ORDER BY dt.created_at DESC
                 LIMIT 40"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_accounts,
                        COALESCE(SUM(balance), 0)::float8 AS total_balance,
                        COUNT(DISTINCT patient_id) FILTER (WHERE balance > 0)::bigint AS active_patients
                 FROM deposits
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            Patient::query()
                .filter(Patient::company_id.eq(company_id) & Patient::deleted_at.is_null())
                .order_by(Patient::name.asc())
                .limit(100)
                .get()
                .await
                .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, COALESCE(base_price, 0)::float8 AS price
                 FROM treatments
                 WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, COALESCE(sell_price, 0)::float8 AS price
                 FROM products
                 WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL
                 ORDER BY name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let deposits = deposit_rows
        .into_iter()
        .map(|row| DepositListRow {
            id: row.try_get("id").unwrap_or_default(),
            patient_id: row.try_get("patient_id").unwrap_or_default(),
            patient_name: row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string()),
            patient_code: row.try_get("patient_code").unwrap_or_else(|_| "—".to_string()),
            service_type: row.try_get("service_type").unwrap_or_default(),
            label: row.try_get("label").unwrap_or_default(),
            balance: row.try_get("balance").unwrap_or(0.0),
            remaining_qty: row.try_get("remaining_qty").unwrap_or(0),
            updated_at: row.try_get("updated_at").unwrap_or_default(),
        })
        .collect();

    let transactions = tx_rows
        .into_iter()
        .map(|row| DepositTxRow {
            id: row.try_get("id").unwrap_or_default(),
            document_number: row.try_get("document_number").unwrap_or_default(),
            patient_name: row.try_get("patient_name").unwrap_or_else(|_| "Pasien".to_string()),
            patient_code: row.try_get("patient_code").unwrap_or_else(|_| "—".to_string()),
            deposit_label: row.try_get("deposit_label").unwrap_or_default(),
            invoice_number: row.try_get("invoice_number").unwrap_or_default(),
            payment_method: row.try_get("payment_method").unwrap_or_default(),
            tx_type: row.try_get("tx_type").unwrap_or_default(),
            amount: row.try_get("amount").unwrap_or(0.0),
            qty_delta: row.try_get("qty_delta").unwrap_or(0),
            balance_after: row.try_get("balance_after").unwrap_or(0.0),
            created_by_name: row.try_get("created_by_name").unwrap_or_else(|_| "Sistem".to_string()),
            created_at: row.try_get("created_at").unwrap_or_default(),
        })
        .collect();

    let summary = match summary_row {
        Some(r) => DepositsSummary {
            total_accounts: r.try_get("total_accounts").unwrap_or(0),
            total_balance: r.try_get("total_balance").unwrap_or(0.0),
            active_patients: r.try_get("active_patients").unwrap_or(0),
        },
        None => DepositsSummary {
            total_accounts: 0,
            total_balance: 0.0,
            active_patients: 0,
        },
    };

    let patients = patient_rows
        .into_iter()
        .map(|p| FinancePatientOption {
            id: p.id.to_string(),
            name: p.name,
            patient_code: p.patient_code,
        })
        .collect();

    let treatments = treatment_rows
        .into_iter()
        .map(|r| FinanceCatalogOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            price: r.try_get("price").unwrap_or(0.0),
        })
        .collect();

    let products = product_rows
        .into_iter()
        .map(|r| FinanceCatalogOption {
            id: r.try_get("id").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            price: r.try_get("price").unwrap_or(0.0),
        })
        .collect();

    Ok(DepositsPageData {
        deposits,
        transactions,
        summary,
        patients,
        treatments,
        products,
        branch_name: branch_name_res?,
    })
}

pub struct TopupDepositInput {
    pub branch: Branch,
    pub actor_id: Uuid,
    pub patient_id: Uuid,
    pub service_type: String,
    pub tx_type: String,
    pub label: String,
    pub amount: Decimal,
    pub qty_delta: i32,
    /// How the customer paid the top-up (cash/qris/transfer/card). Ignored for usage entries.
    pub payment_method: Option<String>,
}

pub async fn topup_patient_deposit(input: TopupDepositInput) -> laravel::Result<Deposit> {
    let amount = input.amount;
    let clean_label = input.label.trim().to_string();
    if amount <= Decimal::from(0) || amount != amount.round(2) || clean_label.is_empty() {
        return Err(laravel::abort(422));
    }

    let svc = if input.service_type.trim().eq_ignore_ascii_case("product") {
        "product"
    } else {
        "treatment"
    };
    let tx_type = input.tx_type.trim().to_ascii_lowercase();
    if !matches!(tx_type.as_str(), "usage" | "topup") {
        return Err(laravel::abort(422));
    }
    let is_usage = tx_type == "usage";

    crate::actions::patients::require_company_patient(input.branch.company_id, input.patient_id).await?;

    let (period_year, period_month) =
        crate::support::business_date::document_period(crate::support::business_date::clinic_date_now());
    let bkm_number = next_document_number(
        input.branch.company_id,
        input.branch.id,
        &input.branch.code,
        DocumentType::DepositReceipt,
        period_year,
        period_month,
    )
    .await?;
    let pay_number = if !is_usage {
        Some(
            next_document_number(
                input.branch.company_id,
                input.branch.id,
                &input.branch.code,
                DocumentType::Payment,
                period_year,
                period_month,
            )
            .await?,
        )
    } else {
        None
    };

    let signed_qty_delta = if is_usage {
        -input.qty_delta.checked_abs().ok_or_else(|| laravel::abort(422))?
    } else {
        input.qty_delta.max(0)
    };
    let branch_id = input.branch.id;
    let company_id = input.branch.company_id;
    let patient_id = input.patient_id;
    let actor_id = input.actor_id;

    let deposit = db::transaction(async |tx| {
        // A row lock alone cannot serialize two first top-ups for the same account.
        let account_key = format!("deposit:{branch_id}:{patient_id}:{svc}:{clean_label}");
        db::query!(tx, "SELECT pg_advisory_xact_lock(hashtextextended({account_key}, 0))")
            .select()
            .await?;
        let topup_payment = if is_usage {
            None
        } else {
            let method = input.payment_method.as_deref().map(str::trim).unwrap_or("cash");
            if !crate::support::payment_method::CASH_DRAWER_METHODS.contains(&method) {
                return Err(laravel::abort(422));
            }
            let session_id = resolve_topup_session(tx, branch_id, actor_id).await?;
            let payment_id = laravel::str::uuid7();
            let payment = create!(Payment {
                id: payment_id,
                branch_id,
                cashier_session_id: Some(session_id),
                patient_id: Some(patient_id),
                payment_number: pay_number.clone().unwrap_or_default(),
                payment_method: method,
                amount: amount.clone(),
                cash_received: if method == "cash" { Some(amount.clone()) } else { None },
                change_amount: Decimal::from(0),
                reference_no: None,
                idempotency_key: format!("DEP-TOPUP-{}", payment_id.simple()),
                status: "succeeded",
                is_deposit_topup: true,
                paid_at: Timestamp::now(),
                processed_by: actor_id,
            })
            .await?;
            Some(payment)
        };

        let existing = db::query!(
            tx,
            "SELECT id FROM deposits
             WHERE branch_id = {branch_id} AND patient_id = {patient_id} AND company_id = {company_id}
               AND service_type = {svc} AND label = {clean_label}
             ORDER BY id LIMIT 2 FOR UPDATE"
        )
        .select_as::<Uuid>()
        .await?;
        if existing.len() > 1 {
            return Err(laravel::abort(409));
        }

        let deposit = if let Some(id) = existing.first() {
            let mut dep = Deposit::find_or_fail(*id).await?;
            let new_bal = if is_usage {
                dep.balance.clone() - amount.clone()
            } else {
                dep.balance.clone() + amount.clone()
            };
            let new_qty = dep
                .remaining_qty
                .checked_add(signed_qty_delta)
                .ok_or_else(|| laravel::abort(422))?;
            if new_bal < Decimal::from(0) || new_qty < 0 {
                return Err(laravel::abort(422));
            }
            update!(dep {
                balance: new_bal,
                remaining_qty: new_qty,
                updated_at: Timestamp::now()
            })
            .await?;
            dep
        } else {
            if is_usage {
                return Err(laravel::abort(422));
            }
            create!(Deposit {
                company_id,
                branch_id,
                patient_id,
                service_type: svc,
                label: clean_label.clone(),
                balance: amount.clone(),
                remaining_qty: signed_qty_delta,
            })
            .await?
        };

        create!(DepositTransaction {
            deposit_id: deposit.id,
            branch_id,
            document_number: bkm_number.clone(),
            tx_type: tx_type.clone(),
            amount: amount.clone(),
            qty_delta: signed_qty_delta,
            balance_after: deposit.balance.clone(),
            payment_id: topup_payment.as_ref().map(|p| p.id),
            invoice_id: None,
            created_by: Some(actor_id),
            created_at: Timestamp::now(),
        })
        .await?;

        Ok(deposit)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(company_id),
        branch_id: Some(branch_id),
        actor_id: Some(actor_id),
        action: format!("deposit.{tx_type}"),
        resource_type: "deposit".to_string(),
        resource_id: Some(deposit.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({
            "document_number": bkm_number,
            "patient_id": patient_id,
            "amount": amount,
            "label": clean_label,
        })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(deposit)
}

pub async fn list_incomes_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    category_id: Option<&str>,
) -> laravel::Result<IncomesPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let cat_uuid = category_id
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .and_then(|s| s.parse::<Uuid>().ok());
    let month_start = Timestamp::now()
        .to_string()
        .get(0..7)
        .map(|ym| format!("{ym}-01"))
        .unwrap_or_else(|| "2026-12-01".to_string());

    let (branch_name_res, income_rows, category_rows, summary_row) = tokio::join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT i.id::text AS id, i.invoice_number, i.title,
                        COALESCE(ic.name, 'Umum') AS category_name,
                        i.recorded_on::text AS recorded_on,
                        COALESCE(i.amount, 0)::float8 AS amount,
                        i.notes,
                        COALESCE(u.name, 'Sistem') AS created_by_name
                 FROM incomes i
                 LEFT JOIN income_categories ic ON ic.id = i.category_id
                 LEFT JOIN users u ON u.id = i.created_by
                 WHERE ({branch_id}::uuid IS NULL OR i.branch_id = {branch_id})
                   AND ({cat_uuid}::uuid IS NULL OR i.category_id = {cat_uuid})
                   AND (
                     {search_pattern}::text IS NULL
                     OR i.invoice_number ILIKE {search_pattern}
                     OR i.title ILIKE {search_pattern}
                   )
                 ORDER BY i.recorded_on DESC, i.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!("SELECT id::text AS id, name FROM income_categories ORDER BY name ASC")
                .select()
                .await
                .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT COUNT(*)::bigint AS total_records,
                        COALESCE(SUM(amount), 0)::float8 AS total_amount,
                        COALESCE(SUM(CASE WHEN recorded_on >= {month_start}::date AND recorded_on < ({month_start}::date + INTERVAL '1 month') THEN amount ELSE 0 END), 0)::float8 AS month_amount
                 FROM incomes
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
    );

    let incomes = income_rows
        .into_iter()
        .map(|row| IncomeListRow {
            id: row.try_get("id").unwrap_or_default(),
            invoice_number: row.try_get("invoice_number").unwrap_or_default(),
            title: row.try_get("title").unwrap_or_default(),
            category_name: row.try_get("category_name").unwrap_or_else(|_| "Umum".to_string()),
            recorded_on: row.try_get("recorded_on").unwrap_or_default(),
            amount: row.try_get("amount").unwrap_or(0.0),
            notes: row.try_get::<Option<String>>("notes").ok().flatten(),
            created_by_name: row.try_get("created_by_name").unwrap_or_else(|_| "Sistem".to_string()),
        })
        .collect();

    let categories = category_rows
        .into_iter()
        .map(|row| FinanceCategoryOption {
            id: row.try_get("id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
        })
        .collect();

    let summary = match summary_row {
        Some(r) => IncomesSummary {
            total_records: r.try_get("total_records").unwrap_or(0),
            total_amount: r.try_get("total_amount").unwrap_or(0.0),
            month_amount: r.try_get("month_amount").unwrap_or(0.0),
        },
        None => IncomesSummary {
            total_records: 0,
            total_amount: 0.0,
            month_amount: 0.0,
        },
    };

    Ok(IncomesPageData {
        incomes,
        categories,
        summary,
        branch_name: branch_name_res?,
    })
}

pub async fn create_income_record(
    branch: Branch,
    actor_id: Uuid,
    category_id: Option<Uuid>,
    title: String,
    recorded_on: String,
    amount: Decimal,
    notes: Option<String>,
) -> laravel::Result<Income> {
    let amount_f = validate_finance_amount(&amount)?;
    let clean_title = title.trim().to_string();
    if clean_title.is_empty() {
        invalid!(title => "Judul pendapatan wajib diisi.");
    }
    if let Some(cid) = category_id {
        let company_id = branch.company_id;
        let exists: Option<i32> = db::query!(
            "SELECT 1 FROM income_categories
             WHERE id = {cid} AND company_id = {company_id} AND is_active = TRUE"
        )
        .scalar()
        .await?;
        if exists.is_none() {
            invalid!(category_id => "Kategori pendapatan tidak valid atau tidak ditemukan.");
        }
    }

    let ts = Timestamp::now().to_string();
    let suffix: String = ts.chars().filter(|c| c.is_ascii_digit()).rev().take(6).collect();
    let invoice_number = format!("INC-{}-{suffix}", branch.code);
    let date = parse_strict_transaction_date(&recorded_on)?;
    let clean_notes = notes.filter(|n| !n.trim().is_empty());

    let created = create!(Income {
        branch_id: branch.id,
        category_id,
        invoice_number: invoice_number.clone(),
        title: clean_title.clone(),
        recorded_on: date,
        amount,
        notes: clean_notes,
        created_by: Some(actor_id),
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(branch.company_id),
        branch_id: Some(branch.id),
        actor_id: Some(actor_id),
        action: "income.created".to_string(),
        resource_type: "income".to_string(),
        resource_id: Some(created.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "invoice_number": invoice_number, "title": clean_title, "amount": amount_f })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(created)
}

pub async fn list_expenses_data(
    branch_id: Option<Uuid>,
    search: Option<&str>,
    status_filter: Option<&str>,
    category_id: Option<&str>,
) -> laravel::Result<ExpensesPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let st_filter = status_filter
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.to_lowercase());
    let cat_uuid = category_id
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .and_then(|s| s.parse::<Uuid>().ok());

    let (branch_name_res, expense_rows, category_rows, summary_row) = tokio::join!(
        resolve_branch_label(branch_id),
        async {
            db::query!(
                "SELECT e.id::text AS id, e.invoice_number, e.title,
                        COALESCE(ec.name, 'Operasional') AS category_name,
                        e.recorded_on::text AS recorded_on,
                        COALESCE(e.amount, 0)::float8 AS amount,
                        e.status,
                        COALESCE(cu.name, 'Sistem') AS created_by_name,
                        au.name AS approved_by_name
                 FROM expenses e
                 LEFT JOIN expense_categories ec ON ec.id = e.category_id
                 LEFT JOIN users cu ON cu.id = e.created_by
                 LEFT JOIN users au ON au.id = e.approved_by
                 WHERE ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                   AND ({st_filter}::text IS NULL OR LOWER(e.status) = {st_filter})
                   AND ({cat_uuid}::uuid IS NULL OR e.category_id = {cat_uuid})
                   AND (
                     {search_pattern}::text IS NULL
                     OR e.invoice_number ILIKE {search_pattern}
                     OR e.title ILIKE {search_pattern}
                   )
                 ORDER BY e.recorded_on DESC, e.created_at DESC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!("SELECT id::text AS id, name FROM expense_categories ORDER BY name ASC")
                .select()
                .await
                .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT
                    COUNT(*) FILTER (WHERE status = 'pending')::bigint AS pending_count,
                    COUNT(*) FILTER (WHERE status = 'approved')::bigint AS approved_count,
                    COUNT(*) FILTER (WHERE status = 'rejected')::bigint AS rejected_count,
                    COALESCE(SUM(CASE WHEN status = 'approved' THEN amount ELSE 0 END), 0)::float8 AS approved_amount
                 FROM expenses
                 WHERE ({branch_id}::uuid IS NULL OR branch_id = {branch_id})"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
    );

    let expenses = expense_rows
        .into_iter()
        .map(|row| ExpenseListRow {
            id: row.try_get("id").unwrap_or_default(),
            invoice_number: row.try_get("invoice_number").unwrap_or_default(),
            title: row.try_get("title").unwrap_or_default(),
            category_name: row
                .try_get("category_name")
                .unwrap_or_else(|_| "Operasional".to_string()),
            recorded_on: row.try_get("recorded_on").unwrap_or_default(),
            amount: row.try_get("amount").unwrap_or(0.0),
            status: row.try_get("status").unwrap_or_default(),
            created_by_name: row.try_get("created_by_name").unwrap_or_else(|_| "Sistem".to_string()),
            approved_by_name: row.try_get::<Option<String>>("approved_by_name").ok().flatten(),
        })
        .collect();

    let categories = category_rows
        .into_iter()
        .map(|row| FinanceCategoryOption {
            id: row.try_get("id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
        })
        .collect();

    let summary = match summary_row {
        Some(r) => ExpensesSummary {
            pending_count: r.try_get("pending_count").unwrap_or(0),
            approved_count: r.try_get("approved_count").unwrap_or(0),
            rejected_count: r.try_get("rejected_count").unwrap_or(0),
            approved_amount: r.try_get("approved_amount").unwrap_or(0.0),
        },
        None => ExpensesSummary {
            pending_count: 0,
            approved_count: 0,
            rejected_count: 0,
            approved_amount: 0.0,
        },
    };

    Ok(ExpensesPageData {
        expenses,
        categories,
        summary,
        branch_name: branch_name_res?,
    })
}

pub async fn create_expense_record(
    branch: Branch,
    actor_id: Uuid,
    category_id: Option<Uuid>,
    title: String,
    recorded_on: String,
    amount: Decimal,
) -> laravel::Result<Expense> {
    let amount_f = validate_finance_amount(&amount)?;
    let clean_title = title.trim().to_string();
    if clean_title.is_empty() {
        invalid!(title => "Judul biaya wajib diisi.");
    }
    if let Some(cid) = category_id {
        let company_id = branch.company_id;
        let exists: Option<i32> = db::query!(
            "SELECT 1 FROM expense_categories
             WHERE id = {cid} AND company_id = {company_id} AND is_active = TRUE"
        )
        .scalar()
        .await?;
        if exists.is_none() {
            invalid!(category_id => "Kategori biaya tidak valid atau tidak ditemukan.");
        }
    }

    let ts = Timestamp::now().to_string();
    let suffix: String = ts.chars().filter(|c| c.is_ascii_digit()).rev().take(6).collect();
    let invoice_number = format!("EXP-{}-{suffix}", branch.code);
    let date = parse_strict_transaction_date(&recorded_on)?;

    let created = create!(Expense {
        branch_id: branch.id,
        category_id,
        invoice_number: invoice_number.clone(),
        title: clean_title.clone(),
        recorded_on: date,
        amount,
        status: "pending",
        created_by: Some(actor_id),
        approved_by: None,
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(branch.company_id),
        branch_id: Some(branch.id),
        actor_id: Some(actor_id),
        action: "expense.created".to_string(),
        resource_type: "expense".to_string(),
        resource_id: Some(created.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "invoice_number": invoice_number, "title": clean_title, "amount": amount_f })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(created)
}

pub async fn update_expense_status(
    mut expense: Expense,
    actor_id: Uuid,
    next_status: &str,
) -> laravel::Result<Expense> {
    if expense.status != "pending" {
        return Err(laravel::abort_with(
            422,
            "Hanya pengajuan biaya berstatus pending yang dapat diproses.",
        ));
    }
    if expense.created_by == Some(actor_id) {
        return Err(laravel::abort_with(
            403,
            "Pembuat biaya tidak dapat menyetujui atau menolak pengajuannya sendiri.",
        ));
    }

    let status_str = match next_status {
        "approved" => "approved",
        "rejected" => "rejected",
        _ => return Err(laravel::abort(422)),
    };

    update!(expense {
        status: status_str,
        approved_by: Some(actor_id),
        updated_at: Timestamp::now(),
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: None,
        branch_id: Some(expense.branch_id),
        actor_id: Some(actor_id),
        action: format!("expense.{status_str}"),
        resource_type: "expense".to_string(),
        resource_id: Some(expense.id),
        request_id: None,
        before_data: Some(json!({ "status": "pending" })),
        after_data: Some(json!({ "status": status_str })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(expense)
}

/// Returns the caller's open cashier session for the branch, locking it for the balance change.
async fn resolve_topup_session(
    tx: &mut db::AnyTransaction<'_>,
    branch_id: Uuid,
    cashier_id: Uuid,
) -> laravel::Result<Uuid> {
    let session_id: Option<Uuid> = db::query!(
        tx,
        "SELECT id FROM cashier_sessions
         WHERE branch_id = {branch_id} AND cashier_id = {cashier_id} AND status = 'open'
         ORDER BY opened_at DESC
         LIMIT 1
         FOR UPDATE"
    )
    .scalar()
    .await?;

    session_id.ok_or_else(|| laravel::abort(409))
}

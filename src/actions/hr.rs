use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::models::{Branch, Employee, User, UserBranch, UserRole};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HrOption {
    pub id: String,
    pub name: String,
    pub extra: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeListRow {
    pub id: String,
    pub employee_code: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub branch_id: String,
    pub branch_name: String,
    pub department_id: Option<String>,
    pub department_name: String,
    pub position_id: Option<String>,
    pub position_name: String,
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub role_names: Vec<String>,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeesSummary {
    pub total_count: i64,
    pub active_count: i64,
    pub with_account_count: i64,
    pub inactive_count: i64,
}

pub struct EmployeeCatalogData {
    pub branches: Vec<HrOption>,
    pub departments: Vec<HrOption>,
    pub positions: Vec<HrOption>,
    pub roles: Vec<HrOption>,
    pub treatments: Vec<HrOption>,
}

pub struct EmployeesPageData {
    pub employees: Vec<EmployeeListRow>,
    pub summary: EmployeesSummary,
    pub catalog: EmployeeCatalogData,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeTreatmentCommissionRow {
    pub treatment_id: String,
    pub treatment_code: String,
    pub treatment_name: String,
    pub commission_rate: f64,
    pub recommendation_rate: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct EmployeeTreatmentCommissionInputLine {
    pub treatment_id: Uuid,
    pub commission_rate: f64,
    pub recommendation_rate: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeDetailData {
    pub id: String,
    pub employee_code: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub branch_id: String,
    pub branch_name: String,
    pub department_id: Option<String>,
    pub department_name: String,
    pub position_id: Option<String>,
    pub position_name: String,
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub user_email: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub role_ids: Vec<String>,
    pub role_names: Vec<String>,
    pub branch_ids: Vec<String>,
    pub branch_names: Vec<String>,
    pub consultation_commission_rate: Option<f64>,
    pub treatment_commission_rate: Option<f64>,
    pub recommendation_commission_rate: Option<f64>,
    pub treatment_commissions: Vec<EmployeeTreatmentCommissionRow>,
}

pub struct CreateEmployeeInput {
    pub company_id: Uuid,
    pub actor_id: Uuid,
    pub employee_code: Option<String>,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub branch_id: Uuid,
    pub branch_ids: Vec<Uuid>,
    pub department_id: Option<Uuid>,
    pub position_id: Option<Uuid>,
    pub is_active: bool,
    pub create_account: bool,
    pub username: Option<String>,
    pub password: Option<String>,
    pub role_id: Option<Uuid>,
    pub consultation_commission_rate: Option<f64>,
    pub treatment_commission_rate: Option<f64>,
    pub recommendation_commission_rate: Option<f64>,
    pub treatment_commissions: Vec<EmployeeTreatmentCommissionInputLine>,
}

pub struct UpdateEmployeeInput {
    pub actor_id: Uuid,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub branch_id: Uuid,
    pub branch_ids: Vec<Uuid>,
    pub department_id: Option<Uuid>,
    pub position_id: Option<Uuid>,
    pub is_active: bool,
    pub consultation_commission_rate: Option<f64>,
    pub treatment_commission_rate: Option<f64>,
    pub recommendation_commission_rate: Option<f64>,
    pub treatment_commissions: Vec<EmployeeTreatmentCommissionInputLine>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserAccessRow {
    pub id: String,
    pub name: String,
    pub username: String,
    pub email: String,
    pub default_branch_id: Option<String>,
    pub default_branch_name: String,
    pub is_active: bool,
    pub role_ids: Vec<String>,
    pub role_names: Vec<String>,
    pub branch_ids: Vec<String>,
    pub branch_names: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleSummaryRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub permission_count: i64,
    pub user_count: i64,
}

pub struct RolesPageData {
    pub users: Vec<UserAccessRow>,
    pub roles: Vec<RoleSummaryRow>,
    pub branches: Vec<HrOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorScheduleRow {
    pub id: String,
    pub branch_id: String,
    pub branch_name: String,
    pub doctor_id: String,
    pub doctor_name: String,
    pub poli_name: String,
    pub day_of_week: i32,
    pub start_time: String,
    pub end_time: String,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DutySessionRow {
    pub id: String,
    pub branch_name: String,
    pub doctor_name: String,
    pub poli_name: String,
    pub duty_date: String,
    pub session_type: String,
    pub status: String,
}

pub struct SchedulesPageData {
    pub schedules: Vec<DoctorScheduleRow>,
    pub duty_sessions: Vec<DutySessionRow>,
    pub branches: Vec<HrOption>,
    pub doctors: Vec<HrOption>,
}

pub async fn get_employee_catalog(company_id: Uuid) -> laravel::Result<EmployeeCatalogData> {
    let (branch_rows, dept_rows, pos_rows, role_rows, treatment_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT id::text AS id, name, code AS extra
                 FROM branches WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL ORDER BY code ASC, name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, NULL::text AS extra
                 FROM departments WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, department_id::text AS extra
                 FROM positions WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!("SELECT id::text AS id, name, code AS extra FROM roles WHERE company_id = {company_id} ORDER BY name ASC")
                .select()
                .await
                .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, code AS extra
                 FROM treatments WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL ORDER BY name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    macro_rules! map_opts {
        ($rows:expr) => {
            $rows
                .into_iter()
                .map(|r| HrOption {
                    id: r.try_get("id").unwrap_or_default(),
                    name: r.try_get("name").unwrap_or_default(),
                    extra: r.try_get::<Option<String>>("extra").ok().flatten(),
                })
                .collect()
        };
    }

    Ok(EmployeeCatalogData {
        branches: map_opts!(branch_rows),
        departments: map_opts!(dept_rows),
        positions: map_opts!(pos_rows),
        roles: map_opts!(role_rows),
        treatments: map_opts!(treatment_rows),
    })
}

pub async fn list_employees_data(
    company_id: Uuid,
    branch_id: Option<Uuid>,
    department_id: Option<Uuid>,
    status: Option<&str>,
    search: Option<&str>,
) -> laravel::Result<EmployeesPageData> {
    let search_pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let active_filter: Option<bool> = match status.map(str::trim) {
        Some("active") => Some(true),
        Some("inactive") => Some(false),
        _ => None,
    };

    let (emp_rows, summary_row, user_role_rows, catalog) = tokio::join!(
        async {
            db::query!(
                "SELECT e.id::text AS id, e.employee_code, e.name, e.phone, e.email,
                        e.branch_id::text AS branch_id,
                        COALESCE(b.name, '-') AS branch_name,
                        e.department_id::text AS department_id,
                        COALESCE(d.name, '-') AS department_name,
                        e.position_id::text AS position_id,
                        COALESCE(pos.name, '-') AS position_name,
                        e.user_id::text AS user_id,
                        u.username,
                        e.is_active
                 FROM employees e
                 LEFT JOIN branches b ON b.id = e.branch_id
                 LEFT JOIN departments d ON d.id = e.department_id
                 LEFT JOIN positions pos ON pos.id = e.position_id
                 LEFT JOIN users u ON u.id = e.user_id
                 WHERE e.company_id = {company_id} AND e.deleted_at IS NULL
                   AND ({branch_id}::uuid IS NULL OR e.branch_id = {branch_id})
                   AND ({department_id}::uuid IS NULL OR e.department_id = {department_id})
                   AND ({active_filter}::bool IS NULL OR e.is_active = {active_filter})
                   AND (
                     {search_pattern}::text IS NULL
                     OR e.name ILIKE {search_pattern}
                     OR e.employee_code ILIKE {search_pattern}
                     OR COALESCE(e.email, '') ILIKE {search_pattern}
                     OR COALESCE(e.phone, '') ILIKE {search_pattern}
                   )
                 ORDER BY e.name ASC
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
                        COUNT(*) FILTER (WHERE user_id IS NOT NULL)::bigint AS with_account_count,
                        COUNT(*) FILTER (WHERE is_active = FALSE)::bigint AS inactive_count
                 FROM employees
                 WHERE company_id = {company_id} AND deleted_at IS NULL"
            )
            .select()
            .await
            .ok()
            .and_then(|rows| rows.into_iter().next())
        },
        async {
            db::query!(
                "SELECT ur.user_id::text AS user_id, r.name AS role_name
                 FROM user_roles ur
                 INNER JOIN roles r ON r.id = ur.role_id
                 WHERE r.company_id = {company_id}
                 ORDER BY r.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        get_employee_catalog(company_id),
    );

    let mut roles_by_user: HashMap<String, Vec<String>> = HashMap::new();
    for r in user_role_rows {
        let uid: String = r.try_get("user_id").unwrap_or_default();
        let rname: String = r.try_get("role_name").unwrap_or_default();
        roles_by_user.entry(uid).or_default().push(rname);
    }

    let employees = emp_rows
        .into_iter()
        .map(|r| {
            let user_id: Option<String> = r.try_get::<Option<String>>("user_id").ok().flatten();
            let role_names = user_id
                .as_ref()
                .and_then(|uid| roles_by_user.get(uid).cloned())
                .unwrap_or_default();
            EmployeeListRow {
                id: r.try_get("id").unwrap_or_default(),
                employee_code: r.try_get("employee_code").unwrap_or_default(),
                name: r.try_get("name").unwrap_or_default(),
                phone: r.try_get::<Option<String>>("phone").ok().flatten(),
                email: r.try_get::<Option<String>>("email").ok().flatten(),
                branch_id: r.try_get("branch_id").unwrap_or_default(),
                branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
                department_id: r.try_get::<Option<String>>("department_id").ok().flatten(),
                department_name: r.try_get("department_name").unwrap_or_else(|_| "-".to_string()),
                position_id: r.try_get::<Option<String>>("position_id").ok().flatten(),
                position_name: r.try_get("position_name").unwrap_or_else(|_| "-".to_string()),
                user_id,
                username: r.try_get::<Option<String>>("username").ok().flatten(),
                role_names,
                is_active: r.try_get("is_active").unwrap_or(true),
            }
        })
        .collect();

    let summary = match summary_row {
        Some(r) => EmployeesSummary {
            total_count: r.try_get("total_count").unwrap_or(0),
            active_count: r.try_get("active_count").unwrap_or(0),
            with_account_count: r.try_get("with_account_count").unwrap_or(0),
            inactive_count: r.try_get("inactive_count").unwrap_or(0),
        },
        None => EmployeesSummary {
            total_count: 0,
            active_count: 0,
            with_account_count: 0,
            inactive_count: 0,
        },
    };

    Ok(EmployeesPageData {
        employees,
        summary,
        catalog: catalog?,
    })
}

pub async fn get_employee_detail(employee_id: Uuid) -> laravel::Result<EmployeeDetailData> {
    let row = db::query!(
        "SELECT e.id::text AS id, e.employee_code, e.name, e.phone, e.email,
                e.branch_id::text AS branch_id,
                COALESCE(b.name, '-') AS branch_name,
                e.department_id::text AS department_id,
                COALESCE(d.name, '-') AS department_name,
                e.position_id::text AS position_id,
                COALESCE(pos.name, '-') AS position_name,
                e.user_id::text AS user_id,
                u.username, u.email AS user_email,
                e.consultation_commission_rate::float8 AS consultation_commission_rate,
                e.treatment_commission_rate::float8 AS treatment_commission_rate,
                e.recommendation_commission_rate::float8 AS recommendation_commission_rate,
                e.is_active, e.created_at::text AS created_at
         FROM employees e
         LEFT JOIN branches b ON b.id = e.branch_id
         LEFT JOIN departments d ON d.id = e.department_id
         LEFT JOIN positions pos ON pos.id = e.position_id
         LEFT JOIN users u ON u.id = e.user_id
         WHERE e.id = {employee_id} AND e.deleted_at IS NULL
         LIMIT 1"
    )
    .select()
    .await?
    .into_iter()
    .next()
    .ok_or_else(|| laravel::abort(404))?;

    let user_id_str: Option<String> = row.try_get::<Option<String>>("user_id").ok().flatten();
    let mut role_ids = Vec::new();
    let mut role_names = Vec::new();
    let mut branch_ids = Vec::new();
    let mut branch_names = Vec::new();

    if let Some(uid) = user_id_str.as_deref().and_then(|s| s.parse::<Uuid>().ok()) {
        let (r_rows, b_rows) = tokio::join!(
            async {
                db::query!(
                    "SELECT r.id::text AS id, r.name
                     FROM user_roles ur
                     INNER JOIN roles r ON r.id = ur.role_id
                     WHERE ur.user_id = {uid}
                     ORDER BY r.name ASC"
                )
                .select()
                .await
                .unwrap_or_default()
            },
            async {
                db::query!(
                    "SELECT b.id::text AS id, b.name
                     FROM user_branches ub
                     INNER JOIN branches b ON b.id = ub.branch_id
                     WHERE ub.user_id = {uid} AND b.deleted_at IS NULL
                     ORDER BY ub.is_default DESC, b.name ASC"
                )
                .select()
                .await
                .unwrap_or_default()
            },
        );

        for rr in r_rows {
            role_ids.push(rr.try_get("id").unwrap_or_default());
            role_names.push(rr.try_get("name").unwrap_or_default());
        }
        for br in b_rows {
            branch_ids.push(br.try_get("id").unwrap_or_default());
            branch_names.push(br.try_get("name").unwrap_or_default());
        }
    }

    let override_rows = db::query!(
        "SELECT etc.treatment_id::text AS treatment_id,
                t.code AS treatment_code,
                t.name AS treatment_name,
                etc.commission_rate::float8 AS commission_rate,
                etc.recommendation_rate::float8 AS recommendation_rate
         FROM employee_treatment_commissions etc
         INNER JOIN treatments t ON t.id = etc.treatment_id
         WHERE etc.employee_id = {employee_id} AND t.deleted_at IS NULL
         ORDER BY t.name ASC"
    )
    .select()
    .await
    .unwrap_or_default();

    let treatment_commissions = override_rows
        .into_iter()
        .map(|r| EmployeeTreatmentCommissionRow {
            treatment_id: r.try_get("treatment_id").unwrap_or_default(),
            treatment_code: r.try_get("treatment_code").unwrap_or_default(),
            treatment_name: r.try_get("treatment_name").unwrap_or_default(),
            commission_rate: r.try_get("commission_rate").unwrap_or(0.0),
            recommendation_rate: r.try_get::<Option<f64>>("recommendation_rate").ok().flatten(),
        })
        .collect();

    Ok(EmployeeDetailData {
        id: row.try_get("id").unwrap_or_default(),
        employee_code: row.try_get("employee_code").unwrap_or_default(),
        name: row.try_get("name").unwrap_or_default(),
        phone: row.try_get::<Option<String>>("phone").ok().flatten(),
        email: row.try_get::<Option<String>>("email").ok().flatten(),
        branch_id: row.try_get("branch_id").unwrap_or_default(),
        branch_name: row.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
        department_id: row.try_get::<Option<String>>("department_id").ok().flatten(),
        department_name: row.try_get("department_name").unwrap_or_else(|_| "-".to_string()),
        position_id: row.try_get::<Option<String>>("position_id").ok().flatten(),
        position_name: row.try_get("position_name").unwrap_or_else(|_| "-".to_string()),
        user_id: user_id_str,
        username: row.try_get::<Option<String>>("username").ok().flatten(),
        user_email: row.try_get::<Option<String>>("user_email").ok().flatten(),
        is_active: row.try_get("is_active").unwrap_or(true),
        created_at: row.try_get("created_at").unwrap_or_default(),
        role_ids,
        role_names,
        branch_ids,
        branch_names,
        consultation_commission_rate: row
            .try_get::<Option<f64>>("consultation_commission_rate")
            .ok()
            .flatten(),
        treatment_commission_rate: row
            .try_get::<Option<f64>>("treatment_commission_rate")
            .ok()
            .flatten(),
        recommendation_commission_rate: row
            .try_get::<Option<f64>>("recommendation_commission_rate")
            .ok()
            .flatten(),
        treatment_commissions,
    })
}

fn validate_opt_rate(val: Option<f64>, label: &str) -> laravel::Result<Option<laravel::numeric::Decimal>> {
    let Some(v) = val else {
        return Ok(None);
    };
    if !v.is_finite() || !(0.0..=100.0).contains(&v) {
        return Err(laravel::abort_with(
            422,
            format!("{label} harus antara 0% sampai 100%."),
        ));
    }
    Ok(Some(
        format!("{v:.2}")
            .parse::<laravel::numeric::Decimal>()
            .unwrap_or_default(),
    ))
}

async fn sync_employee_commissions_tx(
    tx: &mut db::AnyTransaction<'_>,
    employee_id: Uuid,
    company_id: Uuid,
    consultation_rate: Option<laravel::numeric::Decimal>,
    treatment_rate: Option<laravel::numeric::Decimal>,
    recommendation_rate: Option<laravel::numeric::Decimal>,
    overrides: Vec<EmployeeTreatmentCommissionInputLine>,
) -> laravel::Result<()> {
    db::query!(
        tx,
        "UPDATE employees
         SET consultation_commission_rate = {consultation_rate},
             treatment_commission_rate = {treatment_rate},
             recommendation_commission_rate = {recommendation_rate}
         WHERE id = {employee_id}"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "DELETE FROM employee_treatment_commissions WHERE employee_id = {employee_id}"
    )
    .update()
    .await?;

    let mut seen = std::collections::HashSet::new();
    for line in overrides {
        if !seen.insert(line.treatment_id) {
            continue;
        }
        if !line.commission_rate.is_finite() || !(0.0..=100.0).contains(&line.commission_rate) {
            return Err(laravel::abort_with(
                422,
                "Komisi khusus per tindakan harus antara 0% sampai 100%.",
            ));
        }
        let rec_dec = validate_opt_rate(line.recommendation_rate, "Komisi rekomendasi khusus")?;
        let tid = line.treatment_id;
        let exists: bool = db::query!(
            tx,
            "SELECT EXISTS(SELECT 1 FROM treatments WHERE id = {tid} AND company_id = {company_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !exists {
            return Err(laravel::abort_with(
                422,
                "Tindakan untuk komisi khusus tidak ditemukan.",
            ));
        }
        let id = laravel::str::uuid7();
        let comm_dec = format!("{:.2}", line.commission_rate)
            .parse::<laravel::numeric::Decimal>()
            .unwrap_or_default();
        db::query!(
            tx,
            "INSERT INTO employee_treatment_commissions
             (id, employee_id, treatment_id, commission_rate, recommendation_rate, created_at, updated_at)
             VALUES ({id}, {employee_id}, {tid}, {comm_dec}, {rec_dec}, NOW(), NOW())"
        )
        .update()
        .await?;
    }
    Ok(())
}

pub async fn create_employee_full(input: CreateEmployeeInput) -> laravel::Result<Uuid> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(laravel::abort(422));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(input.branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let code = match input.employee_code.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(c) => c.to_uppercase(),
        None => format!("EMP-{}", laravel::str::uuid7().to_string()[..6].to_uppercase()),
    };

    let duplicate_emp = db::query!(
        "SELECT id::text AS id
         FROM employees
         WHERE company_id = {branch.company_id}
           AND UPPER(employee_code) = {code}
           AND deleted_at IS NULL
         LIMIT 1"
    )
    .select()
    .await?
    .into_iter()
    .next();
    if duplicate_emp.is_some() {
        return Err(laravel::abort_with(422, "Kode karyawan sudah terdaftar."));
    }

    let clean_phone = input
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let clean_email = input
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if let Some(ref em) = clean_email {
        let parts: Vec<&str> = em.split('@').collect();
        if parts.len() != 2
            || parts[0].is_empty()
            || !parts[1].contains('.')
            || em.chars().any(char::is_whitespace)
        {
            return Err(laravel::abort_with(422, "Format email karyawan tidak valid."));
        }
    }
    if let Some(dept_id) = input.department_id {
        let dept_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM departments WHERE id = {dept_id} AND company_id = {branch.company_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !dept_exists {
            return Err(laravel::abort_with(422, "Departemen tidak ditemukan."));
        }
    }
    if let Some(pos_id) = input.position_id {
        let pos_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM positions WHERE id = {pos_id} AND company_id = {branch.company_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !pos_exists {
            return Err(laravel::abort_with(422, "Jabatan tidak ditemukan."));
        }
    }

    let emp_id = db::transaction(async |tx| {
        let mut linked_user_id: Option<Uuid> = None;

        if input.create_account {
            let username = input
                .username
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_lowercase)
                .unwrap_or_else(|| code.to_lowercase().replace('-', "."));
            let user_email = clean_email
                .clone()
                .unwrap_or_else(|| format!("{username}@rahmie.local"));

            let duplicate_user = db::query!(
                "SELECT id::text AS id
                 FROM users
                 WHERE (LOWER(username) = LOWER({username}) OR LOWER(email) = LOWER({user_email}))
                   AND deleted_at IS NULL
                 LIMIT 1"
            )
            .select()
            .await?
            .into_iter()
            .next();
            if duplicate_user.is_some() {
                return Err(laravel::abort_with(422, "Username atau email akun sudah terdaftar."));
            }
            let raw_password = input
                .password
                .as_deref()
                .map(str::trim)
                .filter(|s| s.len() >= 10)
                .ok_or_else(|| {
                    laravel::abort_with(422, "Password akun karyawan wajib diisi minimal 10 karakter.")
                })?
                .to_string();

            let user = create!(User {
                company_id: Some(branch.company_id),
                default_branch_id: Some(branch.id),
                name: name.clone(),
                username,
                email: user_email,
                email_verified_at: Some(laravel::now()),
                password: raw_password,
            })
            .await?;

            let mut assigned_branches: Vec<Uuid> = Vec::new();
            assigned_branches.push(branch.id);
            for bid in &input.branch_ids {
                if !assigned_branches.contains(bid) {
                    assigned_branches.push(*bid);
                }
            }
            for bid in assigned_branches {
                create!(UserBranch {
                    user_id: user.id,
                    branch_id: bid,
                    is_default: bid == branch.id,
                    created_at: laravel::now(),
                })
                .await?;
            }

            if let Some(rid) = input.role_id {
                create!(UserRole {
                    user_id: user.id,
                    role_id: rid,
                    created_at: laravel::now(),
                })
                .await?;
            }

            linked_user_id = Some(user.id);
        }

        let consult_dec = validate_opt_rate(input.consultation_commission_rate, "Komisi konsultasi")?;
        let trt_dec = validate_opt_rate(input.treatment_commission_rate, "Komisi tindakan")?;
        let rec_dec = validate_opt_rate(input.recommendation_commission_rate, "Komisi rekomendasi")?;

        let emp = create!(Employee {
            company_id: input.company_id,
            branch_id: branch.id,
            department_id: input.department_id,
            position_id: input.position_id,
            user_id: linked_user_id,
            employee_code: code.clone(),
            name: name.clone(),
            phone: clean_phone,
            email: clean_email,
            is_active: input.is_active,
        })
        .await?;

        sync_employee_commissions_tx(
            tx,
            emp.id,
            input.company_id,
            consult_dec,
            trt_dec,
            rec_dec,
            input.treatment_commissions,
        )
        .await?;

        Ok(emp.id)
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(input.company_id),
        branch_id: Some(input.branch_id),
        actor_id: Some(input.actor_id),
        action: "hr.employee.created".to_string(),
        resource_type: "employee".to_string(),
        resource_id: Some(emp_id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "employee_code": code, "name": name })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(emp_id)
}

pub async fn update_employee_full(employee_id: Uuid, input: UpdateEmployeeInput) -> laravel::Result<()> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(laravel::abort(422));
    }

    let clean_phone = input
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let clean_email = input
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if let Some(ref em) = clean_email {
        let parts: Vec<&str> = em.split('@').collect();
        if parts.len() != 2
            || parts[0].is_empty()
            || !parts[1].contains('.')
            || em.chars().any(char::is_whitespace)
        {
            return Err(laravel::abort_with(422, "Format email karyawan tidak valid."));
        }
    }
    if let Some(dept_id) = input.department_id {
        let dept_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM departments WHERE id = {dept_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !dept_exists {
            return Err(laravel::abort_with(422, "Departemen tidak ditemukan."));
        }
    }
    if let Some(pos_id) = input.position_id {
        let pos_exists: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM positions WHERE id = {pos_id} AND deleted_at IS NULL)"
        )
        .scalar()
        .await?
        .unwrap_or(false);
        if !pos_exists {
            return Err(laravel::abort_with(422, "Jabatan tidak ditemukan."));
        }
    }
    let now = laravel::now();
    let branch_id = input.branch_id;
    let dept_id = input.department_id;
    let pos_id = input.position_id;
    let is_active = input.is_active;

    let consult_dec = validate_opt_rate(input.consultation_commission_rate, "Komisi konsultasi")?;
    let trt_dec = validate_opt_rate(input.treatment_commission_rate, "Komisi tindakan")?;
    let rec_dec = validate_opt_rate(input.recommendation_commission_rate, "Komisi rekomendasi")?;

    db::transaction(async |tx| {
        let row = db::query!(
            tx,
            "UPDATE employees
             SET name = {name},
                 phone = {clean_phone},
                 email = {clean_email},
                 branch_id = {branch_id},
                 department_id = {dept_id},
                 position_id = {pos_id},
                 is_active = {is_active},
                 updated_at = {now}
             WHERE id = {employee_id} AND deleted_at IS NULL
             RETURNING user_id, company_id"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;
        let user_id: Option<Uuid> = row.try_get("user_id").ok().flatten();
        let emp_company_id: Uuid = row.try_get("company_id")?;

        sync_employee_commissions_tx(
            tx,
            employee_id,
            emp_company_id,
            consult_dec,
            trt_dec,
            rec_dec,
            input.treatment_commissions,
        )
        .await?;

        if let Some(uid) = user_id {
            db::query!(
                tx,
                "UPDATE users
                 SET name = {name},
                     default_branch_id = {branch_id},
                     is_active = {is_active},
                     updated_at = {now}
                 WHERE id = {uid}"
            )
            .update()
            .await?;

            if !input.branch_ids.is_empty() {
                let mut assigned_branches: Vec<Uuid> = Vec::new();
                assigned_branches.push(branch_id);
                for bid in &input.branch_ids {
                    if !assigned_branches.contains(bid) {
                        assigned_branches.push(*bid);
                    }
                }
                db::query!(tx, "DELETE FROM user_branches WHERE user_id = {uid}")
                    .update()
                    .await?;
                for bid in assigned_branches {
                    create!(UserBranch {
                        user_id: uid,
                        branch_id: bid,
                        is_default: bid == branch_id,
                        created_at: now.clone(),
                    })
                    .await?;
                }
            }
        }

        Ok(())
    })
    .await
}

pub async fn toggle_employee_status(employee_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    db::transaction(async |tx| {
        let row = db::query!(
            tx,
            "UPDATE employees
             SET is_active = NOT is_active, updated_at = {now}
             WHERE id = {employee_id} AND deleted_at IS NULL
             RETURNING user_id, is_active"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;

        let user_id: Option<Uuid> = row.try_get::<Option<Uuid>>("user_id").ok().flatten();
        let is_active: bool = row.try_get("is_active").unwrap_or(true);
        if let Some(uid) = user_id {
            db::query!(
                tx,
                "UPDATE users SET is_active = {is_active}, updated_at = {now} WHERE id = {uid}"
            )
            .update()
            .await?;
        }
        Ok(())
    })
    .await
}

pub async fn list_roles_and_users_data(company_id: Uuid) -> laravel::Result<RolesPageData> {
    let (user_rows, ur_rows, ub_rows, role_rows, branch_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT u.id::text AS id, u.name, u.username, u.email,
                        u.default_branch_id::text AS default_branch_id,
                        COALESCE(b.name, '-') AS default_branch_name,
                        u.is_active
                 FROM users u
                 LEFT JOIN branches b ON b.id = u.default_branch_id AND b.company_id = {company_id}
                 WHERE u.company_id = {company_id} AND u.deleted_at IS NULL
                 ORDER BY u.name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT ur.user_id::text AS user_id, r.id::text AS role_id, r.name AS role_name
                 FROM user_roles ur
                 INNER JOIN roles r ON r.id = ur.role_id
                 JOIN users u ON u.id = ur.user_id AND u.company_id = r.company_id
                 WHERE r.company_id = {company_id}
                 ORDER BY r.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT ub.user_id::text AS user_id, b.id::text AS branch_id, b.name AS branch_name
                 FROM user_branches ub
                 INNER JOIN branches b ON b.id = ub.branch_id
                 JOIN users u ON u.id = ub.user_id AND u.company_id = b.company_id
                 WHERE b.company_id = {company_id} AND b.deleted_at IS NULL
                 ORDER BY ub.is_default DESC, b.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT r.id::text AS id, r.code, r.name, r.description,
                        (SELECT COUNT(*)::bigint FROM role_permissions rp WHERE rp.role_id = r.id) AS permission_count,
                        (SELECT COUNT(*)::bigint FROM user_roles ur WHERE ur.role_id = r.id) AS user_count
                 FROM roles r
                 WHERE r.company_id = {company_id}
                 ORDER BY r.name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, code AS extra
                 FROM branches WHERE company_id = {company_id} AND is_active = TRUE AND deleted_at IS NULL ORDER BY code ASC, name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let mut roles_map: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    for r in ur_rows {
        let uid: String = r.try_get("user_id").unwrap_or_default();
        let rid: String = r.try_get("role_id").unwrap_or_default();
        let rname: String = r.try_get("role_name").unwrap_or_default();
        let entry = roles_map.entry(uid).or_default();
        entry.0.push(rid);
        entry.1.push(rname);
    }

    let mut branches_map: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    for r in ub_rows {
        let uid: String = r.try_get("user_id").unwrap_or_default();
        let bid: String = r.try_get("branch_id").unwrap_or_default();
        let bname: String = r.try_get("branch_name").unwrap_or_default();
        let entry = branches_map.entry(uid).or_default();
        entry.0.push(bid);
        entry.1.push(bname);
    }

    let users = user_rows
        .into_iter()
        .map(|u| {
            let id: String = u.try_get("id").unwrap_or_default();
            let (role_ids, role_names) = roles_map.remove(&id).unwrap_or_default();
            let (branch_ids, branch_names) = branches_map.remove(&id).unwrap_or_default();
            UserAccessRow {
                id,
                name: u.try_get("name").unwrap_or_default(),
                username: u.try_get("username").unwrap_or_default(),
                email: u.try_get("email").unwrap_or_default(),
                default_branch_id: u.try_get::<Option<String>>("default_branch_id").ok().flatten(),
                default_branch_name: u.try_get("default_branch_name").unwrap_or_else(|_| "-".to_string()),
                is_active: u.try_get("is_active").unwrap_or(true),
                role_ids,
                role_names,
                branch_ids,
                branch_names,
            }
        })
        .collect();

    let roles = role_rows
        .into_iter()
        .map(|r| RoleSummaryRow {
            id: r.try_get("id").unwrap_or_default(),
            code: r.try_get("code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            description: r.try_get::<Option<String>>("description").ok().flatten(),
            permission_count: r.try_get("permission_count").unwrap_or(0),
            user_count: r.try_get("user_count").unwrap_or(0),
        })
        .collect();

    let branches = branch_rows
        .into_iter()
        .map(|b| HrOption {
            id: b.try_get("id").unwrap_or_default(),
            name: b.try_get("name").unwrap_or_default(),
            extra: b.try_get::<Option<String>>("extra").ok().flatten(),
        })
        .collect();

    Ok(RolesPageData { users, roles, branches })
}

pub async fn update_user_access(
    company_id: Uuid,
    target_user_id: Uuid,
    role_ids: Vec<Uuid>,
    branch_ids: Vec<Uuid>,
    default_branch_id: Option<Uuid>,
) -> laravel::Result<()> {
    let now = laravel::now();
    let effective_default = default_branch_id.or_else(|| branch_ids.first().copied());
    if effective_default.is_some_and(|id| !branch_ids.contains(&id)) {
        return Err(laravel::abort(422));
    }

    db::transaction(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE id = {target_user_id} AND company_id = {company_id} AND deleted_at IS NULL FOR UPDATE")
            .scalar::<Uuid>().await?.ok_or_else(|| laravel::abort(404))?;
        if !role_ids.is_empty() {
            let count = db::query!(tx, "SELECT COUNT(*)::bigint FROM roles WHERE company_id = {company_id} AND id IN ({...role_ids})")
                .scalar::<i64>().await?.unwrap_or_default();
            if usize::try_from(count).ok() != Some(role_ids.len()) {
                return Err(laravel::abort(422));
            }
        }
        if !branch_ids.is_empty() {
            let count = db::query!(tx, "SELECT COUNT(*)::bigint FROM branches WHERE company_id = {company_id} AND id IN ({...branch_ids}) AND is_active AND deleted_at IS NULL")
                .scalar::<i64>().await?.unwrap_or_default();
            if usize::try_from(count).ok() != Some(branch_ids.len()) {
                return Err(laravel::abort(422));
            }
        }
        db::query!(tx, "DELETE FROM user_roles WHERE user_id = {target_user_id}")
            .update()
            .await?;
        for rid in role_ids {
            create!(UserRole {
                user_id: target_user_id,
                role_id: rid,
                created_at: now.clone(),
            })
            .await?;
        }

        db::query!(tx, "DELETE FROM user_branches WHERE user_id = {target_user_id}")
            .update()
            .await?;
        for bid in &branch_ids {
            let is_def = effective_default == Some(*bid);
            create!(UserBranch {
                user_id: target_user_id,
                branch_id: *bid,
                is_default: is_def,
                created_at: now.clone(),
            })
            .await?;
        }

        db::query!(
            tx,
            "UPDATE users SET default_branch_id = {effective_default}, updated_at = {now} WHERE id = {target_user_id}"
        )
        .update()
        .await?;

        Ok(())
    })
    .await
}

pub async fn list_doctor_schedules_data(branch_id: Option<Uuid>) -> laravel::Result<SchedulesPageData> {
    let (sched_rows, duty_rows, branch_rows, doctor_rows) = tokio::join!(
        async {
            db::query!(
                "SELECT ds.id::text AS id, ds.branch_id::text AS branch_id,
                        COALESCE(b.name, '-') AS branch_name,
                        ds.doctor_id::text AS doctor_id,
                        COALESCE(u.name, '-') AS doctor_name,
                        ds.poli_name, ds.day_of_week, ds.start_time, ds.end_time, ds.is_active
                 FROM doctor_schedules ds
                 LEFT JOIN branches b ON b.id = ds.branch_id
                 LEFT JOIN users u ON u.id = ds.doctor_id
                 WHERE ({branch_id}::uuid IS NULL OR ds.branch_id = {branch_id})
                 ORDER BY ds.day_of_week ASC, ds.start_time ASC, u.name ASC
                 LIMIT 100"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT dd.id::text AS id,
                        COALESCE(b.name, '-') AS branch_name,
                        COALESCE(u.name, '-') AS doctor_name,
                        dd.poli_name, dd.duty_date::text AS duty_date,
                        dd.session_type, dd.status
                 FROM doctor_duty_sessions dd
                 LEFT JOIN branches b ON b.id = dd.branch_id
                 LEFT JOIN users u ON u.id = dd.doctor_id
                 WHERE ({branch_id}::uuid IS NULL OR dd.branch_id = {branch_id})
                 ORDER BY dd.duty_date DESC, dd.created_at DESC
                 LIMIT 60"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT id::text AS id, name, code AS extra
                 FROM branches WHERE is_active = TRUE AND deleted_at IS NULL ORDER BY code ASC, name ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT DISTINCT u.id::text AS id, u.name, NULL::text AS extra
                 FROM users u
                 LEFT JOIN user_roles ur ON ur.user_id = u.id
                 LEFT JOIN roles r ON r.id = ur.role_id
                 WHERE u.is_active = TRUE AND u.deleted_at IS NULL
                   AND (r.code = 'dokter' OR u.username ILIKE '%dokter%' OR u.name ILIKE 'dr.%')
                 ORDER BY u.name ASC
                 LIMIT 50"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let schedules = sched_rows
        .into_iter()
        .map(|r| DoctorScheduleRow {
            id: r.try_get("id").unwrap_or_default(),
            branch_id: r.try_get("branch_id").unwrap_or_default(),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            doctor_id: r.try_get("doctor_id").unwrap_or_default(),
            doctor_name: r.try_get("doctor_name").unwrap_or_else(|_| "-".to_string()),
            poli_name: r.try_get("poli_name").unwrap_or_default(),
            day_of_week: r.try_get("day_of_week").unwrap_or(1),
            start_time: r.try_get("start_time").unwrap_or_default(),
            end_time: r.try_get("end_time").unwrap_or_default(),
            is_active: r.try_get("is_active").unwrap_or(true),
        })
        .collect();

    let duty_sessions = duty_rows
        .into_iter()
        .map(|r| DutySessionRow {
            id: r.try_get("id").unwrap_or_default(),
            branch_name: r.try_get("branch_name").unwrap_or_else(|_| "-".to_string()),
            doctor_name: r.try_get("doctor_name").unwrap_or_else(|_| "-".to_string()),
            poli_name: r.try_get("poli_name").unwrap_or_default(),
            duty_date: r.try_get("duty_date").unwrap_or_default(),
            session_type: r.try_get("session_type").unwrap_or_default(),
            status: r.try_get("status").unwrap_or_default(),
        })
        .collect();

    macro_rules! map_opts {
        ($rows:expr) => {
            $rows
                .into_iter()
                .map(|r| HrOption {
                    id: r.try_get("id").unwrap_or_default(),
                    name: r.try_get("name").unwrap_or_default(),
                    extra: r.try_get::<Option<String>>("extra").ok().flatten(),
                })
                .collect()
        };
    }

    Ok(SchedulesPageData {
        schedules,
        duty_sessions,
        branches: map_opts!(branch_rows),
        doctors: map_opts!(doctor_rows),
    })
}

fn parse_hhmm(raw: &str) -> Option<i32> {
    let trimmed = raw.trim();
    let (h_str, m_str) = trimmed.split_once(':')?;
    if h_str.len() != 2 || m_str.len() != 2 {
        return None;
    }
    let h: i32 = h_str.parse().ok()?;
    let m: i32 = m_str.parse().ok()?;
    if !(0..=23).contains(&h) || !(0..=59).contains(&m) {
        return None;
    }
    Some(h * 60 + m)
}

pub async fn create_doctor_schedule(
    branch_id: Uuid,
    doctor_id: Uuid,
    poli_name: String,
    day_of_week: i32,
    start_time: String,
    end_time: String,
) -> laravel::Result<Uuid> {
    let clean_poli = poli_name.trim().to_string();
    let (Some(start_min), Some(end_min)) = (parse_hhmm(&start_time), parse_hhmm(&end_time)) else {
        return Err(laravel::abort_with(422, "Format jam harus HH:MM (00:00 - 23:59)."));
    };
    if clean_poli.is_empty() || !(1..=7).contains(&day_of_week) || end_min <= start_min {
        return Err(laravel::abort_with(
            422,
            "Jam selesai harus lebih besar dari jam mulai dan hari harus 1–7.",
        ));
    }

    let clean_start = start_time.trim().to_string();
    let clean_end = end_time.trim().to_string();
    let overlap: bool = db::query!(
        "SELECT EXISTS(
            SELECT 1 FROM doctor_schedules
            WHERE branch_id = {branch_id}
              AND doctor_id = {doctor_id}
              AND day_of_week = {day_of_week}
              AND is_active = TRUE
              AND start_time < {clean_end}
              AND end_time > {clean_start}
        )"
    )
    .scalar()
    .await?
    .unwrap_or(false);
    if overlap {
        return Err(laravel::abort_with(422, "Jadwal dokter bentrok dengan jadwal aktif lain."));
    }

    let id = laravel::str::uuid7();
    let now = laravel::now();
    db::query!(
        "INSERT INTO doctor_schedules (id, branch_id, doctor_id, poli_name, day_of_week, start_time, end_time, is_active, created_at, updated_at)
         VALUES ({id}, {branch_id}, {doctor_id}, {clean_poli}, {day_of_week}, {clean_start}, {clean_end}, TRUE, {now}, {now})"
    )
    .update()
    .await?;

    Ok(id)
}

pub async fn toggle_doctor_schedule(schedule_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    let updated = db::query!(
        "UPDATE doctor_schedules SET is_active = NOT is_active, updated_at = {now} WHERE id = {schedule_id}"
    )
    .update()
    .await?;

    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn delete_doctor_schedule(schedule_id: Uuid) -> laravel::Result<()> {
    let deleted = db::query!("DELETE FROM doctor_schedules WHERE id = {schedule_id}")
        .update()
        .await?;

    if deleted == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BranchMasterRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: bool,
    pub warehouse_count: i64,
    pub employee_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRow {
    pub id: String,
    pub code: String,
    pub module: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RolePermissionPair {
    pub role_id: String,
    pub permission_id: String,
}

pub struct PermissionsMatrixData {
    pub roles: Vec<RoleSummaryRow>,
    pub permissions: Vec<PermissionRow>,
    pub assigned: Vec<RolePermissionPair>,
}

pub async fn list_branches_master_data() -> laravel::Result<Vec<BranchMasterRow>> {
    let rows = db::query!(
        "SELECT b.id::text AS id, b.code, b.name, b.phone, b.address, b.is_active,
                (SELECT COUNT(*)::bigint FROM warehouses w WHERE w.branch_id = b.id AND w.deleted_at IS NULL) AS warehouse_count,
                (SELECT COUNT(*)::bigint FROM employees e WHERE e.branch_id = b.id AND e.deleted_at IS NULL) AS employee_count
         FROM branches b
         WHERE b.deleted_at IS NULL
         ORDER BY b.code ASC, b.name ASC"
    )
    .select()
    .await
    .unwrap_or_default();

    Ok(rows
        .into_iter()
        .map(|r| BranchMasterRow {
            id: r.try_get("id").unwrap_or_default(),
            code: r.try_get("code").unwrap_or_default(),
            name: r.try_get("name").unwrap_or_default(),
            phone: r.try_get::<Option<String>>("phone").ok().flatten(),
            address: r.try_get::<Option<String>>("address").ok().flatten(),
            is_active: r.try_get("is_active").unwrap_or(true),
            warehouse_count: r.try_get("warehouse_count").unwrap_or(0),
            employee_count: r.try_get("employee_count").unwrap_or(0),
        })
        .collect())
}

pub async fn create_branch_master(
    company_id: Uuid,
    code: String,
    name: String,
    phone: Option<String>,
    address: Option<String>,
) -> laravel::Result<Uuid> {
    let clean_code = code.trim().to_uppercase();
    let clean_name = name.trim().to_string();
    if clean_code.is_empty() || clean_name.is_empty() {
        return Err(laravel::abort_with(422, "Kode dan nama cabang wajib diisi."));
    }

    let duplicate_branch = db::query!(
        "SELECT id::text AS id
         FROM branches
         WHERE company_id = {company_id}
           AND UPPER(code) = {clean_code}
           AND deleted_at IS NULL
         LIMIT 1"
    )
    .select()
    .await?
    .into_iter()
    .next();
    if duplicate_branch.is_some() {
        return Err(laravel::abort_with(422, "Kode cabang sudah terdaftar."));
    }

    let id = laravel::str::uuid7();
    let now = laravel::now();
    let clean_phone = phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let clean_addr = address
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    db::query!(
        "INSERT INTO branches (id, company_id, code, name, phone, address, is_active, created_at, updated_at)
         VALUES ({id}, {company_id}, {clean_code}, {clean_name}, {clean_phone}, {clean_addr}, TRUE, {now}, {now})"
    )
    .update()
    .await?;

    Ok(id)
}

pub async fn toggle_branch_status(branch_id: Uuid) -> laravel::Result<()> {
    let now = laravel::now();
    let updated = db::query!(
        "UPDATE branches SET is_active = NOT is_active, updated_at = {now} WHERE id = {branch_id} AND deleted_at IS NULL"
    )
    .update()
    .await?;
    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

pub async fn list_role_permissions_matrix(company_id: Uuid) -> laravel::Result<PermissionsMatrixData> {
    let (roles_data, perm_rows, rp_rows) = tokio::join!(
        list_roles_and_users_data(company_id),
        async {
            db::query!(
                "SELECT id::text AS id, code, module, description
                 FROM permissions
                 ORDER BY module ASC, code ASC"
            )
            .select()
            .await
            .unwrap_or_default()
        },
        async {
            db::query!(
                "SELECT rp.role_id::text AS role_id, rp.permission_id::text AS permission_id
                 FROM role_permissions rp JOIN roles r ON r.id = rp.role_id WHERE r.company_id = {company_id}"
            )
            .select()
            .await
            .unwrap_or_default()
        },
    );

    let permissions = perm_rows
        .into_iter()
        .map(|r| PermissionRow {
            id: r.try_get("id").unwrap_or_default(),
            code: r.try_get("code").unwrap_or_default(),
            module: r.try_get("module").unwrap_or_default(),
            description: r.try_get::<Option<String>>("description").ok().flatten(),
        })
        .collect();

    let assigned = rp_rows
        .into_iter()
        .map(|r| RolePermissionPair {
            role_id: r.try_get("role_id").unwrap_or_default(),
            permission_id: r.try_get("permission_id").unwrap_or_default(),
        })
        .collect();

    Ok(PermissionsMatrixData {
        roles: roles_data?.roles,
        permissions,
        assigned,
    })
}

pub async fn toggle_role_permission(company_id: Uuid, role_id: Uuid, permission_id: Uuid) -> laravel::Result<()> {
    db::transaction(async |tx| {
        db::query!(
            tx,
            "SELECT id FROM roles WHERE id = {role_id} AND company_id = {company_id} FOR UPDATE"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

        let removed = db::query!(
            tx,
            "DELETE FROM role_permissions WHERE role_id = {role_id} AND permission_id = {permission_id} RETURNING id"
        )
        .delete_returning_as::<Uuid>()
        .await?;
        if removed.is_none() {
            let id = laravel::str::uuid7();
            db::query!(
                tx,
                "INSERT INTO role_permissions (id, role_id, permission_id) VALUES ({id}, {role_id}, {permission_id})"
            )
            .update()
            .await?;
        }
        Ok(())
    })
    .await
}

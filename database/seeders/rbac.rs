use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;

use crate::models::{Permission, Role, RolePermission};

pub const SYSTEM_ROLES: &[(&str, &str)] = &[
    ("owner", "Owner"),
    ("super_admin", "Super Admin"),
    ("admin_cabang", "Admin Cabang"),
    ("resepsionis", "Resepsionis / Front Liner"),
    ("dokter", "Dokter"),
    ("perawat", "Perawat"),
    ("beauty_therapist", "Beauty Therapist"),
    ("apoteker", "Apoteker"),
    ("kasir", "Kasir"),
    ("keuangan", "Keuangan"),
    ("akunting", "Akunting"),
    ("gudang_pusat", "Gudang Pusat"),
    ("gudang_cabang", "Gudang Cabang"),
    ("admin_gudang", "Admin Gudang"),
    ("hr", "HR"),
    ("admin_ecommerce", "Admin Ecommerce"),
    ("data_entry", "Data Entry"),
    ("operator", "Operator"),
    ("it_admin", "IT Admin"),
];

pub const CORE_PERMISSIONS: &[(&str, &str, &str)] = &[
    ("dashboard.view", "dashboard", "Lihat dashboard operasional"),
    ("patients.view", "patients", "Lihat daftar pasien"),
    ("patients.create", "patients", "Tambah pasien baru"),
    ("patients.update", "patients", "Ubah data pasien"),
    ("patients.delete", "patients", "Nonaktifkan pasien"),
    ("patients.export", "patients", "Export data pasien"),
    ("visits.view", "registrations", "Lihat pendaftaran dan antrean"),
    ("visits.create", "registrations", "Buat pendaftaran kunjungan"),
    ("visits.cancel", "registrations", "Batalkan kunjungan"),
    ("medical_records.view", "clinical", "Lihat rekam medis"),
    ("medical_records.create", "clinical", "Buat pemeriksaan medis"),
    ("medical_records.finalize", "clinical", "Finalisasi rekam medis"),
    ("medical_records.amend", "clinical", "Buat addendum rekam medis"),
    ("treatments.view", "treatments", "Lihat daftar tindakan"),
    ("treatments.order", "treatments", "Buat order tindakan"),
    ("treatments.execute", "treatments", "Catat pelaksanaan tindakan"),
    ("treatments.manage", "treatments", "Kelola master tindakan dan tarif"),
    ("prescriptions.create", "pharmacy", "Buat resep dokter"),
    ("prescriptions.verify", "pharmacy", "Verifikasi resep di apotek"),
    ("prescriptions.dispense", "pharmacy", "Serahkan barang apotek"),
    ("invoices.view", "cashier", "Lihat tagihan"),
    ("invoices.create", "cashier", "Buat tagihan"),
    ("payments.collect", "cashier", "Terima pembayaran kasir"),
    ("payments.refund", "cashier", "Ajukan refund pembayaran"),
    ("payments.approve", "cashier", "Setujui void/refund"),
    ("deposits.view", "finance", "Lihat saldo deposit"),
    ("deposits.manage", "finance", "Kelola top-up dan penggunaan deposit"),
    ("inventory.view", "inventory", "Lihat stok persediaan"),
    (
        "inventory.manage",
        "inventory",
        "Kelola master produk, pemasok, dan harga",
    ),
    ("inventory.transfer", "inventory", "Buat dan kirim mutasi stok"),
    ("inventory.receive", "inventory", "Terima mutasi/pembelian stok"),
    ("inventory.adjust", "inventory", "Ajukan opname/penyesuaian stok"),
    ("inventory.approve", "inventory", "Setujui opname/penyesuaian stok"),
    (
        "marketing.manage",
        "marketing",
        "Kelola event, promo, dan diskon anggota",
    ),
    ("ecommerce.manage", "ecommerce", "Kelola CMS, alokasi, dan order online"),
    ("finance.manage", "finance", "Catat pendapatan dan biaya operasional"),
    ("finance.approve", "finance", "Setujui atau tolak biaya operasional"),
    ("reports.view", "reports", "Lihat laporan"),
    ("reports.export", "reports", "Export laporan"),
    ("users.manage", "settings", "Kelola akun pengguna"),
    ("roles.manage", "settings", "Kelola role dan permission"),
    ("audit_logs.view", "settings", "Lihat log audit"),
];

const ROLE_MATRIX: &[(&str, &[&str])] = &[
    (
        "owner",
        &[
            "dashboard.view",
            "patients.view",
            "treatments.view",
            "invoices.view",
            "deposits.view",
            "inventory.view",
            "marketing.manage",
            "reports.view",
            "reports.export",
            "audit_logs.view",
        ],
    ),
    (
        "admin_cabang",
        &[
            "dashboard.view",
            "patients.view",
            "patients.create",
            "patients.update",
            "visits.view",
            "visits.create",
            "visits.cancel",
            "treatments.view",
            "invoices.view",
            "payments.approve",
            "deposits.view",
            "inventory.view",
            "marketing.manage",
            "reports.view",
        ],
    ),
    (
        "resepsionis",
        &[
            "dashboard.view",
            "patients.view",
            "patients.create",
            "patients.update",
            "visits.view",
            "visits.create",
            "visits.cancel",
            "treatments.view",
            "deposits.view",
        ],
    ),
    (
        "dokter",
        &[
            "dashboard.view",
            "patients.view",
            "visits.view",
            "medical_records.view",
            "medical_records.create",
            "medical_records.finalize",
            "medical_records.amend",
            "treatments.view",
            "treatments.order",
            "treatments.execute",
            "prescriptions.create",
        ],
    ),
    (
        "perawat",
        &[
            "dashboard.view",
            "patients.view",
            "visits.view",
            "treatments.view",
            "treatments.execute",
        ],
    ),
    (
        "beauty_therapist",
        &[
            "dashboard.view",
            "patients.view",
            "visits.view",
            "treatments.view",
            "treatments.execute",
        ],
    ),
    (
        "apoteker",
        &[
            "dashboard.view",
            "patients.view",
            "prescriptions.verify",
            "prescriptions.dispense",
            "invoices.view",
            "invoices.create",
            "inventory.view",
        ],
    ),
    (
        "kasir",
        &[
            "dashboard.view",
            "patients.view",
            "invoices.view",
            "invoices.create",
            "payments.collect",
            "payments.refund",
            "deposits.view",
            "deposits.manage",
        ],
    ),
    (
        "keuangan",
        &[
            "dashboard.view",
            "patients.view",
            "invoices.view",
            "payments.approve",
            "deposits.view",
            "deposits.manage",
            "finance.manage",
            "finance.approve",
            "reports.view",
            "reports.export",
        ],
    ),
    (
        "akunting",
        &[
            "dashboard.view",
            "invoices.view",
            "payments.approve",
            "deposits.view",
            "finance.manage",
            "finance.approve",
            "reports.view",
            "reports.export",
        ],
    ),
    (
        "gudang_pusat",
        &[
            "dashboard.view",
            "inventory.view",
            "inventory.manage",
            "inventory.transfer",
            "inventory.receive",
            "inventory.adjust",
        ],
    ),
    (
        "gudang_cabang",
        &[
            "dashboard.view",
            "inventory.view",
            "inventory.manage",
            "inventory.receive",
            "inventory.adjust",
        ],
    ),
    (
        "admin_gudang",
        &[
            "dashboard.view",
            "inventory.view",
            "inventory.manage",
            "inventory.adjust",
            "inventory.approve",
        ],
    ),
    (
        "hr",
        &["dashboard.view", "users.manage", "roles.manage", "reports.view"],
    ),
    (
        "admin_ecommerce",
        &["dashboard.view", "inventory.view", "ecommerce.manage", "reports.view"],
    ),
    ("it_admin", &["dashboard.view", "audit_logs.view"]),
];

pub async fn seed_rbac(company_id: Uuid) -> laravel::Result<()> {
    let mut perm_map: HashMap<&'static str, Uuid> = HashMap::with_capacity(CORE_PERMISSIONS.len());

    for (code, module, description) in CORE_PERMISSIONS {
        let perm = if let Some(existing) = Permission::query().filter(Permission::code.eq(*code)).first().await? {
            existing
        } else {
            create!(Permission {
                code: *code,
                module: *module,
                description: *description,
            })
            .await?
        };
        perm_map.insert(*code, perm.id);
    }

    let matrix_map: HashMap<&'static str, &'static [&'static str]> = ROLE_MATRIX.iter().copied().collect();

    // Roles without an explicit matrix row only receive `dashboard.view`; clear their other grants first
    // so a previously seeded (-update) run cannot leave stale access behind.
    for (code, _) in SYSTEM_ROLES {
        if *code == "super_admin" || matrix_map.contains_key(*code) {
            continue;
        }

        let Some(role) = Role::query()
            .filter(Role::company_id.eq(company_id) & Role::code.eq(*code))
            .first()
            .await?
        else {
            continue;
        };
        let role_id = role.id;

        db::query!(
            "DELETE FROM role_permissions rp
             USING permissions p
             WHERE rp.role_id = {role_id}
               AND p.id = rp.permission_id
               AND p.code <> 'dashboard.view'"
        )
        .update()
        .await?;
    }

    for (code, name) in SYSTEM_ROLES {
        let role = if let Some(existing) = Role::query()
            .filter(Role::company_id.eq(company_id) & Role::code.eq(*code))
            .first()
            .await?
        {
            existing
        } else {
            create!(Role {
                company_id,
                code: *code,
                name: *name,
                is_system: true,
            })
            .await?
        };

        let target_perms: Vec<Uuid> = if *code == "super_admin" {
            // Super Admin excludes clinical medical_records.* and treatment execution by default
            // (BR-25). Clinical work stays with clinical roles.
            perm_map
                .iter()
                .filter(|(perm_code, _)| {
                    !perm_code.starts_with("medical_records.") && *perm_code != &"treatments.execute"
                })
                .map(|(_, id)| *id)
                .collect()
        } else if let Some(codes) = matrix_map.get(*code) {
            codes.iter().filter_map(|c| perm_map.get(c).copied()).collect()
        } else {
            vec![*perm_map.get("dashboard.view").unwrap()]
        };

        for perm_id in target_perms {
            let exists = RolePermission::query()
                .filter(RolePermission::role_id.eq(role.id) & RolePermission::permission_id.eq(perm_id))
                .first()
                .await?
                .is_some();

            if !exists {
                create!(RolePermission {
                    role_id: role.id,
                    permission_id: perm_id,
                })
                .await?;
            }
        }
    }

    Ok(())
}

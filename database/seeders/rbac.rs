use std::collections::HashMap;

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
    ("inventory.transfer", "inventory", "Buat dan kirim mutasi stok"),
    ("inventory.receive", "inventory", "Terima mutasi/pembelian stok"),
    ("inventory.adjust", "inventory", "Ajukan opname/penyesuaian stok"),
    ("inventory.approve", "inventory", "Setujui opname/penyesuaian stok"),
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
            "reports.view",
            "reports.export",
        ],
    ),
    (
        "gudang_pusat",
        &[
            "dashboard.view",
            "inventory.view",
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
            "inventory.receive",
            "inventory.adjust",
        ],
    ),
    (
        "admin_gudang",
        &[
            "dashboard.view",
            "inventory.view",
            "inventory.adjust",
            "inventory.approve",
        ],
    ),
    ("hr", &["dashboard.view", "users.manage", "reports.view"]),
    ("admin_ecommerce", &["dashboard.view", "inventory.view", "reports.view"]),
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
            // Super Admin excludes clinical medical_records.* by default (BR-25).
            perm_map
                .iter()
                .filter(|(perm_code, _)| !perm_code.starts_with("medical_records."))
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

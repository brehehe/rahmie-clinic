use laravel::model::create;

use crate::models::{Branch, Company, Department, Position, Warehouse};

pub async fn seed_organization() -> laravel::Result<Company> {
    if let Some(existing) = Company::query().filter(Company::code.eq("RAHMIE")).first().await? {
        return Ok(existing);
    }

    let company = create!(Company {
        code: "RAHMIE",
        name: "Rahmie Clinic",
        address: "Jl. Raya Guranganyar No. 23 Cerme Gresik",
        phone: "0811300509",
        email: "info@rahmieclinic.co.id",
    })
    .await?;

    let cerme = create!(Branch {
        company_id: company.id,
        code: "01",
        name: "Cerme",
        office_type: "head_office",
        address: "Jl. Raya Guranganyar No. 23 Cerme Gresik",
        phone: "0811300509",
        email: "info@rahmieclinic.co.id",
    })
    .await?;

    let duduk = create!(Branch {
        company_id: company.id,
        code: "02",
        name: "Duduk Sampeyan",
        office_type: "branch_office",
        address: "Ruko D'Raya Regency R.1, Jl. Raya Duduk Sampeyan - Gresik",
        phone: "085102434763",
        email: "info@rahmieclinic.co.id",
    })
    .await?;

    let giri = create!(Branch {
        company_id: company.id,
        code: "03",
        name: "Giri-Kebomas",
        office_type: "branch_office",
        address: "Jl. Sunan Giri No. 26 Kebomas Gresik",
        phone: "085101364766",
        email: "info@rahmieclinic.co.id",
    })
    .await?;

    let warehouses = [
        (Some(cerme.id), "WH-CTR-01", "Gudang Utama - Cerme", "central"),
        (Some(cerme.id), "WH-APK-01", "Apotik - Cerme Gresik", "pharmacy"),
        (
            Some(duduk.id),
            "WH-APK-02",
            "Apotik - Duduk Sampeyan Gresik",
            "pharmacy",
        ),
        (Some(giri.id), "WH-APK-03", "Apotik - Giri", "pharmacy"),
    ];

    for (branch_id, code, name, warehouse_type) in warehouses {
        create!(Warehouse {
            company_id: company.id,
            branch_id,
            code,
            name,
            warehouse_type,
        })
        .await?;
    }

    let departments = [
        "Admin Management",
        "Akunting",
        "Apotik",
        "Dokter",
        "Ecommerce",
        "Gudang",
        "IT",
        "Keuangan",
        "Perawatan",
        "Resepsionis",
        "SDM",
        "UGD",
        "Umum",
    ];

    let positions_by_dept: &[(&str, &[&str])] = &[
        ("Admin Management", &["Owner", "Super Admin", "Admin Cabang", "Manager Operasional"]),
        ("Akunting", &["Staff Akunting", "Supervisor Akunting"]),
        ("Apotik", &["Apoteker Penanggung Jawab", "Apoteker Pendamping", "Asisten Apoteker"]),
        ("Dokter", &["Dokter Umum", "Dokter Estetika", "Dokter Spesialis"]),
        ("Ecommerce", &["Admin Ecommerce", "Customer Service Online"]),
        ("Gudang", &["Kepala Gudang", "Staff Gudang", "Admin Gudang"]),
        ("IT", &["IT Admin", "IT Support"]),
        ("Keuangan", &["Staff Keuangan", "Kasir", "Supervisor Keuangan"]),
        ("Perawatan", &["Perawat", "Beauty Therapist", "Head Therapist"]),
        ("Resepsionis", &["Resepsionis / Front Liner", "Koordinator Front Office"]),
        ("SDM", &["HRD", "Staff SDM"]),
        ("UGD", &["Dokter Jaga", "Perawat Jaga"]),
        ("Umum", &["Staff Umum", "Operator", "Data Entry"]),
    ];

    for dept_name in departments {
        let dept = create!(Department {
            company_id: company.id,
            name: dept_name,
        })
        .await?;

        if let Some((_, pos_names)) = positions_by_dept.iter().find(|(d, _)| *d == dept_name) {
            for pos_name in *pos_names {
                create!(Position {
                    company_id: company.id,
                    department_id: dept.id,
                    name: *pos_name,
                })
                .await?;
            }
        }
    }

    Ok(company)
}

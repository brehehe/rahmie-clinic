use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Uuid;

use crate::models::{Product, ProductCategory, ProductStock, Treatment, TreatmentCategory, Warehouse};

pub async fn seed_catalog(company_id: Uuid) -> laravel::Result<()> {
    let cat_defs = [
        ("Konsultasi", "Admin"),
        ("Facial", "Facial"),
        ("Laser", "Laser"),
        ("Skin Booster", "Injeksi"),
    ];

    let mut treat_cats = Vec::new();
    for (name, group) in cat_defs {
        let cat = if let Some(existing) = TreatmentCategory::query()
            .filter(TreatmentCategory::company_id.eq(company_id) & TreatmentCategory::name.eq(name))
            .first()
            .await?
        {
            existing
        } else {
            create!(TreatmentCategory {
                company_id,
                name,
                group_name: group,
            })
            .await?
        };
        treat_cats.push((name, cat.id));
    }

    let find_tcat = |target: &str| treat_cats.iter().find(|(n, _)| *n == target).map(|(_, id)| *id);

    let treatments = [
        (
            "TRT-ADM-01",
            "Konsultasi Dokter Kecantikan",
            "Konsultasi",
            30_000,
            15,
            true,
        ),
        ("TRT-FAC-01", "Facial Standart", "Facial", 100_000, 45, false),
        ("TRT-FAC-02", "Facial + Serum", "Facial", 150_000, 60, false),
        ("TRT-LSR-01", "Laser Glass Skin Face", "Laser", 500_000, 45, true),
        ("TRT-INJ-01", "Injeksi DNA Salmon", "Skin Booster", 1_500_000, 30, true),
    ];

    for (code, name, cat_name, price, mins, req_doc) in treatments {
        let exists = Treatment::query()
            .filter(Treatment::company_id.eq(company_id) & Treatment::code.eq(code))
            .first()
            .await?
            .is_some();

        if !exists {
            create!(Treatment {
                company_id,
                category_id: find_tcat(cat_name),
                code,
                name,
                service_type: "Jasa",
                base_price: Decimal::from(price),
                duration_minutes: mins,
                requires_doctor: req_doc,
            })
            .await?;
        }
    }

    let cream_cat = ProductCategory::query()
        .filter(ProductCategory::company_id.eq(company_id) & ProductCategory::prefix_code.eq("CR"))
        .first()
        .await?
        .map(|c| c.id);
    let serum_cat = ProductCategory::query()
        .filter(ProductCategory::company_id.eq(company_id) & ProductCategory::prefix_code.eq("SR"))
        .first()
        .await?
        .map(|c| c.id);
    let soap_cat = ProductCategory::query()
        .filter(ProductCategory::company_id.eq(company_id) & ProductCategory::prefix_code.eq("SB"))
        .first()
        .await?
        .map(|c| c.id);

    let products = [
        (
            "CR-0001",
            "Hydra Whitening Sunscreen",
            cream_cat,
            85_000,
            150_000,
            10,
            false,
        ),
        ("SR-0001", "Radiance Serum", serum_cat, 110_000, 185_000, 8, false),
        (
            "SB-0001",
            "Brightening Facial Wash",
            soap_cat,
            75_000,
            145_000,
            12,
            false,
        ),
    ];

    let cerme_pharmacy = Warehouse::query()
        .filter(Warehouse::company_id.eq(company_id) & Warehouse::code.eq("WH-APK-01"))
        .first()
        .await?;

    for (sku, name, cat_id, buy, sell, min_stock, req_rx) in products {
        let product = if let Some(existing) = Product::query()
            .filter(Product::company_id.eq(company_id) & Product::sku.eq(sku))
            .first()
            .await?
        {
            existing
        } else {
            create!(Product {
                company_id,
                category_id: cat_id,
                sku,
                name,
                unit: "PCS",
                purchase_price: Decimal::from(buy),
                sell_price: Decimal::from(sell),
                min_stock,
                requires_prescription: req_rx,
                track_expiry: true,
            })
            .await?
        };

        if let Some(ref wh) = cerme_pharmacy {
            let has_stock = ProductStock::query()
                .filter(ProductStock::warehouse_id.eq(wh.id) & ProductStock::product_id.eq(product.id))
                .first()
                .await?
                .is_some();

            if !has_stock {
                create!(ProductStock {
                    warehouse_id: wh.id,
                    product_id: product.id,
                    on_hand_qty: 25,
                    updated_at: laravel::now(),
                })
                .await?;
            }
        }
    }

    Ok(())
}

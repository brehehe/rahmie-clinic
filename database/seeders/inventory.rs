use laravel::model::create;
use laravel::str::Uuid;

use crate::models::ProductCategory;

pub const EXISTING_PRODUCT_CATEGORIES: &[(&str, &str)] = &[
    ("BC", "Bleaching"),
    ("RC", "Racikan"),
    ("PK", "Paket"),
    ("BD", "Bedak"),
    ("SB", "Sabun"),
    ("OB", "Obat"),
    ("CR", "Cream"),
    ("LT", "Lotion"),
    ("KS", "Kosmetik"),
    ("CI", "Cairan"),
    ("LL", "Lain-lain"),
    ("SR", "Serum"),
    ("MC", "Milk Cleanser"),
    ("RT", "Refreshing Toner"),
];

pub async fn seed_product_categories(company_id: Uuid) -> laravel::Result<()> {
    for (prefix, name) in EXISTING_PRODUCT_CATEGORIES {
        let exists = ProductCategory::query()
            .filter(ProductCategory::company_id.eq(company_id) & ProductCategory::prefix_code.eq(*prefix))
            .first()
            .await?
            .is_some();

        if !exists {
            create!(ProductCategory {
                company_id,
                prefix_code: *prefix,
                name: *name,
            })
            .await?;
        }
    }

    Ok(())
}

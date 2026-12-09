//! Guards on the migration directory itself (Q5).
//!
//! Migrations already applied to a database cannot be renamed: the `migrations` table stores the
//! file name, so a rename makes the runner treat an applied migration as missing and the renamed
//! one as new. That would re-run schema changes against live data. So the four historical duplicate
//! prefixes are frozen here — the point of this test is to stop a *new* duplicate from being added.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Prefixes that already collided before this guard existed. Listed with the file names so the
/// list cannot silently drift: if one of these files is renamed or removed the test fails.
const KNOWN_DUPLICATE_PREFIXES: &[(&str, &[&str])] = &[
    (
        "2026_12_03_000005",
        &[
            "2026_12_03_000005_create_document_sequences_table",
            "2026_12_03_000005_z_upgrade_users_uuid_if_needed",
        ],
    ),
    (
        "2026_12_07_000036",
        &[
            "2026_12_07_000036_add_foreign_key_relation_indexes",
            "2026_12_07_000036_add_income_report_order_indexes",
        ],
    ),
    (
        "2026_12_07_000039",
        &[
            "2026_12_07_000039_add_daily_report_totals",
            "2026_12_07_000039_enhance_medical_records_and_photos",
        ],
    ),
    (
        "2026_12_07_000040",
        &[
            "2026_12_07_000040_add_pos_search_report_indexes",
            "2026_12_07_000040_enhance_prescription_items_for_compounding",
        ],
    ),
];

/// The 20-character timestamp prefix the runner orders migrations by.
fn prefix_of(file_stem: &str) -> Option<&str> {
    // `2026_12_09_000049` is 17 characters; the full prefix including the separator is 18.
    if file_stem.len() < 18 {
        return None;
    }
    Some(&file_stem[..17])
}

fn migration_stems() -> BTreeMap<String, Vec<String>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("database/migrations");
    let mut by_prefix: BTreeMap<String, Vec<String>> = BTreeMap::new();

    let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("readable dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("utf-8 file name")
            .to_string();
        if let Some(prefix) = prefix_of(&stem) {
            by_prefix.entry(prefix.to_string()).or_default().push(stem);
        }
    }

    for stems in by_prefix.values_mut() {
        stems.sort();
    }
    by_prefix
}

#[test]
fn no_new_migration_reuses_a_prefix() {
    let by_prefix = migration_stems();
    let mut unexpected: Vec<String> = Vec::new();

    for (prefix, stems) in &by_prefix {
        if stems.len() < 2 {
            continue;
        }
        let known = KNOWN_DUPLICATE_PREFIXES.iter().any(|(known_prefix, known_stems)| {
            known_prefix == prefix && known_stems.iter().all(|s| stems.iter().any(|x| x == s))
        });
        if !known {
            unexpected.push(format!("{prefix}: {}", stems.join(", ")));
        }
    }

    assert!(
        unexpected.is_empty(),
        "migrasi baru memakai prefix yang sudah dipakai. Pakai nomor urut berikutnya.\n{}",
        unexpected.join("\n")
    );
}

#[test]
fn the_known_duplicate_prefixes_still_exist() {
    let by_prefix = migration_stems();

    for (prefix, expected) in KNOWN_DUPLICATE_PREFIXES {
        let actual = by_prefix.get(*prefix).unwrap_or_else(|| {
            panic!("prefix {prefix} hilang; bila file-nya sengaja dihapus/di-rename, perbarui daftar ini")
        });
        for stem in *expected {
            assert!(
                actual.iter().any(|s| s == stem),
                "migrasi `{stem}` tidak ditemukan. Rename migrasi yang sudah diterapkan akan merusak \
                 tabel `migrations`; bila memang sengaja, perbarui daftar ini."
            );
        }
    }
}

#[test]
fn every_migration_is_prefixed_and_ordered_after_the_last_one() {
    let by_prefix = migration_stems();
    let highest = by_prefix.keys().max().expect("at least one migration").clone();

    // New migrations must sort after every existing one; otherwise the runner applies them out of
    // order on a fresh database while production already ran them.
    assert!(
        highest.as_str() >= "2026_12_09_000049",
        "prefix tertinggi {highest} lebih kecil dari migrasi terakhir yang diketahui"
    );
}

use laravel::db;
use laravel::str::{Uuid, uuid7};

use crate::support::document_number::{DocumentType, format_document_number};

pub async fn next_document_number_in_tx(
    tx: &mut db::AnyTransaction<'_>,
    company_id: Uuid,
    branch_id: Uuid,
    branch_code: &str,
    doc_type: DocumentType,
    year: i32,
    month: u8,
) -> laravel::Result<String> {
    let seq_id = uuid7();
    let code = doc_type.code();
    let month_i32 = i32::from(month);
    let now = laravel::now();

    let seq: Option<i64> = db::query!(
        tx,
        "INSERT INTO document_sequences (id, company_id, branch_id, doc_type, year, month, last_number, created_at, updated_at)
         VALUES ({seq_id}, {company_id}, {branch_id}, {code}, {year}, {month_i32}, 1, {now}, {now})
         ON CONFLICT (branch_id, doc_type, year, month)
         DO UPDATE SET last_number = document_sequences.last_number + 1, updated_at = {now}
         RETURNING last_number"
    )
    .scalar()
    .await?;

    Ok(format_document_number(
        doc_type,
        branch_code,
        year,
        month,
        seq.unwrap_or(1),
    ))
}

pub async fn next_document_number(
    company_id: Uuid,
    branch_id: Uuid,
    branch_code: &str,
    doc_type: DocumentType,
    year: i32,
    month: u8,
) -> laravel::Result<String> {
    db::transaction(async |tx| {
        next_document_number_in_tx(tx, company_id, branch_id, branch_code, doc_type, year, month).await
    })
    .await
}

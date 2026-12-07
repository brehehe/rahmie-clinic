use app::support::document_number::{DocumentType, format_document_number, format_patient_code, roman_month};

#[test]
fn formats_patient_code_and_transactional_document_numbers() {
    assert_eq!(format_patient_code("01", 2390), "PL-01002390");
    assert_eq!(
        format_document_number(DocumentType::PharmacyBill, "01", 2026, 12, 19643),
        "19643/01/APK/XII/2026"
    );
    assert_eq!(
        format_document_number(DocumentType::Prescription, "01", 2026, 12, 2722),
        "02722/01/RES/XII/2026"
    );
    assert_eq!(
        format_document_number(DocumentType::DepositReceipt, "01", 2022, 5, 143),
        "00143/01/BKM/V/2022"
    );
    assert_eq!(
        format_document_number(DocumentType::StockTransferOut, "01", 2026, 12, 732),
        "00732/01/BKB/XII/2026"
    );
    assert_eq!(
        format_document_number(DocumentType::GoodsReceipt, "01", 2026, 12, 300),
        "00300/01/BTB/XII/2026"
    );
    assert_eq!(
        format_document_number(DocumentType::StockAdjustment, "01", 2026, 11, 103),
        "00103/01/ADJ/XI/2026"
    );
    assert_eq!(
        format_document_number(DocumentType::StockOpname, "01", 2026, 10, 53),
        "00053/01/STO/X/2026"
    );
    assert_eq!(roman_month(1), "I");
    assert_eq!(roman_month(12), "XII");
}

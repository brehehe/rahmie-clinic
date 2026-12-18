#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentType {
    PatientCode,
    PurchaseOrder,
    PharmacyBill,
    Prescription,
    DepositReceipt,
    StockTransferOut,
    GoodsReceipt,
    StockAdjustment,
    StockOpname,
    Invoice,
    Visit,
    Payment,
    TreatmentOrder,
}

impl DocumentType {
    pub const fn code(self) -> &'static str {
        match self {
            Self::PatientCode => "PL",
            Self::PurchaseOrder => "PO",
            Self::PharmacyBill => "APK",
            Self::Prescription => "RES",
            Self::DepositReceipt => "BKM",
            Self::StockTransferOut => "BKB",
            Self::GoodsReceipt => "BTB",
            Self::StockAdjustment => "ADJ",
            Self::StockOpname => "STO",
            Self::Invoice => "INV",
            Self::Visit => "VST",
            Self::Payment => "PAY",
            Self::TreatmentOrder => "TRT",
        }
    }
}

pub const fn roman_month(month: u8) -> &'static str {
    match month {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        6 => "VI",
        7 => "VII",
        8 => "VIII",
        9 => "IX",
        10 => "X",
        11 => "XI",
        12 => "XII",
        _ => "?",
    }
}

pub fn format_patient_code(branch_code: &str, sequence: i64) -> String {
    format!("PL-{branch_code}{sequence:06}")
}

pub fn format_document_number(
    doc_type: DocumentType,
    branch_code: &str,
    year: i32,
    month: u8,
    sequence: i64,
) -> String {
    match doc_type {
        DocumentType::PatientCode => return format_patient_code(branch_code, sequence),
        DocumentType::Visit | DocumentType::Payment | DocumentType::TreatmentOrder => {
            return format!("{}-{branch_code}-{sequence:05}", doc_type.code());
        }
        _ => {}
    }

    let code = doc_type.code();
    let roman = roman_month(month);

    format!("{sequence:05}/{branch_code}/{code}/{roman}/{year}")
}

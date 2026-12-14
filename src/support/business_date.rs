use laravel::time::civil::Date;

/// Business date for the clinic. The clinic operates on Asia/Jakarta dates regardless of the
/// database session timezone, so queue numbers and document periods stay stable.
pub fn clinic_date_now() -> Date {
    clinic_date(laravel::now().timestamp())
}

pub fn clinic_date(timestamp: laravel::time::Timestamp) -> Date {
    timestamp
        .in_tz("Asia/Jakarta")
        .expect("Asia/Jakarta timezone is bundled")
        .date()
}

/// Period used to allocate document sequence numbers.
pub fn document_period(date: Date) -> (i32, u8) {
    (i32::from(date.year()), date.month() as u8)
}

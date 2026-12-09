use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;

/// Business date for the clinic. The clinic operates on Asia/Jakarta dates regardless of the
/// database session timezone, so queue numbers and document periods stay stable.
pub fn clinic_date_now() -> Date {
    let jakarta = TimeZone::get("Asia/Jakarta").expect("Asia/Jakarta timezone is bundled");
    let zoned = laravel::now().with_time_zone(jakarta);
    Date::new(zoned.year(), zoned.month(), zoned.day()).unwrap_or_else(|_| Date::constant(2026, 12, 9))
}

/// Period used to allocate document sequence numbers.
pub fn document_period(date: Date) -> (i32, u8) {
    (i32::from(date.year()), date.month() as u8)
}

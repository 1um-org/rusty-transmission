//! HTTP `Date` header formatting.

use http::HeaderValue;
use tr_codec::tzif::LocalZone;

pub(super) fn http_date(now: i64) -> HeaderValue {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let date = LocalZone::utc().local_parts(now.clamp(-11_644_473_600, 253_402_300_799));
    let day = DAYS
        .get(usize::from(date.weekday))
        .copied()
        .unwrap_or("Thu");
    let month = MONTHS
        .get(usize::from(date.month.saturating_sub(1)))
        .copied()
        .unwrap_or("Jan");
    format!(
        "{day}, {:02} {month} {:04} {:02}:{:02}:{:02} GMT",
        date.day, date.year, date.hour, date.minute, date.second
    )
    .parse()
    .unwrap_or_else(|_| HeaderValue::from_static("Thu, 01 Jan 1970 00:00:00 GMT"))
}

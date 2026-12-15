use time::macros::format_description;
use time::{Date, OffsetDateTime};

const DATE: &[time::format_description::BorrowedFormatItem<'_>] =
    format_description!("[year]-[month]-[day]");
const DISPLAY: &[time::format_description::BorrowedFormatItem<'_>] =
    format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
const MEDIUM: &[time::format_description::BorrowedFormatItem<'_>] =
    format_description!("[month repr:short] [day padding:none], [year]");
const SHORT: &[time::format_description::BorrowedFormatItem<'_>] =
    format_description!("[month repr:short] [day padding:none]");

pub fn rfc3339(value: OffsetDateTime) -> String {
    value
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap()
}

pub fn display(value: OffsetDateTime) -> String {
    value.format(DISPLAY).unwrap()
}

pub fn medium(value: OffsetDateTime) -> String {
    value.date().format(MEDIUM).unwrap()
}

pub fn short(value: OffsetDateTime) -> String {
    value.date().format(SHORT).unwrap()
}

pub fn medium_iso(iso: &str) -> String {
    iso.get(..10)
        .and_then(|prefix| Date::parse(prefix, DATE).ok())
        .map(|date| date.format(MEDIUM).unwrap())
        .unwrap_or_else(|| iso.to_owned())
}

pub mod option {
    use serde::de::Error;
    use serde::{Deserialize, Deserializer};
    use time::format_description::well_known::Rfc3339;
    use time::{Date, OffsetDateTime, Time};

    use super::DATE;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<OffsetDateTime>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let Some(value) = Option::<String>::deserialize(deserializer)? else {
            return Ok(None);
        };
        if let Ok(value) = OffsetDateTime::parse(&value, &Rfc3339) {
            return Ok(Some(value));
        }

        Date::parse(&value, DATE)
            .map(|date| date.with_time(Time::MIDNIGHT).assume_utc())
            .map(Some)
            .map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::{medium, medium_iso, short};

    #[test]
    fn formats_english_dates_without_leading_zero_days() {
        assert_eq!(medium(datetime!(2026-12-02 08:30 UTC)), "Dec 2, 2026");
        assert_eq!(medium(datetime!(2026-12-10 08:30 UTC)), "Dec 10, 2026");
        assert_eq!(short(datetime!(2026-12-02 08:30 UTC)), "Dec 2");
        assert_eq!(short(datetime!(2026-12-10 08:30 UTC)), "Dec 10");
        assert_eq!(medium_iso("2026-08-05T14:20:00Z"), "Aug 5, 2026");
    }
}

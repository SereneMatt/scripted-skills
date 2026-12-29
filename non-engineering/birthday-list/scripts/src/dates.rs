use chrono::{Datelike, NaiveDate};

pub fn dob(raw: &str) -> Option<NaiveDate> {
    let parts: Vec<_> = raw.trim().split(['/', '.', '-']).collect();
    if parts.len() != 3
        || parts[2].len() != 4
        || parts
            .iter()
            .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    NaiveDate::from_ymd_opt(
        parts[2].parse().ok()?,
        parts[1].parse().ok()?,
        parts[0].parse().ok()?,
    )
}

pub fn age(born: NaiveDate, today: NaiveDate) -> i32 {
    today.year()
        - born.year()
        - i32::from((today.month(), today.day()) < (born.month(), born.day()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_and_ages() {
        assert!(dob("31/02/2010").is_none());
        assert!(dob("1/2/10").is_none());
        assert!(dob("1/2/2010 junk").is_none());
        assert!(dob("29.02.2012").is_some());
        assert_eq!(
            age(dob("26-09-2010").unwrap(), dob("25/09/2026").unwrap()),
            15
        );
        assert_eq!(
            age(dob("25/09/2010").unwrap(), dob("25/09/2026").unwrap()),
            16
        );
    }
}

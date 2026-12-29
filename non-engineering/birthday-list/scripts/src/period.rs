use chrono::{Datelike, NaiveDate};

pub struct Request {
    pub month: Option<u32>,
    pub year: Option<i32>,
    pub as_of: Option<NaiveDate>,
    pub all: bool,
}

pub struct Period {
    pub today: NaiveDate,
    pub month: u32,
    pub year: i32,
    pub age_on: NaiveDate,
}

pub fn resolve(now: NaiveDate, request: &Request) -> Period {
    let today = request.as_of.unwrap_or(now);
    let month = request.month.unwrap_or(today.month() % 12 + 1);
    let year = request
        .year
        .unwrap_or(today.year() + i32::from(month < today.month()));
    let age_on = if request.as_of.is_some() || request.all {
        today
    } else {
        NaiveDate::from_ymd_opt(year, month, 1)
            .expect("clap bounds month to 1-12 and year to 1-9999")
    };
    Period {
        today,
        month,
        year,
        age_on,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn request() -> Request {
        Request {
            month: None,
            year: None,
            as_of: None,
            all: false,
        }
    }

    #[test]
    fn defaults_to_next_month_across_the_year_end() {
        let period = resolve(date(2026, 12, 29), &request());
        assert_eq!((period.month, period.year), (1, 2027));
    }

    #[test]
    fn an_earlier_month_rolls_to_next_year() {
        for month in [1, 11] {
            let period = resolve(
                date(2026, 12, 29),
                &Request {
                    month: Some(month),
                    ..request()
                },
            );
            assert_eq!((period.month, period.year), (month, 2027));
        }
    }

    #[test]
    fn an_explicit_year_wins() {
        let period = resolve(
            date(2026, 12, 29),
            &Request {
                month: Some(11),
                year: Some(2026),
                ..request()
            },
        );
        assert_eq!((period.month, period.year), (11, 2026));
        let period = resolve(
            date(2026, 12, 29),
            &Request {
                year: Some(2030),
                ..request()
            },
        );
        assert_eq!((period.month, period.year), (1, 2030));
    }

    #[test]
    fn ages_are_measured_on_the_first_of_the_month() {
        let period = resolve(date(2026, 12, 29), &request());
        assert_eq!(period.age_on, date(2027, 1, 1));
        assert_eq!(period.today, date(2026, 12, 29));
    }

    #[test]
    fn as_of_sets_the_age_date() {
        let period = resolve(
            date(2026, 12, 29),
            &Request {
                as_of: Some(date(2026, 9, 25)),
                ..request()
            },
        );
        assert_eq!((period.month, period.year), (10, 2026));
        assert_eq!(period.age_on, date(2026, 9, 25));
    }

    #[test]
    fn all_measures_ages_from_today() {
        let period = resolve(
            date(2026, 12, 29),
            &Request {
                all: true,
                ..request()
            },
        );
        assert_eq!(period.age_on, date(2026, 12, 29));
    }
}

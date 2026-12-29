use crate::Result;

pub struct Table {
    pub headers: Vec<String>,
    pub records: Vec<Vec<String>>,
}

pub struct Columns {
    pub dob: Option<usize>,
    pub addr: Option<usize>,
    pub zip: Option<usize>,
    pub city: Option<usize>,
    pub dept: Option<usize>,
}

fn col(headers: &[String], names: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|h| names.contains(&h.trim().to_lowercase().as_str()))
}

impl Table {
    pub fn parse(text: &str) -> Result<Self> {
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .from_reader(text.as_bytes());
        let mut records = Vec::new();
        for record in reader.records() {
            let r = record?;
            if r.iter().any(|v| !v.trim().is_empty()) {
                records.push(r.iter().map(String::from).collect::<Vec<_>>());
            }
        }
        if records.is_empty() {
            return Err("No data found".into());
        }
        let headers = records.remove(0);
        Ok(Self { headers, records })
    }

    pub fn columns(&self) -> Columns {
        let h = &self.headers;
        Columns {
            dob: col(h, &["date of birth", "dob", "birthday", "day of birth"]),
            addr: col(h, &["full mailing address", "address", "mailing address"]),
            zip: col(
                h,
                &["zip code / plz", "zip", "plz", "postal code", "zip code"],
            ),
            city: col(h, &["city", "town"]),
            dept: col(h, &["department", "departments"]),
        }
    }
}

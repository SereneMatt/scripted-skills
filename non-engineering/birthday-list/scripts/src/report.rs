use crate::{
    Result,
    address::AddressRules,
    dates::{age, dob},
    table::{Columns, Table},
};
use chrono::{Datelike, NaiveDate};
use std::collections::BTreeMap;

pub struct Options {
    pub all: bool,
    pub month: u32,
    pub today: NaiveDate,
    pub age_on: NaiveDate,
    pub sort: bool,
    pub address: Option<AddressSteps>,
}

pub struct AddressSteps {
    pub column: usize,
    pub check: bool,
    pub split: bool,
    pub skip_invalid: bool,
}

pub struct Report {
    pub csv: Vec<u8>,
    pub contacts: usize,
    pub skipped: usize,
    pub invalid: usize,
    pub summary: BTreeMap<String, usize>,
}

type Row = (Vec<String>, Option<NaiveDate>);

fn select(
    records: Vec<Vec<String>>,
    width: usize,
    cols: &Columns,
    opts: &Options,
) -> Result<(Vec<Row>, usize)> {
    let mut rows = Vec::new();
    let mut invalid = 0;
    for (idx, mut r) in records.into_iter().enumerate() {
        if r.len() > width {
            return Err(format!("Data record {} has more fields than the header", idx + 1).into());
        }
        r.resize(width, String::new());
        let born = cols
            .dob
            .and_then(|i| dob(&r[i]))
            .filter(|d| *d <= opts.today.min(opts.age_on));
        if cols.dob.is_some() && born.is_none() {
            invalid += 1;
        }
        if opts.all || born.is_some_and(|d| d.month() == opts.month) {
            rows.push((r, born));
        }
    }
    if opts.sort {
        rows.sort_by_key(|(_, d)| {
            d.map(|d| (d.day(), d.month(), d.year()))
                .unwrap_or((99, 99, 9999))
        });
    }
    Ok((rows, invalid))
}

fn extend_headers(headers: &mut Vec<String>, cols: &Columns, opts: &Options) {
    if let Some(steps) = &opts.address {
        if steps.split {
            headers[steps.column] = "Address".into();
        }
        if steps.check && !steps.skip_invalid {
            headers.push("Notes".into());
        }
    }
    if cols.dept.is_some() {
        headers.push("Team".into());
    }
    if cols.dob.is_some() {
        headers.push("Generation".into());
    }
}

pub fn build(table: Table, cols: &Columns, opts: &Options) -> Result<Report> {
    let Table {
        mut headers,
        records,
    } = table;
    let width = headers.len();
    let (rows, invalid) = select(records, width, cols, opts)?;
    extend_headers(&mut headers, cols, opts);
    let rules = AddressRules::new();
    let mut summary = BTreeMap::<String, usize>::new();
    let mut writer = csv::Writer::from_writer(Vec::new());
    headers.rotate_left(width);
    writer.write_record(&headers)?;
    let mut contacts = 0;
    let mut skipped = 0;
    for (mut row, born) in rows {
        let team = cols.dept.map(|i| {
            if row[i].trim().is_empty() {
                "No"
            } else {
                "Yes"
            }
        });
        if let Some(steps) = &opts.address {
            let i = steps.column;
            let (address, notes) = rules.process(
                &row[i],
                cols.zip.map(|i| row[i].as_str()).unwrap_or(""),
                cols.city.map(|i| row[i].as_str()).unwrap_or(""),
            );
            if steps.split {
                row[i] = address;
            }
            if steps.check {
                let has_issues = !notes.is_empty();
                if !steps.skip_invalid {
                    row.push(notes.join("; "));
                }
                for note in notes {
                    *summary
                        .entry(note.split(" (").next().unwrap().into())
                        .or_default() += 1;
                }
                if steps.skip_invalid && has_issues {
                    skipped += 1;
                    continue;
                }
            }
        }
        if let Some(team) = team {
            row.push(team.into());
        }
        if cols.dob.is_some() {
            row.push(
                match born {
                    Some(b) if age(b, opts.age_on) <= 15 => "Yes",
                    Some(_) => "No",
                    None => "Unknown",
                }
                .into(),
            );
        }
        row.rotate_left(width);
        writer.write_record(row)?;
        contacts += 1;
    }
    Ok(Report {
        csv: writer.into_inner()?,
        contacts,
        skipped,
        invalid,
        summary,
    })
}

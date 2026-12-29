mod address;
mod cli;
mod dates;
mod output;
mod period;
mod report;
mod source;
mod table;
mod workbook;

use chrono::Local;
use clap::Parser;
use cli::Args;
use std::{error::Error, fs, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn run(args: Args) -> Result<()> {
    let period::Period {
        today,
        month,
        year,
        age_on,
    } = period::resolve(
        Local::now().date_naive(),
        &period::Request {
            month: args.month,
            year: args.year,
            as_of: args.as_of,
            all: args.all,
        },
    );
    let output = args.output.unwrap_or_else(|| {
        PathBuf::from(if args.all {
            "contacts-processed.csv".into()
        } else {
            format!("birthdays-{year}-{month:02}.csv")
        })
    });
    if output.exists() && fs::canonicalize(&output).ok() == fs::canonicalize(&args.source).ok() {
        return Err("Output must differ from source".into());
    }
    let table = table::Table::parse(&source::load(&args.source)?)?;
    let cols = table.columns();
    if cols.dob.is_none() && !args.all {
        return Err("No Date of Birth column found".into());
    }
    if cols.addr.is_none() && args.skip_invalid {
        return Err("--skip-invalid needs an address column".into());
    }
    if cols.addr.is_none() && (!args.no_check || !args.no_split) {
        eprintln!("No address column: skipping address steps.");
    }
    let opts = report::Options {
        all: args.all,
        month,
        today,
        age_on,
        sort: !args.no_sort,
        address: cols
            .addr
            .filter(|_| !args.no_check || !args.no_split)
            .map(|column| report::AddressSteps {
                column,
                check: !args.no_check,
                split: !args.no_split,
                skip_invalid: args.skip_invalid,
            }),
    };
    let report = report::build(table, &cols, &opts)?;
    output::save(&output, report.csv, args.overwrite)?;
    println!("Wrote {} contacts to {}", report.contacts, output.display());
    if args.skip_invalid {
        let noun = if report.skipped == 1 {
            "contact"
        } else {
            "contacts"
        };
        eprintln!("Skipped {} {noun} with address issues", report.skipped);
    }
    eprintln!(
        "Invalid or future DOBs: {} ({})",
        report.invalid,
        if args.all {
            "retained with Unknown age classification"
        } else {
            "omitted"
        }
    );
    for (note, count) in report.summary {
        eprintln!("{count:>3}  {note}");
    }
    Ok(())
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

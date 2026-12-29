use chrono::NaiveDate;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Extract monthly birthdays and prepare mailing addresses")]
pub struct Args {
    /// Local UTF-8 CSV or Google Sheets share URL
    pub source: String,
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=12), conflicts_with = "all")]
    pub month: Option<u32>,
    #[arg(long, value_parser = clap::value_parser!(i32).range(1..=9999))]
    pub year: Option<i32>,
    #[arg(long)]
    pub all: bool,
    /// Output .csv or .xlsx (Excel includes colors and a legend)
    #[arg(long)]
    pub output: Option<PathBuf>,
    #[arg(long)]
    pub overwrite: bool,
    #[arg(long)]
    pub no_sort: bool,
    #[arg(long)]
    pub no_check: bool,
    #[arg(long)]
    pub no_split: bool,
    /// Leave out rows with address issues (the red rows)
    #[arg(long, conflicts_with = "no_check")]
    pub skip_invalid: bool,
    /// Stands in for today and measures ages on this date (default: ages on the 1st of the target month)
    #[arg(long)]
    pub as_of: Option<NaiveDate>,
}

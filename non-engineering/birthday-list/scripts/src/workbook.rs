use crate::Result;
use rust_xlsxwriter::{Format, Workbook};

pub fn colored_workbook(csv_bytes: &[u8]) -> Result<Vec<u8>> {
    let mut reader = csv::Reader::from_reader(csv_bytes);
    let headers = reader.headers()?.clone();
    let notes = headers.iter().position(|h| h == "Notes");
    let team = headers.iter().position(|h| h == "Team");
    let generation = headers.iter().position(|h| h == "Generation");
    let base = Format::new().set_text_wrap();
    let green = base.clone().set_background_color("#F3FAF0");
    let blue = base.clone().set_background_color("#EFF7FD");
    let red = base.clone().set_background_color("#FDEEEE");
    let heading = base.clone().set_bold().set_background_color("#F2F2F2");
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet().set_name("Birthdays")?;
    sheet.set_freeze_panes(1, 3)?;
    for (c, h) in headers.iter().enumerate() {
        sheet.write_string_with_format(0, c as u16, h, &heading)?;
        sheet.set_column_width(
            c as u16,
            match h {
                "Notes" | "Address" => 42,
                "Team" | "Generation" => 13,
                _ => 22,
            },
        )?;
    }
    let mut count = 0;
    for (r, record) in reader.records().enumerate() {
        let record = record?;
        let issue = notes.is_some_and(|i| !record[i].is_empty());
        let row = (r + 1) as u32;
        count = row;
        sheet.set_row_height(row, 48)?;
        let format = if issue {
            &red
        } else if generation.is_some_and(|i| &record[i] == "Yes") {
            &blue
        } else if team.is_some_and(|i| &record[i] == "Yes") {
            &green
        } else {
            &base
        };
        for (c, value) in record.iter().enumerate() {
            sheet.write_string_with_format(row, c as u16, value, format)?;
        }
    }
    sheet.autofilter(0, 0, count, (headers.len() - 1) as u16)?;
    let legend = workbook.add_worksheet().set_name("Legend")?;
    legend.set_column_width(0, 44)?;
    legend.set_column_width(1, 65)?;
    legend.write_string_with_format(0, 0, "Legend", &heading)?;
    let mut entries = vec![
        ("Team people", "Green row: department is filled in", &green),
        (
            "Next Generation (15 and younger)",
            "Blue row: age 0–15 on the reference date",
            &blue,
        ),
    ];
    if notes.is_some() {
        entries.push(("Invalid address", "Red row: address issues to review", &red));
    }
    for (i, (label, explanation, format)) in entries.iter().enumerate() {
        let row = i as u32 + 1;
        legend.write_string_with_format(row, 0, *label, format)?;
        legend.write_string(row, 1, *explanation)?;
    }
    let priority = if notes.is_some() {
        "Priority: Invalid address, then Generation, then Team"
    } else {
        "Priority: Generation, then Team"
    };
    let row = entries.len() as u32 + 2;
    legend.write_string(row, 0, "Overlapping categories")?;
    legend.write_string(row, 1, priority)?;
    workbook.save_to_buffer().map_err(Into::into)
}

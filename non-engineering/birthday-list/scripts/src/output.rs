use crate::{Result, workbook::colored_workbook};
use std::{fs::OpenOptions, io::Write, path::Path};

pub fn save(path: &Path, csv: Vec<u8>, overwrite: bool) -> Result<()> {
    let bytes = if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("xlsx"))
    {
        colored_workbook(&csv)?
    } else {
        csv
    };
    let mut options = OpenOptions::new();
    options.write(true);
    if overwrite {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    let mut file = options.open(path).map_err(|e| {
        format!(
            "Cannot write {}: {e} (existing files require --overwrite)",
            path.display()
        )
    })?;
    file.write_all(&bytes)?;
    Ok(())
}

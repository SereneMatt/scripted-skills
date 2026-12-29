use crate::Result;
use regex::Regex;
use std::{fs, process::Command};

fn export_url(source: &str) -> Result<String> {
    let re = Regex::new(r"^https://docs\.google\.com/spreadsheets/d/([A-Za-z0-9_-]+)(?:/|\?|#|$)")?;
    let caps = re
        .captures(source)
        .ok_or("Expected an https://docs.google.com/spreadsheets/d/... URL")?;
    let gid_re = Regex::new(r"[?#&]gid=(\d+)")?;
    let gid = gid_re
        .captures(source)
        .map(|c| format!("&gid={}", &c[1]))
        .unwrap_or_default();
    Ok(format!(
        "https://docs.google.com/spreadsheets/d/{}/export?format=csv{gid}",
        &caps[1]
    ))
}

pub fn load(source: &str) -> Result<String> {
    let text = if source.starts_with("http:") || source.starts_with("https:") {
        let output = Command::new("curl")
            .args([
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--max-time",
                "30",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                &export_url(source)?,
            ])
            .output()?;
        if !output.status.success() {
            return Err("Couldn't download sheet. Use a local CSV export for private sheets; also check network connectivity.".into());
        }
        String::from_utf8(output.stdout)?
    } else {
        fs::read_to_string(source)?
    };
    let text = text.trim_start_matches('\u{feff}').to_string();
    if text.trim_start().starts_with('<') {
        return Err(
            "Received HTML instead of CSV. Use a local CSV export for a private sheet.".into(),
        );
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sheets_links() {
        assert_eq!(
            export_url("https://docs.google.com/spreadsheets/d/abc/edit?usp=sharing").unwrap(),
            "https://docs.google.com/spreadsheets/d/abc/export?format=csv"
        );
        assert_eq!(
            export_url("https://docs.google.com/spreadsheets/d/abc-123/edit#gid=42").unwrap(),
            "https://docs.google.com/spreadsheets/d/abc-123/export?format=csv&gid=42"
        );
        assert!(export_url("https://evil.example/spreadsheets/d/abc").is_err());
    }
}

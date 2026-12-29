use std::{fs, path::PathBuf, process::Command};

fn contacts(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("birthday-skip-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("contacts.csv");
    fs::write(&source, "Name,DOB,Address,PLZ,City\nValid,03/09/2000,\"Hauptstraße 4, 01234 Dresden, Germany\",01234,Dresden\nRed,04/09/2000,\"Parkweg, Germany\",1234,Berlin\n").unwrap();
    source
}

fn run(source: &PathBuf, extra: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_birthday-list"))
        .arg(source)
        .args(["--month", "9", "--as-of", "2026-09-25", "--output"])
        .arg(source.with_file_name("out.csv"))
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn skip_invalid_leaves_out_rows_with_address_issues() {
    let source = contacts("drop");
    let result = run(&source, &["--skip-invalid"]);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "{stderr}");
    assert!(
        stderr.contains("Skipped 1 contact with address issues"),
        "{stderr}"
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("Wrote 1 contacts"));
    let mut reader = csv::Reader::from_path(source.with_file_name("out.csv")).unwrap();
    assert!(!reader.headers().unwrap().iter().any(|h| h == "Notes"));
    let name = reader
        .headers()
        .unwrap()
        .iter()
        .position(|h| h == "Name")
        .unwrap();
    let names: Vec<_> = reader
        .records()
        .map(|r| r.unwrap()[name].to_string())
        .collect();
    assert_eq!(names, ["Valid"]);
    fs::remove_dir_all(source.parent().unwrap()).unwrap();
}

#[test]
fn skip_invalid_is_refused_without_address_checks() {
    let source = contacts("conflict");
    let result = run(&source, &["--skip-invalid", "--no-check"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("cannot be used with '--no-check'"));
    assert!(!source.with_file_name("out.csv").exists());
    fs::remove_dir_all(source.parent().unwrap()).unwrap();
}

#[test]
fn skip_invalid_is_refused_without_an_address_column() {
    let source = contacts("no-address");
    fs::write(&source, "Name,DOB\nValid,03/09/2000\n").unwrap();
    let result = run(&source, &["--skip-invalid"]);
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr).contains("--skip-invalid needs an address column")
    );
    assert!(!source.with_file_name("out.csv").exists());
    fs::remove_dir_all(source.parent().unwrap()).unwrap();
}

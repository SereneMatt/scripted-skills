use std::{fs, process::Command};

#[test]
fn december_run_defaults_to_next_january() {
    let dir = std::env::temp_dir().join(format!("birthday-default-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("contacts.csv"), "Name,DOB\nJanuary,10/01/2011\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_birthday-list"))
        .current_dir(&dir)
        .args(["contacts.csv", "--as-of", "2026-12-29"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "{stderr}");
    let rows = csv::Reader::from_path(dir.join("birthdays-2027-01.csv"))
        .unwrap()
        .records()
        .count();
    assert_eq!(rows, 1);
    fs::remove_dir_all(&dir).unwrap();
}

# birthday-list

`birthday-list` ([`SKILL.md`](SKILL.md)) extracts birthdays from a local CSV or Google Sheets link using a Rust CLI. It defaults to the current month, sorts by birthday day, formats mailing addresses, flags issues.

```bash
# from this folder
cargo run --quiet --locked --manifest-path scripts/Cargo.toml -- contacts.csv
cargo run --quiet --locked --manifest-path scripts/Cargo.toml -- contacts.csv --month 10 --year 2026 --output birthdays-2026-10.csv
```

Requires Rust/Cargo; Sheets downloads also require curl. Private sheets can be exported to CSV locally. Run with `--help` for options.

To make the skill available in Codex, link this `birthday-list` folder into `~/.codex/skills/`. Then ask: “Use $birthday-list to pull next month's birthdays from contacts.csv.” This is an on-demand workflow, not a scheduled task.

Run validation (from this folder):

```bash
cargo test --locked --manifest-path scripts/Cargo.toml
```

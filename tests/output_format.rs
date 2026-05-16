use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

const CLEAN_FIXTURE: &str = "tests/fixtures/clean";
const ISSUES_FIXTURE: &str = "tests/fixtures/issues";

#[test]
fn text_output_is_the_default() {
    Command::cargo_bin("soroban-lint")
        .unwrap()
        .arg(CLEAN_FIXTURE)
        .assert()
        .success()
        .stdout(predicate::str::contains("No issues found"));
}

#[test]
fn text_output_reports_findings() {
    Command::cargo_bin("soroban-lint")
        .unwrap()
        .arg(ISSUES_FIXTURE)
        .assert()
        .failure()
        .stdout(predicate::str::contains("[WARN]"))
        .stdout(predicate::str::contains("panic_in_contract"))
        .stdout(predicate::str::contains("Found"));
}

#[test]
fn json_output_is_empty_array_when_clean() {
    let output = Command::cargo_bin("soroban-lint")
        .unwrap()
        .args(["--output", "json", CLEAN_FIXTURE])
        .output()
        .unwrap();

    assert!(output.status.success(), "expected success exit code");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.trim(), "[]");
    assert!(
        !stdout.contains("soroban-lint"),
        "json mode should not emit the text-mode header"
    );
}

#[test]
fn json_output_emits_valid_array_with_findings() {
    let output = Command::cargo_bin("soroban-lint")
        .unwrap()
        .args(["--output", "json", ISSUES_FIXTURE])
        .output()
        .unwrap();

    assert!(
        !output.status.success(),
        "expected non-zero exit when issues are found"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let parsed: Value = serde_json::from_str(stdout.trim()).expect("stdout should parse as JSON");
    let findings = parsed.as_array().expect("json output should be an array");
    assert!(findings.iter().any(|finding| {
        finding["rule"] == "panic_in_contract"
            && finding["severity"] == "warning"
            && finding["line"] == 2
    }));
}

#[test]
fn invalid_output_format_is_rejected() {
    Command::cargo_bin("soroban-lint")
        .unwrap()
        .args(["--output", "xml", CLEAN_FIXTURE])
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid value"));
}

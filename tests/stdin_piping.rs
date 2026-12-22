use std::fs::File;
use std::io::Write;
use std::process::{Command, Stdio};

fn run_gimme_with_piped_stdin(args: &[&str], input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gimme"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn gimme");

    child
        .stdin
        .take()
        .expect("stdin was not piped")
        .write_all(input.as_bytes())
        .expect("failed to write to gimme stdin");

    child.wait_with_output().expect("failed to wait for gimme")
}

#[test]
fn piped_stdin_extracts_emails_and_links() {
    let output = run_gimme_with_piped_stdin(
        &["--email", "--link"],
        "Contact Alice@Example.com or bob@example.org, docs at https://example.com/guide",
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout,
        "alice@example.com\nbob@example.org\nhttps://example.com/guide\n"
    );
}

#[test]
fn redirected_file_stdin_extracts_phone_numbers() {
    let path = std::env::temp_dir().join(format!("gimme-stdin-test-{}.txt", std::process::id()));
    std::fs::write(&path, "Call 555-867-5309 for support").unwrap();
    let file = File::open(&path).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_gimme"))
        .arg("--phone")
        .stdin(Stdio::from(file))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("failed to run gimme with file stdin");

    std::fs::remove_file(&path).ok();

    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "555-867-5309\n");
}

#[test]
fn piped_stdin_without_matches_prints_not_found() {
    let output = run_gimme_with_piped_stdin(&["--email"], "plain text with no contact info here\n");

    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "No emails found\n");
}

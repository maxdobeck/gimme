use std::io::Write;
use std::process::{Command, Stdio};

use gimme::contacts::{find_emails, StringExt};

const VALID_CORPUS: &str = include_str!("fixtures/email_corpus_valid.txt");
const INVALID_CORPUS: &str = include_str!("fixtures/email_corpus_invalid.txt");

fn valid_lines() -> Vec<&'static str> {
    VALID_CORPUS.lines().filter(|l| !l.is_empty()).collect()
}

fn invalid_lines() -> Vec<&'static str> {
    INVALID_CORPUS.lines().filter(|l| !l.is_empty()).collect()
}

fn expected_sorted() -> Vec<String> {
    let mut expected: Vec<String> = valid_lines()
        .into_iter()
        .map(|s| s.to_lowercase())
        .collect();
    expected.sort();
    expected.dedup();
    expected
}

/// Embed valid corpus entries in log, HTML mailto, JSON, and prose contexts,
/// mixed with invalid noise lines.
fn messy_document() -> String {
    let mut lines = vec!["HEADER: synthetic corpus".to_string()];
    for (idx, email) in valid_lines().iter().enumerate() {
        lines.push(match idx % 4 {
            0 => format!(
                "2026-12-22T10:00:{:02}Z INFO user_login email={}, status=200",
                idx % 60,
                email
            ),
            1 => format!(r#"<a href="mailto:{}">{}</a>"#, email, email),
            2 => format!("json: {{\"contact\": \"{}\"}}", email),
            _ => format!("Reach out to {} when you get a chance.", email),
        });
    }
    for noise in invalid_lines() {
        lines.push(noise.to_string());
    }
    lines.join("\n")
}

#[test]
fn valid_corpus_entries_pass_email_validation() {
    for email in valid_lines() {
        assert!(
            email.is_email().is_some(),
            "expected valid email: {:?}",
            email
        );
    }
}

#[test]
fn invalid_corpus_entries_produce_no_emails() {
    assert_eq!(
        find_emails(&invalid_lines().join("\n")),
        Vec::<String>::new()
    );
}

#[test]
fn messy_document_has_exact_expected_extraction_no_misses_no_extras() {
    let mut got = find_emails(&messy_document());
    got.sort();
    assert_eq!(got, expected_sorted());
}

#[test]
fn cli_email_flag_matches_expected_on_corpus() {
    let document = messy_document();
    let mut child = Command::new(env!("CARGO_BIN_EXE_gimme"))
        .arg("--email")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn gimme");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(document.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
    let mut got: Vec<String> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    got.sort();
    assert_eq!(got, expected_sorted());
}

#[test]
fn dotless_numeric_domain_behavior_is_explicit() {
    // Allowed under the Wikipedia-valid dotless-domain rule (admin@example).
    assert_eq!(find_emails("12345@67890"), vec!["12345@67890".to_string()]);
}

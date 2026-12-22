use std::io::Write;
use std::process::{Command, Stdio};

fn run_with_piped_stdin(input: &str, rust_log: Option<&str>) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gimme"));
    cmd.args(["--email"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match rust_log {
        Some(level) => cmd.env("RUST_LOG", level),
        None => cmd.env_remove("RUST_LOG"),
    };

    let mut child = cmd.spawn().expect("failed to spawn gimme");
    child
        .stdin
        .take()
        .expect("stdin was not piped")
        .write_all(input.as_bytes())
        .expect("failed to write stdin");
    child.wait_with_output().expect("failed to wait for gimme")
}

#[test]
fn debug_logs_go_to_stderr_without_polluting_stdout() {
    let output = run_with_piped_stdin("alice@example.com", Some("gimme=debug"));

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "alice@example.com\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("from stdin"), "unexpected stderr: {}", stderr);
}

#[test]
fn logging_is_quiet_by_default() {
    let output = run_with_piped_stdin("bob@example.com", None);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "bob@example.com\n"
    );
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
}

use std::io::Write;
use std::process::{Command, Stdio};

fn run_gimme_host(input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gimme"))
        .arg("--host")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn gimme");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn cli_groups_hosts_and_ports_from_piped_input() {
    let stdout = run_gimme_host("curl http://Internal.local:8080/health host1:22,443 10.0.0.1");
    assert_eq!(stdout, "10.0.0.1\nhost1:22,443\ninternal.local:8080\n");
}

#[test]
fn cli_prints_not_found_when_no_hosts_present() {
    assert_eq!(run_gimme_host("nothing to see here\n"), "No hosts found\n");
}

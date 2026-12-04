use std::process::Command;

fn example(name: &str) -> String {
    format!(
        "{}/examples/{name}.json",
        concat!(env!("CARGO_MANIFEST_DIR"), "/crates/grant-sieve")
    )
}

#[test]
fn deny_additions_returns_gate_exit_code() {
    let output = kit_command()
        .args([&example("before"), &example("after"), "--deny-additions"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("4 added"));
    assert!(stdout.contains("gate: REJECTED"));
}

#[test]
fn json_output_is_machine_readable() {
    let output = kit_command()
        .args([&example("before"), &example("after"), "--format", "json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["added"].as_array().unwrap().len(), 4);
    assert_eq!(report["expiry_extensions"].as_array().unwrap().len(), 1);
}

fn kit_command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_agent-access-kit"));
    command
        .arg("grant-sieve")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/crates/grant-sieve"));
    command
}

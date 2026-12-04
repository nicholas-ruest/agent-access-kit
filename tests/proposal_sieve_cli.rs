use predicates::prelude::*;
use std::path::PathBuf;

fn example(name: &str) -> PathBuf {
    PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/crates/proposal-sieve"
    ))
    .join("examples")
    .join(name)
}

#[test]
fn allows_a_fully_audited_proposal() {
    kit_command()
        .args([
            "--proposal",
            example("allowed.json").to_str().unwrap(),
            "--policy",
            example("policy.toml").to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("verdict: ALLOW"));
}

#[test]
fn blocks_a_proposal_with_an_unaudited_target() {
    kit_command()
        .args([
            "--proposal",
            example("blocked.json").to_str().unwrap(),
            "--policy",
            example("policy.toml").to_str().unwrap(),
        ])
        .assert()
        .code(2)
        .stdout(predicate::str::contains("endpoint-uninspected"))
        .stdout(predicate::str::contains("redirect-cross-origin"));
}

#[test]
fn emits_machine_readable_json() {
    kit_command()
        .args([
            "--proposal",
            example("allowed.json").to_str().unwrap(),
            "--policy",
            example("policy.toml").to_str().unwrap(),
            "--format",
            "json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"allowed\": true"))
        .stdout(predicate::str::contains("\"proposal_digest\": \"sha256:"));
}

fn kit_command() -> assert_cmd::Command {
    let mut command = assert_cmd::Command::new(env!("CARGO_BIN_EXE_agent-access-kit"));
    command.arg("proposal-sieve").current_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/crates/proposal-sieve"
    ));
    command
}

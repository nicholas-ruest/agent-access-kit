use std::process::Command;

const TOOLS: &[&str] = &[
    "referent-gate",
    "tierlock",
    "proposal-sieve",
    "inlet-guard",
    "grantline",
    "capability-ladder",
    "grant-sieve",
    "patch-cage",
];

#[test]
fn every_tool_is_discoverable_and_has_nested_help() {
    let root = Command::new(env!("CARGO_BIN_EXE_agent-access-kit"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(root.status.success());
    let help = String::from_utf8(root.stdout).unwrap();
    for tool in TOOLS {
        assert!(help.contains(tool));
        let output = Command::new(env!("CARGO_BIN_EXE_agent-access-kit"))
            .args([*tool, "--help"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{tool}");
        assert!(
            String::from_utf8_lossy(&output.stdout).contains(&format!("agent-access-kit {tool}"))
        );
    }
}

#[test]
fn unknown_tool_is_a_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-access-kit"))
        .arg("not-a-tool")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

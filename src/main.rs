use std::process::ExitCode;

fn main() -> ExitCode {
    let command = clap::Command::new("agent-access-kit")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Agent Access Kit: 8 tools, one Rust executable")
        .subcommand_required(true)
        .arg_required_else_help(true);
    let command = command.subcommand(referent_gate::cli::command().name("referent-gate"));
    let command = command.subcommand(tierlock::cli::command().name("tierlock"));
    let command = command.subcommand(proposal_sieve::cli::command().name("proposal-sieve"));
    let command = command.subcommand(inlet_guard::cli::command().name("inlet-guard"));
    let command = command.subcommand(grantline::cli::command().name("grantline"));
    let command = command.subcommand(capability_ladder::cli::command().name("capability-ladder"));
    let command = command.subcommand(grant_sieve::cli::command().name("grant-sieve"));
    let command = command.subcommand(patch_cage::cli::command().name("patch-cage"));
    let matches = command.get_matches();
    match matches.subcommand() {
        Some(("referent-gate", args)) => referent_gate::cli::run_matches(args),
        Some(("tierlock", args)) => tierlock::cli::run_matches(args),
        Some(("proposal-sieve", args)) => proposal_sieve::cli::run_matches(args),
        Some(("inlet-guard", args)) => inlet_guard::cli::run_matches(args),
        Some(("grantline", args)) => grantline::cli::run_matches(args),
        Some(("capability-ladder", args)) => capability_ladder::cli::run_matches(args),
        Some(("grant-sieve", args)) => grant_sieve::cli::run_matches(args),
        Some(("patch-cage", args)) => patch_cage::cli::run_matches(args),
        _ => ExitCode::from(2),
    }
}

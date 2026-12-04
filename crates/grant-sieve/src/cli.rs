#![forbid(unsafe_code)]

use crate::{Comparison, PermissionChange, compare, load_snapshot};
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Detect effective permission growth between access-grant snapshots",
    after_help = "Exit codes: 0 accepted, 1 input/runtime error, 2 policy gate rejected the change."
)]
struct Cli {
    /// Earlier access-grant snapshot.
    before: PathBuf,
    /// Proposed access-grant snapshot.
    after: PathBuf,
    /// Output representation.
    #[arg(long, value_enum, default_value_t = OutputFormat::Table)]
    format: OutputFormat,
    /// Reject if any effective permission is added.
    #[arg(long)]
    deny_additions: bool,
    /// Maximum effective permission additions accepted by the gate.
    #[arg(long)]
    max_added: Option<usize>,
    /// Maximum same-ID grant expiry extensions accepted by the gate.
    #[arg(long)]
    max_extensions: Option<usize>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Table,
    Json,
}

fn run_cli(cli: Cli) -> std::process::ExitCode {
    match run(cli) {
        Ok(rejected) => std::process::ExitCode::from(if rejected { 2 } else { 0 }),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<bool, Box<dyn std::error::Error>> {
    let before = load_snapshot(&cli.before)?;
    let after = load_snapshot(&cli.after)?;
    let report = compare(&before, &after)?;
    let rejected = (cli.deny_additions && !report.added.is_empty())
        || cli
            .max_added
            .is_some_and(|limit| report.added.len() > limit)
        || cli
            .max_extensions
            .is_some_and(|limit| report.expiry_extensions.len() > limit);

    match cli.format {
        OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&report)?),
        OutputFormat::Table => print_table(&report, rejected),
    }
    Ok(rejected)
}

fn print_table(report: &Comparison, rejected: bool) {
    println!(
        "grant-sieve: {} -> {}",
        report.before_as_of, report.after_as_of
    );
    println!(
        "summary: {} added, {} removed, {} retained, {} expiry extensions",
        report.added.len(),
        report.removed.len(),
        report.retained_count,
        report.expiry_extensions.len()
    );
    if !report.added.is_empty() {
        println!("\nADDED EFFECTIVE PERMISSIONS");
        print_changes(&report.added);
    }
    if !report.removed.is_empty() {
        println!("\nREMOVED EFFECTIVE PERMISSIONS");
        print_changes(&report.removed);
    }
    if !report.expiry_extensions.is_empty() {
        println!("\nEXPIRY EXTENSIONS");
        for extension in &report.expiry_extensions {
            println!(
                "  {}  {}  {} -> {}",
                extension.principal, extension.grant_id, extension.before, extension.after
            );
        }
    }
    println!("\ngate: {}", if rejected { "REJECTED" } else { "ACCEPTED" });
}

fn print_changes(changes: &[PermissionChange]) {
    for change in changes {
        println!(
            "  {}  {}  {}  [{}]",
            change.permission.principal,
            change.permission.action,
            change.permission.resource,
            change.evidence_grant_ids.join(",")
        );
    }
}

/// Argument schema used by the kit and standalone binary.
#[must_use]
pub fn command() -> clap::Command {
    <Cli as clap::CommandFactory>::command()
}

/// Execute arguments validated against this tool's schema.
pub fn run_matches(matches: &clap::ArgMatches) -> std::process::ExitCode {
    match <Cli as clap::FromArgMatches>::from_arg_matches(matches) {
        Ok(cli) => std::process::Termination::report(run_cli(cli)),
        Err(error) => {
            let _ = error.print();
            std::process::ExitCode::from(2)
        }
    }
}

/// Run the original standalone command.
pub fn entry() -> std::process::ExitCode {
    run_matches(&command().get_matches())
}

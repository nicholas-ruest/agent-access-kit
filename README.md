# Agent Access Kit

**8 tools. One install. One Rust executable.**

Inspect agent identity, delegation, permissions, inbound requests and proposed changes before execution.

Every subcommand calls its Rust library in-process. No child tool binaries or shell dispatch are required. The original standalone binaries, examples, tests and license notices remain available under `crates/`.

## Install the review branch

Until the initial implementation PR is merged:

```bash
cargo install --git https://github.com/nicholas-ruest/agent-access-kit \
  --branch feat/combined-cli --locked agent-access-kit
agent-access-kit --help
```

From a checkout:

```bash
cargo install --path . --locked
agent-access-kit referent-gate --help
```

After merge, the Git install command can omit `--branch feat/combined-cli`. The pinned and tested toolchain is Rust 1.100.1. Existing component MSRV declarations are retained, but this integration does not independently certify every older toolchain.

## Commands

| Command | Responsibility and original usage |
|---|---|
| `agent-access-kit referent-gate` | [Fail-closed referential ambiguity checks for agent actions](crates/referent-gate/README.md) |
| `agent-access-kit tierlock` | [Seal and verify authority-preserving execution itineraries](crates/tierlock/README.md) |
| `agent-access-kit proposal-sieve` | [Fail-closed whole-proposal endpoint auditing for agent and sandbox plans](crates/proposal-sieve/README.md) |
| `agent-access-kit inlet-guard` | [Fail-closed inbound boundary checks for local agent gateways](crates/inlet-guard/README.md) |
| `agent-access-kit grantline` | [Verify attenuated delegation mandates and authorize bounded agent actions](crates/grantline/README.md) |
| `agent-access-kit capability-ladder` | [Audit delegated capability chains for privilege amplification and context drift](crates/capability-ladder/README.md) |
| `agent-access-kit grant-sieve` | [Detect effective permission growth between portable access-grant snapshots](crates/grant-sieve/README.md) |
| `agent-access-kit patch-cage` | [Fail-closed policy checks for Git patches before remediation](crates/patch-cage/README.md) |

Append `--help` to any subcommand. All original flags, defaults, input formats, output formats and verdict exit codes are retained. Root `--version` reports the kit version; a tool's `--version` reports its component version. Files are resolved relative to the caller's working directory.

Original documentation shows standalone invocations. Replace the leading tool name with `agent-access-kit <tool-name>` and run examples from that tool's directory, or adjust example paths to `crates/<tool-name>/examples/`. Standalone development remains possible using `cargo run -p <tool-name> -- <arguments>`.

## Scope

These tools evaluate declared inputs and recorded evidence. Bundling them does not turn them into an enforcement sandbox or prove that every real action was recorded. `grantline` and `capability-ladder` retain distinct contracts and checks; neither silently substitutes for the other.

There is no universal pipeline or shared result schema in this release. Review each command's schema before joining inputs and outputs. New cross-tool workflows can be added without changing the standalone domain algorithms.

## Architecture

Each component exports `cli::command()` and `cli::run_matches()`. The root executable combines the Clap schemas and dispatches parsed arguments directly to the matching adapter. The standalone executable calls that same adapter. Existing process exit behavior is returned as Rust exit codes, preserving command results without terminating a library caller.

The domain libraries are copied from the immutable revisions in [docs/sources.json](docs/sources.json), with only the CLI module export added. Release optimization settings are centralized at the workspace root. Deprecated binary lookup helpers in upstream CLI tests are modernized without weakening their assertions.

## Verify

```bash
bash scripts/check.sh
cargo build --release --locked -p agent-access-kit
```

The suite includes original unit and standalone CLI tests, equivalent scenarios through the combined executable, help for every subcommand and unknown-command rejection. Tests exercise actual outputs and failure paths, not just argument parsing. The GitHub Actions workflow runs the same checks and builds a Linux executable artifact. See [validation](docs/validation.md) for local results.

## Provenance and rollback

Original repositories remain unchanged. Adoption can be reversed by reinstalling the original standalone tools; no service, database or data migration is introduced. This manually requested consolidation creates no schedules, agents or deployments.

MIT licensed integration; original MIT and dual MIT/Apache-2.0 notices are preserved per component. See [source revisions](docs/sources.json) and each crate's license files.

# 🛡️ Agent Access Kit

**Resolve intent. Inspect authority. Bound the proposed action.**

[![CI](https://github.com/nicholas-ruest/agent-access-kit/actions/workflows/ci.yml/badge.svg)](https://github.com/nicholas-ruest/agent-access-kit/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.100.1-tested?logo=rust)
![Commands](https://img.shields.io/badge/commands-8-blue)

Combine eight independent tools for referential ambiguity, execution handoffs, network proposals, inbound requests, delegation, permission changes, and patch boundaries.

**8 tools. One installed executable. Real Rust source in this repository.** Commands execute their library code in the same process. The workspace includes the component implementations, original standalone entry points, examples, and tests. Installing the kit does not require installing its component executables separately.

![Tool map and responsibilities](docs/visuals/01-overview.svg)

## Contents

- [Who this is for](#who-this-is-for)
- [Install and quick start](#install-and-quick-start)
- [Command reference](#command-reference)
- [Inputs and outputs](#inputs-and-outputs)
- [Worked examples](#worked-examples)
- [Architecture](#architecture)
- [Operating boundaries](#operating-boundaries)
- [Verification and development](#verification-and-development)
- [Provenance and licensing](#provenance-and-licensing)
- [Troubleshooting](#troubleshooting)

## Who this is for

Agent platform engineers, security reviewers, and developers integrating explicit authorization checks into their own execution systems.

Typical uses:

- Reject ambiguous action targets before a consequential tool call.
- Review whether a child mandate expands its parent’s permissions or budget.
- Audit every declared endpoint in an agent or sandbox proposal.
- Check that a remediation patch stays within approved paths and change limits.

The kit provides a common installation and command-discovery surface. Tool-specific policies, schemas, algorithms, and result formats remain explicit. Choose a command because its contract fits your problem; do not treat a similar name or file extension as proof that two contracts are interchangeable.

## Install and quick start

The implementation is on `main`. Install from Git with Cargo:

```bash
cargo install --git https://github.com/nicholas-ruest/agent-access-kit \
  --branch main --locked agent-access-kit
agent-access-kit --help
agent-access-kit referent-gate --help
```

For a checkout with examples and tests:

```bash
git clone https://github.com/nicholas-ruest/agent-access-kit.git
cd agent-access-kit
cargo build --release --locked -p agent-access-kit
cargo install --path . --locked
```

The repository pins Rust **1.100.1** through `rust-toolchain.toml`; the recorded integration checks used that toolchain on Linux. Rustup can install the pinned toolchain when you enter the checkout. A native linker and the standard Rust build prerequisites are needed. Dependency downloads require network access during an uncached build. Component minimum-version declarations are retained, but the combined workspace has not independently certified every older toolchain or operating system.

The executable is installed in Cargo’s bin directory, commonly `$HOME/.cargo/bin`. Add that directory to `PATH` if your shell cannot find the command. Run without installing by using `cargo run --locked -p agent-access-kit -- <tool> <arguments>`. Use `-p agent-access-kit` explicitly because this workspace contains multiple binary packages.

For repeatable deployments, use `--rev <full-commit-sha>` in place of `--branch main`. Keep that revision, `Cargo.lock`, the toolchain version, your input files, and policy files with your run record. A moving branch is convenient for exploration; an immutable revision is necessary to identify exactly what you ran.

## Registry packaging

crates.io and npm release preparation is implemented. Publication is manual and is not triggered by a commit or tag. See [publishing instructions](docs/publishing.md) for workspace crate archives, five native npm platforms, artifact checks, and the dependency-first publish order. Until registry publication, use the Git installation above.

## Command reference

| Invocation | Responsibility | Documentation |
|---|---|---|
| `agent-access-kit referent-gate` | Resolve ambiguous targets | [Guide](crates/referent-gate/README.md) · [Source](https://github.com/nicholas-ruest/referent-gate) |
| `agent-access-kit tierlock` | Verify sealed execution handoffs | [Guide](crates/tierlock/README.md) · [Source](https://github.com/nicholas-ruest/tierlock) |
| `agent-access-kit proposal-sieve` | Audit proposed endpoint sets | [Guide](crates/proposal-sieve/README.md) · [Source](https://github.com/nicholas-ruest/proposal-sieve) |
| `agent-access-kit inlet-guard` | Check inbound request envelopes | [Guide](crates/inlet-guard/README.md) · [Source](https://github.com/nicholas-ruest/inlet-guard) |
| `agent-access-kit grantline` | Check delegation narrowing | [Guide](crates/grantline/README.md) · [Source](https://github.com/nicholas-ruest/grantline) |
| `agent-access-kit capability-ladder` | Audit authority chains | [Guide](crates/capability-ladder/README.md) · [Source](https://github.com/nicholas-ruest/capability-ladder) |
| `agent-access-kit grant-sieve` | Compare effective grants | [Guide](crates/grant-sieve/README.md) · [Source](https://github.com/nicholas-ruest/grant-sieve) |
| `agent-access-kit patch-cage` | Bound proposed patch changes | [Guide](crates/patch-cage/README.md) · [Source](https://github.com/nicholas-ruest/patch-cage) |

Append `--help` at the level you are using, including nested actions such as `compile`, `verify`, or `render` where supported. The root `--version` identifies the kit; a component’s version identifies that component. Original guides use standalone names: replace the leading command with `agent-access-kit <tool>` to use the integrated executable.

Paths are relative to your current working directory. When following an original guide from the repository root, prefix fixture paths with `crates/<tool>/`. Alternatively, change into that component directory and use the installed kit command there. Do not assume the executable finds repository fixtures from an unrelated directory.

## Inputs and outputs

![Selected input, validation, and output contracts](docs/visuals/03-contracts.svg)

| Input family | Check or transformation | Result |
|---|---|---|
| Candidates + observations | Probability and evidence margins | Decision + suggested probe |
| Sealed itinerary + receipts | Integrity, expiry and identity | Handoff verification report |
| Endpoint proposal + policy | Every declared target and redirect | ALLOW / BLOCK findings |
| Parent / child mandates | Non-expanding delegated authority | Delegation / authorization result |
| Git patch + envelope | Paths, churn and file operations | Patch admission result |

This table highlights representative contracts, not every option. The linked component guides and nested help are the authoritative references for field names, required values, supported formats, defaults, and exit-code meanings. There is no universal JSON envelope or shared configuration file across the kit.

Preserve the exact input bytes where a command binds evidence to digests or ranges. Keep source fixtures separate from outputs, choose explicit output paths, and read each command’s overwrite behavior before rerunning. Some tools print reports to standard output; others write files or support multiple formats. Select machine-readable output only when that particular tool advertises it.

## Worked examples

![Caller-controlled example workflow](docs/visuals/04-workflow.svg)

Run the following from the repository root after installation. Paths refer to fixtures committed in this workspace. Generated artifacts use a fresh temporary directory where needed.

```bash
agent-access-kit inlet-guard check \
  --policy crates/inlet-guard/examples/policy.json \
  --request crates/inlet-guard/examples/allowed-request.json
agent-access-kit grantline verify-chain crates/grantline/examples/chain.json
agent-access-kit referent-gate --help
agent-access-kit patch-cage --help
```

The first two commands exercise separate request and delegation fixtures. They are independent checks, not successive stages of a shared authorization protocol. The help commands show how to supply ambiguity evidence or a patch envelope for other reviews. Fixture policies are examples, not production policy recommendations. Your integration must decide which check is appropriate and must enforce its result before executing an action.

For scripts, inspect the command’s documented exit statuses and preserve its diagnostic output. A policy violation, an infeasible plan, malformed input, and an I/O error may have different meanings. Do not assume one kit-wide mapping for every nonzero result. A wrapper should stop or branch deliberately when a command fails; it should never convert an unrecognized error into success.

### The central mechanism

![Delegated authority must only narrow](docs/visuals/05-mechanism.svg)

**Parent scope → narrower child scope.** The illustration explains a domain relationship rather than reporting measured performance. Its values and geometry are schematic. Consult the relevant component implementation and tests for the exact algorithm, edge cases, thresholds, and supported inputs. The combined executable preserves those domain implementations instead of introducing a substitute algorithm during consolidation.

## Architecture

![In-process Rust command dispatch architecture](docs/visuals/02-architecture.svg)

Components expose `cli::command()` and `cli::run_matches()` adapters. The root composes the command schemas and forwards parsed matches to the selected adapter.

The standalone binary calls the same component adapter as the root executable. This keeps behavior aligned while supporting both the kit installation and focused component development. There is no shell dispatch, subprocess dependency, runtime repository fetch, or requirement for sibling binaries on `PATH`.

| Repository location | Purpose |
|---|---|
| `Cargo.toml` / `Cargo.lock` | Workspace, path dependencies, release profile, and locked dependency graph |
| `src/main.rs` | Root command composition and dispatch |
| `crates/<tool>/src/lib.rs` | Component domain implementation |
| `crates/<tool>/src/cli.rs` | CLI adapter used by integrated and standalone commands |
| `crates/<tool>/src/main.rs` | Retained standalone entry point |
| `tests/` | Integration scenarios exercised through the combined executable |
| `crates/<tool>/tests/` | Retained component integration tests, where supplied |
| `docs/sources.json` | Original repositories, immutable revisions, licenses, and adaptation notes |
| `docs/visuals/` | Seven self-contained animated SVG explanations |
| `scripts/check.sh` | Formatting, linting, and workspace test checks |

Domain library code is retained from the recorded source revisions, with the CLI module exposed for integration. Release settings are centralized at the workspace root. Test adapters update binary lookup and fixture paths where needed while preserving original assertions. Source provenance makes those changes reviewable.

## Operating boundaries

![Scope boundaries and caller responsibilities](docs/visuals/06-boundaries.svg)

- Auditors do not intercept real tool calls.
- Declared inputs may omit real-world activity.
- A passing report does not grant execution authority.

This release does not add a live service, deployment, scheduler, autonomous agent, or background remediation loop. Execution begins when a caller invokes a command. Any policy enforcement, scheduling, approval, or downstream action belongs to the integrating application and must be explicitly implemented there.

Review findings in context. A report describes the supplied evidence under the selected contract; missing events, incorrect measurements, stale policies, or incomplete source data can undermine its usefulness. Existing overwrite protections and exceptional behaviors are retained rather than normalized into an undocumented shared policy.

Adoption is reversible: reinstall the original standalone tools and use their original invocation forms. No shared service or database migration is introduced by the consolidation. For executable rollback, install a previously verified kit commit with Cargo’s `--rev` option and `--force` when intentionally replacing an existing installation. Preserve a copy of important inputs and outputs independently of any binary upgrade.

## Verification and development

![Recorded verification and reproducible checks](docs/visuals/07-verification.svg)

The recorded Linux integration validation passed **137 tests**, formatting, strict Clippy, release compilation, and installation using Rust **1.100.1** on **December 4, 2026**. See [the validation record](docs/validation.md) for scope. This is a dated result, not a claim that every future revision or platform is verified.

Reproduce the checks for your checkout:

```bash
bash scripts/check.sh
cargo build --release --locked -p agent-access-kit
cargo install --path . --locked
agent-access-kit --help
```

The check script runs `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo test --workspace --locked`. Tests include original component behavior, equivalent scenarios through root dispatch, nested help routes, and unknown-command rejection. They check outputs and failure paths, not only whether a command parses.

GitHub Actions runs the checks and builds a Linux executable artifact. Review the workflow result for the commit you intend to use. Passing tests establish compatibility with the checked scenarios; they are not independent certification of scientific correctness, operational safety, or security properties for every possible input.

To work on one component:

```bash
cargo test --locked -p referent-gate
cargo run --locked -p referent-gate -- --help
```

When contributing a behavior change, update its original tests and an appropriate root-dispatch scenario, then update the relevant component guide and this README when the public contract changes. Keep adapters thin. If proposing a cross-tool pipeline or common result schema, document field mappings and failure behavior explicitly before treating tools as interchangeable.

### Visual documentation

All seven diagrams are local SVG assets with native SVG geometry and CSS animation. They contain no JavaScript, external fonts, or remote resources. Each has a title and description, and `prefers-reduced-motion: reduce` disables motion without removing information. Motion illustrates flow and emphasis; no status or conclusion depends on watching an animation. Static viewers retain the complete diagram. See [visual validation](docs/visual-validation.md) for the rendering checks.

## Provenance and licensing

| Original project | Pinned source revision | Recorded license |
|---|---|---|
| [referent-gate](https://github.com/nicholas-ruest/referent-gate) | [`fa189d9328d4`](https://github.com/nicholas-ruest/referent-gate/tree/fa189d9328d478fdda54b24be97719e682cbc4d4) | MIT |
| [tierlock](https://github.com/nicholas-ruest/tierlock) | [`b297382c4e7f`](https://github.com/nicholas-ruest/tierlock/tree/b297382c4e7ff5962915d838ce2003b6e4e1e6ab) | MIT |
| [proposal-sieve](https://github.com/nicholas-ruest/proposal-sieve) | [`04114b526ebe`](https://github.com/nicholas-ruest/proposal-sieve/tree/04114b526ebe511c2145c39fd48a0bea2ffcd5e1) | MIT |
| [inlet-guard](https://github.com/nicholas-ruest/inlet-guard) | [`aa5c0230d25c`](https://github.com/nicholas-ruest/inlet-guard/tree/aa5c0230d25c7dd181d9404f8eb826a8b29243db) | MIT |
| [grantline](https://github.com/nicholas-ruest/grantline) | [`3ed153270f07`](https://github.com/nicholas-ruest/grantline/tree/3ed153270f072c275a92d7d7497dc05a7104d540) | MIT |
| [capability-ladder](https://github.com/nicholas-ruest/capability-ladder) | [`4ec9bc4f1e55`](https://github.com/nicholas-ruest/capability-ladder/tree/4ec9bc4f1e550b17e490825a77fbe1bcaf8ef98a) | MIT |
| [grant-sieve](https://github.com/nicholas-ruest/grant-sieve) | [`cb3de3e3888d`](https://github.com/nicholas-ruest/grant-sieve/tree/cb3de3e3888d0909aafb44190204d70b4a152af7) | MIT |
| [patch-cage](https://github.com/nicholas-ruest/patch-cage) | [`3b09e1ea272e`](https://github.com/nicholas-ruest/patch-cage/tree/3b09e1ea272eac6b0cc372b389c4ab8a8e000521) | MIT OR Apache-2.0 |

The integration is MIT licensed. Preserve each component’s original license notices, including dual-license notices where applicable. [docs/sources.json](docs/sources.json) records full source SHAs and adaptation notes; each `crates/<tool>/` directory retains its source documentation and license files. Original repositories remain independent and are not rewritten by this kit.

## Troubleshooting

| Symptom | What to check |
|---|---|
| Shell cannot find the kit | Confirm `cargo install` completed and Cargo’s bin directory is on `PATH`. |
| Cargo asks which binary to run | Use `cargo run -p agent-access-kit -- ...` to select the root package. |
| Example file cannot be found | Run from the repository root or adjust paths for your working directory. |
| Flag is rejected | Read `--help` for the selected component and nested action; flags are not global across tools. |
| Report contains a negative finding | Inspect the finding and original inputs; distinguish a valid rejection from an execution error. |
| Output already exists | Choose a fresh destination or use that component’s documented overwrite option when intentional. |
| Results differ after an upgrade | Compare commit, lockfile, toolchain, inputs, policy, and explicit options before comparing output. |
| SVG is static in a viewer | Check reduced-motion preferences and viewer CSS support; all explanatory content remains visible. |

For an issue report, include the kit commit, toolchain and OS, exact command, a minimal non-sensitive input, observed output, and expected behavior. Remove secrets and personal data before sharing fixtures. Reproducible examples make it possible to distinguish a component issue from a dispatch or documentation issue.

# grant-sieve

grant-sieve answers a concrete review question: **what effective access does
this proposed grant snapshot add?**

It evaluates wildcard grants against a declared, finite inventory of resources
and actions, compares the resulting permission sets, identifies expiry
extensions, and returns a distinct exit code when a CI policy rejects the
change. Everything runs locally; snapshots and grant notes are never sent to a
service.

## Why the inventory matters

A wildcard such as repo:acme/* has no finite meaning by itself. Each snapshot
therefore declares the concrete resources and actions known at that point.
grant-sieve evaluates each snapshot over its own inventory and compares the
resulting concrete permission sets, so an existing wildcard that starts
covering a newly introduced resource is reported as privilege growth.

## Install

Rust 1.88 or newer is required.

    cargo install --git https://github.com/nicholas-ruest/grant-sieve --locked

Or clone the repository and build it:

    cargo build --release --locked

## Use

Compare the included snapshots:

    cargo run -- examples/before.json examples/after.json

Reject any effective permission addition with exit code 2:

    cargo run -- examples/before.json examples/after.json --deny-additions

Emit deterministic JSON for another tool:

    cargo run -- examples/before.json examples/after.json --format json

Allow a bounded review budget:

    grant-sieve before.json after.json --max-added 2 --max-extensions 0

Exit codes are 0 for accepted, 1 for invalid input/runtime failure, and 2 for a
policy rejection.

## Snapshot format

    {
      "version": 1,
      "as_of": "2026-11-27T21:00:00-05:00",
      "resources": ["repo:acme/api", "repo:acme/web"],
      "actions": ["read", "write", "deploy", "delete"],
      "grants": [
        {
          "id": "deploy-window",
          "principal": "release-bot",
          "resource": "repo:acme/*",
          "actions": ["read", "deploy"],
          "expires_at": "2026-11-28T02:00:00Z",
          "note": "Approved release window"
        }
      ]
    }

Patterns are anchored and support one metacharacter: an asterisk matches zero
or more Unicode characters. Other characters are literal. Expiries are RFC
3339 and a grant is inactive when expires_at is at or before as_of. Omitting
expires_at means the grant is permanent. Reusing a grant ID makes later
expiration or conversion to permanent visible as an expiry extension.

Inputs fail closed on unsupported schema versions, unknown fields, duplicate
inventory values or grant IDs, blank values, and malformed timestamps.

## Verification

    cargo fmt --check
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test --all-features

CI repeats those checks on stable Rust and the declared Rust 1.88 minimum.

## Limitations

- The tool evaluates generic allow grants; it does not model deny rules,
  conditions, group membership, or a provider-specific IAM language.
- Inventories must list every concrete resource and action relevant to review.
- Grant IDs are snapshot-local evidence keys, not cryptographic identities.
- grant-sieve reports authorization drift; it does not approve a change.

## License

MIT

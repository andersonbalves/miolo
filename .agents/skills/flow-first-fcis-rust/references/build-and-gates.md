# Build and gates

## Lints (`Cargo.toml`)

```toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
dbg_macro = "deny"
print_stdout = "deny"
print_stderr = "deny"
wildcard_enum_match_arm = "deny"
as_conversions = "deny"
allow_attributes_without_reason = "deny"
# Off crate-wide; src/domain/mod.rs turns these back on for the core.
disallowed_methods = "allow"
disallowed_macros = "allow"
disallowed_types = "allow"
```

In a workspace, put this under `[workspace.lints]` and add `[lints] workspace = true` to each member; a member without that line gets no lints.

Test code is exempt from the `unwrap` / `expect` / `panic` lints through `clippy.toml`, both in `#[cfg(test)]` modules and in `tests/`.

## Purity of the core

Module visibility does not stop the core from calling the clock. Two files do:

1. Copy [assets/clippy.toml](../assets/clippy.toml) to the repository root. It lists the banned methods, types and macros. Add the project's own (`uuid::Uuid::new_v4`, `chrono::Utc::now`, `jiff::Timestamp::now`): a path to a crate that is not a dependency does not fail the build, so check the spelling.
2. Turn those lints on for the core only, in `src/domain/mod.rs`:

```rust
//! Functional core: pure, synchronous, no I/O. `clippy.toml` lists what is banned here.
#![deny(
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    clippy::disallowed_types,
    clippy::arithmetic_side_effects
)]

pub mod orders;
```

The attribute covers every submodule. Add the first three to each `tui/**/state.rs` too. `arithmetic_side_effects` makes unchecked `+` and `*` on integers an error where money and quantities are computed.

## Layer boundaries

Rust modules in one crate can import each other freely, so the matrix needs a test. Copy [assets/architecture.rs](../assets/architecture.rs) to `tests/` and run `cargo add --dev syn -F full,visit`. It parses each file and rejects:

| Layer | May not name |
|---|---|
| `domain/` | outer layers, I/O modules of `std`, I/O crates, `serde` |
| `application/` | `adapters/inbound`, `tui`, `bootstrap`, transport crates, drivers |
| `adapters/inbound/` | `adapters/outbound`, `tui`, `bootstrap`, drivers |
| `tui/` | `adapters`, `bootstrap`, drivers |
| `adapters/outbound/` | `application`, `adapters/inbound`, `tui`, `bootstrap`, transport crates |

- Remove the `tui` assertion when the project has no such layer: a missing directory fails on purpose, so the gate cannot pass empty.
- Extend the crate lists with what the project uses. When you add a crate that does I/O, add it to `IO`.
- It sees `use` trees, inline paths and derive paths, but not paths inside macro arguments such as `format!("{}", crate::adapters::x())`.
- Its last test feeds it known violations. Keep it: a gate nobody has seen fail is not evidence.

A separate `domain` crate gives a compile-time guarantee for dependencies and layers. The clippy setup is still needed there for the clock and environment, which come from `std`.

## Guardrails stay up

Do not add `#[allow(...)]` to make a change pass; fix the code. A justified exception uses `#[expect(lint, reason = "...")]`, which warns once it is no longer needed. In a review diff, look for new `allow`, `#[ignore]`, `unsafe`, `_ =>` on domain enums and entries removed from `clippy.toml` or `architecture.rs`.

## CI commands (typical)

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked                       # unit, property, boundary and integration (needs Docker)
cargo test --locked --lib --test architecture   # fast loop, no Docker
cargo sqlx prepare --check                # only with query! macros
# post-deploy: see acceptance-cucumber.md
```

`cargo deny check` (advisories, licenses) and `cargo mutants` on `src/domain/` are worth adding for critical projects. Use the project's own commands when it has them (`just`, `make`, `xtask`), and record the real output in the report.

---
name: flow-first-fcis-rust
description: Rust implementation of Flow-First FCIS (Functional Core, Imperative Shell) using layer-then-domain organization (domain/, application/, adapters/{inbound,outbound}/, bootstrap/, plus optional tui/ for ratatui) - newtypes with private fields and TryFrom/FromStr parsers, enums with exhaustive match, Result and thiserror for typed failures, ownership-consuming transitions, axum, clap and ratatui shells, sqlx and reqwest outbound adapters with optimistic version or ETag, proptest unit/property tests, Testcontainers integration tests, a standalone cucumber-rs acceptance crate, and rustfmt/clippy/syn layer-boundary gates. Use whenever writing, scaffolding, refactoring or reviewing Rust code (Cargo, tokio, axum, sqlx, clap) in an FCIS / flow-first project, or when the user asks for Rust with functional core and imperative shell, even if they only say "em Rust".
---

# Flow-First FCIS in Rust

This skill is the Rust layer over `flow-first-fcis`, which owns the rules, the workflow (detect → contract → model flow → test-first → artifacts → report) and the artifacts (`flow.mmd`, traceability README). Load it first and follow its workflow; this skill tells you how each step looks in Rust. For reviews, combine with `fcis-review`; with `openspec/`, with `fcis-openspec`.

Existing project conventions (crates, versions, layout, toolchain) win over the defaults here. Before adding a dependency, check `Cargo.toml` and `Cargo.lock`, then use `cargo add`; do not guess version numbers from memory. The examples were compiled with edition 2024, axum 0.8, sqlx 0.9, reqwest 0.13, ratatui 0.30, cucumber 0.23 and thiserror 2; check the crate docs when the project uses another major version.

## Idiom map

| FCIS need | Rust |
|---|---|
| Distinct ids / units | Newtype with a private field: `pub struct OrderId(i64)`, built only through `TryFrom` / `FromStr` |
| States / failures (sum types) | `enum`, with data in the variants that need it |
| Exhaustiveness | `match` that lists every variant; no `_ =>` over domain enums (`clippy::wildcard_enum_match_arm`) |
| Immutability | Take the value and return a new one: `Order { status, ..order }`; confined `let mut` is fine |
| Expected failures | `Result<T, E>` with one error enum per decision and per flow; `thiserror` for the boilerplate |
| Absence | `Option<T>` |
| Effects | `async fn` in `application/` and `adapters/` only; `domain/` is plain synchronous functions |
| Time / ids / random / env | Passed in as values; `SystemTime::now()`, `Uuid::new_v4()`, `rand`, `std::env` live in the shell |

## Rust traps the rules care about

- **Private means private to the module and its children.** A newtype declared beside the functions that use it is not protected from them. Give each model its own file, and keep the field without `pub`.
- **`#[derive(Deserialize)]` and `#[derive(sqlx::Type)]` bypass the parser.** Derived code sits in the same module, so it fills private fields: `-1` becomes a valid `OrderId`. Derive on wire and row structs in `adapters/`, then convert with `TryFrom`. The same goes for `Default` when the default value is not valid.
- **`_ =>` hides new variants**, and so does `matches!(status, ...)` in a decision. `#[non_exhaustive]` on your own domain enums forces `_ =>` on every other crate, so leave it off in a workspace. Wildcards stay fine for open sets (`&str`, integers, key codes).
- **Integer overflow panics in debug and wraps in release.** Use `checked_add` / `checked_mul` for money and quantities and return a typed failure. `as` truncates silently: use `From` / `TryFrom`.
- **`unwrap`, `expect`, `panic!` and slice indexing** belong in tests or in proven, commented invariants, not on input or error paths. A panic is a bug report, not a failure channel.
- **Rust has no unchecked exceptions, so infrastructure failure is part of the flow's error enum.** Do not collapse it: `.ok()`, `unwrap_or_default()` or `map_err(|_| NotFound)` on an I/O result turns an outage into a domain answer.
- **A blanket `#[from] sqlx::Error` on a flow error** makes `?` swallow the unique violation that should have been `AlreadyExists`, and brings the driver into `application/`. Translate in the adapter.
- **Futures can be dropped at any `.await`.** The server drops the handler when the client disconnects, so a flow may stop between two effects. Keep related writes in one transaction (dropping it rolls back). When the remaining steps must finish anyway, use an outbox or run the flow in `tokio::spawn`.
- **Interior mutability is hidden mutation.** `RefCell`, `Mutex`, `OnceLock`, `LazyLock` and `static` state stay out of the core, even behind `&self`.
- **Traits added for mocking.** A `trait OrderRepository` with one implementation, plus `Arc<dyn ...>` and `async_trait`, is the pass-through layer the core skill warns about. Use the concrete struct; add a trait for a second real implementation.

## Failure strategy

- **Domain failures**: one enum per decision (`CancelRejected`) in `domain/<domain>/decisions/`.
- **Flow failures**: one enum per flow (`CancelOrderError`) that wraps the decision's enum and adds `NotFound`, `Conflict` and `Infrastructure(InfraError)`. `#[from]` on variants with a single meaning keeps `?` linear, so the function body reads like `flow.mmd`.
- **Infrastructure failures**: outbound adapters translate driver errors to `InfraError`, which keeps the cause but no driver type. Each inbound adapter handles the `Infrastructure` variant in one shared function: log the cause chain, answer 503 (or exit code 75).
- **`anyhow`** is for `bootstrap/` and `main`, where the only thing left to do is report. It erases the variants, so keep it out of `domain/`, `application/` and adapter signatures.

Read [references/errors-and-types.md](references/errors-and-types.md) for `InfraError`, accumulating validation errors and typestate.

## Reference slice

Core, `src/domain/orders/models/order.rs`:

```rust
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(i64); // private field: only this module can build one

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("order id must be a positive integer")]
pub struct InvalidOrderId;

impl OrderId {
    pub fn get(self) -> i64 {
        self.0
    }
}

impl TryFrom<i64> for OrderId {
    type Error = InvalidOrderId;

    fn try_from(raw: i64) -> Result<Self, Self::Error> {
        if raw > 0 { Ok(Self(raw)) } else { Err(InvalidOrderId) }
    }
}

impl FromStr for OrderId {
    type Err = InvalidOrderId;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        raw.parse::<i64>().map_err(|_| InvalidOrderId)?.try_into()
    }
}
```

`CustomerId(String)` follows the same pattern through `TryFrom<String>`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Paid,
    Shipped,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub owner: CustomerId,
    pub status: OrderStatus,
}
```

`src/domain/orders/decisions/cancel_order.rs`:

```rust
use crate::domain::orders::models::order::{CustomerId, Order, OrderStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CancelRejected {
    #[error("order already shipped")]
    AlreadyShipped,
    #[error("order already cancelled")]
    AlreadyCancelled,
}

pub fn can_cancel(actor: &CustomerId, order: &Order) -> bool {
    *actor == order.owner
}

/// Consumes the order: the caller cannot keep using the state that was just superseded.
pub fn decide_cancellation(order: Order) -> Result<Order, CancelRejected> {
    match order.status {
        OrderStatus::Pending | OrderStatus::Paid => {
            Ok(Order { status: OrderStatus::Cancelled, ..order })
        }
        OrderStatus::Shipped => Err(CancelRejected::AlreadyShipped),
        OrderStatus::Cancelled => Err(CancelRejected::AlreadyCancelled),
    }
}
```

Shell orchestrator, `src/application/orders/flows/cancel/cancel_order_flow.rs`, statements in the same order as `flow.mmd`:

```rust
use crate::adapters::outbound::db::order_store::OrderStore;
use crate::adapters::outbound::infra_error::InfraError;
use crate::domain::orders::decisions::cancel_order::{
    CancelRejected, can_cancel, decide_cancellation,
};
use crate::domain::orders::models::order::{CustomerId, InvalidOrderId, Order, OrderId};

#[derive(Debug, thiserror::Error)]
pub enum CancelOrderError {
    #[error(transparent)]
    InvalidInput(#[from] InvalidOrderId),
    #[error("order not found")]
    NotFound,
    #[error(transparent)]
    Rejected(#[from] CancelRejected),
    #[error("order changed concurrently")]
    Conflict,
    #[error(transparent)]
    Infrastructure(#[from] InfraError),
}

#[derive(Clone)]
pub struct CancelOrderFlow {
    orders: OrderStore,
}

impl CancelOrderFlow {
    pub fn new(orders: OrderStore) -> Self {
        Self { orders }
    }

    /// `actor` comes from authentication, never from the request payload.
    pub async fn execute(
        &self,
        actor: &CustomerId,
        raw_order_id: &str,
    ) -> Result<Order, CancelOrderError> {
        let id: OrderId = raw_order_id.parse()?; // P
        let loaded = self.orders.load(id).await?.ok_or(CancelOrderError::NotFound)?; // E
        if !can_cancel(actor, &loaded.order) {
            return Err(CancelOrderError::NotFound); // D: no leak
        }
        let cancelled = decide_cancellation(loaded.order)?; // P
        if !self.orders.save_if_version(&cancelled, loaded.version).await? {
            return Err(CancelOrderError::Conflict); // E
        }
        Ok(cancelled)
    }
}
```

`OrderStore` is a concrete, cheaply cloned struct in `adapters/outbound/db/`; see [references/persistence.md](references/persistence.md). Inbound adapters receive the flow already wired by `bootstrap/`, so they never name `adapters/outbound/`.

## Project layout

Organize **layer > domain** in one package with a library and thin binaries. The library is what lets `tests/` reach the code.

```text
repo/
├── AGENTS.md
├── Cargo.toml                            # [lints] shared by every target
├── clippy.toml                           # what the core may not call
├── migrations/
├── src/
│   ├── lib.rs                            # pub mod domain; application; adapters; bootstrap; (tui)
│   ├── main.rs                           # or bin/<tool>.rs: calls bootstrap, nothing else
│   ├── domain/                           # Functional Core
│   │   ├── mod.rs                        # turns on the purity lints
│   │   └── orders/
│   │       ├── models/order.rs           # OrderId, CustomerId, OrderStatus, Order
│   │       └── decisions/cancel_order.rs # rule, typed failures, unit + property tests
│   ├── application/                      # Imperative Shell: orchestrators
│   │   └── orders/flows/cancel/          # (or usecases/)
│   │       ├── cancel_order_flow.rs
│   │       ├── flow.mmd
│   │       └── README.md
│   ├── adapters/
│   │   ├── inbound/
│   │   │   ├── http/                     # cancel_order.rs, auth.rs, errors.rs
│   │   │   └── cli/                      # cancel_order.rs
│   │   └── outbound/                     # concrete-first, by technology
│   │       ├── infra_error.rs
│   │       ├── db/order_store.rs
│   │       ├── http/orders_gateway.rs
│   │       └── fs/session_store.rs
│   ├── tui/cancel_order/                 # optional: state.rs (pure) + screen.rs (ratatui)
│   └── bootstrap/                        # wiring, config, server or CLI start
├── tests/
│   ├── architecture.rs                   # layer-boundary gate
│   └── cancel_order_flow.rs              # integration, Testcontainers
└── acceptance/                           # standalone crate, zero imports from ../src
```

- `mod.rs` files only declare modules. Name files after the use case (`cancel_order_flow.rs`), not after the role alone (`flow.rs`), so search results stay readable.
- `tui/` has the same access as `adapters/inbound/`: `application/` and `domain/` only.
- A small single-domain CLI may omit the `<domain>/` segment. The layer boundaries stay the same.
- When the team wants the compiler to enforce the core boundary, move `domain/` to its own workspace crate whose `Cargo.toml` lists no I/O crate. Orphan rules then apply: map outcomes with functions such as `to_response`, not with `impl IntoResponse for` a type of another crate.

## Tests and gates

| Evidence | Rust default | Details |
|---|---|---|
| Unit (core) | `#[cfg(test)] mod tests` in the decision's file, plain values, no mocks | [testing.md](references/testing.md) |
| Property (core) | `proptest` | [testing.md](references/testing.md) |
| Integration (shell) | `tests/*.rs` with Testcontainers, `wiremock` or `tempfile` | [testing.md](references/testing.md) |
| Adapter mapping | `to_response` / `render` unit tests; `Router::oneshot`; ratatui `TestBackend` | stack reference |
| Acceptance | `cucumber` in the standalone `acceptance/` crate against a deployed env or a built binary | [acceptance-cucumber.md](references/acceptance-cucumber.md) |
| Static | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `tests/architecture.rs` | [build-and-gates.md](references/build-and-gates.md) |

Start test names with the requirement ID they evidence, in snake case: `req_can_02_rejects_shipped_order`.

## References

| File | Read when |
|---|---|
| [references/errors-and-types.md](references/errors-and-types.md) | Writing error enums or `InfraError`, accumulating validation errors, choosing typestate |
| [references/axum.md](references/axum.md) | The shell is axum: routes, auth extractor, 503 mapping, wiring |
| [references/cli-and-tui.md](references/cli-and-tui.md) | The shell is a clap CLI or a ratatui screen |
| [references/persistence.md](references/persistence.md) | Writing outbound adapters: sqlx, transactions and outbox, reqwest with ETag, filesystem |
| [references/testing.md](references/testing.md) | Writing unit, property or integration tests |
| [references/acceptance-cucumber.md](references/acceptance-cucumber.md) | Creating or extending the acceptance crate |
| [references/build-and-gates.md](references/build-and-gates.md) | Setting up lints, the boundary gate and CI commands |
| [assets/clippy.toml](assets/clippy.toml) | Copy to the repository root: calls and types banned in the core |
| [assets/architecture.rs](assets/architecture.rs) | Copy to `tests/`: the layer-boundary gate |

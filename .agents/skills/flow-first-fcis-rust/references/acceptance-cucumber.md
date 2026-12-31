# Acceptance crate: cucumber against a deployed environment

The acceptance suite is a **standalone crate** that tests the system as a black box, through its public HTTP API (`ACCEPTANCE_BASE_URL`) or its built binary (`ACCEPTANCE_CLI_BIN`, run with `tokio::process::Command`). It never depends on the application's crate, so it catches what in-process tests cannot: wiring, configuration, auth, serialization, migrations.

```text
acceptance/
├── Cargo.toml
├── features/orders/cancel-order.feature
└── tests/acceptance/
    ├── main.rs                  # runner, reports, safety guard
    ├── env.rs                   # configuration from environment variables
    ├── world.rs                 # per-scenario state + HTTP driver
    └── cancel_order_steps.rs
```

`src/lib.rs` exists but is empty, because Cargo needs a target.

## `Cargo.toml`

```toml
[package]
name = "acceptance"
version = "0.0.0"
edition = "2024"
publish = false

[workspace] # standalone: keeps the application's workspace from adopting this crate

[dev-dependencies]
cucumber = { version = "0.23.0", features = ["output-junit"] }
futures = "0.3.34"
reqwest = { version = "0.13.6", features = ["json"] }
serde_json = "1.0.158"
tokio = { version = "1.55.1", features = ["macros", "rt-multi-thread"] }

[[test]]
name = "acceptance"
harness = false # cucumber prints its own report
```

Use the current versions (`cargo add --dev`). The empty `[workspace]` table is what keeps the crate out of a parent workspace, so the application's `cargo test` never runs it.

## Runner (`main.rs`)

```rust
mod cancel_order_steps;
mod env;
mod world;

use std::fs::File;

use cucumber::{World as _, WriterExt as _, writer};
use futures::FutureExt as _;

use crate::env::Env;
use crate::world::World;

#[tokio::main]
async fn main() {
    let env = Env::load(); // fail before the first scenario when configuration is missing
    std::fs::create_dir_all("reports").expect("create reports/");
    let junit = File::create("reports/junit.xml").expect("create the JUnit report");

    World::cucumber()
        .before(move |feature, rule, scenario, _world| {
            let destructive = feature
                .tags
                .iter()
                .chain(rule.iter().flat_map(|r| &r.tags))
                .chain(&scenario.tags)
                .any(|tag| tag == "destructive");
            let refuse = destructive && env.name == "production";
            async move {
                assert!(
                    !refuse,
                    "@destructive scenarios never run against production"
                )
            }
            .boxed_local()
        })
        .with_writer(
            writer::Basic::stdout()
                .summarized()
                .tee::<World, _>(writer::JUnit::for_tee(junit, 0))
                .normalized(),
        )
        .fail_on_skipped() // a step without a definition is a failure, not a pass
        .run_and_exit("features")
        .await;
}
```

Three details that are easy to get wrong:

- **The guard is in `before`, not in `filter_run`.** `--tags` on the command line replaces the `filter_run` closure, so a guard there disappears exactly when someone selects tags.
- **`fail_on_skipped()`**: without it, a step with no definition is skipped and the run is green.
- **A tag expression that matches nothing exits with 0.** In CI, check that the summary or `reports/junit.xml` has scenarios.

## World and driver (`world.rs`)

```rust
use reqwest::{Client, Response, StatusCode};
use serde_json::{Value, json};

use crate::env::Env;

/// Per-scenario state plus the HTTP driver. Cucumber builds a fresh one for each scenario.
#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct World {
    http: Client,
    env: Env,
    pub order_id: String,
    pub last: Option<(StatusCode, Value)>,
}

impl World {
    fn new() -> Self {
        Self {
            http: Client::new(),
            env: Env::load(),
            order_id: String::new(),
            last: None,
        }
    }

    pub async fn create_order(&mut self, status: &str) {
        let body = json!({ "reference": self.env.run_id, "status": status });
        let (code, order) = self
            .send(self.http.post(self.url("/test-support/orders")).json(&body))
            .await;
        assert_eq!(code, StatusCode::CREATED, "seeding failed: {order}");
        self.order_id = order["id"].to_string();
    }

    pub async fn cancel_order(&mut self) {
        let path = format!("/orders/{}/cancel", self.order_id);
        self.last = Some(self.send(self.http.post(self.url(&path))).await);
    }

    pub async fn read_order(&self) -> Value {
        self.send(
            self.http
                .get(self.url(&format!("/orders/{}", self.order_id))),
        )
        .await
        .1
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.env.base_url)
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> (StatusCode, Value) {
        let response: Response = request
            .bearer_auth(&self.env.customer_token)
            .send()
            .await
            .expect("service reachable");
        (response.status(), response.json().await.expect("JSON body"))
    }
}
```

`env.rs` reads each variable and panics when one is missing: `ACCEPTANCE_BASE_URL`, `ACCEPTANCE_ENV`, `ACCEPTANCE_RUN_ID`, `ACCEPTANCE_CUSTOMER_TOKEN`. Get tokens through the system's real auth flow for dedicated test users, and keep them in the CI secret store.

## Steps (`cancel_order_steps.rs`)

```rust
use cucumber::{given, then, when};
use reqwest::StatusCode;

use crate::world::World;

#[given(expr = "a(n) {word} order owned by the authenticated customer")]
async fn an_owned_order(world: &mut World, status: String) {
    world.create_order(&status).await;
}

#[when("the customer requests its cancellation")]
async fn request_cancellation(world: &mut World) {
    world.cancel_order().await;
}

#[then("the operation is confirmed")]
async fn confirmed(world: &mut World) {
    let (status, _) = world.last.as_ref().expect("a previous response");
    assert_eq!(*status, StatusCode::OK);
}

#[then(expr = "the operation is rejected with {string}")]
async fn rejected(world: &mut World, code: String) {
    let (status, body) = world.last.as_ref().expect("a previous response");
    assert_eq!(*status, StatusCode::CONFLICT);
    assert_eq!(body["error"], code);
}

#[then(expr = "reading the order shows it {string}")]
async fn order_shows(world: &mut World, expected: String) {
    assert_eq!(world.read_order().await["status"], expected);
}
```

Steps translate Gherkin into driver calls and assertions; `assert!` is right here. In Cucumber expressions, `a(n)` marks optional text, `{word}` and `{string}` capture arguments.

## Running

```sh
ACCEPTANCE_BASE_URL=https://staging.acme.dev ACCEPTANCE_ENV=staging \
ACCEPTANCE_RUN_ID=$CI_RUN_ID ACCEPTANCE_CUSTOMER_TOKEN=... \
  cargo test --manifest-path acceptance/Cargo.toml --test acceptance -- --tags @smoke
```

`cargo test` runs with the crate as working directory, so `features` and `reports` resolve there.

## Rules for the suite

- Features mirror the spec's scenarios. Tag each with its requirement (`@REQ-CAN-02`), plus `@smoke` / `@regression`, and `@destructive` when it must never touch production.
- Each scenario creates its own data, marked with the run id. Scenarios run concurrently by default, so shared records make them flaky.
- Reach states through the public API. When a state is unreachable that way, use a seeding endpoint that exists only outside production (`/test-support/orders` above) and say so in the feature.
- Assert only through the public interface, never with a database query.
- Precise races and injected I/O failures stay in the application's integration tests; the traceability table points there.
- Run after deploy: `@smoke` every time, full regression on schedule or before promotion.

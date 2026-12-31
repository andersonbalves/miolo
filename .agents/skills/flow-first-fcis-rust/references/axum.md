# axum shell

axum lives in `src/adapters/inbound/http/` and `src/bootstrap/`. An inbound module extracts raw input, calls one flow and maps the outcome. `domain/` and `application/` never name `axum`.

## Route (`src/adapters/inbound/http/cancel_order.rs`)

```rust
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::Serialize;

use super::auth::AuthenticatedCustomer;
use super::errors::{error_response, infrastructure_failure};
use crate::application::orders::flows::cancel::cancel_order_flow::{
    CancelOrderError, CancelOrderFlow,
};
use crate::domain::orders::decisions::cancel_order::CancelRejected;
use crate::domain::orders::models::order::Order;

#[derive(Serialize)]
struct CancelledOrderDto {
    id: i64,
    status: &'static str,
}

pub fn routes(flow: CancelOrderFlow) -> Router {
    Router::new().route("/orders/{id}/cancel", post(cancel_order)).with_state(flow)
}

async fn cancel_order(
    State(flow): State<CancelOrderFlow>,
    AuthenticatedCustomer(actor): AuthenticatedCustomer,
    Path(raw_order_id): Path<String>, // raw on purpose: the flow owns validation
) -> Response {
    to_response(flow.execute(&actor, &raw_order_id).await)
}

fn to_response(outcome: Result<Order, CancelOrderError>) -> Response {
    match outcome {
        Ok(order) => {
            Json(CancelledOrderDto { id: order.id.get(), status: "cancelled" }).into_response()
        }
        Err(CancelOrderError::InvalidInput(_)) => {
            error_response(StatusCode::BAD_REQUEST, "invalid_order_id")
        }
        Err(CancelOrderError::NotFound) => error_response(StatusCode::NOT_FOUND, "order_not_found"),
        Err(CancelOrderError::Rejected(CancelRejected::AlreadyShipped)) => {
            error_response(StatusCode::CONFLICT, "already_shipped")
        }
        Err(CancelOrderError::Rejected(CancelRejected::AlreadyCancelled)) => {
            error_response(StatusCode::CONFLICT, "already_cancelled")
        }
        Err(CancelOrderError::Conflict) => {
            error_response(StatusCode::CONFLICT, "concurrent_update")
        }
        Err(CancelOrderError::Infrastructure(e)) => infrastructure_failure(&e),
    }
}
```

- `Path<String>` is deliberate: `Path<OrderId>` or `Path<i64>` would reject bad input inside axum, with its own body, before the flow runs. For JSON bodies, take `Result<Json<Dto>, JsonRejection>` and map the rejection to your 400 contract.
- `to_response` is a plain function, so its mapping is tested without a server or database. `CancelOrderFlow` is `State` because it is a cheap clone; there is no `Arc<dyn ...>`.
- Handler errors such as "the trait `Handler` is not implemented" usually mean that an extractor is in the wrong order (the body goes last) or that the future is not `Send`. `#[axum::debug_handler]` names the reason.

## Authentication (`src/adapters/inbound/http/auth.rs`)

```rust
use axum::extract::FromRequestParts;
use axum::http::{StatusCode, request::Parts};

use crate::domain::orders::models::order::CustomerId;

/// Identity placed in the request extensions by the authentication middleware.
/// Fails closed: a route without that middleware answers 401.
pub struct AuthenticatedCustomer(pub CustomerId);

impl<S: Send + Sync> FromRequestParts<S> for AuthenticatedCustomer {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        parts.extensions.get::<CustomerId>().cloned().map(Self).ok_or(StatusCode::UNAUTHORIZED)
    }
}
```

The middleware (`axum::middleware::from_fn_with_state`) verifies the token and inserts the `CustomerId`. A handler that takes `AuthenticatedCustomer` cannot be reached anonymously, even if someone forgets the layer. axum 0.8 extractors are native `async fn`: no `#[async_trait]`.

## Infrastructure failures (`src/adapters/inbound/http/errors.rs`)

```rust
use std::error::Error;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

pub fn error_response(status: StatusCode, code: &'static str) -> Response {
    (status, Json(json!({ "error": code }))).into_response()
}

/// The one place where infrastructure failures become a response.
pub fn infrastructure_failure(error: &dyn Error) -> Response {
    let causes: Vec<String> =
        std::iter::successors(error.source(), |&e| e.source()).map(ToString::to_string).collect();
    tracing::error!(%error, ?causes, "infrastructure failure");
    error_response(StatusCode::SERVICE_UNAVAILABLE, "unavailable")
}
```

This is the central handler: every `to_response` sends its `Infrastructure` arm here. Log the operation and the causes, never bodies or tokens. A panic closes the connection without a response; add `CatchPanicLayer` from `tower-http` if the project needs a 500.

## Wiring (`src/bootstrap/http.rs`)

```rust
pub fn router(pool: PgPool) -> Router {
    let orders = OrderStore::new(pool);
    Router::new().merge(cancel_order::routes(CancelOrderFlow::new(orders)))
    // .layer(authentication middleware that inserts CustomerId into the extensions)
}

pub async fn serve() -> anyhow::Result<()> {
    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(3))
        .connect(&database_url)
        .await
        .context("connect to the database")?;
    sqlx::migrate!().run(&pool).await.context("run migrations")?;
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.context("bind")?;
    axum::serve(listener, router(pool))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .context("serve")
}
```

`router(pool)` is separate from `serve()` so tests can call it in process.

## Tests

`Router` is a `tower::Service`: `oneshot` drives it without a port. A lazy pool that points to a closed port proves the 503 path with no container:

```rust
fn unreachable_pool() -> PgPool {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy("postgres://nobody@127.0.0.1:1/none")
        .unwrap()
}

fn cancel_request(id: &str) -> Request<Body> {
    Request::post(format!("/orders/{id}/cancel")).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn req_can_05_database_outage_answers_503() {
    let app = router(unreachable_pool()).layer(Extension(customer("alice")));
    let response = app.oneshot(cancel_request("1")).await.unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}
```

Repeat with an `Extension` missing (401) and a malformed id (400). In real tests, send a token through the authentication middleware when the project has one.

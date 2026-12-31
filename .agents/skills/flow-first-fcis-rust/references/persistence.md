# Outbound adapters: SQL, HTTP, filesystem

All outbound I/O lives in `src/adapters/outbound/` by technology. The same rules apply to each:

1. **Concrete-first**: a struct with `async fn` methods. No trait until there is a second real implementation.
2. **Data coming back is untrusted**: rows, upstream JSON and files are rebuilt through the domain constructors. A failure there is `InfraError::Corrupt`.
3. **Translate selectively**: only outcomes with domain meaning become values (`Option`, `bool`, a typed variant). Everything else is `InfraError::Unavailable`.

## sqlx (`src/adapters/outbound/db/order_store.rs`)

```rust
use sqlx::PgPool;

use crate::adapters::outbound::infra_error::InfraError;
use crate::domain::orders::models::order::{CustomerId, Order, OrderId, OrderStatus};

#[derive(Debug)]
pub struct LoadedOrder {
    pub order: Order,
    pub version: i64,
}

#[derive(sqlx::FromRow)]
struct OrderRow {
    id: i64,
    owner: String,
    status: String,
    version: i64,
}

impl TryFrom<OrderRow> for LoadedOrder {
    type Error = InfraError;

    /// Rows are untrusted too: rebuild through the domain constructors.
    fn try_from(row: OrderRow) -> Result<Self, Self::Error> {
        let corrupt = || InfraError::Corrupt { origin: "orders table" };
        Ok(Self {
            order: Order {
                id: OrderId::try_from(row.id).map_err(|_| corrupt())?,
                owner: CustomerId::try_from(row.owner).map_err(|_| corrupt())?,
                status: status_from_db(&row.status).ok_or_else(corrupt)?,
            },
            version: row.version,
        })
    }
}

fn status_to_db(status: OrderStatus) -> &'static str {
    match status {
        OrderStatus::Pending => "pending",
        OrderStatus::Paid => "paid",
        OrderStatus::Shipped => "shipped",
        OrderStatus::Cancelled => "cancelled",
    }
}

fn status_from_db(raw: &str) -> Option<OrderStatus> {
    match raw {
        "pending" => Some(OrderStatus::Pending),
        "paid" => Some(OrderStatus::Paid),
        "shipped" => Some(OrderStatus::Shipped),
        "cancelled" => Some(OrderStatus::Cancelled),
        _ => None,
    }
}
```

```rust
#[derive(Clone)]
pub struct OrderStore {
    pool: PgPool, // already reference-counted: clone it, do not wrap it in Arc
}

impl OrderStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn load(&self, id: OrderId) -> Result<Option<LoadedOrder>, InfraError> {
        sqlx::query_as::<_, OrderRow>("SELECT id, owner, status, version FROM orders WHERE id = $1")
            .bind(id.get())
            .fetch_optional(&self.pool)
            .await
            .map_err(InfraError::unavailable("load order"))?
            .map(LoadedOrder::try_from)
            .transpose()
    }

    /// Compare-and-set: `true` only if exactly one row matched the expected version.
    pub async fn save_if_version(
        &self,
        order: &Order,
        expected_version: i64,
    ) -> Result<bool, InfraError> {
        let done = sqlx::query(
            "UPDATE orders SET status = $1, version = version + 1 WHERE id = $2 AND version = $3",
        )
        .bind(status_to_db(order.status))
        .bind(order.id.get())
        .bind(expected_version)
        .execute(&self.pool)
        .await
        .map_err(InfraError::unavailable("save order"))?;
        Ok(done.rows_affected() == 1)
    }
}
```

- `rows_affected() == 1` is the compare-and-set. Ignoring the result of `execute` is a lost update.
- `query!` / `query_as!` check SQL against the schema at compile time. Prefer them when the project has the setup: a dev database, or a committed `.sqlx/` directory from `cargo sqlx prepare` with `cargo sqlx prepare --check` in CI. The runtime functions above rely on the integration tests for the same proof.
- sqlx 0.9 accepts only `&'static str` as SQL. For dynamic filters use `QueryBuilder` with `push_bind`; `AssertSqlSafe(format!(...))` is an injection risk and needs a justification in review.
- Another ORM or query builder in the project (Diesel, SeaORM) keeps its models in `adapters/outbound/db/`; the compare-and-set and the conversion stay the same.

### Constraint with domain meaning

```rust
#[derive(Debug, thiserror::Error)]
pub enum InsertOrderError {
    #[error("order already exists")]
    AlreadyExists,
    #[error(transparent)]
    Infrastructure(#[from] InfraError),
}
```

```rust
pub async fn insert(&self, order: &Order) -> Result<(), InsertOrderError> {
    let inserted =
        sqlx::query("INSERT INTO orders (id, owner, status, version) VALUES ($1, $2, $3, 1)")
            .bind(order.id.get())
            .bind(order.owner.as_str())
            .bind(status_to_db(order.status))
            .execute(&self.pool)
            .await;
    match inserted {
        Ok(_) => Ok(()),
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("orders_pkey") => {
            Err(InsertOrderError::AlreadyExists)
        }
        Err(e) => Err(InfraError::unavailable("insert order")(e).into()),
    }
}
```

Match the constraint name, not just "unique violation": a table may have several.

### Transactions

Writes that must commit together belong in one store method, which keeps `sqlx` out of `application/`:

```rust
/// State change and outbox row commit together, or not at all.
pub async fn save_with_event(
    &self,
    order: &Order,
    expected_version: i64,
    event: &serde_json::Value,
) -> Result<bool, InfraError> {
    let unavailable = || InfraError::unavailable("save order with event");
    let mut tx = self.pool.begin().await.map_err(unavailable())?;
    let done = sqlx::query(
        "UPDATE orders SET status = $1, version = version + 1 WHERE id = $2 AND version = $3",
    )
    .bind(status_to_db(order.status))
    .bind(order.id.get())
    .bind(expected_version)
    .execute(&mut *tx)
    .await
    .map_err(unavailable())?;
    if done.rows_affected() != 1 {
        return Ok(false); // dropping `tx` rolls back
    }
    sqlx::query("INSERT INTO outbox (payload) VALUES ($1::jsonb)")
        .bind(event.to_string())
        .execute(&mut *tx)
        .await
        .map_err(unavailable())?;
    tx.commit().await.map_err(unavailable())?;
    Ok(true)
}
```

Dropping the transaction rolls it back, on `?`, on early return and when the request is cancelled. Do not hold it across HTTP or queue calls: write the outbox row and publish after commit.

## HTTP gateway (`src/adapters/outbound/http/orders_gateway.rs`)

Serde derives stay on the DTO:

```rust
/// Wire format. Serde derives stay here, never on domain types.
#[derive(Serialize, Deserialize)]
struct OrderDto {
    id: i64,
    owner: String,
    status: StatusDto,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StatusDto {
    Pending,
    Paid,
    Shipped,
    Cancelled,
}
```

```rust
const CORRUPT: InfraError = InfraError::Corrupt { origin: "orders API" };

#[derive(Clone)]
pub struct OrdersGateway {
    http: Client, // built once in bootstrap, with a timeout
    base_url: String,
}

impl OrdersGateway {
    pub fn new(http: Client, base_url: String) -> Self {
        Self { http, base_url }
    }

    fn url(&self, id: OrderId) -> String {
        format!("{}/orders/{}", self.base_url, id.get())
    }

    pub async fn load(&self, id: OrderId) -> Result<Option<FetchedOrder>, InfraError> {
        let unavailable = || InfraError::unavailable("GET order");
        let response = self.http.get(self.url(id)).send().await.map_err(unavailable())?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let response = response.error_for_status().map_err(unavailable())?;
        let etag = response
            .headers()
            .get(header::ETAG)
            .and_then(|v| v.to_str().ok())
            .ok_or(CORRUPT)? // without it the write could not be conditional
            .to_owned();
        let body = response.bytes().await.map_err(unavailable())?;
        let dto: OrderDto = serde_json::from_slice(&body).map_err(|_| CORRUPT)?;
        Ok(Some(FetchedOrder {
            order: Order {
                id: OrderId::try_from(dto.id).map_err(|_| CORRUPT)?,
                owner: CustomerId::try_from(dto.owner).map_err(|_| CORRUPT)?,
                status: dto.status.into(),
            },
            etag,
        }))
    }

    /// Conditional write: `false` when the resource changed since `etag` was read.
    pub async fn save_if_match(&self, order: &Order, etag: &str) -> Result<bool, InfraError> {
        let unavailable = || InfraError::unavailable("PUT order");
        let response = self
            .http
            .put(self.url(order.id))
            .header(header::IF_MATCH, etag)
            .json(&OrderDto {
                id: order.id.get(),
                owner: order.owner.as_str().to_owned(),
                status: order.status.into(),
            })
            .send()
            .await
            .map_err(unavailable())?;
        if response.status() == StatusCode::PRECONDITION_FAILED {
            return Ok(false);
        }
        response.error_for_status().map_err(unavailable())?;
        Ok(true)
    }
}
```

- `StatusDto` converts to `OrderStatus` with an exhaustive `From` in each direction.
- reqwest has no default timeout. Set one on the `Client` in `bootstrap/`, and reuse that client: it holds the connection pool.
- `send()` succeeds on 4xx and 5xx. Check the statuses with domain meaning, then call `error_for_status()`.
- reqwest errors print the URL. If it can hold secrets, call `.without_url()` before wrapping the error.

## Filesystem (`src/adapters/outbound/fs/session_store.rs`)

```rust
/// `None` when nobody is logged in; permission and disk errors stay infrastructure failures.
pub fn load_session(path: &Path) -> Result<Option<CustomerId>, InfraError> {
    match std::fs::read_to_string(path) {
        Ok(raw) => CustomerId::try_from(raw.trim().to_owned())
            .map(Some)
            .map_err(|_| InfraError::Corrupt { origin: "session file" }),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(InfraError::unavailable("read session")(e)),
    }
}
```

`std::fs` is fine in a CLI. In a server use `tokio::fs` or `spawn_blocking`, because blocking a worker thread stalls other requests. Run subprocesses with `Command::new(program).args([...])`, never through a shell with untrusted arguments.

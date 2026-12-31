# Testing in Rust

`cargo test` and `proptest` are the defaults. Keep `cargo nextest`, `rstest` or `insta` if the project already uses them.

## Unit and property tests (core)

They sit at the end of the decision's file, so rule and evidence change together:

```rust
#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::domain::orders::models::order::OrderId;

    fn an_order(status: OrderStatus) -> Order {
        Order {
            id: OrderId::try_from(10).unwrap(),
            owner: CustomerId::try_from("alice".to_owned()).unwrap(),
            status,
        }
    }

    #[test]
    fn req_can_01_paid_order_becomes_cancelled() {
        let cancelled = decide_cancellation(an_order(OrderStatus::Paid)).unwrap();
        assert_eq!(cancelled, an_order(OrderStatus::Cancelled));
    }

    #[test]
    fn req_can_02_rejects_shipped_order() {
        assert_eq!(
            decide_cancellation(an_order(OrderStatus::Shipped)),
            Err(CancelRejected::AlreadyShipped)
        );
    }

    #[test]
    fn req_can_03_only_the_owner_can_cancel() {
        let bob = CustomerId::try_from("bob".to_owned()).unwrap();
        let order = an_order(OrderStatus::Pending);
        assert!(can_cancel(&order.owner, &order));
        assert!(!can_cancel(&bob, &order));
    }

    fn order_with(status: impl Strategy<Value = OrderStatus>) -> impl Strategy<Value = Order> {
        (1..=i64::MAX, "[a-z0-9]{1,20}", status).prop_map(|(id, owner, status)| Order {
            id: OrderId::try_from(id).unwrap(),
            owner: CustomerId::try_from(owner).unwrap(),
            status,
        })
    }

    proptest! {
        #[test]
        fn req_can_01_keeps_identity_and_cannot_repeat(
            original in order_with(prop_oneof![Just(OrderStatus::Pending), Just(OrderStatus::Paid)]),
        ) {
            let cancelled = decide_cancellation(original.clone()).unwrap();
            prop_assert_eq!(cancelled.id, original.id);
            prop_assert_eq!(&cancelled.owner, &original.owner);
            prop_assert_eq!(cancelled.status, OrderStatus::Cancelled);
            prop_assert_eq!(decide_cancellation(cancelled), Err(CancelRejected::AlreadyCancelled));
        }

        #[test]
        fn req_can_02_rejects_every_ineligible_state(
            order in order_with(prop_oneof![Just(OrderStatus::Shipped), Just(OrderStatus::Cancelled)]),
        ) {
            prop_assert!(decide_cancellation(order).is_err());
        }
    }
}
```

- Inside `proptest!` use `prop_assert!` / `prop_assert_eq!`: plain `assert!` also fails the test, but prints a panic for every shrinking step.
- Generate domain values through their constructors with `prop_map`. `any::<i64>()` plus `prop_filter` rejects many cases and can abort the test.
- proptest writes failing cases to `proptest-regressions/`. Commit it, and add the shrunk case as a named unit test.
- Every state must appear in at least one property. Derive properties from the rule: preservation, closure, no repeat, round-trip, conservation.
- "Input unchanged" needs no assertion when the function takes a value or `&T` without interior mutability: the compiler proves it.
- A `mockall` import in `domain/` means that an effect leaked into the core.

## Integration tests (shell)

Files in `tests/` see only the library's public API. Start Postgres with real migrations:

```rust
/// Keep the container alive: dropping it stops the database.
struct Db {
    pool: PgPool,
    _container: ContainerAsync<Postgres>,
}

async fn start_db() -> Db {
    let container = Postgres::default().with_tag("16.6").start().await.unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    let pool = PgPool::connect(&url).await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    Db { pool, _container: container }
}
```

Use the `testcontainers` re-exported by `testcontainers-modules`, so the versions match. Pin the image tag to the production major version.

What every write flow must prove:

```rust
#[tokio::test]
async fn cancel_order_against_postgres() {
    let db = start_db().await;
    let store = OrderStore::new(db.pool.clone());
    let flow = CancelOrderFlow::new(store.clone());
    let alice = customer("alice");

    // REQ-CAN-01: an eligible order is cancelled and versioned
    store.insert(&order(1, "alice", OrderStatus::Paid)).await.unwrap();
    assert_eq!(flow.execute(&alice, "1").await.unwrap().status, OrderStatus::Cancelled);
    assert_eq!(row(&db.pool, 1).await, ("cancelled".to_owned(), 2));

    // REQ-CAN-02: a rejection writes nothing
    store.insert(&order(2, "alice", OrderStatus::Shipped)).await.unwrap();
    assert!(matches!(
        flow.execute(&alice, "2").await,
        Err(CancelOrderError::Rejected(CancelRejected::AlreadyShipped))
    ));
    assert_eq!(row(&db.pool, 2).await, ("shipped".to_owned(), 1));

    // REQ-CAN-03: another customer's order looks like a missing one
    store.insert(&order(3, "bob", OrderStatus::Pending)).await.unwrap();
    for id in ["3", "999"] {
        assert!(matches!(flow.execute(&alice, id).await, Err(CancelOrderError::NotFound)));
    }

    // REQ-CAN-04: a stale version does not overwrite a concurrent change
    store.insert(&order(4, "alice", OrderStatus::Pending)).await.unwrap();
    let loaded = store.load(OrderId::try_from(4).unwrap()).await.unwrap().unwrap();
    sqlx::query("UPDATE orders SET status = 'shipped', version = 2 WHERE id = 4")
        .execute(&db.pool)
        .await
        .unwrap();
    let cancelled = decide_cancellation(loaded.order).unwrap();
    assert!(!store.save_if_version(&cancelled, loaded.version).await.unwrap());
    // ... assert the row still says "shipped", version 2
}
```

One container per test function costs seconds. Group scenarios as above, with unique ids, or share a container and create one database per test. A `static` container is never dropped, so it outlives the test process.

Infrastructure failure (REQ-CAN-05) needs no container: see the unreachable pool in [axum.md](axum.md).

### HTTP gateways

`wiremock` serves real HTTP on a random port:

```rust
#[tokio::test]
async fn gateway_uses_etag_and_never_hides_5xx() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/orders/1"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", "\"v1\"")
                .set_body_json(serde_json::json!({"id": 1, "owner": "alice", "status": "paid"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/orders/1"))
        .and(header("if-match", "\"v1\""))
        .respond_with(ResponseTemplate::new(412))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/orders/2"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/orders/3"))
        .respond_with(
            ResponseTemplate::new(200).insert_header("etag", "x").set_body_json(
                serde_json::json!({"id": 3, "owner": "alice", "status": "exploded"}),
            ),
        )
        .mount(&server)
        .await;
    let gateway = gateway(&server);
    let id = |n: i64| OrderId::try_from(n).unwrap();

    let fetched = gateway.load(id(1)).await.unwrap().unwrap();
    assert!(!gateway.save_if_match(&fetched.order, &fetched.etag).await.unwrap());
    assert!(matches!(gateway.load(id(2)).await, Err(InfraError::Unavailable { .. })));
    assert!(matches!(gateway.load(id(3)).await, Err(InfraError::Corrupt { .. })));
    assert!(gateway.load(id(4)).await.unwrap().is_none());
}
```

For files, use `tempfile::tempdir()`. For a whole binary, use `assert_cmd` with `cargo_bin_cmd!`.

## Naming and location

- Unit and property: `mod tests` in `src/domain/<domain>/decisions/<use_case>.rs`.
- Adapter mapping: `mod tests` in the adapter's file, against `to_response` / `render`.
- Integration: `tests/<use_case>_flow.rs`. Each file in `tests/` is a separate binary to link, so group by use case.
- Names start with the requirement ID in snake case (`req_can_04_...`).

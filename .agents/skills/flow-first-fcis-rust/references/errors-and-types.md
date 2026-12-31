# Errors and types

## Parsing at the boundary

`TryFrom` / `FromStr` with a private field is the whole pattern: no `new_unchecked`, no `From<i64>`. Use a unit struct as the error when there is one reason to fail, an enum when the caller must tell reasons apart. Expose the inner value through a getter (`get()`, `as_str()`), not `Deref`, which brings back every operation of the raw type.

When the boundary is JSON, deserialize into a DTO with primitive fields and convert:

- a body that is not valid JSON or has the wrong shape is the transport's failure (400 in the adapter);
- a well-formed body with an invalid value is the flow's `InvalidInput`.

## `InfraError`

One type shared by the outbound adapters (`src/adapters/outbound/infra_error.rs`). It keeps the cause for logs and hides the driver from `application/`:

```rust
use std::error::Error;

/// Infrastructure failure, stripped of driver types so `application/` never sees `sqlx` or `reqwest`.
#[derive(Debug, thiserror::Error)]
pub enum InfraError {
    #[error("{operation} failed")]
    Unavailable {
        operation: &'static str,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("corrupt data from {origin}")]
    Corrupt { origin: &'static str },
}

impl InfraError {
    /// Use as `.map_err(InfraError::unavailable("load order"))`.
    pub fn unavailable<E>(operation: &'static str) -> impl FnOnce(E) -> Self
    where
        E: Into<Box<dyn Error + Send + Sync>>,
    {
        move |source| Self::Unavailable { operation, source: source.into() }
    }
}
```

- Naming the operation at the call site is what makes a 503 log useful, and it is why there is no `From<sqlx::Error>`.
- `Corrupt` means stored or upstream data broke its contract. It is not the user's validation error, so it goes the 503 way.
- Do not derive `Clone` or `PartialEq` on flow errors that carry a source. Tests assert with `matches!`.

## Accumulating validation errors

`?` stops at the first failure. When a form or import must report them all, match on every result at once. No crate is needed:

```rust
pub fn validate_signup(name: &str, email: &str) -> Result<Signup, Vec<SignupError>> {
    match (Name::parse(name), Email::parse(email)) {
        (Ok(name), Ok(email)) => Ok(Signup { name, email }),
        (name, email) => Err([name.err(), email.err()].into_iter().flatten().collect()),
    }
}
```

The `(Ok, Ok)` arm is the only one that builds a `Signup`, so a forgotten check does not compile.

## Climbing the type ladder

Start with an enum for the state. Move data into the variant when it exists only in that state (`Shipped { tracking: TrackingCode }`), instead of an `Option` that is "always set when shipped".

Use typestate when the program holds a value across several steps and calling them out of order must not compile:

```rust
pub struct Draft;
pub struct Published {
    by: CustomerId,
}
pub struct Article<S> {
    title: String,
    state: S,
}
impl Article<Draft> {
    pub fn publish(self, by: CustomerId) -> Article<Published> {
        Article { title: self.title, state: Published { by } }
    }
}
```

It does not fit entities loaded from storage: the state is known only at run time, so you end up with an enum over the typestates. Prefer the enum there.

## Ownership as evidence

A transition that takes `Order` by value leaves the caller without the old state, so "used the stale order after cancelling" does not compile. Take `&Order` for questions (`can_cancel`), and by value for transitions. If a caller needs the original after a rejection, put it in the error variant or let the caller clone it visibly.

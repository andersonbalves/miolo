//! Orchestration of use cases and external effects.
//! Deterministic decisions. Supply time, identifiers and external state as values.
#![no_std]
#![deny(
    clippy::disallowed_methods,
    clippy::disallowed_macros,
    clippy::disallowed_types
)]

extern crate alloc;

pub mod runtime;

pub mod indexing;

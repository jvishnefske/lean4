//! Pure Rust runtime for Lean 4 code generation
//!
//! This crate provides all necessary primitives for executing Lean 4 code
//! compiled to Rust. It includes object representation, memory management,
//! primitive operations, and task scheduling.
//!
//! # Architecture
//!
//! - `object`: Core `LeanValue` enum and object representation
//! - `alloc`: Memory allocation and deallocation strategies
//! - `primitives`: Operations on Nat, Array, String, and other built-ins
//! - `task`: Concurrency and task management
//!
//! # Safety
//!
//! The runtime assumes that generated code correctly uses the API.
//! Violations of the ownership contract (e.g., double-free) may result
//! in undefined behavior.

pub mod object;
pub mod alloc;
pub mod primitives;
pub mod task;

pub use object::LeanValue;
pub use alloc::{allocate_ctor, free_value};
pub use primitives::{nat, array, string_ops};
pub use task::{spawn_task, TaskHandle};

/// Version of the lean-runtime library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
}

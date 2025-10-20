//! Memory allocation and management
//!
//! This module provides allocation strategies for Lean objects.
//! The primary strategy is stack-based with Rust's native ownership model,
//! delegating all memory management to Rust's allocator and Drop trait.
//!
//! For scenarios requiring shared ownership across thread boundaries,
//! `Arc<Mutex<LeanValue>>` patterns are recommended.

use crate::object::LeanValue;
use std::sync::{Arc, Mutex};

/// Allocate a constructor object
///
/// This is a simple wrapper around `LeanValue::new_ctor` that provides
/// a familiar "allocate" interface for generated code.
pub fn allocate_ctor(type_id: u32, ctor_idx: u32, fields: Vec<LeanValue>) -> LeanValue {
    LeanValue::new_ctor(type_id, ctor_idx, fields)
}

/// Allocate an array
pub fn allocate_array(elements: Vec<LeanValue>) -> LeanValue {
    LeanValue::Array(elements)
}

/// Allocate a string
pub fn allocate_string(s: String) -> LeanValue {
    LeanValue::String(s)
}

/// Allocate a closure (partial application)
pub fn allocate_closure(fn_id: u32, arity: usize, args: Vec<LeanValue>) -> LeanValue {
    LeanValue::new_closure(fn_id, arity, args)
}

/// "Free" a value - in Rust this is implicit via Drop
///
/// This function exists for symmetry with the C API but does nothing,
/// as Rust's RAII automatically deallocates when values go out of scope.
/// This can be used for explicit deallocation if needed for debugging.
#[inline]
pub fn free_value(_value: LeanValue) {
    // Rust automatically drops the value when this function returns
    // and all references are gone
}

/// Reference-counted wrapper for values that need to be shared
///
/// Used when the same value needs to be referenced from multiple places.
/// This is the Rust equivalent of Lean's reference counting, but automatic.
pub type SharedValue = Arc<Mutex<LeanValue>>;

/// Create a shared reference to a value
pub fn make_shared(value: LeanValue) -> SharedValue {
    Arc::new(Mutex::new(value))
}

/// Clone a shared reference (increments reference count)
pub fn share_clone(shared: &SharedValue) -> SharedValue {
    Arc::clone(shared)
}

/// Convenience: extract value from shared reference (may panic if poisoned)
pub fn get_shared(shared: &SharedValue) -> Option<LeanValue> {
    shared.lock().ok().map(|guard| guard.clone())
}

/// Object pool allocator (optional optimization)
///
/// For high-performance scenarios, objects can be allocated from a pool
/// rather than the global allocator. This reduces allocation overhead.
pub struct ObjectPool {
    // Simplified: could be extended with actual pooling logic
}

impl ObjectPool {
    pub fn new() -> Self {
        ObjectPool {}
    }

    pub fn allocate(&self, type_id: u32, ctor_idx: u32, fields: Vec<LeanValue>) -> LeanValue {
        // Currently delegates to standard allocation
        // Could be optimized with actual pooling
        allocate_ctor(type_id, ctor_idx, fields)
    }

    pub fn free(&self, _value: LeanValue) {
        // Pooling would track freed objects for reuse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allocate_constructor() {
        let fields = vec![LeanValue::Int(42)];
        let obj = allocate_ctor(1, 0, fields);
        assert!(obj.is_constructor());
    }

    #[test]
    fn test_allocate_array() {
        let arr = allocate_array(vec![LeanValue::Int(1), LeanValue::Int(2)]);
        assert!(arr.is_array());
        assert_eq!(arr.as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_allocate_string() {
        let s = allocate_string("hello".to_string());
        assert!(s.is_string());
        assert_eq!(s.as_string(), Some("hello"));
    }

    #[test]
    fn test_shared_value() {
        let val = LeanValue::Int(42);
        let shared = make_shared(val);
        let shared2 = share_clone(&shared);

        let v1 = get_shared(&shared);
        let v2 = get_shared(&shared2);

        assert_eq!(v1.and_then(|v| v.as_int()), Some(42));
        assert_eq!(v2.and_then(|v| v.as_int()), Some(42));
    }

    #[test]
    fn test_object_pool() {
        let pool = ObjectPool::new();
        let obj = pool.allocate(1, 0, vec![LeanValue::Bool(true)]);
        assert!(obj.is_constructor());
    }
}

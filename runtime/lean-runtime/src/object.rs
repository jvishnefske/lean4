//! Core Lean object representation
//!
//! This module defines `LeanValue`, the primary abstraction for all Lean objects.
//! It uses Rust's enum to represent different value types, allowing for
//! type-safe manipulation without explicit downcasting or void pointers.

use num_bigint::BigUint;

/// The main Lean value representation
///
/// This enum captures all possible Lean runtime values. Each variant
/// represents a different category of object that Lean code can work with.
#[derive(Clone, Debug)]
pub enum LeanValue {
    /// Constructor: an algebraic data type instance
    ///
    /// Fields:
    /// - `type_id`: Unique identifier for the constructor type
    /// - `ctor_idx`: Constructor index within the type (discriminant)
    /// - `fields`: The data fields of this constructor instance
    Constructor {
        type_id: u32,
        ctor_idx: u32,
        fields: Box<[LeanValue]>,
    },

    /// Closure: a partial application or function object
    ///
    /// Represents a function with some arguments already applied.
    /// Fields:
    /// - `fn_id`: Identifier for the underlying function
    /// - `arity`: Total number of arguments needed to fully apply
    /// - `captured_args`: Arguments already bound to this closure
    Closure {
        fn_id: u32,
        arity: usize,
        captured_args: Box<[LeanValue]>,
    },

    /// Homogeneous array of Lean values
    Array(Vec<LeanValue>),

    /// UTF-8 encoded string
    String(String),

    /// Arbitrary precision integer
    Int(i64),

    /// Arbitrary precision natural number (unsigned)
    Nat(BigUint),

    /// Boolean value (true or false)
    Bool(bool),

    /// Unit value (carries no information)
    Unit,
}

impl LeanValue {
    /// Create a new constructor object
    pub fn new_ctor(type_id: u32, ctor_idx: u32, fields: Vec<LeanValue>) -> Self {
        LeanValue::Constructor {
            type_id,
            ctor_idx,
            fields: fields.into_boxed_slice(),
        }
    }

    /// Create a new closure (partial application)
    pub fn new_closure(fn_id: u32, arity: usize, captured_args: Vec<LeanValue>) -> Self {
        LeanValue::Closure {
            fn_id,
            arity,
            captured_args: captured_args.into_boxed_slice(),
        }
    }

    /// Access a field of a constructor by index
    ///
    /// Returns `None` if the value is not a constructor or the index is out of bounds.
    pub fn proj(&self, field_idx: usize) -> Option<&LeanValue> {
        match self {
            LeanValue::Constructor { fields, .. } => fields.get(field_idx),
            _ => None,
        }
    }

    /// Mutably access a field of a constructor by index
    ///
    /// Returns `None` if the value is not a constructor or the index is out of bounds.
    /// Note: Due to the immutability of `Box<[T]>`, this is not yet implemented.
    /// Use `reuse` for destructive updates instead.
    #[allow(dead_code)]
    pub fn proj_mut(&mut self, _field_idx: usize) -> Option<&mut LeanValue> {
        match self {
            LeanValue::Constructor { .. } => {
                // Convert boxed slice to mutable: requires unsafe since Box<[T]> is immutable
                // In practice, we'd need to restructure or use Arc<Mutex<...>> for shared mutation
                None // Not yet implemented
            }
            _ => None,
        }
    }

    /// Apply additional arguments to a closure, reducing its arity
    ///
    /// If the closure reaches arity 0, it would be fully applied.
    /// This function does not execute the closure; that's left to the compiled code.
    pub fn apply(&self, new_args: Vec<LeanValue>) -> Option<LeanValue> {
        match self {
            LeanValue::Closure {
                fn_id,
                arity,
                captured_args,
            } => {
                let mut combined = captured_args.to_vec();
                combined.extend(new_args);
                let new_arity = if *arity > combined.len() {
                    arity - combined.len()
                } else {
                    0
                };
                Some(LeanValue::Closure {
                    fn_id: *fn_id,
                    arity: new_arity,
                    captured_args: combined.into_boxed_slice(),
                })
            }
            _ => None,
        }
    }

    /// In-place update: destructively replace a constructor's structure
    ///
    /// This is the Rust equivalent of the `reuse` IR instruction.
    /// Because `self` is moved into this method and is unique (owned),
    /// Rust's borrow checker guarantees it's safe to reuse the allocation.
    pub fn reuse(self, new_ctor_idx: u32, new_fields: Vec<LeanValue>) -> LeanValue {
        match self {
            LeanValue::Constructor { type_id, .. } => {
                // In a real implementation, we might try to reuse the underlying
                // allocation. For now, we allocate fresh.
                LeanValue::Constructor {
                    type_id,
                    ctor_idx: new_ctor_idx,
                    fields: new_fields.into_boxed_slice(),
                }
            }
            _ => {
                // If not a constructor, just return a fresh constructor
                LeanValue::Constructor {
                    type_id: 0,
                    ctor_idx: new_ctor_idx,
                    fields: new_fields.into_boxed_slice(),
                }
            }
        }
    }

    /// Query predicates
    pub fn is_unit(&self) -> bool {
        matches!(self, LeanValue::Unit)
    }

    pub fn is_constructor(&self) -> bool {
        matches!(self, LeanValue::Constructor { .. })
    }

    pub fn is_closure(&self) -> bool {
        matches!(self, LeanValue::Closure { .. })
    }

    pub fn is_array(&self) -> bool {
        matches!(self, LeanValue::Array(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, LeanValue::String(_))
    }

    /// Type conversions / accessors (returning None for wrong types)
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            LeanValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            LeanValue::Int(i) => Some(*i),
            _ => None,
        }
    }

    pub fn as_nat(&self) -> Option<&BigUint> {
        match self {
            LeanValue::Nat(n) => Some(n),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            LeanValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[LeanValue]> {
        match self {
            LeanValue::Array(arr) => Some(arr),
            _ => None,
        }
    }

    pub fn as_array_mut(&mut self) -> Option<&mut Vec<LeanValue>> {
        match self {
            LeanValue::Array(arr) => Some(arr),
            _ => None,
        }
    }

    pub fn as_closure(&self) -> Option<(&u32, usize, &[LeanValue])> {
        match self {
            LeanValue::Closure {
                fn_id,
                arity,
                captured_args,
            } => Some((fn_id, *arity, captured_args)),
            _ => None,
        }
    }

    /// Get string representation for debugging
    pub fn to_debug_string(&self) -> String {
        match self {
            LeanValue::Unit => "()".to_string(),
            LeanValue::Bool(b) => b.to_string(),
            LeanValue::Int(i) => i.to_string(),
            LeanValue::Nat(n) => n.to_string(),
            LeanValue::String(s) => format!("\"{}\"", s),
            LeanValue::Array(arr) => {
                let elements = arr
                    .iter()
                    .map(|v| v.to_debug_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("[{}]", elements)
            }
            LeanValue::Constructor {
                type_id,
                ctor_idx,
                fields,
            } => {
                let field_strs = fields
                    .iter()
                    .map(|v| v.to_debug_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Constructor(type={}, idx={}, fields=[{}])", type_id, ctor_idx, field_strs)
            }
            LeanValue::Closure {
                fn_id,
                arity,
                captured_args,
            } => {
                let arg_strs = captured_args
                    .iter()
                    .map(|v| v.to_debug_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Closure(fn={}, arity={}, args=[{}])", fn_id, arity, arg_strs)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constructor_creation() {
        let fields = vec![LeanValue::Bool(true), LeanValue::Int(42)];
        let ctor = LeanValue::new_ctor(1, 0, fields);
        assert!(ctor.is_constructor());
    }

    #[test]
    fn test_constructor_projection() {
        let fields = vec![LeanValue::Bool(true), LeanValue::Int(42)];
        let ctor = LeanValue::new_ctor(1, 0, fields);

        assert_eq!(ctor.proj(0).unwrap().as_bool(), Some(true));
        assert_eq!(ctor.proj(1).unwrap().as_int(), Some(42));
        assert!(ctor.proj(2).is_none());
    }

    #[test]
    fn test_closure_creation() {
        let closure = LeanValue::new_closure(5, 3, vec![LeanValue::Int(10)]);
        assert!(closure.is_closure());

        let (fn_id, arity, args) = closure.as_closure().unwrap();
        assert_eq!(*fn_id, 5u32);
        assert_eq!(arity, 3);
        assert_eq!(args.len(), 1);
    }

    #[test]
    fn test_reuse_pattern() {
        let original = LeanValue::new_ctor(1, 0, vec![LeanValue::Int(1), LeanValue::Int(2)]);
        let reused = original.reuse(1, vec![LeanValue::Int(3), LeanValue::Int(4)]);

        assert!(reused.is_constructor());
        assert_eq!(reused.proj(0).unwrap().as_int(), Some(3));
        assert_eq!(reused.proj(1).unwrap().as_int(), Some(4));
    }

    #[test]
    fn test_array_operations() {
        let arr = LeanValue::Array(vec![
            LeanValue::Int(1),
            LeanValue::Int(2),
            LeanValue::Int(3),
        ]);

        assert!(arr.is_array());
        let elements = arr.as_array().unwrap();
        assert_eq!(elements.len(), 3);
        assert_eq!(elements[0].as_int(), Some(1));
    }

    #[test]
    fn test_type_conversions() {
        let bool_val = LeanValue::Bool(true);
        assert_eq!(bool_val.as_bool(), Some(true));
        assert!(bool_val.as_int().is_none());

        let int_val = LeanValue::Int(-42);
        assert_eq!(int_val.as_int(), Some(-42));
        assert!(int_val.as_bool().is_none());
    }
}

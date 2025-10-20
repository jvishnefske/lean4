//! Primitive operations on built-in types
//!
//! This module provides implementations for operations on Nat, Array, String,
//! and other primitive types. These are the functions that generated Rust code
//! will call to perform operations on values.

use crate::object::LeanValue;
use num_bigint::BigUint;

// ============================================================================
// Natural Number (Nat) Operations
// ============================================================================

pub mod nat {
    use super::*;

    /// Add two natural numbers
    pub fn add(a: &BigUint, b: &BigUint) -> BigUint {
        a + b
    }

    /// Subtract two natural numbers (saturating at 0)
    pub fn sub(a: &BigUint, b: &BigUint) -> BigUint {
        if a >= b {
            a - b
        } else {
            BigUint::from(0u32)
        }
    }

    /// Multiply two natural numbers
    pub fn mul(a: &BigUint, b: &BigUint) -> BigUint {
        a * b
    }

    /// Divide two natural numbers (returns 0 if dividing by 0)
    pub fn div(a: &BigUint, b: &BigUint) -> BigUint {
        if b == &BigUint::from(0u32) {
            BigUint::from(0u32)
        } else {
            a / b
        }
    }

    /// Modulo operation (returns 0 if modulo by 0)
    pub fn rem(a: &BigUint, b: &BigUint) -> BigUint {
        if b == &BigUint::from(0u32) {
            BigUint::from(0u32)
        } else {
            a % b
        }
    }

    /// Compare two natural numbers
    /// Returns: -1 if a < b, 0 if a == b, 1 if a > b
    pub fn cmp(a: &BigUint, b: &BigUint) -> i32 {
        match a.cmp(b) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    /// Check equality
    pub fn eq(a: &BigUint, b: &BigUint) -> bool {
        a == b
    }

    /// Check if a < b
    pub fn lt(a: &BigUint, b: &BigUint) -> bool {
        a < b
    }

    /// Check if a <= b
    pub fn le(a: &BigUint, b: &BigUint) -> bool {
        a <= b
    }

    /// Convert Nat to string for printing
    pub fn to_string(n: &BigUint) -> String {
        n.to_string()
    }
}

// ============================================================================
// Integer (Int) Operations
// ============================================================================

pub mod int {
    /// Add two integers
    pub fn add(a: i64, b: i64) -> i64 {
        a.wrapping_add(b)
    }

    /// Subtract two integers
    pub fn sub(a: i64, b: i64) -> i64 {
        a.wrapping_sub(b)
    }

    /// Multiply two integers
    pub fn mul(a: i64, b: i64) -> i64 {
        a.wrapping_mul(b)
    }

    /// Divide two integers (panics on divide by zero or overflow)
    pub fn div(a: i64, b: i64) -> i64 {
        if b == 0 {
            panic!("division by zero");
        }
        a.wrapping_div(b)
    }

    /// Compare two integers
    pub fn cmp(a: i64, b: i64) -> i32 {
        match a.cmp(&b) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    /// Negate an integer
    pub fn neg(a: i64) -> i64 {
        a.wrapping_neg()
    }
}

// ============================================================================
// Array Operations
// ============================================================================

pub mod array {
    use super::*;

    /// Get the length of an array
    pub fn len(arr: &[LeanValue]) -> usize {
        arr.len()
    }

    /// Get element at index (panics if out of bounds)
    pub fn get(arr: &[LeanValue], idx: usize) -> &LeanValue {
        &arr[idx]
    }

    /// Get element at index (returns None if out of bounds)
    pub fn get_safe(arr: &[LeanValue], idx: usize) -> Option<&LeanValue> {
        arr.get(idx)
    }

    /// Set element at index (requires mutable ownership)
    pub fn set(arr: &mut Vec<LeanValue>, idx: usize, value: LeanValue) {
        if idx < arr.len() {
            arr[idx] = value;
        }
    }

    /// Push an element to the end of an array
    pub fn push(mut arr: Vec<LeanValue>, value: LeanValue) -> Vec<LeanValue> {
        arr.push(value);
        arr
    }

    /// Pop an element from the end of an array
    pub fn pop(mut arr: Vec<LeanValue>) -> (Vec<LeanValue>, Option<LeanValue>) {
        let popped = arr.pop();
        (arr, popped)
    }

    /// Create a new array with capacity
    pub fn create_with_capacity(capacity: usize) -> Vec<LeanValue> {
        Vec::with_capacity(capacity)
    }

    /// Convert array to vector (already is one, but explicit for clarity)
    pub fn to_vec(arr: &[LeanValue]) -> Vec<LeanValue> {
        arr.to_vec()
    }
}

// ============================================================================
// String Operations
// ============================================================================

pub mod string_ops {
    /// Get the length of a string in bytes
    pub fn len(s: &str) -> usize {
        s.len()
    }

    /// Get the length in Unicode characters
    pub fn char_len(s: &str) -> usize {
        s.chars().count()
    }

    /// Append two strings
    pub fn append(mut s1: String, s2: &str) -> String {
        s1.push_str(s2);
        s1
    }

    /// Prepend s2 to s1
    pub fn prepend(s2: &str, s1: String) -> String {
        let mut result = s2.to_string();
        result.push_str(&s1);
        result
    }

    /// Check if string is empty
    pub fn is_empty(s: &str) -> bool {
        s.is_empty()
    }

    /// Get substring (byte indices)
    pub fn substring(s: &str, start: usize, end: usize) -> Option<String> {
        if start <= end && end <= s.len() {
            Some(s[start..end].to_string())
        } else {
            None
        }
    }

    /// Check if string contains substring
    pub fn contains(s: &str, substring: &str) -> bool {
        s.contains(substring)
    }

    /// Split string by delimiter
    pub fn split(s: &str, delimiter: &str) -> Vec<String> {
        s.split(delimiter).map(|part| part.to_string()).collect()
    }

    /// Convert to uppercase
    pub fn to_upper(s: &str) -> String {
        s.to_uppercase()
    }

    /// Convert to lowercase
    pub fn to_lower(s: &str) -> String {
        s.to_lowercase()
    }

    /// Trim whitespace
    pub fn trim(s: &str) -> String {
        s.trim().to_string()
    }
}

// ============================================================================
// Boolean Operations
// ============================================================================

pub mod boolean {
    /// Logical AND
    pub fn and(a: bool, b: bool) -> bool {
        a && b
    }

    /// Logical OR
    pub fn or(a: bool, b: bool) -> bool {
        a || b
    }

    /// Logical NOT
    pub fn not(a: bool) -> bool {
        !a
    }
}

// ============================================================================
// Unit and Control Flow
// ============================================================================

pub mod unit {
    use super::*;

    /// The unit value (carries no information)
    pub fn unit() -> LeanValue {
        LeanValue::Unit
    }

    /// Check if a value is unit
    pub fn is_unit(val: &LeanValue) -> bool {
        val.is_unit()
    }
}

#[cfg(test)]
mod tests {
    use super::nat;
    use super::int;
    use super::array;
    use super::string_ops;
    use super::boolean;
    use crate::LeanValue;
    use num_bigint::BigUint;

    #[test]
    fn test_nat_arithmetic() {
        let a = BigUint::from(10u32);
        let b = BigUint::from(3u32);

        assert_eq!(nat::add(&a, &b), BigUint::from(13u32));
        assert_eq!(nat::sub(&a, &b), BigUint::from(7u32));
        assert_eq!(nat::mul(&a, &b), BigUint::from(30u32));
        assert_eq!(nat::div(&a, &b), BigUint::from(3u32));
    }

    #[test]
    fn test_nat_comparison() {
        let a = BigUint::from(10u32);
        let b = BigUint::from(3u32);

        assert_eq!(nat::cmp(&a, &b), 1);
        assert_eq!(nat::cmp(&b, &a), -1);
        assert_eq!(nat::cmp(&a, &a), 0);
    }

    #[test]
    fn test_int_arithmetic() {
        assert_eq!(int::add(10, 3), 13);
        assert_eq!(int::sub(10, 3), 7);
        assert_eq!(int::mul(10, 3), 30);
        assert_eq!(int::div(10, 3), 3);
    }

    #[test]
    fn test_array_operations() {
        let mut arr = vec![LeanValue::Int(1), LeanValue::Int(2), LeanValue::Int(3)];

        assert_eq!(array::len(&arr), 3);
        assert_eq!(array::get(&arr, 1).as_int(), Some(2));

        array::set(&mut arr, 1, LeanValue::Int(20));
        assert_eq!(array::get(&arr, 1).as_int(), Some(20));
    }

    #[test]
    fn test_string_operations() {
        let s1 = "hello".to_string();
        let s2 = " world";

        let combined = string_ops::append(s1, s2);
        assert_eq!(combined, "hello world");

        assert_eq!(string_ops::len("hello"), 5);
        assert!(string_ops::contains("hello world", "world"));
    }

    #[test]
    fn test_boolean_operations() {
        assert!(boolean::and(true, true));
        assert!(!boolean::and(true, false));
        assert!(boolean::or(true, false));
        assert!(!boolean::not(true));
    }

    #[test]
    #[should_panic]
    fn test_int_division_by_zero() {
        let _ = int::div(10, 0);
    }
}

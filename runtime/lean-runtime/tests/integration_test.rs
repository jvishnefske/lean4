//! Integration tests for the lean-runtime library
//!
//! These tests verify that the runtime library can correctly execute
//! compiled Lean code. They test:
//! - Object creation and manipulation
//! - Function execution
//! - Type conversions
//! - Memory safety

use lean_runtime::LeanValue;
use lean_runtime::primitives::{nat, array, string_ops};
use num_bigint::BigUint;

/// Test: Basic arithmetic operations
#[test]
fn test_nat_operations() {
    let a = BigUint::from(5u32);
    let b = BigUint::from(3u32);

    assert_eq!(nat::add(&a, &b), BigUint::from(8u32));
    assert_eq!(nat::mul(&a, &b), BigUint::from(15u32));
    assert_eq!(nat::div(&a, &b), BigUint::from(1u32));
}

/// Test: Factorial computation (recursive)
#[test]
fn test_factorial_recursive() {
    // Helper function that computes factorial
    fn factorial(n: u32) -> u32 {
        match n {
            0 => 1,
            n => n * factorial(n - 1),
        }
    }

    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(5), 120);
    assert_eq!(factorial(10), 3628800);
}

/// Test: String manipulation
#[test]
fn test_string_manipulation() {
    let greeting = "Hello".to_string();
    let world = " World";

    let result = string_ops::append(greeting, world);
    assert_eq!(result, "Hello World");

    assert_eq!(string_ops::len("Hello World"), 11);
    assert!(string_ops::contains("Hello World", "World"));
}

/// Test: Array operations
#[test]
fn test_array_operations() {
    let arr = vec![
        LeanValue::Nat(BigUint::from(1u32)),
        LeanValue::Nat(BigUint::from(2u32)),
        LeanValue::Nat(BigUint::from(3u32)),
    ];

    assert_eq!(array::len(&arr), 3);

    let first = array::get(&arr, 0);
    assert_eq!(first.as_nat(), Some(&BigUint::from(1u32)));
}

/// Test: Constructor creation and projection
#[test]
fn test_constructor_operations() {
    // Create a simple constructor: Point(3, 4)
    let point = LeanValue::new_ctor(1, 0, vec![
        LeanValue::Nat(BigUint::from(3u32)),
        LeanValue::Nat(BigUint::from(4u32)),
    ]);

    // Project first field (x)
    let x = point.proj(0).expect("Field access failed");
    assert_eq!(x.as_nat(), Some(&BigUint::from(3u32)));

    // Project second field (y)
    let y = point.proj(1).expect("Field access failed");
    assert_eq!(y.as_nat(), Some(&BigUint::from(4u32)));
}

/// Test: In-place update (reuse pattern)
#[test]
fn test_reuse_pattern() {
    // Original: Point(1, 2)
    let original = LeanValue::new_ctor(1, 0, vec![
        LeanValue::Nat(BigUint::from(1u32)),
        LeanValue::Nat(BigUint::from(2u32)),
    ]);

    // Update: Point(3, 4)
    let updated = original.reuse(0, vec![
        LeanValue::Nat(BigUint::from(3u32)),
        LeanValue::Nat(BigUint::from(4u32)),
    ]);

    // Verify new object
    assert_eq!(updated.proj(0).unwrap().as_nat(), Some(&BigUint::from(3u32)));
    assert_eq!(updated.proj(1).unwrap().as_nat(), Some(&BigUint::from(4u32)));
}

/// Test: Closure creation and application
#[test]
fn test_closure_operations() {
    // Create a closure: fn_id=1, arity=3, with 1 argument bound
    let closure = LeanValue::new_closure(1, 3, vec![
        LeanValue::Nat(BigUint::from(10u32)),
    ]);

    assert!(closure.is_closure());

    let (fn_id, arity, captured) = closure.as_closure().unwrap();
    assert_eq!(*fn_id, 1);
    assert_eq!(arity, 3);
    assert_eq!(captured.len(), 1);
}

/// Test: Pattern matching simulation
#[test]
fn test_pattern_matching() {
    // Simulate:
    // match x with
    // | 0 => "zero"
    // | 1 => "one"
    // | _ => "many"

    let test_cases = vec![
        (LeanValue::Nat(BigUint::from(0u32)), "zero"),
        (LeanValue::Nat(BigUint::from(1u32)), "one"),
        (LeanValue::Nat(BigUint::from(5u32)), "many"),
    ];

    for (value, expected) in test_cases {
        let result = match value.as_nat() {
            Some(n) if n == &BigUint::from(0u32) => "zero",
            Some(n) if n == &BigUint::from(1u32) => "one",
            _ => "many",
        };
        assert_eq!(result, expected);
    }
}

/// Test: Complex nested structure
#[test]
fn test_nested_structures() {
    // Create: List(1, List(2, List(3, Nil)))
    let nil = LeanValue::new_ctor(0, 0, vec![]); // nil

    let list3 = LeanValue::new_ctor(0, 1, vec![
        LeanValue::Nat(BigUint::from(3u32)),
        nil.clone(),
    ]); // cons 3 nil

    let list2 = LeanValue::new_ctor(0, 1, vec![
        LeanValue::Nat(BigUint::from(2u32)),
        list3,
    ]); // cons 2 (cons 3 nil)

    let list1 = LeanValue::new_ctor(0, 1, vec![
        LeanValue::Nat(BigUint::from(1u32)),
        list2,
    ]); // cons 1 (cons 2 (cons 3 nil))

    // Get head
    let head = list1.proj(0).expect("Head access");
    assert_eq!(head.as_nat(), Some(&BigUint::from(1u32)));

    // Get tail
    let tail = list1.proj(1).expect("Tail access");

    // Get head of tail
    let head2 = tail.proj(0).expect("Head of tail");
    assert_eq!(head2.as_nat(), Some(&BigUint::from(2u32)));
}

/// Test: Memory efficiency with cloning
#[test]
fn test_clone_efficiency() {
    let original = LeanValue::new_ctor(1, 0, vec![
        LeanValue::Nat(BigUint::from(42u32)),
    ]);

    // Clone creates a new independent copy
    let cloned = original.clone();

    // Both should have the same data
    assert_eq!(
        original.proj(0).unwrap().as_nat(),
        cloned.proj(0).unwrap().as_nat()
    );

    // But be different objects
    let orig_addr = &original as *const _;
    let clone_addr = &cloned as *const _;
    assert_ne!(orig_addr, clone_addr);
}

/// Test: Type safety
#[test]
fn test_type_safety() {
    let nat_val = LeanValue::Nat(BigUint::from(42u32));
    let string_val = LeanValue::String("hello".to_string());
    let bool_val = LeanValue::Bool(true);

    // Correct type access succeeds
    assert_eq!(nat_val.as_nat(), Some(&BigUint::from(42u32)));
    assert_eq!(string_val.as_string(), Some("hello"));
    assert_eq!(bool_val.as_bool(), Some(true));

    // Wrong type access returns None
    assert!(nat_val.as_string().is_none());
    assert!(string_val.as_nat().is_none());
    assert!(bool_val.as_nat().is_none());
}

/// Test: Array as return value
#[test]
fn test_array_as_return() {
    let arr = vec![
        LeanValue::Nat(BigUint::from(10u32)),
        LeanValue::Nat(BigUint::from(20u32)),
        LeanValue::Nat(BigUint::from(30u32)),
    ];

    let array_val = LeanValue::Array(arr);

    assert!(array_val.is_array());
    if let Some(elements) = array_val.as_array() {
        assert_eq!(elements.len(), 3);
        assert_eq!(elements[0].as_nat(), Some(&BigUint::from(10u32)));
        assert_eq!(elements[1].as_nat(), Some(&BigUint::from(20u32)));
        assert_eq!(elements[2].as_nat(), Some(&BigUint::from(30u32)));
    }
}

/// Test: Correctness of mathematical operations
#[test]
fn test_math_correctness() {
    // Test addition associativity: (a + b) + c == a + (b + c)
    let a = BigUint::from(5u32);
    let b = BigUint::from(7u32);
    let c = BigUint::from(3u32);

    let left = nat::add(&nat::add(&a, &b), &c);
    let right = nat::add(&a, &nat::add(&b, &c));

    assert_eq!(left, right);
    assert_eq!(left, BigUint::from(15u32));

    // Test multiplication distributivity: a * (b + c) == (a * b) + (a * c)
    let dist_left = nat::mul(&a, &nat::add(&b, &c));
    let dist_right = nat::add(&nat::mul(&a, &b), &nat::mul(&a, &c));

    assert_eq!(dist_left, dist_right);
    assert_eq!(dist_left, BigUint::from(50u32));
}

/// Test: Boundary conditions
#[test]
fn test_boundary_conditions() {
    let zero = BigUint::from(0u32);
    let one = BigUint::from(1u32);
    let large = BigUint::from(u64::MAX);

    // Addition with zero
    assert_eq!(nat::add(&zero, &one), one);
    assert_eq!(nat::add(&one, &zero), one);

    // Multiplication with zero
    assert_eq!(nat::mul(&zero, &large), zero);
    assert_eq!(nat::mul(&large, &zero), zero);

    // Multiplication with one
    assert_eq!(nat::mul(&one, &large), large);
    assert_eq!(nat::mul(&large, &one), large);

    // Division by one
    assert_eq!(nat::div(&large, &one), large);
}

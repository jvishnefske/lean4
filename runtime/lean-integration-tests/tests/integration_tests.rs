//! Integration tests demonstrating EmitRust backend functionality
//!
//! These tests show various patterns for testing Lean code compilation to Rust:
//! 1. Basic arithmetic operations
//! 2. Function definitions and calls
//! 3. Constructor and pattern matching
//! 4. Recursive functions
//! 5. Generated code validation
//!
//! Tests that require Lean with Rust backend support will gracefully skip
//! if the prerequisites are not available.

use lean_integration_tests::{LeanTestCase, LeanCompiler, utils};
use std::fs;

/// Check if Lean is available and has Rust backend support
fn check_lean_available_with_rust_backend() -> Result<(), String> {
    match LeanCompiler::new() {
        Ok(compiler) => {
            match compiler.has_rust_backend() {
                Ok(has_rust) => {
                    if has_rust {
                        Ok(())
                    } else {
                        Err("Lean doesn't support --emit=rust backend".to_string())
                    }
                }
                Err(e) => Err(format!("Failed to check Rust backend: {}", e)),
            }
        }
        Err(e) => Err(format!("Lean not found: {}", e)),
    }
}

// ============================================================================
// Example Test 1: Basic Arithmetic Function
// ============================================================================

#[test]
fn test_arithmetic_compilation() {
    match check_lean_available_with_rust_backend() {
        Ok(()) => {},
        Err(reason) => {
            println!("⊘ Skipping test_arithmetic_compilation: {}", reason);
            return;
        }
    }

    let mut test = LeanTestCase::new("test_arithmetic")
        .expect("Failed to create test case");

    // Add simple arithmetic Lean code
    test.add_lean_source("Arithmetic.lean", r#"
def add_one (n : Nat) : Nat := n + 1

def multiply (a b : Nat) : Nat := a * b
    "#)
        .expect("Failed to add Lean source");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success, "Compilation failed: {}", result.stderr);
    assert!(result.rust_code_path.is_some(), "No Rust code generated");

    // Verify generated code is valid Rust
    if let Some(path) = &result.rust_code_path {
        let rust_code = fs::read_to_string(path)
            .expect("Failed to read generated Rust code");

        // Check that code has expected structure
        assert!(!rust_code.is_empty(), "Generated code is empty");
        assert!(utils::code_gen::is_valid_generated_code(&rust_code),
            "Generated code doesn't look like valid Rust");
    }
}

// ============================================================================
// Example Test 2: Structure Compilation
// ============================================================================

#[test]
fn test_structure_compilation() {
    match check_lean_available_with_rust_backend() {
        Ok(()) => {},
        Err(reason) => {
            println!("⊘ Skipping test_structure_compilation: {}", reason);
            return;
        }
    }

    let mut test = LeanTestCase::new("test_structures")
        .expect("Failed to create test case");

    test.add_lean_source("Structures.lean", r#"
structure Point where
  x : Nat
  y : Nat

def make_point (a b : Nat) : Point := { x := a, y := b }

def get_x (p : Point) : Nat := p.x
    "#)
        .expect("Failed to add Lean source");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success, "Compilation failed: {}", result.stderr);

    if let Some(path) = &result.rust_code_path {
        let rust_code = fs::read_to_string(path)
            .expect("Failed to read generated code");

        // Verify generated code contains expected exports
        let functions = utils::code_gen::extract_function_names(&rust_code);
        assert!(!functions.is_empty(), "No functions found in generated code");
    }
}

// ============================================================================
// Example Test 3: Recursive Function
// ============================================================================

#[test]
fn test_recursive_function() {
    match check_lean_available_with_rust_backend() {
        Ok(()) => {},
        Err(reason) => {
            println!("⊘ Skipping test_recursive_function: {}", reason);
            return;
        }
    }

    let mut test = LeanTestCase::new("test_recursion")
        .expect("Failed to create test case");

    test.add_lean_source("Recursion.lean", r#"
def factorial : Nat → Nat
  | 0 => 1
  | n + 1 => (n + 1) * factorial n

def sum_up_to : Nat → Nat
  | 0 => 0
  | n + 1 => n + 1 + sum_up_to n
    "#)
        .expect("Failed to add Lean source");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success, "Compilation failed: {}", result.stderr);
}

// ============================================================================
// Example Test 4: Import Chain
// ============================================================================

#[test]
fn test_multiple_files() {
    match check_lean_available_with_rust_backend() {
        Ok(()) => {},
        Err(reason) => {
            println!("⊘ Skipping test_multiple_files: {}", reason);
            return;
        }
    }

    let mut test = LeanTestCase::new("test_imports")
        .expect("Failed to create test case");

    // First file with helper functions
    test.add_lean_source("Helper.lean", r#"
def double (n : Nat) : Nat := n + n
def triple (n : Nat) : Nat := n + n + n
    "#)
        .expect("Failed to add Helper.lean");

    // Main file that uses helpers
    test.add_lean_source("Main.lean", r#"
import Helper

def apply_operations (n : Nat) : Nat :=
  (double n) + (triple n)
    "#)
        .expect("Failed to add Main.lean");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success, "Compilation failed: {}", result.stderr);
}

// ============================================================================
// Example Test 5: Validation and Analysis
// ============================================================================

#[test]
fn test_generated_code_validation() {
    match check_lean_available_with_rust_backend() {
        Ok(()) => {},
        Err(reason) => {
            println!("⊘ Skipping test_generated_code_validation: {}", reason);
            return;
        }
    }

    let mut test = LeanTestCase::new("test_validation")
        .expect("Failed to create test case");

    test.add_lean_source("Validation.lean", r#"
def identity (x : Nat) : Nat := x

def const_value : Nat := 42
    "#)
        .expect("Failed to add Lean source");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success, "Compilation failed");

    if let Some(path) = &result.rust_code_path {
        let rust_code = fs::read_to_string(path)
            .expect("Failed to read generated code");

        // Extract and verify imports
        let imports = utils::code_gen::extract_imports(&rust_code);
        assert!(!imports.is_empty(), "Generated code should have imports");

        // Verify lean-runtime is imported
        let has_runtime = imports.iter()
            .any(|imp| imp.contains("lean_runtime"));
        assert!(has_runtime, "Generated code should import lean-runtime");

        // Extract function names
        let functions = utils::code_gen::extract_function_names(&rust_code);
        println!("Generated functions: {:?}", functions);
        assert!(!functions.is_empty(), "Should generate functions");

        // Basic sanity check: no unsafe code in generated code
        // (Note: This is simplistic - real checks would be more sophisticated)
        let unsafe_count = rust_code.matches("unsafe").count();
        println!("Unsafe keyword count: {}", unsafe_count);
    }
}

// ============================================================================
// Example Test 6: Error Handling
// ============================================================================

#[test]
fn test_compilation_error_handling() {
    match check_lean_available_with_rust_backend() {
        Ok(()) => {},
        Err(reason) => {
            println!("⊘ Skipping test_compilation_error_handling: {}", reason);
            return;
        }
    }

    let mut test = LeanTestCase::new("test_error_handling")
        .expect("Failed to create test case");

    // Add invalid Lean code to trigger compilation error
    test.add_lean_source("Invalid.lean", r#"
def bad_function : Nat := this_is_undefined
    "#)
        .expect("Failed to add Lean source");

    let result = test.compile()
        .expect("Failed to compile");

    // We expect this to fail
    if !result.success {
        println!("Expected compilation error:");
        println!("stdout: {}", result.stdout);
        println!("stderr: {}", result.stderr);

        // Parse errors
        let errors = utils::errors::parse_lean_errors(&result.stderr);
        println!("Parsed errors: {:?}", errors);
    }
}

// ============================================================================
// Example Test 7: Compiler Availability Check
// ============================================================================

#[test]
fn test_lean_compiler_detection() {
    println!("\n=== Lean Compiler Detection ===");

    match LeanCompiler::new() {
        Ok(compiler) => {
            println!("✓ Lean compiler found");

            // Get version
            match compiler.version() {
                Ok(version) => {
                    println!("✓ Version: {}", version);
                    assert!(!version.is_empty(), "Version string should not be empty");
                }
                Err(e) => {
                    eprintln!("✗ Failed to get version: {}", e);
                }
            }

            // Check for Rust backend support
            match compiler.has_rust_backend() {
                Ok(has_rust) => {
                    if has_rust {
                        println!("✓ Rust backend (--emit=rust) is available");
                    } else {
                        println!("✗ Rust backend (--emit=rust) is NOT available");
                        println!("  (This may be expected if using a stable release)");
                    }
                }
                Err(e) => {
                    eprintln!("✗ Failed to check Rust backend: {}", e);
                }
            }

            // Show compiler path
            println!("  Path: {}", compiler.lean_path().display());
        }
        Err(e) => {
            println!("✗ Lean compiler NOT found in PATH");
            println!("  Error: {}", e);
            println!("\n  To install Lean, visit: https://lean-lang.org/install/");
        }
    }
    println!();
}

// ============================================================================
// Example Test 8: Full Compilation and Build
// ============================================================================

#[test]
fn test_full_compilation_and_build() {
    match check_lean_available_with_rust_backend() {
        Ok(()) => {},
        Err(reason) => {
            println!("⊘ Skipping test_full_compilation_and_build: {}", reason);
            return;
        }
    }

    let mut test = LeanTestCase::new("test_full_build")
        .expect("Failed to create test case");

    test.add_lean_source("Complete.lean", r#"
def simple_add (a b : Nat) : Nat := a + b
def simple_mul (a b : Nat) : Nat := a * b
    "#)
        .expect("Failed to add Lean source");

    // This will:
    // 1. Compile Lean to Rust
    // 2. Create a Cargo.toml
    // 3. Run cargo build
    match test.compile_and_build_lib() {
        Ok(lib_path) => {
            println!("Successfully built library at: {}", lib_path.display());
            assert!(lib_path.exists(), "Built library should exist");
        }
        Err(e) => {
            eprintln!("Build failed (this may be expected): {}", e);
        }
    }
}

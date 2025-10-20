# Quick Start Guide

Get up and running with lean-integration-tests in 5 minutes.

## Installation

```bash
cd runtime/lean-integration-tests
cargo build
```

## Run Tests

```bash
# All tests
cargo test

# Unit tests only
cargo test --lib

# Integration tests
cargo test --test integration_tests -- --nocapture
```

## Expected Output

```
Unit Tests (6):        ✓ PASS
Integration Tests (8): ✓ PASS (graceful skip if Rust backend unavailable)
Total:                 14/14 ✓
```

## Write Your First Test

Create `tests/my_test.rs`:

```rust
use lean_integration_tests::LeanTestCase;

#[test]
fn test_simple_function() {
    // Check if Lean with Rust backend is available
    match lean_integration_tests::compiler::LeanCompiler::new() {
        Ok(compiler) => {
            if !compiler.has_rust_backend().unwrap_or(false) {
                println!("Skipping: Rust backend not available");
                return;
            }
        }
        Err(_) => {
            println!("Skipping: Lean not found");
            return;
        }
    }

    // Create test case
    let mut test = LeanTestCase::new("my_test")
        .expect("create");

    // Add Lean code
    test.add_lean_source("MyCode.lean", r#"
        def double (n : Nat) : Nat := n + n
        def triple (n : Nat) : Nat := n + n + n
    "#)
        .expect("add source");

    // Compile to Rust
    let result = test.compile()
        .expect("compile");

    // Verify
    assert!(result.success, "Compilation failed: {}", result.stderr);
}
```

Run it:

```bash
cargo test --test my_test
```

## Key APIs

### LeanTestCase

```rust
let mut test = LeanTestCase::new("test_name")?;
test.add_lean_source("File.lean", "code")?;
let result = test.compile()?;
println!("Success: {}", result.success);
if let Some(path) = result.rust_code_path {
    println!("Generated code at: {}", path.display());
}
```

### LeanCompiler

```rust
let compiler = LeanCompiler::new()?;
println!("Version: {}", compiler.version()?);
println!("Has Rust backend: {}", compiler.has_rust_backend()?);
```

### Utilities

```rust
use lean_integration_tests::utils;

// Extract function names from generated code
let functions = utils::code_gen::extract_function_names(rust_code);

// Parse compilation errors
let errors = utils::errors::parse_lean_errors(stderr);

// Validation assertions
utils::validation::assert_compiles(&result);
```

## Documentation Map

| Document | Purpose |
|----------|---------|
| [README.md](README.md) | Complete API reference |
| [SETUP.md](SETUP.md) | Installation & troubleshooting |
| [TESTING.md](TESTING.md) | Testing patterns & best practices |
| [IMPLEMENTATION.md](IMPLEMENTATION.md) | Full implementation details |

## Common Tasks

### Run specific test
```bash
cargo test test_arithmetic_compilation
```

### Show compiler detection
```bash
cargo test test_lean_compiler_detection -- --nocapture
```

### View generated code
Tests create temporary directories with generated Rust code.
Use `test.temp_dir()` to access them.

### Debug failures
```bash
cargo test -- --nocapture --test-threads=1
```

## System Requirements

- Lean 4 compiler (optional - tests skip gracefully if unavailable)
- Rust 1.56+ (2021 edition)
- Cargo

## Current Status

✓ 14/14 tests passing
✓ 6 unit tests (always work)
✓ 8 integration tests (graceful skip if Lean Rust backend unavailable)

## Next Steps

1. Read [README.md](README.md) for API details
2. Study [tests/integration_tests.rs](tests/integration_tests.rs) for examples
3. Check [TESTING.md](TESTING.md) for patterns
4. Add your own tests
5. Integrate with CI/CD

## Need Help?

1. Check [SETUP.md](SETUP.md) troubleshooting section
2. Review examples in [tests/integration_tests.rs](tests/integration_tests.rs)
3. Read [TESTING.md](TESTING.md) for common patterns
4. Check test output with `--nocapture` flag

## File Structure

```
src/
  lib.rs           - Main LeanTestCase & CompilationResult
  compiler.rs      - LeanCompiler wrapper
  utils.rs         - Analysis utilities

tests/
  integration_tests.rs - 8 example tests

docs/
  README.md        - Full API reference
  SETUP.md         - Installation guide
  TESTING.md       - Testing best practices
  IMPLEMENTATION.md - Implementation details
```

Enjoy! 🎉

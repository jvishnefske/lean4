# Integration Testing Guide for EmitRust

This guide provides best practices and advanced patterns for writing integration tests for the Lean 4 Rust backend.

## Table of Contents

1. [Getting Started](#getting-started)
2. [Test Structure](#test-structure)
3. [Common Patterns](#common-patterns)
4. [Advanced Techniques](#advanced-techniques)
5. [Performance Considerations](#performance-considerations)
6. [Debugging Failed Tests](#debugging-failed-tests)
7. [Best Practices](#best-practices)

## Getting Started

### Prerequisites

Before writing tests, ensure you have:

1. Lean 4 compiler with Rust backend support
2. Rust toolchain
3. Path setup verified

```bash
# Verify setup
lean --version
lean --help | grep emit
cargo --version
rustc --version
```

### Your First Test

```rust
#[test]
fn my_first_test() {
    use lean_integration_tests::LeanTestCase;

    // Create a test case
    let mut test = LeanTestCase::new("my_first_test")
        .expect("Failed to create test case");

    // Add Lean source code
    test.add_lean_source("MyCode.lean", r#"
        def hello : String := "Hello, World!"
    "#)
        .expect("Failed to add source");

    // Compile to Rust
    let result = test.compile()
        .expect("Failed to compile");

    // Verify success
    assert!(result.success, "Compilation failed: {}", result.stderr);
}
```

## Test Structure

### Basic Components

Every test should follow this structure:

```rust
#[test]
fn test_name() {
    // 1. Create test case
    let mut test = LeanTestCase::new("test_name")
        .expect("create");

    // 2. Add sources
    test.add_lean_source("File.lean", "code")
        .expect("add source");

    // 3. Optionally configure
    test.set_config(TestConfig::new()
        .with_verbose(true)
    );

    // 4. Execute compilation
    let result = test.compile()
        .expect("compile");

    // 5. Assert results
    assert!(result.success);
}
```

### Skip Checks

Use the `is_lean_available()` pattern for optional tests:

```rust
#[test]
fn test_when_lean_available() {
    if !is_lean_available() {
        eprintln!("Skipping: Lean not available");
        return;
    }

    // Your test here
}
```

Use `#[ignore]` for tests that require additional setup:

```rust
#[test]
#[ignore]  // Remove when Rust backend is available
fn test_pending_feature() {
    // Test code
}
```

## Common Patterns

### Pattern 1: Single File Compilation

```rust
#[test]
fn test_single_file() {
    let mut test = LeanTestCase::new("single_file")
        .expect("create");

    test.add_lean_source("Logic.lean", r#"
        def is_even : Nat → Bool
          | 0 => true
          | 1 => false
          | n + 2 => is_even n
    "#)
        .expect("add");

    let result = test.compile().expect("compile");
    assert!(result.success);
}
```

### Pattern 2: Multiple Related Files

```rust
#[test]
fn test_multiple_files() {
    let mut test = LeanTestCase::new("multi_file")
        .expect("create");

    // Base module
    test.add_lean_source("Base.lean", r#"
        namespace Base
        def utility_1 : Nat := 10
        def utility_2 : Nat := 20
        end Base
    "#).expect("add base");

    // Extension module
    test.add_lean_source("Extended.lean", r#"
        import Base
        def combined := Base.utility_1 + Base.utility_2
    "#).expect("add extended");

    let result = test.compile().expect("compile");
    assert!(result.success);
}
```

### Pattern 3: Code Analysis After Compilation

```rust
#[test]
fn test_with_code_analysis() {
    use lean_integration_tests::utils;
    use std::fs;

    let mut test = LeanTestCase::new("analysis")
        .expect("create");

    test.add_lean_source("Analyzed.lean", r#"
        def function_a : Nat := 1
        def function_b : Nat := 2
        def function_c : Nat := 3
    "#).expect("add");

    let result = test.compile().expect("compile");

    if let Some(path) = &result.rust_code_path {
        let code = fs::read_to_string(path)
            .expect("read generated");

        // Analyze structure
        let functions = utils::code_gen::extract_function_names(&code);
        assert!(functions.len() >= 3, "Expected at least 3 functions");

        // Check imports
        let imports = utils::code_gen::extract_imports(&code);
        assert!(!imports.is_empty(), "Expected imports");

        // Verify validity
        assert!(utils::code_gen::is_valid_generated_code(&code),
            "Generated code invalid");
    }
}
```

### Pattern 4: Error Case Testing

```rust
#[test]
fn test_compilation_error() {
    use lean_integration_tests::utils::errors;

    let mut test = LeanTestCase::new("error_test")
        .expect("create");

    test.add_lean_source("BadCode.lean", r#"
        def invalid : Nat := undefined_symbol
    "#).expect("add");

    let result = test.compile().expect("compile");

    // We expect failure
    if !result.success {
        let parsed_errors = errors::parse_lean_errors(&result.stderr);
        println!("Found {} errors", parsed_errors.len());

        for error in parsed_errors {
            println!("Error at {:?}:{:?}: {}",
                error.file, error.line, error.message);
        }
    }
}
```

### Pattern 5: Full Compilation and Build

```rust
#[test]
fn test_compile_and_build() {
    let mut test = LeanTestCase::new("build_test")
        .expect("create");

    test.add_lean_source("BuildMe.lean", r#"
        def compute : Nat := 42
    "#).expect("add");

    match test.compile_and_build_lib() {
        Ok(lib_path) => {
            println!("Built library: {}", lib_path.display());
            assert!(lib_path.exists());
        }
        Err(e) => {
            eprintln!("Build failed (may be expected): {}", e);
        }
    }
}
```

## Advanced Techniques

### Custom Configuration

```rust
#[test]
fn test_with_custom_config() {
    use lean_integration_tests::utils::TestConfig;

    let mut test = LeanTestCase::new("custom_config")
        .expect("create");

    test.add_lean_source("Config.lean", "code").expect("add");

    // Apply custom configuration
    let config = TestConfig::new()
        .with_lean_path("/custom/path/to/lean")
        .with_verbose(true)
        .with_timeout_secs(120);

    test.set_config(config);

    let result = test.compile().expect("compile");
    assert!(result.success);
}
```

### Parameterized Tests

```rust
fn run_function_test(name: &str, lean_code: &str, expected_functions: &[&str]) {
    use lean_integration_tests::{LeanTestCase, utils};
    use std::fs;

    let mut test = LeanTestCase::new(name)
        .expect("create");

    test.add_lean_source("Test.lean", lean_code)
        .expect("add");

    let result = test.compile()
        .expect("compile");

    assert!(result.success);

    if let Some(path) = &result.rust_code_path {
        let code = fs::read_to_string(path).expect("read");
        let functions = utils::code_gen::extract_function_names(&code);

        for expected in expected_functions {
            assert!(functions.contains(&expected.to_string()),
                "Missing function: {}", expected);
        }
    }
}

#[test]
fn test_multiple_scenarios() {
    run_function_test(
        "test_add",
        r#"def add (a b : Nat) : Nat := a + b"#,
        &["add"]
    );

    run_function_test(
        "test_pair",
        r#"
            def first (p : Nat × Nat) : Nat := p.1
            def second (p : Nat × Nat) : Nat := p.2
        "#,
        &["first", "second"]
    );
}
```

### Validation Utilities

```rust
#[test]
fn test_with_validation() {
    use lean_integration_tests::utils::validation;

    let mut test = LeanTestCase::new("validate")
        .expect("create");

    test.add_lean_source("Valid.lean", r#"
        def safe_function : Nat := 0
    "#).expect("add");

    let result = test.compile().expect("compile");

    // Use validation utilities
    validation::assert_compiles(&result);

    // Verify no unsafe code
    if let Some(path) = &result.rust_code_path {
        let code = std::fs::read_to_string(path).expect("read");
        validation::assert_no_unsafe_code(&code);
    }
}
```

## Performance Considerations

### Caching Test Results

```rust
#[test]
fn test_with_caching() {
    use std::path::PathBuf;

    let cache_dir = PathBuf::from("/tmp/lean_test_cache");
    std::fs::create_dir_all(&cache_dir).ok();

    let mut test = LeanTestCase::new("cached_test")
        .expect("create");

    test.add_lean_source("Cached.lean", "code").expect("add");

    // Check cache first
    let cache_key = "my_test_v1";
    let cached_result = cache_dir.join(format!("{}.rs", cache_key));

    if cached_result.exists() {
        println!("Using cached result");
    } else {
        let result = test.compile().expect("compile");

        if let Some(path) = result.rust_code_path {
            let code = std::fs::read_to_string(&path).expect("read");
            std::fs::write(&cached_result, code).ok();
        }
    }
}
```

### Parallel Test Execution

Tests run in parallel by default with `cargo test`:

```bash
# Run with specific parallelism
cargo test --test integration_tests -- --test-threads=4

# Run sequentially if needed
cargo test --test integration_tests -- --test-threads=1
```

## Debugging Failed Tests

### Enable Verbose Output

```bash
cargo test --test integration_tests -- --nocapture
```

### Print Generated Code

```rust
#[test]
fn debug_test() {
    use std::fs;

    let mut test = LeanTestCase::new("debug")
        .expect("create");

    test.add_lean_source("Debug.lean", "code").expect("add");

    let result = test.compile().expect("compile");

    if let Some(path) = &result.rust_code_path {
        let code = fs::read_to_string(path).expect("read");
        println!("Generated Rust code:\n{}", code);
    }

    println!("Compilation stdout:\n{}", result.stdout);
    println!("Compilation stderr:\n{}", result.stderr);
}
```

### Inspect Temporary Files

```rust
#[test]
fn inspect_temp_files() {
    let mut test = LeanTestCase::new("inspect")
        .expect("create");

    test.add_lean_source("Inspect.lean", "code").expect("add");

    let temp_path = test.temp_dir().to_path_buf();
    println!("Test directory: {}", temp_path.display());

    let result = test.compile().expect("compile");
    println!("Compilation result: {:?}", result);

    // Keep files for inspection (don't drop test)
    std::mem::forget(test);
}
```

## Best Practices

### 1. Clear Naming

```rust
// Good: Describes what is tested
#[test]
fn test_recursive_function_compilation()

// Bad: Vague name
#[test]
fn test_1()
```

### 2. Minimal Test Cases

```rust
// Good: Single concern
#[test]
fn test_simple_addition() {
    // ... test just addition
}

// Less ideal: Testing too much
#[test]
fn test_everything() {
    // ... test 5 different features
}
```

### 3. Descriptive Error Messages

```rust
// Good: Helpful assertion messages
assert!(result.success,
    "Failed to compile Lean code: {}\nDetails: {}",
    result.stderr, result.stdout);

// Less helpful
assert!(result.success);
```

### 4. Handle Conditional Tests

```rust
// Good: Clear why test is skipped
fn is_lean_available() -> bool {
    lean_integration_tests::LeanCompiler::new().is_ok()
}

#[test]
fn test_requires_lean() {
    if !is_lean_available() {
        eprintln!("Lean not in PATH - skipping test");
        return;
    }
    // ... test
}

// Also good: Use #[ignore] for known-to-fail
#[test]
#[ignore]  // TODO: Fix when issue #1234 is resolved
fn test_pending_feature() {
    // ...
}
```

### 5. Resource Cleanup

```rust
#[test]
fn test_with_cleanup() {
    let mut test = LeanTestCase::new("cleanup")
        .expect("create");

    test.add_lean_source("Cleanup.lean", "code").expect("add");

    let result = test.compile().expect("compile");

    // test cleanup happens automatically when test scope ends
    // (TempDir is dropped and cleaned up)
    assert!(result.success);
}
```

### 6. Document Complex Tests

```rust
/// Tests that EmitRust correctly handles recursive type families.
///
/// Verifies that:
/// - Recursive constructors are properly expanded
/// - Type checking succeeds for valid definitions
/// - Generated Rust code has proper ownership semantics
#[test]
fn test_recursive_type_families() {
    // Implementation...
}
```

## Continuous Integration

### GitHub Actions Example

```yaml
name: Integration Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2

      - name: Install Lean
        run: |
          curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh -s -- --default-toolchain leanprover/lean4:nightly -y

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable

      - name: Run integration tests
        run: |
          cd runtime/lean-integration-tests
          cargo test --test integration_tests
```

## Troubleshooting

### Test Hangs or Times Out

- Check for infinite loops in test Lean code
- Increase timeout with `TestConfig::with_timeout_secs()`
- Run test directly to see what's happening

### "Lean not found"

```bash
# Verify installation
which lean
# or
lean --version
```

### Build failures in generated code

- Check generated Rust code for errors
- Verify lean-runtime dependency is correct
- Check Rust version compatibility

## Additional Resources

- [README.md](README.md) - API reference and examples
- [integration_tests.rs](tests/integration_tests.rs) - Comprehensive examples
- [lean-runtime](../lean-runtime/) - Runtime library being tested
- [EmitRust.lean](../../src/Lean/Compiler/IR/EmitRust.lean) - Code generator implementation

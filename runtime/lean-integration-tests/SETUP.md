# Setup Guide for lean-integration-tests

Quick setup guide to get integration testing for EmitRust up and running.

## Quick Start (5 minutes)

### 1. Prerequisites

Ensure you have:

```bash
# Verify Lean is in PATH
lean --version

# Verify Rust toolchain
cargo --version
rustc --version
```

### 2. Build and Run Tests

```bash
# Navigate to the integration tests crate
cd runtime/lean-integration-tests

# Run all tests
cargo test --lib

# Run integration tests (currently ignored pending full Rust backend support)
cargo test --test integration_tests -- --nocapture

# Run single test
cargo test test_config_builder -- --nocapture
```

## Project Structure

```
lean-integration-tests/
├── Cargo.toml              # Project manifest
├── src/
│   ├── lib.rs              # Main library code
│   ├── compiler.rs         # Lean compiler wrapper
│   └── utils.rs            # Utilities and helpers
├── tests/
│   └── integration_tests.rs # Example tests
├── README.md               # API documentation
├── TESTING.md              # Testing patterns and best practices
└── SETUP.md                # This file
```

## How It Works

### 1. Create a Test Case

```rust
use lean_integration_tests::LeanTestCase;

#[test]
fn my_test() {
    let mut test = LeanTestCase::new("my_test")
        .expect("Failed to create test case");

    test.add_lean_source("MyFile.lean", r#"
        def my_function : Nat := 42
    "#)
        .expect("Failed to add source");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success, "Compilation failed");
}
```

### 2. Understand Test Lifecycle

```
1. Create temporary directory
   ↓
2. Write Lean source files
   ↓
3. Invoke Lean compiler with --emit=rust
   ↓
4. Capture Rust output
   ↓
5. Optional: Build with cargo
   ↓
6. Cleanup (automatic)
```

### 3. Analyze Results

```rust
// Access compilation results
if result.success {
    // Check generated Rust code
    if let Some(path) = result.rust_code_path {
        let code = std::fs::read_to_string(path)?;
        // Analyze...
    }
}

// Check for errors
println!("Stdout: {}", result.stdout);
println!("Stderr: {}", result.stderr);
```

## Common Workflows

### Running Specific Tests

```bash
# Run tests matching pattern
cargo test test_arithmetic --lib

# Run with captured output
cargo test test_arithmetic --lib -- --nocapture

# Run a single test from integration_tests
cargo test --test integration_tests test_arithmetic_compilation -- --nocapture --ignored
```

### Enabling Verbose Logging

```bash
# Set rust log level
RUST_LOG=debug cargo test --lib

# Show all output
cargo test --lib -- --nocapture
```

### Building Documentation

```bash
# Generate and open documentation
cargo doc --open

# Generate with private items documented
cargo doc --document-private-items --open
```

## Test Status

### Current Tests

- ✅ **Unit Tests** (`src/lib.rs`, `src/compiler.rs`, `src/utils.rs`)
  - Config builder tests
  - Function extraction tests
  - Import extraction tests
  - Code validation tests
  - Compiler detection tests

- ⏸️ **Integration Tests** (marked `#[ignore]`)
  - Pending full Lean Rust backend support
  - Can be enabled by removing `#[ignore]` attribute
  - Requires: Lean compiler with `--emit=rust` support

### Enabling Integration Tests

When Lean Rust backend is ready:

```bash
# Remove #[ignore] from test functions in tests/integration_tests.rs
# Then run:
cargo test --test integration_tests -- --nocapture
```

## Troubleshooting

### "Lean not found in PATH"

```bash
# Install Lean (using elan)
curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh

# Verify installation
lean --version
```

### "Rust backend not available"

```bash
# Check if your Lean build includes Rust backend
lean --help | grep emit

# If not found, you may need a development build of Lean
```

### Build Errors

```bash
# Clean build
cargo clean
cargo build

# Check for dependency issues
cargo tree

# Update dependencies
cargo update
```

### Tests Not Running

```bash
# Ensure you're in the right directory
cd runtime/lean-integration-tests

# Check test discovery
cargo test --lib -- --list

# Run with verbose output
cargo test --lib -- --nocapture --test-threads=1
```

## Dependency Overview

- **lean-runtime**: Core runtime library being tested
- **tempfile**: Temporary directory management
- **anyhow**: Error handling
- **serde/serde_json**: Serialization (for test metadata)
- **criterion**: Performance benchmarking (dev-only)

## Development Workflow

### Adding a New Test

1. Add test function to `tests/integration_tests.rs`
2. Name it descriptively: `test_feature_description`
3. Include documentation
4. Mark with `#[ignore]` if pending features
5. Run: `cargo test --test integration_tests`

### Adding a New Utility Function

1. Add to appropriate module (`src/compiler.rs`, `src/utils.rs`)
2. Include documentation with examples
3. Add unit tests in module
4. Run: `cargo test --lib`

### Documentation

```rust
/// Descriptive doc comment
///
/// More detailed explanation with examples:
///
/// ```
/// let result = my_function();
/// assert!(result.is_ok());
/// ```
pub fn my_function() {
    // Implementation
}
```

## Running Tests in CI/CD

### GitHub Actions Example

```yaml
- name: Test integration testing framework
  run: |
    cd runtime/lean-integration-tests
    cargo test --lib
    cargo test --test integration_tests
```

## Next Steps

1. **Read** [README.md](README.md) for API reference
2. **Study** [tests/integration_tests.rs](tests/integration_tests.rs) for examples
3. **Review** [TESTING.md](TESTING.md) for best practices
4. **Check** `src/lib.rs` for available utilities

## Additional Resources

- [Lean Documentation](https://lean-lang.org)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Cargo Guide](https://doc.rust-lang.org/cargo/)
- [EmitRust Implementation](../../src/Lean/Compiler/IR/EmitRust.lean)
- [lean-runtime Library](../lean-runtime)

## Support

For issues or questions:

1. Check existing tests in `tests/integration_tests.rs`
2. Review documentation in `README.md` and `TESTING.md`
3. Look at source code documentation in `src/`
4. File an issue in the Lean 4 repository

## Contributing

When contributing new tests or utilities:

1. Follow existing code style
2. Add comprehensive documentation
3. Include unit tests for utilities
4. Update relevant documentation files
5. Ensure all tests pass: `cargo test --all`

---

**Last Updated**: October 2024
**Status**: Beta - Ready for use with Lean Rust backend

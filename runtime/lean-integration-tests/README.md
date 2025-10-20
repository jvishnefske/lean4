# lean-integration-tests

Integration testing framework for the Lean 4 Rust code generation backend (EmitRust).

This crate provides utilities to:
1. Invoke the Lean compiler with the Rust backend
2. Compile generated Rust code as library crates
3. Validate generated code correctness
4. Analyze compilation results

## Features

- **Lean Compiler Integration**: Automatically finds and invokes the `lean` executable from PATH
- **Rust Code Generation**: Compiles Lean code to Rust using the `--emit=rust` backend
- **Cargo Integration**: Automatically builds generated Rust code with cargo
- **Test Harness**: Framework for writing integration tests with multiple Lean source files
- **Code Analysis**: Utilities for analyzing generated code structure and imports
- **Error Parsing**: Helper functions for parsing and formatting Lean compilation errors

## Installation

Add to your `Cargo.toml`:

```toml
[dev-dependencies]
lean-integration-tests = { path = "../../runtime/lean-integration-tests" }
```

## Prerequisites

- Lean 4 compiler with Rust backend support in PATH
- Rust toolchain (for compiling generated code)
- Cargo (for building generated crates)

## Quick Start

### Basic Usage

```rust
use lean_integration_tests::LeanTestCase;

#[test]
fn test_simple_function() {
    let mut test = LeanTestCase::new("test_simple")
        .expect("Failed to create test case");

    test.add_lean_source("Simple.lean", r#"
        def add (a b : Nat) : Nat := a + b
    "#)
        .expect("Failed to add Lean source");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success, "Compilation failed: {}", result.stderr);
    assert!(result.rust_code_path.is_some());
}
```

### Compile and Build

To compile Lean code and build it as a Rust library:

```rust
use lean_integration_tests::LeanTestCase;

#[test]
fn test_with_build() {
    let mut test = LeanTestCase::new("test_build")
        .expect("Failed to create test case");

    test.add_lean_source("Program.lean", r#"
        def factorial : Nat → Nat
          | 0 => 1
          | n + 1 => (n + 1) * factorial n
    "#)
        .expect("Failed to add Lean source");

    let lib_path = test.compile_and_build_lib()
        .expect("Compilation and build failed");

    println!("Built library at: {}", lib_path.display());
}
```

### Multiple Source Files

```rust
use lean_integration_tests::LeanTestCase;

#[test]
fn test_multiple_files() {
    let mut test = LeanTestCase::new("test_imports")
        .expect("Failed to create test case");

    test.add_lean_source("Helper.lean", r#"
        def helper_function : Nat := 42
    "#)
        .expect("Failed to add Helper.lean");

    test.add_lean_source("Main.lean", r#"
        import Helper
        def main : Nat := helper_function + 1
    "#)
        .expect("Failed to add Main.lean");

    let result = test.compile()
        .expect("Failed to compile");

    assert!(result.success);
}
```

## API Reference

### `LeanTestCase`

Main test case management struct.

#### Methods

- `new(name: &str) -> Result<Self>` - Create a new test case
- `add_lean_source(filename: &str, source: &str) -> Result<()>` - Add Lean source code
- `set_config(config: TestConfig)` - Configure test parameters
- `compile() -> Result<CompilationResult>` - Compile Lean code to Rust
- `compile_and_build_lib() -> Result<PathBuf>` - Compile and build as Rust library
- `temp_dir() -> &Path` - Get the temporary directory path

### `CompilationResult`

Result of Lean-to-Rust compilation.

```rust
pub struct CompilationResult {
    pub success: bool,                    // Did compilation succeed?
    pub rust_code_path: Option<PathBuf>,  // Path to generated .rs file
    pub stdout: String,                   // Standard output
    pub stderr: String,                   // Standard error
    pub exit_code: Option<i32>,           // Process exit code
}
```

### `LeanCompiler`

Low-level wrapper around the Lean executable.

#### Methods

- `new() -> Result<Self>` - Find and initialize Lean compiler
- `set_lean_path(path: &str)` - Use custom Lean executable path
- `lean_path() -> &Path` - Get current Lean executable path
- `compile_to_rust(lean_file: &Path, output_dir: &Path) -> Result<CompilationResult>` - Compile file
- `compile_package_to_rust(package_dir: &Path, output_dir: &Path) -> Result<CompilationResult>` - Compile package
- `version() -> Result<String>` - Get Lean compiler version
- `has_rust_backend() -> Result<bool>` - Check if Rust backend is available

### `TestConfig`

Configuration for integration tests.

```rust
pub struct TestConfig {
    pub lean_path: String,      // Custom path to Lean executable
    pub verbose: bool,          // Enable verbose output
    pub timeout_secs: u64,      // Compilation timeout
}
```

#### Builder Methods

- `with_lean_path(path: impl Into<String>) -> Self` - Set Lean executable path
- `with_verbose(verbose: bool) -> Self` - Enable/disable verbose output
- `with_timeout_secs(secs: u64) -> Self` - Set timeout

### `utils` Module

Utility functions for code analysis and error handling.

#### Code Generation Analysis

```rust
use lean_integration_tests::utils::code_gen;

// Extract function names
let functions = code_gen::extract_function_names(rust_code);

// Extract imports
let imports = code_gen::extract_imports(rust_code);

// Validate generated code structure
assert!(code_gen::is_valid_generated_code(rust_code));
```

#### Error Parsing

```rust
use lean_integration_tests::utils::errors;

// Parse Lean compilation errors
let errors = errors::parse_lean_errors(stderr);

// Pretty-print errors
let formatted = errors::format_error(
    "Compilation failed",
    stderr,
    Some("Additional context")
);
```

#### Validation Helpers

```rust
use lean_integration_tests::utils::validation;

// Assert compilation succeeded
validation::assert_compiles(&result);

// Verify specific features in code
validation::assert_contains_features(
    rust_code,
    &["pub fn", "LeanValue"]
);

// Check for unsafe code
validation::assert_no_unsafe_code(rust_code);
```

## Examples

See [`tests/integration_tests.rs`](tests/integration_tests.rs) for comprehensive examples including:

1. **Arithmetic Compilation** - Basic function compilation
2. **Structure Compilation** - Compiling Lean structures
3. **Recursive Functions** - Compiling recursive definitions
4. **Multiple Files** - Handling import chains
5. **Code Validation** - Analyzing generated code
6. **Error Handling** - Handling compilation failures
7. **Full Build** - Complete compilation-to-library workflow

## Test Workflow

### Running Tests

```bash
# Run all tests
cargo test --test integration_tests

# Run specific test
cargo test --test integration_tests test_arithmetic_compilation

# Run with output
cargo test --test integration_tests -- --nocapture

# Run without ignoring
cargo test --test integration_tests -- --ignored
```

### Test Organization

Tests are organized into categories:

1. **Compilation Tests** - Verify Lean-to-Rust compilation works
2. **Structure Tests** - Test compiling Lean structures/types
3. **Function Tests** - Test function definition compilation
4. **Multi-file Tests** - Test import/module handling
5. **Validation Tests** - Verify generated code properties
6. **Error Tests** - Test error handling and reporting
7. **Integration Tests** - Full compile-and-build workflows

### Test Patterns

#### Pattern 1: Basic Compilation

```rust
#[test]
fn test_basic() {
    let mut test = LeanTestCase::new("name")
        .expect("create test");

    test.add_lean_source("File.lean", "code")
        .expect("add source");

    let result = test.compile()
        .expect("compile");

    assert!(result.success);
}
```

#### Pattern 2: With Code Analysis

```rust
#[test]
fn test_with_analysis() {
    // ... compilation ...

    let code = fs::read_to_string(&path)?;
    let functions = utils::code_gen::extract_function_names(&code);
    assert!(!functions.is_empty());
}
```

#### Pattern 3: With Error Handling

```rust
#[test]
fn test_error_handling() {
    // ... compilation with intentional error ...

    if !result.success {
        let errors = utils::errors::parse_lean_errors(&result.stderr);
        println!("Errors: {:?}", errors);
    }
}
```

## Troubleshooting

### "Could not find 'lean' executable in PATH"

**Solution**: Install Lean 4 and ensure it's in your PATH:

```bash
# Verify Lean is installed
which lean
lean --version
```

### "Rust backend not available"

**Solution**: Verify your Lean build includes Rust backend support:

```bash
lean --help | grep emit
# Should show: --emit=<format>  Code emission backend
```

### "Cargo build failed"

**Solution**: Check the generated Rust code and Cargo.toml:

```bash
# See generated code
cat /tmp/.../output.rs

# Check error details
cargo build --verbose
```

### Timeout During Compilation

**Solution**: Adjust timeout in test configuration:

```rust
let config = TestConfig::new()
    .with_timeout_secs(120);  // Increase timeout
```

## Architecture

### Data Flow

```
Lean Source Code
    ↓
[Create temp files]
    ↓
[Invoke lean --emit=rust]
    ↓
Generated Rust Code (.rs)
    ↓
[Create Cargo.toml]
    ↓
[Run cargo build]
    ↓
Compiled Library (.a / .lib)
```

### Key Components

1. **LeanTestCase**: Manages test lifecycle and source files
2. **LeanCompiler**: Invokes Lean executable and parses results
3. **CompilationResult**: Encapsulates compilation results
4. **Utils**: Code analysis and validation helpers

## Development

### Building the Crate

```bash
cd runtime/lean-integration-tests
cargo build
cargo test
```

### Running Documentation Tests

```bash
cargo test --doc
```

### Building Documentation

```bash
cargo doc --open
```

## Contributing

When adding new test patterns or utilities:

1. Add the functionality to the appropriate module
2. Include documentation and examples
3. Add tests in the corresponding test module
4. Update this README with new patterns

## License

Apache 2.0 - See LICENSE file in the repository root

## See Also

- [lean-runtime](../lean-runtime/README.md) - The Rust runtime library
- [EmitRust.lean](../../src/Lean/Compiler/IR/EmitRust.lean) - Code generator implementation
- [Integration Test Examples](tests/integration_tests.rs) - Detailed usage examples

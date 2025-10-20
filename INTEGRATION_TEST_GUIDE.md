# Integration Testing Guide: Lean 4 Rust Backend

## Overview

This guide explains how to test the Rust backend integration with the Lean compiler. Tests verify that:
1. Lean code is correctly translated to IR
2. IR is correctly translated to Rust code
3. Generated Rust code compiles successfully
4. Compiled code executes with correct results

## Test Architecture

```
Lean Source Code (.lean)
        ↓
   Lean Compiler
        ↓
   Lean IR (JSON/Debug format)
        ↓
   EmitRust.lean
        ↓
   Generated Rust Code (.rs)
        ↓
   Rust Compiler (rustc)
        ↓
   Executable Binary
        ↓
   Test Execution & Verification
```

## Test Categories

### 1. Unit Tests (Runtime Library)

**Status:** ✅ Complete (25/25 passing)

These test the Rust runtime library in isolation:

```bash
cd runtime/lean-runtime
cargo test --lib
```

Tests verify:
- Object creation and manipulation
- Memory operations
- Primitive operations
- Concurrency primitives

### 2. Code Generation Tests

**Status:** ⚠️ Partial (Infrastructure in place)

These verify that the EmitRust.lean module generates correct Rust code:

#### Approach 1: Manual Testing

Create a simple Lean program:

```lean
-- test.lean
def test_add : Nat → Nat := fun n => n + 1
```

Compile with Rust backend (when integrated):

```bash
lean --emit-rust test.lean -o test.rs
```

Verify generated Rust looks correct:

```bash
cat test.rs
```

#### Approach 2: Golden File Testing

Create golden files with expected output:

```
tests/golden/
├── simple_add.lean
├── simple_add.rs.golden
├── simple_constructor.lean
├── simple_constructor.rs.golden
└── ...
```

Compare generated output with golden:

```bash
lean --emit-rust test.lean -o generated.rs
diff generated.rs simple_add.rs.golden
```

### 3. Compilation Tests

**Status:** 📋 Pending (Ready to implement)

These verify that generated Rust code compiles:

```bash
# Generate Rust code
lean --emit-rust test.lean -o test.rs

# Verify it compiles
rustc --edition 2021 \
  -L dependency=runtime/lean-runtime/target/debug \
  --extern lean_runtime=runtime/lean-runtime/target/debug/liblean_runtime.rlib \
  test.rs -o test_bin

# Check it ran
./test_bin && echo "OK"
```

### 4. End-to-End Tests

**Status:** 📋 Pending (Test harness to build)

These verify the complete pipeline works:

```
Lean Source
    ↓ [Lean compiler with Rust backend]
Rust Code
    ↓ [rustc]
Binary
    ↓ [Execute]
Output
    ↓ [Verify matches expected]
✅ Test passed
```

## Test Examples

### Example 1: Simple Arithmetic

**Input:** `examples/simple_arithmetic.lean`

```lean
def add_one (n : Nat) : Nat := n + 1

#eval add_one 5
```

**Expected Rust Code:**

```rust
pub fn add_one(n: LeanValue) -> LeanValue {
    let result = match n {
        LeanValue::Nat(nat_val) => {
            lean_runtime::primitives::nat::add(&nat_val, &BigUint::from(1u32))
        }
        _ => panic!("type error")
    };
    LeanValue::Nat(result)
}
```

**Execution Test:**

```bash
lean --emit-rust examples/simple_arithmetic.lean -o _test/simple.rs
rustc -L ... -o _test/simple _test/simple.rs
./_test/simple
# Verify output
```

### Example 2: Constructor Test

**Input:** `examples/constructor_test.lean`

```lean
inductive Point where
  | mk (x : Nat) (y : Nat)

def point_x : Point → Nat
  | Point.mk x _ => x
```

**Expected Rust Code:**

```rust
pub fn point_x(p: LeanValue) -> LeanValue {
    match p {
        LeanValue::Constructor { ctor_idx: 0, fields, .. } => {
            fields[0].clone()  // Return x field
        }
        _ => panic!("type error")
    }
}
```

## Setting Up Test Infrastructure

### Step 1: Create Test Framework

Create `tests/integration_tests.rs`:

```rust
use std::process::Command;
use std::path::Path;

#[test]
fn test_simple_add() {
    let lean_file = "examples/simple_arithmetic.lean";
    let rust_file = "_test/simple.rs";

    // Step 1: Generate Rust code
    let output = Command::new("lean")
        .args(&["--emit-rust", lean_file, "-o", rust_file])
        .output()
        .expect("Failed to run lean compiler");

    assert!(output.status.success(), "Lean compilation failed");

    // Step 2: Compile Rust code
    let compile_output = Command::new("rustc")
        .args(&[
            "--edition", "2021",
            "-L", "dependency=runtime/lean-runtime/target/debug",
            "--extern", "lean_runtime=runtime/lean-runtime/target/debug/liblean_runtime.rlib",
            rust_file, "-o", "_test/simple_bin"
        ])
        .output()
        .expect("Failed to compile Rust");

    assert!(compile_output.status.success(), "Rust compilation failed");

    // Step 3: Execute and verify
    let exec_output = Command::new("./_test/simple_bin")
        .output()
        .expect("Failed to execute binary");

    assert!(exec_output.status.success(), "Execution failed");
}
```

### Step 2: Create Test Utilities

Create `tests/test_utils.rs`:

```rust
/// Compile Lean to Rust
pub fn lean_to_rust(lean_file: &str) -> Result<String, String> {
    let output = std::process::Command::new("lean")
        .args(&["--emit-rust", lean_file])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(String::from_utf8(output.stdout).unwrap())
    } else {
        Err(String::from_utf8(output.stderr).unwrap())
    }
}

/// Compile Rust to binary
pub fn rust_to_binary(rust_file: &str, output: &str) -> Result<(), String> {
    let status = std::process::Command::new("rustc")
        .args(&[
            "--edition", "2021",
            "-L", "dependency=runtime/lean-runtime/target/debug",
            "--extern", "lean_runtime=runtime/lean-runtime/target/debug/liblean_runtime.rlib",
            rust_file,
            "-o", output
        ])
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err("Rust compilation failed".to_string())
    }
}

/// Execute binary and return output
pub fn run_binary(binary: &str) -> Result<String, String> {
    let output = std::process::Command::new(binary)
        .output()
        .map_err(|e| e.to_string())?;

    Ok(String::from_utf8(output.stdout).unwrap())
}
```

### Step 3: Run Tests

```bash
# Run all tests including integration tests
cargo test --test '*' --lib

# Run specific integration test
cargo test test_simple_add -- --nocapture

# Run with backtrace on failure
RUST_BACKTRACE=1 cargo test
```

## Continuous Integration

### GitHub Actions Example

Create `.github/workflows/rust-backend-tests.yml`:

```yaml
name: Rust Backend Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2

      - name: Install Lean
        run: |
          curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh

      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable

      - name: Build runtime
        run: cd runtime/lean-runtime && cargo build

      - name: Run unit tests
        run: cd runtime/lean-runtime && cargo test

      - name: Generate code samples
        run: |
          lean --emit-rust examples/simple_arithmetic.lean -o _test/sample.rs

      - name: Compile generated code
        run: |
          rustc --edition 2021 \
            -L dependency=runtime/lean-runtime/target/debug \
            --extern lean_runtime=runtime/lean-runtime/target/debug/liblean_runtime.rlib \
            _test/sample.rs -o _test/sample

      - name: Run compiled binary
        run: ./_test/sample
```

## Test Result Interpretation

### ✅ All Tests Pass

```
test result: ok. 25 passed; 0 failed; 0 ignored
```

Indicates:
- Runtime library is correct
- IR translation works (if code generation tests pass)
- Generated code compiles and executes

### ⚠️ Code Generation Test Fails

```
Error: unsupported expression type
```

Means:
- EmitRust doesn't yet support some IR construct
- Add support to EmitRust.lean
- Add unit test for the construct

### ❌ Compilation Fails

```
error[E0308]: mismatched types
```

Indicates:
- Generated Rust code has type errors
- Check generated `.rs` file
- Fix type translation in EmitRust.lean

### ❌ Runtime Fails

```
Execution error: file not found
```

Could mean:
- Binary wasn't found (path issue)
- Runtime library not linked (linker flags)
- Generated code has runtime errors

## Debugging Generated Code

### 1. Inspect Generated Rust

```bash
# Save generated code
lean --emit-rust test.lean -o test_gen.rs

# View with syntax highlighting
cat test_gen.rs

# Check for obvious errors
rustc --crate-type lib test_gen.rs --error-format short
```

### 2. Add Debug Output

Add to EmitRust.lean:

```lean
emit "// Generated for: "
emit e.toString
emitLn ""
```

### 3. Test Smaller Examples

Start with minimal code:

```lean
-- minimal.lean
def test : Nat := 1
```

Generate and verify before adding complexity.

## Performance Testing

### 1. Benchmark Runtime Operations

```bash
cd runtime/lean-runtime
cargo bench
```

### 2. Compare with C Backend

```bash
# Compile with C backend
lean test.lean -o test_c

# Compile with Rust backend
lean --emit-rust test.lean -o test_rust.rs
rustc ... test_rust.rs -o test_rust

# Time both
time ./test_c
time ./test_rust
```

## Adding New Tests

### Template: New Integration Test

1. Create example: `examples/my_test.lean`
2. Create test file: `tests/test_my_test.rs`
3. Add to test harness
4. Run with `cargo test test_my_test`

### Checklist

- [ ] Example Lean code works (test with regular compiler)
- [ ] Expected output documented
- [ ] Test generates Rust code
- [ ] Rust code compiles without errors
- [ ] Compiled binary produces expected output
- [ ] Test is reproducible on fresh checkout

## Troubleshooting Tests

### Lean Not Found

```
Error: Failed to run lean compiler
```

Solution:

```bash
# Ensure Lean is in PATH
which lean
# Or set path explicitly
export PATH="$PATH:$HOME/.elan/toolchains/leanprover--lean4---v4.xx.x/bin"
```

### Rust Runtime Not Found

```
error: linking with `cc` failed: exit status: 1
could not find lean_runtime
```

Solution:

```bash
# Build runtime first
cd runtime/lean-runtime && cargo build

# Ensure library is in correct location
ls -la runtime/lean-runtime/target/debug/liblean_runtime.rlib
```

### Test Hangs

```
# Test seems stuck
```

Solution:

```bash
# Run with timeout
timeout 5 cargo test

# Add println! debugging
println!("Reached point X");
```

## Next Steps

1. **Integrate with Lean compiler**: Modify compiler pipeline to call EmitRust
2. **Add Lake support**: Build system integration for Rust target
3. **Expand test coverage**: Add tests for all IR constructs
4. **Performance analysis**: Compare Rust vs C backend
5. **Real-world examples**: Test on actual Lean projects

---

**Test Status:** Foundation in place, ready for integration
**Examples Available:** 2 (simple arithmetic, constructors)
**Unit Tests:** 25/25 passing
**Next:** Integrate code generator with Lean compiler

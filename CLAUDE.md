# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

Lean 4 is a self-hosting theorem prover and functional programming language. The repository contains:
- **Lean compiler** (self-hosted in Lean 4 after stage 1)
- **C++14/17 kernel** (type checker and core runtime)
- **Multiple code generation backends** (C, LLVM, and new Rust backend)
- **Standard library** (Lean 4 written)
- **Language Server** (LSP support for IDE integration)
- **Lake package manager** (build system for Lean projects)

Current branch: `feature-emit-rust` - includes new Rust-only backend implementation.

## Build Commands

### Prerequisites
```bash
# Install build tools (Ubuntu example):
sudo apt-get install cmake g++ libgmp-dev libuv1-dev

# Or use Nix:
nix develop
```

### Build
```bash
# Setup and build (release mode)
cmake --preset release
make -C build/release -j$(nproc)

# Output: stage1/bin/lean (compiler) and stage1/lib/ (compiled stdlib)

# Debug build with sanitizers:
cmake --preset sandebug
make -C build/debug -j$(nproc)
```

### Build specific stage
```bash
# Stage 1 (default, fastest - uses pre-built stage 0)
make -C build/release stage1

# Stage 2 (for testing meta-code changes)
make -C build/release stage2

# Rebuild stage 0 (rarely needed, requires write access)
make -C build/release update-stage0-commit
```

## Testing

### Run all tests
```bash
cd build/release
make test ARGS=-j4
```

### Run single test file
```bash
./tests/lean/test_single.sh tests/lean/path/to/test.lean
```

### Interactive test diff (with meld comparison)
```bash
cd tests/lean
./test_single.sh -i bad_class.lean
```

### Run with ctest directly
```bash
cd build/release/stage1
ctest -j 4 --output-on-failure -R "test_name"
ctest --rerun-failed  # Re-run only failed tests
```

## Test Organization

- `tests/lean/` - Language/elaboration tests with `.lean.expected.out` output verification
- `tests/lean/run/` - Execution tests (exit code validation only)
- `tests/lean/interactive/` - LSP server protocol tests
- `tests/lean/errorMsg/` - Error message validation
- `tests/compiler/` - Compiler backend tests (C, LLVM, Rust backends)
- `tests/compiler/foreign/` - FFI integration tests
- `tests/bench/` - Performance benchmarks
- `tests/lake/` - Package manager tests

**Writing tests**: Include module docstring explaining the test purpose and why the behavior is desirable (see `tests/lean/1971.lean` as example).

## Architecture

### Compiler Pipeline
```
Lean Source (.lean)
  ↓ Parser (src/Lean/Parser/)
  ↓ Elaborator & Type Checker (src/Lean/Elab/, 71 modules)
  ↓ Metaprogramming System (src/Lean/Meta/, 72 modules)
  ↓ LCNF Conversion (Lambda Calculus Normal Form)
  ↓ IR Generation (src/Lean/Compiler/IR/)
  ├─→ EmitC → C code → Binary
  ├─→ EmitLLVM → LLVM IR → Binary
  └─→ EmitRust → Rust code → Binary (NEW)
```

### Key Components

**Parser** (`src/Lean/Parser/`)
- Extension system for user-defined syntax
- Macro expansion during parsing
- Output: Abstract Syntax Tree (AST)

**Elaborator** (`src/Lean/Elab/`)
- Type checking and core expression generation
- Macro expansion
- Declaration elaboration
- Tactic interpretation

**Metaprogramming** (`src/Lean/Meta/`)
- Unification and definitional equality
- Tactic framework (`MetaM` monad)
- Simplifier (simp tactic)
- Closure mechanism

**Intermediate Representation** (`src/Lean/Compiler/IR/`)
- Target-independent code: `Decl`, `Expr`, `FnBody`, `Param`
- Supports efficient lowering to C, LLVM, and Rust
- Type system: float, uint8..64, usize, object, struct, etc.

**Code Generators**
- `EmitC.lean` - C code generation
- `EmitLLVM.lean` - Direct LLVM IR
- `EmitRust.lean` - Rust code generation (NEW, ~400 LOC)

**Runtime**
- C++ runtime (`src/runtime/`) - Object model, memory management, I/O
- Rust runtime (`runtime/lean-runtime/`) - Pure Rust alternative (NEW, ~600 LOC, zero unsafe in public API)

### Bootstrap System

Lean uses a 3-stage bootstrap process to break circular dependencies:

- **Stage 0**: Pre-built compiler (archived in `stage0/src/`)
- **Stage 1**: Compiler built by stage 0 (includes all local changes)
- **Stage 2+**: Optional verification builds (test meta-code changes)

When modifying compiler or meta-code that affects code generation, use stage 2 to verify changes don't break the compiler's own compilation.

**Important**: Changes to `.olean` format or meta-code require stage 2 testing.

## Commit Convention

Follow this format (used for squash merge to master):
```
<type>: <subject>

<body>

<footer>
```

**Types**: `feat`, `fix`, `doc`, `style`, `refactor`, `test`, `chore`, `perf`

**Rules**:
- Use imperative present tense: "add" not "added"
- No capitalization on subject
- Every `feat` or `fix` must include `changelog-*` label
- Body should explain motivation, not just what changed
- If labeled `changelog-*`, body must begin with "This PR "

**Example**:
```
fix: improve elaboration of recursive type families

This PR fixes the case where recursive type families were not properly
elaborated when using constructor arguments. The fix ensures that the
type checker validates constructor well-formedness before elaboration.

Closes #1234
```

## Contribution Process

1. **Start with an issue**: Open discussion before starting large changes (RFC prefix for features)
2. **Familiarize yourself**: Review related code and existing issues
3. **Focused changes**: Each PR addresses single, clearly-defined issue
4. **Write tests**: Every feature/bug fix needs tests
5. **Update documentation**: Code comments explaining logic
6. **Follow the build process**: Ensure all stages build successfully
7. **Pass CI**: All automated checks must pass before review
8. **Link issues**: Reference related issues in PR description

**Help wanted**: Issues tagged "help wanted" are good starting points for contributors.

## Lean Standard Library

Located in `src/Init/` and `src/Std/`:
- **Init** (45 modules) - Prelude and initialization
- **Std** (8 main modules) - Standard library data structures and algorithms
- All tests use `prelude` mode to ensure builds use current code, not previous stage

## Lake Package Manager

Located in `src/lake/`:
- Lean's package and build management system
- Used for both Lean projects and Lean compiler itself
- Comprehensive README (40KB) available at `src/lake/README.md`

## Language Server Protocol (LSP)

Located in `src/Lean/Server/`:
- Provides IDE integration for editors
- Capabilities: hover info, diagnostics, completion, navigation
- Used by VSCode and other editor integrations

## Development Tools

- **IDE**: VS Code with Lean 4 extension (uses LSP)
- **Cache**: CCache automatically used if available (speeds up rebuilds)
- **Sanitizers**: Memory/thread safety checks available with debug preset
- **Profiling**: Use `tests/bench/` for performance validation

## External Dependencies

- **GMP** (GNU multiprecision) - Arbitrary precision arithmetic
- **LibUV 1.48.0** - Event-driven I/O
- **LLVM 15** - IR framework for code generation
- **Mimalloc v2.2.3** - Memory allocator (optional, improves performance)
- **CaDical** - SAT solver (external dependency)

## Current Feature Branch: Rust-Only Backend

The `feature-emit-rust` branch includes:

**Rust Runtime** (`runtime/lean-runtime/`)
- Pure Rust implementation of Lean runtime
- ~600 LOC with zero unsafe code in public API
- Modules: object.rs, alloc.rs, primitives.rs, task.rs
- Build: `cargo build && cargo test`
- All core operations type-safe without FFI

**Rust Code Generator** (`src/Lean/Compiler/IR/EmitRust.lean`)
- Generates idiomatic Rust from Lean IR
- Monadic code generation framework
- Full type system translation

**Documentation**:
- `DESIGN_RUST_ONLY_RUNTIME.md` - Design rationale (1000+ lines)
- `IMPLEMENTATION_GUIDE_RUST_BACKEND.md` - Implementation details (500+ lines)
- `README_RUST_BACKEND.md` - Overview (400+ lines)

## File Structure

```
lean4/
├── src/
│   ├── bin/              # Executable entry points (lean, leanc, leanmake)
│   ├── kernel/           # Type checker & kernel (C++14/17)
│   ├── runtime/          # C++ runtime system
│   ├── Lean/             # Compiler implementation (self-hosted)
│   │   ├── Parser/       # Syntax parsing
│   │   ├── Elab/         # Elaboration & type checking (71 modules)
│   │   ├── Meta/         # Metaprogramming & tactics (72 modules)
│   │   ├── Compiler/     # Code generation backends
│   │   │   ├── IR/       # Intermediate representation
│   │   │   ├── EmitC.lean
│   │   │   ├── EmitLLVM.lean
│   │   │   └── EmitRust.lean (NEW)
│   │   ├── Server/       # Language Server Protocol
│   │   └── ...
│   ├── Init/             # Prelude (45 Lean modules)
│   ├── Std/              # Standard library (8 main modules)
│   └── lake/             # Package manager
├── tests/                # Test suite
├── runtime/              # Rust runtime (NEW)
├── doc/                  # Documentation
├── CMakeLists.txt        # Top-level build configuration
└── .github/workflows/    # CI/CD configuration
```

## Performance & Optimization

- **Benchmarks**: Run tests in `tests/bench/` to validate performance
- **Incremental builds**: CMake and CCache support incremental compilation
- **Profiling**: Check `.github/workflows/ci.yml` for performance testing in CI

## Useful Environment Variables

```bash
# Enable verbose output
VERBOSE=1 make -C build/release

# Set parallel jobs
make -C build/release -j8

# Run tests with specific parallelism
cd build/release && make test ARGS=-j4
```

## Key References

- **Build System**: `CMakeLists.txt` (top-level), `CMakePresets.json` (presets)
- **Bootstrap Details**: `doc/dev/bootstrap.md`
- **Testing**: `doc/dev/testing.md`
- **Commit Convention**: `doc/dev/commit_convention.md`
- **External Contributions**: `CONTRIBUTING.md`

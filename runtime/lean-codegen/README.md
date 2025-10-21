# lean-codegen

A Rust library for reading Lean 4 source files and generating clean, idiomatic Rust code.

## Features

- **Lean to Rust Translation**: Convert Lean source files to executable Rust code
- **IR-Based Generation**: Works with Lean's Intermediate Representation (IR)
- **Clean Output**: Generates formatted, idiomatic Rust code
- **Configurable**: Control indentation, formatting, and code generation options

## Usage

```rust
use lean_codegen::{CodeGenerator, GeneratorConfig};

// Create a generator with default configuration
let config = GeneratorConfig::default();
let generator = CodeGenerator::new(config)?;

// Generate Rust code from a Lean file
let rust_code = generator.generate_from_file("example.lean")?;

// Or from a Lean source string
let source = "def factorial : Nat → Nat | 0 => 1 | n + 1 => (n + 1) * factorial n";
let rust_code = generator.generate_from_source(source)?;

println!("{}", rust_code);
```

## Configuration

```rust
use lean_codegen::GeneratorConfig;

let config = GeneratorConfig {
    lean_path: None,              // Auto-detect Lean
    generate_comments: true,      // Include helpful comments
    format_code: true,            // Format output
    indent_width: 4,              // 4 spaces per indent
    max_line_length: 100,         // Wrap at 100 chars
};
```

## Architecture

The code generator works in three stages:

1. **IR Extraction**: Invoke Lean compiler to get IR representation (JSON)
2. **Code Generation**: Translate IR to Rust syntax
3. **Formatting**: Clean up and format the generated code

## API Reference

### `CodeGenerator`

Main entry point for code generation.

**Methods:**
- `new(config: GeneratorConfig) -> Result<Self>` - Create a new generator
- `generate_from_file<P: AsRef<Path>>(&self, lean_file: P) -> Result<String>` - Generate from file
- `generate_from_source(&self, source: &str) -> Result<String>` - Generate from string

### `GeneratorConfig`

Configuration for code generation.

**Fields:**
- `lean_path: Option<PathBuf>` - Path to Lean executable (auto-detected if None)
- `generate_comments: bool` - Whether to include explanatory comments
- `format_code: bool` - Whether to format output
- `indent_width: usize` - Spaces per indentation level
- `max_line_length: usize` - Maximum line length for formatting

### `LeanIR`

Represents Lean's Intermediate Representation.

**Fields:**
- `module_name: String` - Name of the Lean module
- `declarations: Vec<IRDecl>` - Top-level declarations
- `imports: Vec<String>` - Module imports

### `IRDecl`

A top-level declaration.

**Variants:**
- `Function { name, params, return_type, body }` - Function definition
- `External { name, params, return_type }` - External declaration
- `Constant { name, value_type, value }` - Constant value

### `IRExpr`

An IR expression.

**Variants:**
- `Constructor { ctor_idx, fields }` - Data constructor
- `Projection { ctor_idx, field_idx, var }` - Field access
- `Application { func, args }` - Function call
- `PartialApplication { func, args }` - Partial application (closure)
- `Reset { count, var }` - Ownership reset
- `Reuse { var, ctor_idx, update_count, fields }` - In-place update
- `Literal { value }` - Literal value
- `Box { var }` - Box scalar value
- `Unbox { var }` - Unbox scalar value

### `IRFnBody`

Function body (control flow).

**Variants:**
- `Let { var, expr, body }` - Local binding
- `Return { var }` - Return value
- `Case { scrutinee, cases }` - Pattern match
- `Jump { label, args }` - Jump to label

## Example: Complete Workflow

```rust
use lean_codegen::{CodeGenerator, GeneratorConfig};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configure the generator
    let config = GeneratorConfig {
        generate_comments: true,
        format_code: true,
        ..Default::default()
    };

    // Create generator
    let generator = CodeGenerator::new(config)?;

    // Read Lean source
    let lean_code = fs::read_to_string("my_program.lean")?;

    // Generate Rust code
    let rust_code = generator.generate_from_source(&lean_code)?;

    // Write to file
    fs::write("generated.rs", rust_code)?;

    // Compile with rustc
    std::process::Command::new("rustc")
        .arg("generated.rs")
        .arg("-L")
        .arg("target/debug")
        .arg("--extern")
        .arg("lean_runtime=target/debug/liblean_runtime.rlib")
        .status()?;

    println!("Compilation successful!");
    Ok(())
}
```

## Current Limitations

### IR Extraction Not Yet Implemented

The current implementation requires Lean's `EmitRust.lean` module to support JSON IR export. This is **not yet implemented** in the Lean compiler.

**Workaround**: The IR structures are defined and ready. Once Lean supports `--emit-ir=json`, the code generator will work automatically.

### Future Enhancements

- [ ] Complete IR extraction from Lean compiler
- [ ] Support for external functions
- [ ] Optimization passes on IR
- [ ] Better error messages
- [ ] Integration with cargo build system
- [ ] Documentation generation

## Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

## Dependencies

- `serde` - JSON serialization for IR
- `serde_json` - JSON parsing
- `thiserror` - Error handling
- `lean-runtime` - Rust runtime library

## Integration with Lean Compiler

To use this library, the Lean compiler needs to support IR JSON export:

```lean
-- In EmitRust.lean, add:
def emitIRJson (decls : Array Decl) : IO String := do
  let ir := {
    module_name := "MyModule",
    declarations := decls.map declToJson,
    imports := getImports
  }
  return toJson ir
```

Then invoke with:
```bash
lean --emit-ir=json my_file.lean > my_file.ir.json
```

## License

Apache 2.0 (same as Lean 4)

## Contributing

Contributions welcome! See the main Lean 4 repository for contribution guidelines.

## See Also

- [lean-runtime](../lean-runtime/) - Rust runtime library
- [lean-integration-tests](../lean-integration-tests/) - Integration testing framework
- [DESIGN_RUST_ONLY_RUNTIME.md](../../DESIGN_RUST_ONLY_RUNTIME.md) - Architecture specification
- [RUST_BACKEND_UNIFIED.md](../../RUST_BACKEND_UNIFIED.md) - Complete reference

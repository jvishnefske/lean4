# RustFormatter Quick Reference

> **TL;DR**: The `lean-codegen` crate now includes a Rust code formatter using `prettyplease`. It's fast, reliable, and requires no external tools.

## Quick Start

```rust
use lean_codegen::formatter::RustFormatter;

let formatter = RustFormatter::new(4, 100);
let pretty = formatter.format("fn main(){println!(\"Hello\");}");
println!("{}", pretty);
```

**Output:**
```rust
fn main() {
    println!("Hello");
}
```

## Installation

Add to your `Cargo.toml`:
```toml
[dependencies]
lean-codegen = { path = "path/to/lean-codegen" }
```

The formatter dependencies (`prettyplease` and `syn`) are included automatically.

## API

### Create a Formatter
```rust
let formatter = RustFormatter::new(4, 100);
```

### Format Code (Safe)
Returns original code if formatting fails:
```rust
let formatted = formatter.format(unformatted_code);
```

### Format Code (With Errors)
Returns `Result` for explicit error handling:
```rust
match formatter.format_with_rustfmt(code) {
    Ok(formatted) => { /* use formatted */ },
    Err(e) => { /* handle error */ }
}
```

## Common Use Cases

### 1. Format Generated Code
```rust
let mut code = String::new();
code.push_str("fn add(a:i32,b:i32)->i32{a+b}");

let formatter = RustFormatter::new(4, 100);
let formatted = formatter.format(&code);
// Now formatted with proper spacing and indentation
```

### 2. Integrate with Code Generator
```rust
use lean_codegen::{CodeGenerator, GeneratorConfig};

let config = GeneratorConfig::default(); // format_code is true by default
let generator = CodeGenerator::new(config)?;
let rust_code = generator.generate_from_file("input.lean")?;
// Automatically formatted!
```

### 3. Format Multiple Files
```rust
let files = vec!["code1", "code2", "code3"];
let formatter = RustFormatter::new(4, 100);

let formatted: Vec<String> = files
    .iter()
    .map(|code| formatter.format(code))
    .collect();
```

## Examples

Run the included examples:

```bash
# Basic formatting examples
cargo run --example format_demo

# Code generation with formatting
cargo run --example codegen_with_formatting
```

## Testing

```bash
# Run formatter tests
cargo test formatter

# Run all tests
cargo test
```

## Features

✅ **Fast**: No external process spawning
✅ **Reliable**: Based on well-tested `prettyplease` and `syn` crates
✅ **Zero Config**: Works out of the box
✅ **Error Handling**: Graceful fallback for invalid code
✅ **Type Safe**: Uses Rust's official parser

## Limitations

- Requires syntactically valid Rust code
- Uses default formatting configuration (customization coming in future)
- Returns original code unchanged if parsing fails (when using `format()`)

## Documentation

For more details, see:
- **RUSTFMT_USAGE.md** - Complete API reference and examples
- **RUSTFMT_INTEGRATION_SUMMARY.md** - Implementation details
- **examples/** - Working code examples

## Support

- Run `cargo doc --open` to view inline documentation
- Check the examples directory for usage patterns
- All public APIs are documented

## Version

- **lean-codegen**: 0.1.0
- **prettyplease**: 0.2
- **syn**: 2.0

---

**Need Help?** Check the examples or read the full documentation in RUSTFMT_USAGE.md.

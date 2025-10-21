# Using the Rust Formatter (prettyplease)

This document explains how to use the Rust code formatter in the `lean-codegen` crate.

## Overview

The `lean-codegen` crate uses the **`prettyplease`** crate for formatting generated Rust code. This is a modern, well-maintained alternative to the rustfmt command-line tool that provides programmatic formatting capabilities.

### Why prettyplease?

- **Library-based**: Can be used directly in Rust code without spawning external processes
- **Maintained**: Actively developed and compatible with modern Rust versions
- **Zero-config**: Works out of the box with sensible defaults
- **Accurate**: Uses the `syn` parser to ensure correct Rust syntax
- **Fast**: No I/O overhead from invoking external processes

## Basic Usage

```rust
use lean_codegen::formatter::RustFormatter;

let formatter = RustFormatter::new(4, 100);

// Format some ugly Rust code
let ugly = "fn add(a:i32,b:i32)->i32{a+b}";
let pretty = formatter.format(ugly);

println!("{}", pretty);
// Output:
// fn add(a: i32, b: i32) -> i32 {
//     a + b
// }
```

## API Reference

### `RustFormatter`

The main formatter struct that provides code formatting capabilities.

#### Constructor

```rust
pub fn new(indent_width: usize, max_line_length: usize) -> Self
```

Creates a new formatter. Note: The parameters are currently unused but reserved for future configuration support.

**Parameters:**
- `indent_width`: Reserved for future use (currently ignored by prettyplease)
- `max_line_length`: Reserved for future use (currently ignored by prettyplease)

#### Methods

##### `format(&self, code: &str) -> String`

Formats Rust code, returning the formatted version or the original code if formatting fails.

**Parameters:**
- `code`: The Rust source code to format

**Returns:**
- Formatted Rust code as a `String`

**Example:**
```rust
let formatter = RustFormatter::new(4, 100);
let formatted = formatter.format("fn main(){println!(\"Hello\");}");
```

##### `format_with_rustfmt(&self, code: &str) -> Result<String, std::io::Error>`

Formats Rust code using prettyplease, returning a `Result` for error handling.

**Parameters:**
- `code`: The Rust source code to format

**Returns:**
- `Ok(String)`: Successfully formatted code
- `Err(std::io::Error)`: Parsing or formatting error

**Example:**
```rust
let formatter = RustFormatter::new(4, 100);
match formatter.format_with_rustfmt(code) {
    Ok(formatted) => println!("Success: {}", formatted),
    Err(e) => eprintln!("Failed to format: {}", e),
}
```

## Examples

### Example 1: Basic Function Formatting

```rust
use lean_codegen::formatter::RustFormatter;

let formatter = RustFormatter::new(4, 100);
let code = "fn add(a:i32,b:i32)->i32{a+b}";
let formatted = formatter.format(code);

println!("{}", formatted);
```

Output:
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### Example 2: Complex Struct with Implementation

```rust
use lean_codegen::formatter::RustFormatter;

let formatter = RustFormatter::new(4, 100);
let code = r#"
struct Point{x:i32,y:i32}impl Point{fn new(x:i32,y:i32)->Self{Self{x,y}}}
"#;
let formatted = formatter.format(code);

println!("{}", formatted);
```

Output:
```rust
struct Point {
    x: i32,
    y: i32,
}
impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}
```

### Example 3: Match Expressions

```rust
use lean_codegen::formatter::RustFormatter;

let formatter = RustFormatter::new(4, 100);
let code = r#"
fn classify(n:i32)->String{match n{0=>"zero".to_string(),_=>"other".to_string()}}
"#;
let formatted = formatter.format(code);

println!("{}", formatted);
```

Output:
```rust
fn classify(n: i32) -> String {
    match n {
        0 => "zero".to_string(),
        _ => "other".to_string(),
    }
}
```

### Example 4: Error Handling

```rust
use lean_codegen::formatter::RustFormatter;

let formatter = RustFormatter::new(4, 100);
let invalid_code = "fn broken() { let x = ";

// Using format() - returns original on error
let result = formatter.format(invalid_code);
assert_eq!(result, invalid_code);

// Using format_with_rustfmt() - returns Err on error
match formatter.format_with_rustfmt(invalid_code) {
    Ok(formatted) => println!("Formatted: {}", formatted),
    Err(e) => println!("Error: {}", e), // Will print error message
}
```

## Integration with Code Generator

The `RustFormatter` is automatically used by the `CodeGenerator` when `format_code` is enabled:

```rust
use lean_codegen::{CodeGenerator, GeneratorConfig};

let mut config = GeneratorConfig::default();
config.format_code = true; // Enable formatting (default)

let generator = CodeGenerator::new(config)?;
let rust_code = generator.generate_from_file("example.lean")?;
// The generated code will be automatically formatted
```

## Advanced Usage

### Integrating with Custom Code Generation

If you're writing your own code generator:

```rust
use lean_codegen::formatter::RustFormatter;

struct MyCodeGen {
    formatter: RustFormatter,
}

impl MyCodeGen {
    fn new() -> Self {
        Self {
            formatter: RustFormatter::new(4, 100),
        }
    }

    fn generate(&self) -> String {
        let mut code = String::new();

        // Generate code (possibly unformatted)
        code.push_str("fn main(){");
        code.push_str("let x=1;");
        code.push_str("println!(\"{}\",x);");
        code.push_str("}");

        // Format before returning
        self.formatter.format(&code)
    }
}
```

## Dependencies

The formatter depends on:
- **prettyplease** (v0.2): The formatting engine
- **syn** (v2.0): The Rust parser used by prettyplease

These are automatically included when you add `lean-codegen` to your `Cargo.toml`.

## Testing

Run the formatter tests:

```bash
cargo test formatter
```

Run the example:

```bash
cargo run --example format_demo
```

## Limitations

1. **Invalid Syntax**: The formatter requires syntactically valid Rust code. Invalid code will be returned unchanged when using `format()`, or return an error when using `format_with_rustfmt()`.

2. **Configuration**: Currently uses prettyplease's default configuration. Custom formatting options (like indent width) are not yet supported but are reserved for future use.

3. **Comments**: Prettyplease preserves comments but may reformat them according to Rust conventions.

## Future Enhancements

Potential improvements being considered:

- Support for custom formatting configuration
- Integration with rustfmt configuration files (`.rustfmt.toml`)
- Performance optimizations for bulk formatting
- Better error messages for syntax errors

## Troubleshooting

### "Failed to parse Rust code" error

This means the code you're trying to format is not syntactically valid Rust. Common causes:

- Incomplete expressions or statements
- Mismatched braces, brackets, or parentheses
- Invalid token sequences

**Solution**: Use `format()` instead of `format_with_rustfmt()` to get graceful fallback, or fix the syntax errors in your generated code before formatting.

### Unexpected formatting

Prettyplease follows the Rust style guide. If the output looks different from what you expected, it's likely following official Rust formatting conventions.

## See Also

- [prettyplease documentation](https://docs.rs/prettyplease/)
- [syn documentation](https://docs.rs/syn/)
- [Rust Style Guide](https://doc.rust-lang.org/nightly/style-guide/)

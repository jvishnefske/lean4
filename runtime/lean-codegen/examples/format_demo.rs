//! Example demonstrating the use of RustFormatter with prettyplease
//!
//! This example shows how to format generated Rust code using the formatter module.

use lean_codegen::formatter::RustFormatter;

fn main() {
    let formatter = RustFormatter::new(4, 100);

    // Example 1: Badly formatted code
    let ugly_code = r#"fn add(a:i32,b:i32)->i32{a+b}"#;
    println!("=== Example 1: Basic Function ===");
    println!("Before:\n{}\n", ugly_code);
    let formatted = formatter.format(ugly_code);
    println!("After:\n{}\n", formatted);

    // Example 2: Complex nested structures
    let complex_code = r#"
struct Point{x:i32,y:i32}impl Point{fn new(x:i32,y:i32)->Self{Self{x,y}}fn distance(&self)->f64{((self.x*self.x+self.y*self.y)as f64).sqrt()}}
"#;
    println!("=== Example 2: Complex Struct ===");
    println!("Before:\n{}\n", complex_code);
    let formatted = formatter.format(complex_code);
    println!("After:\n{}\n", formatted);

    // Example 3: Match expressions
    let match_code = r#"
fn classify(n:i32)->String{match n{0=>"zero".to_string(),1..=10=>"small".to_string(),11..=100=>"medium".to_string(),_=>"large".to_string()}}
"#;
    println!("=== Example 3: Match Expression ===");
    println!("Before:\n{}\n", match_code);
    let formatted = formatter.format(match_code);
    println!("After:\n{}\n", formatted);

    // Example 4: Using format_with_rustfmt directly for error handling
    let invalid_code = "fn broken() { let x = ";
    println!("=== Example 4: Invalid Code Handling ===");
    println!("Invalid code: {}", invalid_code);
    match formatter.format_with_rustfmt(invalid_code) {
        Ok(formatted) => println!("Formatted: {}", formatted),
        Err(e) => println!("Error (expected): {}", e),
    }
    println!("Fallback result: {}", formatter.format(invalid_code));
}

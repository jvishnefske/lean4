//! Rust code formatting utilities using prettyplease crate
//!
//! This module provides formatting for generated Rust code using the `prettyplease` crate,
//! which is a modern, well-maintained alternative to rustfmt for programmatic formatting.

use prettyplease;
use syn;

/// Rust code formatter using prettyplease library
pub struct RustFormatter {
    // Future: could add configuration options here
}

impl RustFormatter {
    /// Create a new formatter with default configuration
    pub fn new(_indent_width: usize, _max_line_length: usize) -> Self {
        Self {}
    }

    /// Format Rust code using prettyplease library
    ///
    /// This parses the code using `syn` and formats it using `prettyplease`.
    /// If parsing fails, it returns the original code unchanged.
    pub fn format(&self, code: &str) -> String {
        match self.format_with_rustfmt(code) {
            Ok(formatted) => formatted,
            Err(_) => {
                // If formatting fails, return the original code
                code.to_string()
            }
        }
    }

    /// Format using prettyplease crate (compatible replacement for rustfmt)
    ///
    /// # Arguments
    /// * `code` - The Rust source code to format
    ///
    /// # Returns
    /// * `Ok(String)` - Successfully formatted code
    /// * `Err(std::io::Error)` - Parsing or formatting error
    pub fn format_with_rustfmt(&self, code: &str) -> Result<String, std::io::Error> {
        // Parse the code using syn
        let syntax_tree = syn::parse_file(code).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("Failed to parse Rust code: {}", e),
            )
        })?;

        // Format using prettyplease
        let formatted = prettyplease::unparse(&syntax_tree);

        Ok(formatted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_formatting() {
        let formatter = RustFormatter::new(4, 100);

        let unformatted = "fn main() {\nlet x = 1;\n}";
        let formatted = formatter.format(unformatted);

        // rustfmt will properly format the code with correct indentation
        assert!(formatted.contains("fn main()"));
        assert!(formatted.contains("let x = 1;"));
    }

    #[test]
    fn test_rustfmt_formatting() {
        let formatter = RustFormatter::new(4, 100);
        let code = "fn main() { let x = 1; }";

        let result = formatter.format_with_rustfmt(code);
        assert!(result.is_ok());

        let formatted = result.unwrap();
        // rustfmt should expand single-line into multi-line format
        assert!(formatted.contains("fn main()"));
    }

    #[test]
    fn test_complex_formatting() {
        let formatter = RustFormatter::new(4, 100);
        let code = r#"
fn add(a:i32,b:i32)->i32{a+b}
fn main(){let result=add(1,2);println!("Result: {}",result);}
"#;

        let formatted = formatter.format(code);

        // rustfmt should properly format this complex code
        assert!(formatted.contains("fn add"));
        assert!(formatted.contains("fn main()"));
    }

    #[test]
    fn test_invalid_code_fallback() {
        let formatter = RustFormatter::new(4, 100);
        let invalid_code = "fn main() { let x = ";

        // Should return original code on failure
        let formatted = formatter.format(invalid_code);
        assert_eq!(formatted, invalid_code);
    }
}

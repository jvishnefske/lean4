//! Utility functions and configuration for integration tests

/// Configuration for integration tests
#[derive(Debug, Clone)]
pub struct TestConfig {
    /// Custom path to Lean executable (empty string uses PATH search)
    pub lean_path: String,
    /// Enable verbose output during compilation
    pub verbose: bool,
    /// Timeout for compilation (in seconds)
    pub timeout_secs: u64,
}

impl Default for TestConfig {
    fn default() -> Self {
        TestConfig {
            lean_path: String::new(),
            verbose: false,
            timeout_secs: 60,
        }
    }
}

impl TestConfig {
    /// Create a new test configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Set custom Lean executable path
    pub fn with_lean_path(mut self, path: impl Into<String>) -> Self {
        self.lean_path = path.into();
        self
    }

    /// Enable verbose output
    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    /// Set compilation timeout
    pub fn with_timeout_secs(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }
}

/// Utilities for working with generated Rust code
pub mod code_gen {

    /// Extract function names from generated Rust code
    pub fn extract_function_names(rust_code: &str) -> Vec<String> {
        let mut functions = Vec::new();

        for line in rust_code.lines() {
            if line.trim().starts_with("pub fn ") || line.trim().starts_with("fn ") {
                if let Some(fn_name) = extract_fn_name(line) {
                    functions.push(fn_name);
                }
            }
        }

        functions
    }

    /// Extract a single function name from a function definition line
    fn extract_fn_name(line: &str) -> Option<String> {
        let after_fn = line.split("fn ").nth(1)?;
        let fn_name = after_fn.split('(').next()?.trim();

        if !fn_name.is_empty() && fn_name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            Some(fn_name.to_string())
        } else {
            None
        }
    }

    /// Check if generated code looks valid (basic sanity check)
    pub fn is_valid_generated_code(rust_code: &str) -> bool {
        // Basic checks for valid Rust code structure
        let has_use_statements = rust_code.contains("use ");
        let has_functions = rust_code.contains("fn ");

        has_use_statements && has_functions
    }

    /// Extract imports from generated Rust code
    pub fn extract_imports(rust_code: &str) -> Vec<String> {
        rust_code
            .lines()
            .filter(|line| line.trim().starts_with("use "))
            .map(|line| line.trim().to_string())
            .collect()
    }
}

/// Pretty-printing utilities for error messages
pub mod errors {
    /// Format a compilation error with context
    pub fn format_error(
        message: &str,
        stderr: &str,
        context: Option<&str>,
    ) -> String {
        let mut result = format!("Compilation Error: {}\n", message);

        if let Some(ctx) = context {
            result.push_str(&format!("Context: {}\n", ctx));
        }

        if !stderr.is_empty() {
            result.push_str(&format!("Details:\n{}", stderr));
        }

        result
    }

    /// Parse Lean compiler error messages
    pub fn parse_lean_errors(stderr: &str) -> Vec<LeanError> {
        stderr
            .lines()
            .filter_map(|line| parse_single_error(line))
            .collect()
    }

    /// Represents a parsed Lean compiler error
    #[derive(Debug, Clone)]
    pub struct LeanError {
        pub line: Option<usize>,
        pub column: Option<usize>,
        pub message: String,
        pub file: Option<String>,
    }

    /// Parse a single error line from Lean output
    fn parse_single_error(line: &str) -> Option<LeanError> {
        // Lean error format: file.lean:line:col: error: message
        let parts: Vec<&str> = line.split(':').collect();

        if parts.len() >= 4 {
            let file = Some(parts[0].to_string());
            let line = parts[1].parse::<usize>().ok();
            let column = parts[2].parse::<usize>().ok();
            let message = parts[4..].join(":").trim().to_string();

            if !message.is_empty() {
                return Some(LeanError {
                    line,
                    column,
                    message,
                    file,
                });
            }
        }

        None
    }
}

/// Testing utilities for validating generated behavior
pub mod validation {
    /// Verify that generated code compiles without errors
    pub fn assert_compiles(result: &crate::CompilationResult) {
        if !result.success {
            panic!(
                "Compilation failed:\nstdout:\n{}\nstderr:\n{}",
                result.stdout, result.stderr
            );
        }
    }

    /// Verify specific features in generated code
    pub fn assert_contains_features(rust_code: &str, features: &[&str]) {
        for feature in features {
            assert!(
                rust_code.contains(feature),
                "Generated code missing feature: {}",
                feature
            );
        }
    }

    /// Verify that generated code doesn't contain problematic patterns
    pub fn assert_no_unsafe_code(rust_code: &str) {
        // Note: This is a simplistic check and doesn't catch all unsafe code
        assert!(
            !rust_code.contains("unsafe {"),
            "Generated code contains unsafe blocks"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_builder() {
        let config = TestConfig::new()
            .with_verbose(true)
            .with_timeout_secs(120);

        assert!(config.verbose);
        assert_eq!(config.timeout_secs, 120);
    }

    #[test]
    fn test_extract_function_names() {
        let code = r#"
pub fn add(a: i32, b: i32) -> i32 { a + b }
fn helper() { }
pub fn multiply(x: i32, y: i32) -> i32 { x * y }
        "#;

        let functions = code_gen::extract_function_names(code);
        assert!(functions.contains(&"add".to_string()));
        assert!(functions.contains(&"helper".to_string()));
        assert!(functions.contains(&"multiply".to_string()));
    }

    #[test]
    fn test_extract_imports() {
        let code = r#"
use lean_runtime::LeanValue;
use std::collections::HashMap;
        "#;

        let imports = code_gen::extract_imports(code);
        assert_eq!(imports.len(), 2);
        assert!(imports[0].contains("lean_runtime"));
    }

    #[test]
    fn test_is_valid_generated_code() {
        let valid = r#"use lean_runtime::LeanValue;
fn test() { }"#;

        let invalid = "some random text";

        assert!(code_gen::is_valid_generated_code(valid));
        assert!(!code_gen::is_valid_generated_code(invalid));
    }

    #[test]
    fn test_format_error() {
        let error = errors::format_error(
            "Test failed",
            "Some stderr output",
            Some("Context info"),
        );

        assert!(error.contains("Test failed"));
        assert!(error.contains("Some stderr output"));
        assert!(error.contains("Context info"));
    }
}

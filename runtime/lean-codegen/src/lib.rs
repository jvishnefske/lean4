//! Lean to Rust Code Generator
//!
//! This library provides functionality to read Lean source files and generate
//! clean, idiomatic Rust code.
//!
//! # Example
//!
//! ```no_run
//! use lean_codegen::{CodeGenerator, GeneratorConfig};
//!
//! let config = GeneratorConfig::default();
//! let generator = CodeGenerator::new(config)?;
//!
//! let rust_code = generator.generate_from_file("example.lean")?;
//! println!("{}", rust_code);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;
use std::io::Write;

mod ir;
mod rustgen;
pub mod formatter;

pub use ir::{LeanIR, IRDecl, IRExpr, IRFnBody, IRType, IRParam, LitValue};
pub use rustgen::RustCodeGenerator;
pub use formatter::RustFormatter;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CodegenError {
    #[error("Failed to read Lean file: {0}")]
    FileRead(#[from] std::io::Error),

    #[error("Lean compiler not found in PATH")]
    LeanNotFound,

    #[error("Lean compilation failed: {0}")]
    LeanCompilationFailed(String),

    #[error("IR parsing failed: {0}")]
    IRParsingFailed(String),

    #[error("Code generation failed: {0}")]
    CodeGenerationFailed(String),
}

pub type Result<T> = std::result::Result<T, CodegenError>;

/// Configuration for the code generator
#[derive(Debug, Clone)]
pub struct GeneratorConfig {
    /// Path to the Lean executable (auto-detected if None)
    pub lean_path: Option<PathBuf>,

    /// Whether to generate inline comments
    pub generate_comments: bool,

    /// Whether to format the generated code
    pub format_code: bool,

    /// Indentation width (spaces)
    pub indent_width: usize,

    /// Maximum line length for formatting
    pub max_line_length: usize,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            lean_path: None,
            generate_comments: true,
            format_code: true,
            indent_width: 4,
            max_line_length: 100,
        }
    }
}

/// Main code generator for Lean to Rust translation
pub struct CodeGenerator {
    config: GeneratorConfig,
    lean_path: PathBuf,
}

impl CodeGenerator {
    /// Create a new code generator with the given configuration
    pub fn new(config: GeneratorConfig) -> Result<Self> {
        let lean_path = if let Some(path) = &config.lean_path {
            path.clone()
        } else {
            Self::find_lean_executable()?
        };

        Ok(Self { config, lean_path })
    }

    /// Find the Lean executable in PATH
    fn find_lean_executable() -> Result<PathBuf> {
        // Try common locations
        let candidates = ["lean", "lean4", "./build/release/stage1/bin/lean"];

        for candidate in candidates {
            if let Ok(output) = Command::new(candidate).arg("--version").output() {
                if output.status.success() {
                    return Ok(PathBuf::from(candidate));
                }
            }
        }

        Err(CodegenError::LeanNotFound)
    }

    /// Generate Rust code from a Lean source file
    pub fn generate_from_file<P: AsRef<Path>>(&self, lean_file: P) -> Result<String> {
        let lean_file = lean_file.as_ref();

        // Step 1: Compile Lean file to get IR
        let ir = self.compile_to_ir(lean_file)?;

        // Step 2: Generate Rust code from IR
        let rust_code = self.generate_rust_from_ir(&ir)?;

        // Step 3: Format the code if requested
        let final_code = if self.config.format_code {
            self.format_rust_code(&rust_code)?
        } else {
            rust_code
        };

        Ok(final_code)
    }

    /// Generate Rust code from a Lean source string
    pub fn generate_from_source(&self, source: &str) -> Result<String> {
        // Create a temporary file
        use std::fs::File;
        let temp_path = std::env::temp_dir().join(format!("lean_temp_{}.lean", std::process::id()));
        let mut temp_file = File::create(&temp_path)?;
        temp_file.write_all(source.as_bytes())?;
        drop(temp_file);

        let result = self.generate_from_file(&temp_path);

        // Clean up temp file
        let _ = std::fs::remove_file(&temp_path);

        result
    }

    /// Compile a Lean file to IR (JSON format)
    fn compile_to_ir(&self, lean_file: &Path) -> Result<LeanIR> {
        // Create a temporary file for JSON IR output
        let temp_ir = std::env::temp_dir().join(format!("lean_ir_{}.json", std::process::id()));

        // Invoke Lean compiler to generate JSON IR
        // Note: This requires the Lean compiler to support --emit-ir=json flag
        // and have the generateJsonIR function wired into the compiler pipeline
        let output = Command::new(&self.lean_path)
            .arg("--emit-ir=json")
            .arg(lean_file)
            .arg("-o")
            .arg(&temp_ir)
            .output()
            .map_err(|e| CodegenError::LeanCompilationFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            // Clean up temp file
            let _ = std::fs::remove_file(&temp_ir);
            return Err(CodegenError::LeanCompilationFailed(format!(
                "Lean compilation failed: {}",
                stderr
            )));
        }

        // Read the generated JSON IR
        let json_content = std::fs::read_to_string(&temp_ir)
            .map_err(|e| CodegenError::IRParsingFailed(e.to_string()))?;

        // Clean up temp file
        let _ = std::fs::remove_file(&temp_ir);

        // Parse JSON IR
        let ir: LeanIR = serde_json::from_str(&json_content)
            .map_err(|e| CodegenError::IRParsingFailed(format!("JSON parse error: {}", e)))?;

        Ok(ir)
    }

    /// Generate Rust code from IR
    fn generate_rust_from_ir(&self, ir: &LeanIR) -> Result<String> {
        let mut generator = RustCodeGenerator::new(self.config.clone());
        generator.generate(ir)
    }

    /// Format Rust code
    fn format_rust_code(&self, code: &str) -> Result<String> {
        let formatter = RustFormatter::new(
            self.config.indent_width,
            self.config.max_line_length,
        );
        Ok(formatter.format(code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_lean_executable() {
        // This may fail in CI if Lean is not installed
        let result = CodeGenerator::find_lean_executable();
        if result.is_ok() {
            let path = result.unwrap();
            assert!(path.to_str().unwrap().contains("lean"));
        }
    }

    #[test]
    fn test_config_default() {
        let config = GeneratorConfig::default();
        assert!(config.format_code);
        assert!(config.generate_comments);
        assert_eq!(config.indent_width, 4);
    }

    #[test]
    fn test_code_generator_creation() {
        let config = GeneratorConfig::default();
        // This might fail if Lean is not in PATH, which is acceptable
        let _ = CodeGenerator::new(config);
    }
}

//! Integration testing framework for Lean 4 Rust code generation
//!
//! This library provides utilities for testing the EmitRust backend by:
//! 1. Invoking the Lean compiler to generate Rust code from Lean source
//! 2. Compiling generated Rust code as a library crate
//! 3. Providing utilities to load and test generated code
//!
//! # Example
//!
//! ```no_run
//! use lean_integration_tests::LeanTestCase;
//!
//! #[test]
//! fn test_simple_function() {
//!     let mut test = LeanTestCase::new("test_simple").unwrap();
//!     test.add_lean_source("Simple.lean", r#"
//!         def add (a b : Nat) : Nat := a + b
//!     "#).unwrap();
//!     let result = test.compile().unwrap();
//!     assert!(result.success);
//! }
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;
use anyhow::{anyhow, Context, Result};

pub mod compiler;
pub mod utils;

pub use compiler::LeanCompiler;
pub use utils::TestConfig;

/// A single test case for Lean Rust code generation
pub struct LeanTestCase {
    name: String,
    temp_dir: TempDir,
    lean_sources: Vec<(String, String)>,
    config: TestConfig,
}

/// Result of a compilation step
#[derive(Debug, Clone)]
pub struct CompilationResult {
    /// Whether compilation succeeded
    pub success: bool,
    /// Path to the generated Rust code (if successful)
    pub rust_code_path: Option<PathBuf>,
    /// Standard output from compilation
    pub stdout: String,
    /// Standard error from compilation
    pub stderr: String,
    /// Exit code
    pub exit_code: Option<i32>,
}

impl LeanTestCase {
    /// Create a new test case with the given name
    pub fn new(name: &str) -> Result<Self> {
        let temp_dir = TempDir::new()
            .context("Failed to create temporary directory for test")?;

        Ok(LeanTestCase {
            name: name.to_string(),
            temp_dir,
            lean_sources: Vec::new(),
            config: TestConfig::default(),
        })
    }

    /// Get the temporary directory path
    pub fn temp_dir(&self) -> &Path {
        self.temp_dir.path()
    }

    /// Add Lean source code to this test case
    pub fn add_lean_source(&mut self, filename: &str, source: &str) -> Result<()> {
        // Validate filename
        if !filename.ends_with(".lean") {
            return Err(anyhow!("Filename must end with .lean"));
        }

        self.lean_sources.push((filename.to_string(), source.to_string()));
        Ok(())
    }

    /// Set the test configuration
    pub fn set_config(&mut self, config: TestConfig) {
        self.config = config;
    }

    /// Compile the Lean sources to Rust code
    ///
    /// This invokes the Lean compiler with the Rust backend and returns
    /// information about the compilation result.
    pub fn compile(&self) -> Result<CompilationResult> {
        // Write Lean sources to temporary files
        for (filename, source) in &self.lean_sources {
            let file_path = self.temp_dir.path().join(filename);

            // Create parent directories if needed
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent)
                    .context("Failed to create source directory")?;
            }

            fs::write(&file_path, source)
                .context("Failed to write Lean source file")?;
        }

        // Get the primary Lean file (first one)
        let primary_file = self.lean_sources.first()
            .ok_or_else(|| anyhow!("No Lean source files added to test case"))?
            .0.clone();

        let primary_path = self.temp_dir.path().join(&primary_file);

        // Invoke Lean compiler with Rust backend
        let mut compiler = LeanCompiler::new()
            .context("Failed to initialize Lean compiler")?;

        if !self.config.lean_path.is_empty() {
            compiler.set_lean_path(&self.config.lean_path);
        }

        compiler.compile_to_rust(&primary_path, self.temp_dir.path())
            .context("Lean compilation failed")
    }

    /// Compile Lean sources and build as a Rust library crate
    ///
    /// Returns the path to the built library artifact
    pub fn compile_and_build_lib(&self) -> Result<PathBuf> {
        let compile_result = self.compile()?;

        if !compile_result.success {
            return Err(anyhow!(
                "Lean compilation failed:\nstdout: {}\nstderr: {}",
                compile_result.stdout,
                compile_result.stderr
            ));
        }

        let rust_code_path = compile_result.rust_code_path
            .ok_or_else(|| anyhow!("No Rust code path in successful compilation"))?;

        // Create a Cargo.toml for the generated code
        self.create_cargo_toml(&rust_code_path)?;

        // Build the generated code
        self.build_rust_crate(&rust_code_path)
    }

    /// Create a Cargo.toml for the generated Rust code
    fn create_cargo_toml(&self, rust_dir: &Path) -> Result<()> {
        let cargo_toml = rust_dir.join("Cargo.toml");

        let toml_content = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
lean-runtime = {{ path = "{}" }}

[lib]
name = "{}"
path = "lib.rs"
"#,
            self.name,
            self.get_runtime_path()?.display(),
            self.name.replace('-', "_")
        );

        fs::write(cargo_toml, toml_content)
            .context("Failed to write Cargo.toml")?;

        Ok(())
    }

    /// Build the Rust crate and return path to the compiled library
    fn build_rust_crate(&self, rust_dir: &Path) -> Result<PathBuf> {
        let output = Command::new("cargo")
            .arg("build")
            .arg("--release")
            .current_dir(rust_dir)
            .output()
            .context("Failed to execute cargo build")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Cargo build failed:\n{}", stderr));
        }

        // Return path to built library artifact
        // The actual path depends on OS and library type
        let lib_name = self.name.replace('-', "_");
        #[cfg(target_os = "linux")]
        let lib_path = rust_dir.join("target/release").join(format!("lib{}.a", lib_name));

        #[cfg(target_os = "macos")]
        let lib_path = rust_dir.join("target/release").join(format!("lib{}.a", lib_name));

        #[cfg(target_os = "windows")]
        let lib_path = rust_dir.join("target/release").join(format!("{}.lib", lib_name));

        if !lib_path.exists() {
            return Err(anyhow!(
                "Library not found at expected path: {}",
                lib_path.display()
            ));
        }

        Ok(lib_path)
    }

    /// Get the path to the lean-runtime crate
    fn get_runtime_path(&self) -> Result<PathBuf> {
        let current_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        Ok(current_dir.parent()
            .ok_or_else(|| anyhow!("Failed to find runtime path"))?
            .join("lean-runtime"))
    }
}

/// Integration test metadata
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TestMetadata {
    /// Test name
    pub name: String,
    /// Description of what is being tested
    pub description: String,
    /// Expected features to test
    pub features: Vec<String>,
}

impl TestMetadata {
    /// Create new test metadata
    pub fn new(name: &str, description: &str) -> Self {
        TestMetadata {
            name: name.to_string(),
            description: description.to_string(),
            features: Vec::new(),
        }
    }

    /// Add a feature to test
    pub fn add_feature(&mut self, feature: String) {
        self.features.push(feature);
    }
}

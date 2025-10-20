//! Lean compiler invocation for Rust code generation

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use anyhow::{anyhow, Context, Result};
use crate::CompilationResult;

/// Lean compiler wrapper for invoking the Rust backend
pub struct LeanCompiler {
    lean_path: PathBuf,
}

impl LeanCompiler {
    /// Find and create a new Lean compiler instance
    ///
    /// Searches for `lean` executable in PATH
    pub fn new() -> Result<Self> {
        let lean_path = Self::find_lean_executable()
            .context("Could not find 'lean' executable in PATH")?;

        Ok(LeanCompiler { lean_path })
    }

    /// Set custom path to Lean executable
    pub fn set_lean_path(&mut self, path: &str) {
        self.lean_path = PathBuf::from(path);
    }

    /// Get the Lean compiler path
    pub fn lean_path(&self) -> &Path {
        &self.lean_path
    }

    /// Find the Lean executable in PATH
    fn find_lean_executable() -> Result<PathBuf> {
        // Try to find 'lean' in PATH using 'which'
        #[cfg(unix)]
        {
            let output = Command::new("which")
                .arg("lean")
                .output()
                .context("Failed to execute 'which lean'")?;

            if output.status.success() {
                let path_str = String::from_utf8(output.stdout)?
                    .trim()
                    .to_string();

                let path = PathBuf::from(&path_str);
                if path.exists() {
                    return Ok(path);
                }
            }
        }

        // Fallback: try direct execution
        let lean_path = PathBuf::from("lean");
        let output = Command::new(&lean_path)
            .arg("--version")
            .output();

        if output.is_ok() {
            return Ok(lean_path);
        }

        Err(anyhow!(
            "Could not find Lean executable. Make sure 'lean' is in your PATH."
        ))
    }

    /// Compile a Lean file to Rust code using the Rust backend
    ///
    /// # Arguments
    /// - `lean_file`: Path to the Lean source file
    /// - `output_dir`: Directory where generated Rust code should be placed
    pub fn compile_to_rust(&self, lean_file: &Path, output_dir: &Path) -> Result<CompilationResult> {
        // Validate input file
        if !lean_file.exists() {
            return Err(anyhow!("Lean file not found: {}", lean_file.display()));
        }

        if !lean_file.extension().map(|e| e == "lean").unwrap_or(false) {
            return Err(anyhow!("File must have .lean extension"));
        }

        // Create output directory if it doesn't exist
        fs::create_dir_all(output_dir)
            .context("Failed to create output directory")?;

        // Generate output filename
        let file_stem = lean_file.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");

        let rust_output_path = output_dir.join(format!("{}.rs", file_stem));

        // Build the Lean compiler command
        // Expected: lean --emit=rust --output=<path> <input.lean>
        let mut cmd = Command::new(&self.lean_path);

        cmd.arg("--emit=rust")
            .arg(format!("--output={}", rust_output_path.display()))
            .arg(lean_file);

        // Execute the compiler
        let output = cmd.output()
            .context("Failed to execute Lean compiler")?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let success = output.status.success();

        Ok(CompilationResult {
            success,
            rust_code_path: if success {
                Some(rust_output_path)
            } else {
                None
            },
            stdout,
            stderr,
            exit_code: output.status.code(),
        })
    }

    /// Compile a Lean package to Rust code
    ///
    /// This is useful for testing entire projects, not just single files
    pub fn compile_package_to_rust(
        &self,
        package_dir: &Path,
        output_dir: &Path,
    ) -> Result<CompilationResult> {
        if !package_dir.is_dir() {
            return Err(anyhow!("Package directory not found: {}", package_dir.display()));
        }

        // Create output directory
        fs::create_dir_all(output_dir)
            .context("Failed to create output directory")?;

        // Build the Lean compiler command for package compilation
        let mut cmd = Command::new(&self.lean_path);

        cmd.arg("--emit=rust")
            .arg(format!("--output={}", output_dir.display()))
            .arg(package_dir);

        // Execute the compiler
        let output = cmd.output()
            .context("Failed to execute Lean compiler")?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let success = output.status.success();

        Ok(CompilationResult {
            success,
            rust_code_path: if success {
                Some(output_dir.to_path_buf())
            } else {
                None
            },
            stdout,
            stderr,
            exit_code: output.status.code(),
        })
    }

    /// Check the Lean compiler version
    pub fn version(&self) -> Result<String> {
        let output = Command::new(&self.lean_path)
            .arg("--version")
            .output()
            .context("Failed to get Lean version")?;

        if !output.status.success() {
            return Err(anyhow!("Failed to get Lean version"));
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// Verify that Rust backend is available in this Lean build
    pub fn has_rust_backend(&self) -> Result<bool> {
        let output = Command::new(&self.lean_path)
            .arg("--help")
            .output()
            .context("Failed to run lean --help")?;

        let help_text = String::from_utf8_lossy(&output.stdout);
        Ok(help_text.contains("emit=rust"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_lean_executable() {
        // This test checks if Lean is in PATH
        // It's not critical, as the test suite should handle missing Lean gracefully
        match LeanCompiler::find_lean_executable() {
            Ok(path) => {
                assert!(path.exists(), "Found path {} doesn't exist", path.display());
            }
            Err(_) => {
                eprintln!("Lean not found in PATH (this is OK if not installed)");
            }
        }
    }
}

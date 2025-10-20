//! Rust code formatting utilities

/// Simple Rust code formatter
pub struct RustFormatter {
    indent_width: usize,
    max_line_length: usize,
}

impl RustFormatter {
    pub fn new(indent_width: usize, max_line_length: usize) -> Self {
        Self {
            indent_width,
            max_line_length,
        }
    }

    /// Format Rust code
    pub fn format(&self, code: &str) -> String {
        // For now, we'll do basic formatting
        // In production, you might want to use rustfmt via std::process::Command

        let mut formatted = String::new();
        let mut indent_level: usize = 0;

        for line in code.lines() {
            let trimmed = line.trim();

            // Decrease indent for closing braces
            if trimmed.starts_with('}') {
                indent_level = indent_level.saturating_sub(1);
            }

            // Add indentation
            for _ in 0..indent_level {
                formatted.push_str(&" ".repeat(self.indent_width));
            }

            formatted.push_str(trimmed);
            formatted.push('\n');

            // Increase indent after opening braces
            if trimmed.ends_with('{') && !trimmed.contains('}') {
                indent_level += 1;
            }
        }

        formatted
    }

    /// Format using rustfmt if available
    pub fn format_with_rustfmt(&self, code: &str) -> Result<String, std::io::Error> {
        use std::process::{Command, Stdio};
        use std::io::Write;

        let mut child = Command::new("rustfmt")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(code.as_bytes())?;
        }

        let output = child.wait_with_output()?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            // Fall back to basic formatting
            Ok(self.format(code))
        }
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

        assert!(formatted.contains("    let x = 1;"));
    }

    #[test]
    fn test_rustfmt_fallback() {
        let formatter = RustFormatter::new(4, 100);
        let code = "fn main() { let x = 1; }";

        // Try rustfmt, but accept basic formatting if it fails
        let result = formatter.format_with_rustfmt(code);
        assert!(result.is_ok());
    }
}

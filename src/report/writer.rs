//! Report writer for saving benchmark reports to various file formats

use super::BenchmarkReport;
use anyhow::{Context, Result};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Writer for saving benchmark reports to files
pub struct ReportWriter {
    output_dir: PathBuf,
}

impl ReportWriter {
    /// Create a new report writer with the specified output directory
    pub fn new<P: AsRef<Path>>(output_dir: P) -> Self {
        Self {
            output_dir: output_dir.as_ref().to_path_buf(),
        }
    }

    /// Write all report formats to the output directory
    pub fn write_all(&self, report: &BenchmarkReport) -> Result<()> {
        // Create output directory if it doesn't exist
        fs::create_dir_all(&self.output_dir).context("Failed to create output directory")?;

        // Write each format
        self.write_markdown(report)?;
        self.write_json(report)?;
        self.write_csv(report)?;
        self.write_html(report)?;

        println!("\n✓ Reports saved to: {}", self.output_dir.display());

        Ok(())
    }

    /// Write Markdown report
    pub fn write_markdown(&self, report: &BenchmarkReport) -> Result<()> {
        let path = self.output_dir.join("benchmark_report.md");
        let content = report.to_markdown();
        self.write_file(&path, content.as_bytes())?;
        println!("  - Markdown: {}", path.display());
        Ok(())
    }

    /// Write JSON report
    pub fn write_json(&self, report: &BenchmarkReport) -> Result<()> {
        let path = self.output_dir.join("benchmark_report.json");
        let content = report.to_json()?;
        self.write_file(&path, content.as_bytes())?;
        println!("  - JSON: {}", path.display());
        Ok(())
    }

    /// Write CSV report
    pub fn write_csv(&self, report: &BenchmarkReport) -> Result<()> {
        let path = self.output_dir.join("benchmark_results.csv");
        let content = report.to_csv()?;
        self.write_file(&path, content.as_bytes())?;
        println!("  - CSV: {}", path.display());
        Ok(())
    }

    /// Write HTML report
    pub fn write_html(&self, report: &BenchmarkReport) -> Result<()> {
        let path = self.output_dir.join("benchmark_report.html");
        let content = report.to_html();
        self.write_file(&path, content.as_bytes())?;
        println!("  - HTML: {}", path.display());
        Ok(())
    }

    /// Helper method to write content to a file
    fn write_file(&self, path: &Path, content: &[u8]) -> Result<()> {
        let mut file =
            File::create(path).context(format!("Failed to create file: {}", path.display()))?;
        file.write_all(content)
            .context(format!("Failed to write to file: {}", path.display()))?;
        Ok(())
    }

    /// Get the output directory path
    pub fn output_dir(&self) -> &Path {
        &self.output_dir
    }
}

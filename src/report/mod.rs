//! # Report Module
//!
//! This module provides functionality for generating comprehensive benchmark reports,
//! including tables, charts, and analysis of performance metrics across different systems.

pub mod analyzer;
pub mod formatter;
pub mod writer;

pub use analyzer::ResultAnalyzer;
pub use formatter::ResultFormatter;
pub use writer::ReportWriter;

use crate::{BenchmarkResult, OperationType, SystemType};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Comprehensive benchmark report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkReport {
    /// Timestamp when the report was generated
    pub generated_at: String,
    /// Configuration used for benchmarks
    pub config: ReportConfig,
    /// Results organized by system and operation
    pub results: Vec<BenchmarkResult>,
    /// Summary statistics
    pub summary: ReportSummary,
    /// Comparative analysis
    pub comparison: ComparisonAnalysis,
}

/// Configuration metadata for the report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    pub dataset_sizes: Vec<usize>,
    pub num_runs: usize,
    pub warmup_runs: usize,
    pub knn_k: usize,
    pub systems_tested: Vec<String>,
}

/// Summary statistics across all benchmarks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    /// Total number of benchmarks executed
    pub total_benchmarks: usize,
    /// Total duration of all benchmarks
    pub total_duration_secs: f64,
    /// Winner by operation type
    pub winners_by_operation: HashMap<String, SystemWinner>,
    /// Overall winner (best average across all operations)
    pub overall_winner: String,
}

/// Winner information for an operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemWinner {
    pub system: String,
    pub metric: String,
    pub value: f64,
}

/// Comparative analysis between systems
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonAnalysis {
    /// Performance ratios (System A / System B)
    pub performance_ratios: HashMap<String, f64>,
    /// Key findings and insights
    pub insights: Vec<String>,
    /// Recommendations based on analysis
    pub recommendations: Vec<String>,
}

impl BenchmarkReport {
    /// Create a new benchmark report from results
    pub fn new(results: Vec<BenchmarkResult>, config: ReportConfig) -> Self {
        let generated_at = chrono::Utc::now().to_rfc3339();

        // Analyze results
        let analyzer = ResultAnalyzer::new(&results);
        let summary = analyzer.generate_summary(&config);
        let comparison = analyzer.generate_comparison();

        Self {
            generated_at,
            config,
            results,
            summary,
            comparison,
        }
    }

    /// Generate a markdown report
    pub fn to_markdown(&self) -> String {
        ResultFormatter::format_markdown(self)
    }

    /// Generate an HTML report
    pub fn to_html(&self) -> String {
        ResultFormatter::format_html(self)
    }

    /// Generate a JSON report
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| anyhow::anyhow!("Failed to serialize report to JSON: {}", e))
    }

    /// Generate a CSV report for detailed metrics
    pub fn to_csv(&self) -> Result<String> {
        ResultFormatter::format_csv(self)
    }

    /// Save the report to files in multiple formats
    pub fn save_all<P: AsRef<Path>>(&self, output_dir: P) -> Result<()> {
        let writer = ReportWriter::new(output_dir);
        writer.write_all(self)
    }

    /// Get results for a specific system
    pub fn results_for_system(&self, system: SystemType) -> Vec<&BenchmarkResult> {
        self.results.iter().filter(|r| r.system == system).collect()
    }

    /// Get results for a specific operation
    pub fn results_for_operation(&self, operation: OperationType) -> Vec<&BenchmarkResult> {
        self.results
            .iter()
            .filter(|r| r.operation == operation)
            .collect()
    }

    /// Get results for a specific dataset size
    pub fn results_for_size(&self, size: usize) -> Vec<&BenchmarkResult> {
        self.results
            .iter()
            .filter(|r| r.dataset_size == size)
            .collect()
    }
}

/// Helper function to format duration in a human-readable way
pub fn format_duration(secs: f64) -> String {
    if secs < 1.0 {
        format!("{:.2}ms", secs * 1000.0)
    } else if secs < 60.0 {
        format!("{:.2}s", secs)
    } else {
        let mins = (secs / 60.0).floor();
        let remaining_secs = secs % 60.0;
        format!("{}m {:.2}s", mins, remaining_secs)
    }
}

/// Helper function to format throughput
pub fn format_throughput(ops_per_sec: f64) -> String {
    if ops_per_sec >= 1_000_000.0 {
        format!("{:.2}M ops/s", ops_per_sec / 1_000_000.0)
    } else if ops_per_sec >= 1_000.0 {
        format!("{:.2}K ops/s", ops_per_sec / 1_000.0)
    } else {
        format!("{:.2} ops/s", ops_per_sec)
    }
}

/// Helper function to format memory size
pub fn format_memory(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

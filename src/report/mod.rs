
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkReport {
    pub generated_at: String,
    pub config: ReportConfig,
    pub results: Vec<BenchmarkResult>,
    pub summary: ReportSummary,
    pub comparison: ComparisonAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    pub dataset_sizes: Vec<usize>,
    pub num_runs: usize,
    pub warmup_runs: usize,
    pub systems_tested: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub total_benchmarks: usize,
    pub total_duration_secs: f64,
    pub winners_by_operation: HashMap<String, SystemWinner>,
    pub overall_winner: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemWinner {
    pub system: String,
    pub metric: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonAnalysis {
    pub performance_ratios: HashMap<String, f64>,
    pub insights: Vec<String>,
    pub recommendations: Vec<String>,
}

impl BenchmarkReport {
    pub fn new(results: Vec<BenchmarkResult>, config: ReportConfig) -> Self {
        let generated_at = chrono::Utc::now().to_rfc3339();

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

    pub fn to_markdown(&self) -> String {
        ResultFormatter::format_markdown(self)
    }

    pub fn to_html(&self) -> String {
        ResultFormatter::format_html(self)
    }

    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| anyhow::anyhow!("Failed to serialize report to JSON: {}", e))
    }

    pub fn to_csv(&self) -> Result<String> {
        ResultFormatter::format_csv(self)
    }

    pub fn save_all<P: AsRef<Path>>(&self, output_dir: P) -> Result<()> {
        let writer = ReportWriter::new(output_dir);
        writer.write_all(self)
    }

    pub fn results_for_system(&self, system: SystemType) -> Vec<&BenchmarkResult> {
        self.results.iter().filter(|r| r.system == system).collect()
    }

    pub fn results_for_operation(&self, operation: OperationType) -> Vec<&BenchmarkResult> {
        self.results
            .iter()
            .filter(|r| r.operation == operation)
            .collect()
    }

    pub fn results_for_size(&self, size: usize) -> Vec<&BenchmarkResult> {
        self.results
            .iter()
            .filter(|r| r.dataset_size == size)
            .collect()
    }
}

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

pub fn format_throughput(ops_per_sec: f64) -> String {
    if ops_per_sec >= 1_000_000.0 {
        format!("{:.2}M ops/s", ops_per_sec / 1_000_000.0)
    } else if ops_per_sec >= 1_000.0 {
        format!("{:.2}K ops/s", ops_per_sec / 1_000.0)
    } else {
        format!("{:.2} ops/s", ops_per_sec)
    }
}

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

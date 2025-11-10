pub mod analyzer;
pub mod formatter;
pub mod writer;

pub use analyzer::ResultAnalyzer;
pub use formatter::ResultFormatter;
pub use writer::ReportWriter;

use crate::BenchmarkResult;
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
}

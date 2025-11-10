//! Result formatter for generating reports in various formats

use super::BenchmarkReport;
use anyhow::Result;

/// Formatter for benchmark results
pub struct ResultFormatter;

impl ResultFormatter {
    /// Format results as CSV
    pub fn format_csv(report: &BenchmarkReport) -> Result<String> {
        let mut csv = String::new();

        // CSV Header
        csv.push_str("System,Operation,Dataset Size,Throughput (ops/s),Latency (ms),");
        csv.push_str("Latency StdDev (ms),Latency P95 (ms),Latency P99 (ms),");
        csv.push_str("CPU Avg (%),CPU Peak (%),Memory Avg (MB),Memory Peak (MB),");
        csv.push_str("Energy (J),Avg Power (W)\n");

        // CSV Rows
        for result in &report.results {
            csv.push_str(&format!(
                "{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}\n",
                result.system,
                result.operation,
                result.dataset_size,
                result.metrics.throughput_ops_per_sec,
                result.metrics.latency_ms,
                result.metrics.latency_std_dev_ms,
                result.metrics.latency_p95_ms,
                result.metrics.latency_p99_ms,
                result.metrics.cpu.average_percent,
                result.metrics.cpu.peak_percent,
                result.metrics.memory.average_mb,
                result.metrics.memory.peak_mb,
                result
                    .metrics
                    .energy
                    .as_ref()
                    .map(|e| e.total_joules)
                    .unwrap_or(0.0),
                result
                    .metrics
                    .energy
                    .as_ref()
                    .map(|e| e.average_watts)
                    .unwrap_or(0.0),
            ));
        }

        Ok(csv)
    }

    /// Format results as Markdown
    pub fn format_markdown(report: &BenchmarkReport) -> String {
        let mut md = String::new();

        md.push_str(&format!("# Benchmark Report\n\n"));
        md.push_str(&format!("Generated: {}\n\n", report.generated_at));

        // Configuration
        md.push_str("## Configuration\n\n");
        md.push_str(&format!(
            "- Dataset Sizes: {:?}\n",
            report.config.dataset_sizes
        ));
        md.push_str(&format!("- Number of Runs: {}\n", report.config.num_runs));
        md.push_str(&format!(
            "- Systems: {:?}\n\n",
            report.config.systems_tested
        ));

        // Summary
        md.push_str("## Summary\n\n");
        md.push_str(&format!(
            "- Total Benchmarks: {}\n",
            report.summary.total_benchmarks
        ));
        md.push_str(&format!(
            "- Total Duration: {:.2}s\n",
            report.summary.total_duration_secs
        ));
        md.push_str(&format!(
            "- Overall Winner: {}\n\n",
            report.summary.overall_winner
        ));

        // Winners by Operation
        md.push_str("### Winners by Operation\n\n");
        for (operation, winner) in &report.summary.winners_by_operation {
            md.push_str(&format!(
                "- **{}**: {} ({}: {:.2})\n",
                operation, winner.system, winner.metric, winner.value
            ));
        }
        md.push_str("\n");

        // Results Table
        md.push_str("## Detailed Results\n\n");
        md.push_str("| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |\n");
        md.push_str("|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|\n");

        for result in &report.results {
            md.push_str(&format!(
                "| {} | {} | {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} |\n",
                result.system,
                result.operation,
                result.dataset_size,
                result.metrics.throughput_ops_per_sec,
                result.metrics.latency_ms,
                result.metrics.cpu.average_percent,
                result.metrics.memory.average_mb,
                result
                    .metrics
                    .energy
                    .as_ref()
                    .map(|e| e.total_joules)
                    .unwrap_or(0.0),
            ));
        }
        md.push_str("\n");

        // Insights
        if !report.comparison.insights.is_empty() {
            md.push_str("## Key Insights\n\n");
            for insight in &report.comparison.insights {
                md.push_str(&format!("- {}\n", insight));
            }
            md.push_str("\n");
        }

        md
    }

    /// Format results as HTML
    pub fn format_html(report: &BenchmarkReport) -> String {
        let mut html = String::new();

        html.push_str("<!DOCTYPE html>\n<html>\n<head>\n");
        html.push_str("<meta charset=\"utf-8\">\n");
        html.push_str("<title>Benchmark Report</title>\n");
        html.push_str("<style>\n");
        html.push_str("body { font-family: Arial, sans-serif; margin: 20px; }\n");
        html.push_str("table { border-collapse: collapse; width: 100%; margin: 20px 0; }\n");
        html.push_str("th, td { border: 1px solid #ddd; padding: 8px; text-align: left; }\n");
        html.push_str("th { background-color: #4CAF50; color: white; }\n");
        html.push_str("tr:nth-child(even) { background-color: #f2f2f2; }\n");
        html.push_str("</style>\n");
        html.push_str("</head>\n<body>\n");

        html.push_str(&format!("<h1>Benchmark Report</h1>\n"));
        html.push_str(&format!("<p>Generated: {}</p>\n", report.generated_at));

        // Configuration
        html.push_str("<h2>Configuration</h2>\n");
        html.push_str("<ul>\n");
        html.push_str(&format!(
            "<li>Dataset Sizes: {:?}</li>\n",
            report.config.dataset_sizes
        ));
        html.push_str(&format!(
            "<li>Number of Runs: {}</li>\n",
            report.config.num_runs
        ));
        html.push_str(&format!(
            "<li>Systems: {:?}</li>\n",
            report.config.systems_tested
        ));
        html.push_str("</ul>\n");

        // Summary
        html.push_str("<h2>Summary</h2>\n");
        html.push_str("<ul>\n");
        html.push_str(&format!(
            "<li>Total Benchmarks: {}</li>\n",
            report.summary.total_benchmarks
        ));
        html.push_str(&format!(
            "<li>Total Duration: {:.2}s</li>\n",
            report.summary.total_duration_secs
        ));
        html.push_str(&format!(
            "<li>Overall Winner: <strong>{}</strong></li>\n",
            report.summary.overall_winner
        ));
        html.push_str("</ul>\n");

        // Results Table
        html.push_str("<h2>Detailed Results</h2>\n");
        html.push_str("<table>\n");
        html.push_str("<tr>");
        html.push_str("<th>System</th><th>Operation</th><th>Dataset Size</th>");
        html.push_str("<th>Throughput (ops/s)</th><th>Latency (ms)</th>");
        html.push_str("<th>CPU (%)</th><th>Memory (MB)</th><th>Energy (J)</th>");
        html.push_str("</tr>\n");

        for result in &report.results {
            html.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td></tr>\n",
                result.system,
                result.operation,
                result.dataset_size,
                result.metrics.throughput_ops_per_sec,
                result.metrics.latency_ms,
                result.metrics.cpu.average_percent,
                result.metrics.memory.average_mb,
                result.metrics.energy.as_ref().map(|e| e.total_joules).unwrap_or(0.0),
            ));
        }

        html.push_str("</table>\n");
        html.push_str("</body>\n</html>\n");

        html
    }
}

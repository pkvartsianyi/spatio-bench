//! Result formatter for generating reports in various formats

use super::BenchmarkReport;

use anyhow::Result;
use tabled::{Table, Tabled};

/// Formatter for benchmark results
pub struct ResultFormatter;

impl ResultFormatter {
    /// Format results as Markdown
    pub fn format_markdown(report: &BenchmarkReport) -> String {
        let mut output = String::new();

        // Header
        output.push_str("# Geospatial Performance Benchmark Report\n\n");
        output.push_str(&format!("Generated: {}\n\n", report.generated_at));

        // Configuration
        output.push_str("## Configuration\n\n");
        output.push_str(&format!(
            "- Dataset Sizes: {:?}\n",
            report.config.dataset_sizes
        ));
        output.push_str(&format!("- Number of Runs: {}\n", report.config.num_runs));
        output.push_str(&format!("- Warmup Runs: {}\n", report.config.warmup_runs));
        output.push_str(&format!(
            "- Systems Tested: {}\n\n",
            report.config.systems_tested.join(", ")
        ));

        // Summary
        output.push_str("## Summary\n\n");
        output.push_str(&format!(
            "- Total Benchmarks: {}\n",
            report.summary.total_benchmarks
        ));
        output.push_str(&format!(
            "- Total Duration: {:.2}s\n",
            report.summary.total_duration_secs
        ));
        output.push_str(&format!(
            "- Overall Winner: **{}**\n\n",
            report.summary.overall_winner
        ));

        // Winners by Operation
        output.push_str("### Winners by Operation\n\n");
        for (operation, winner) in &report.summary.winners_by_operation {
            output.push_str(&format!(
                "- **{}**: {} ({:.2} {})\n",
                operation, winner.system, winner.value, winner.metric
            ));
        }
        output.push_str("\n");

        // Detailed Results Table
        output.push_str("## Detailed Results\n\n");
        output.push_str(&Self::create_results_table(&report.results));
        output.push_str("\n");

        // Comparison Analysis
        output.push_str("## Comparative Analysis\n\n");
        output.push_str("### Performance Ratios\n\n");
        for (comparison, ratio) in &report.comparison.performance_ratios {
            output.push_str(&format!("- {}: {:.2}x\n", comparison, ratio));
        }
        output.push_str("\n");

        // Insights
        output.push_str("### Key Insights\n\n");
        for insight in &report.comparison.insights {
            output.push_str(&format!("- {}\n", insight));
        }
        output.push_str("\n");

        // Recommendations
        output.push_str("### Recommendations\n\n");
        for recommendation in &report.comparison.recommendations {
            output.push_str(&format!("- {}\n", recommendation));
        }
        output.push_str("\n");

        output
    }

    /// Format results as HTML
    pub fn format_html(report: &BenchmarkReport) -> String {
        let mut output = String::new();

        output.push_str("<!DOCTYPE html>\n");
        output.push_str("<html>\n<head>\n");
        output.push_str("<title>Geospatial Performance Benchmark Report</title>\n");
        output.push_str("<style>\n");
        output.push_str("body { font-family: Arial, sans-serif; margin: 20px; }\n");
        output.push_str("table { border-collapse: collapse; width: 100%; margin: 20px 0; }\n");
        output.push_str("th, td { border: 1px solid #ddd; padding: 8px; text-align: left; }\n");
        output.push_str("th { background-color: #4CAF50; color: white; }\n");
        output.push_str("tr:nth-child(even) { background-color: #f2f2f2; }\n");
        output.push_str(".winner { color: #4CAF50; font-weight: bold; }\n");
        output.push_str("</style>\n");
        output.push_str("</head>\n<body>\n");

        output.push_str("<h1>Geospatial Performance Benchmark Report</h1>\n");
        output.push_str(&format!("<p>Generated: {}</p>\n", report.generated_at));

        output.push_str("<h2>Summary</h2>\n");
        output.push_str(&format!(
            "<p>Total Benchmarks: {}</p>\n",
            report.summary.total_benchmarks
        ));
        output.push_str(&format!(
            "<p>Overall Winner: <span class=\"winner\">{}</span></p>\n",
            report.summary.overall_winner
        ));

        output.push_str("</body>\n</html>\n");
        output
    }

    /// Format results as CSV
    pub fn format_csv(report: &BenchmarkReport) -> Result<String> {
        let mut wtr = csv::Writer::from_writer(vec![]);

        wtr.write_record(&[
            "System",
            "Operation",
            "Dataset Size",
            "Throughput (ops/s)",
            "Latency (ms)",
            "Latency StdDev (ms)",
            "Latency P95 (ms)",
            "Latency P99 (ms)",
            "CPU Avg (%)",
            "CPU Peak (%)",
            "Memory Avg (MB)",
            "Memory Peak (MB)",
            "Energy (J)",
            "Avg Power (W)",
        ])?;

        for result in &report.results {
            let energy_joules = result
                .metrics
                .energy
                .as_ref()
                .map(|e| format!("{:.2}", e.total_joules))
                .unwrap_or_else(|| "N/A".to_string());
            let avg_power = result
                .metrics
                .energy
                .as_ref()
                .map(|e| format!("{:.2}", e.average_watts))
                .unwrap_or_else(|| "N/A".to_string());

            wtr.write_record(&[
                result.system.to_string(),
                result.operation.to_string(),
                result.dataset_size.to_string(),
                format!("{:.2}", result.metrics.throughput_ops_per_sec),
                format!("{:.2}", result.metrics.latency_ms),
                format!("{:.2}", result.metrics.latency_std_dev_ms),
                format!("{:.2}", result.metrics.latency_p95_ms),
                format!("{:.2}", result.metrics.latency_p99_ms),
                format!("{:.2}", result.metrics.cpu.average_percent),
                format!("{:.2}", result.metrics.cpu.peak_percent),
                format!("{:.2}", result.metrics.memory.average_mb),
                format!("{:.2}", result.metrics.memory.peak_mb),
                energy_joules,
                avg_power,
            ])?;
        }

        wtr.flush()?;
        let data = String::from_utf8(wtr.into_inner()?)?;
        Ok(data)
    }

    /// Create a formatted results table
    fn create_results_table(results: &[crate::BenchmarkResult]) -> String {
        if results.is_empty() {
            return "No results available.\n".to_string();
        }

        #[derive(Tabled)]
        struct ResultRow {
            #[tabled(rename = "System")]
            system: String,
            #[tabled(rename = "Operation")]
            operation: String,
            #[tabled(rename = "Size")]
            size: String,
            #[tabled(rename = "Throughput")]
            throughput: String,
            #[tabled(rename = "Latency")]
            latency: String,
            #[tabled(rename = "CPU %")]
            cpu: String,
            #[tabled(rename = "Memory")]
            memory: String,
        }

        let rows: Vec<ResultRow> = results
            .iter()
            .map(|r| ResultRow {
                system: r.system.to_string(),
                operation: r.operation.to_string(),
                size: format!("{}", r.dataset_size),
                throughput: format!("{:.2} ops/s", r.metrics.throughput_ops_per_sec),
                latency: format!("{:.2}ms", r.metrics.latency_ms),
                cpu: format!("{:.1}%", r.metrics.cpu.average_percent),
                memory: format!("{:.1} MB", r.metrics.memory.average_mb),
            })
            .collect();

        Table::new(rows).to_string()
    }
}

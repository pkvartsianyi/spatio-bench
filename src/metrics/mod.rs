//! # Performance Metrics Module
//!
//! This module provides comprehensive performance measurement and monitoring
//! capabilities for geospatial benchmarks, including CPU, memory, energy,
//! throughput, and latency metrics.

pub mod collector;
pub mod monitor;
pub mod stats;

pub use collector::MetricsCollector;
pub use monitor::SystemMonitor;
pub use stats::Statistics;

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Comprehensive performance metrics for a benchmark run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Throughput: operations per second
    pub throughput_ops_per_sec: f64,
    /// Latency: average time per operation in milliseconds
    pub latency_ms: f64,
    /// Latency standard deviation
    pub latency_std_dev_ms: f64,
    /// Minimum latency observed
    pub latency_min_ms: f64,
    /// Maximum latency observed
    pub latency_max_ms: f64,
    /// Median latency (p50)
    pub latency_p50_ms: f64,
    /// 95th percentile latency
    pub latency_p95_ms: f64,
    /// 99th percentile latency
    pub latency_p99_ms: f64,
    /// CPU utilization metrics
    pub cpu: CpuMetrics,
    /// Memory consumption metrics
    pub memory: MemoryMetrics,
    /// Energy consumption (if available)
    pub energy: Option<EnergyMetrics>,
    /// Total execution time
    pub total_duration: Duration,
    /// Number of operations completed
    pub operations_completed: usize,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            throughput_ops_per_sec: 0.0,
            latency_ms: 0.0,
            latency_std_dev_ms: 0.0,
            latency_min_ms: 0.0,
            latency_max_ms: 0.0,
            latency_p50_ms: 0.0,
            latency_p95_ms: 0.0,
            latency_p99_ms: 0.0,
            cpu: CpuMetrics::default(),
            memory: MemoryMetrics::default(),
            energy: None,
            total_duration: Duration::from_secs(0),
            operations_completed: 0,
        }
    }
}

impl PerformanceMetrics {
    /// Create a summary string of the metrics
    pub fn summary(&self) -> String {
        format!(
            "Throughput: {:.2} ops/s, Latency: {:.2}ms (±{:.2}ms), CPU: {:.1}%, Memory: {:.1} MB",
            self.throughput_ops_per_sec,
            self.latency_ms,
            self.latency_std_dev_ms,
            self.cpu.average_percent,
            self.memory.average_mb
        )
    }

    /// Get a detailed report of all metrics
    pub fn detailed_report(&self) -> String {
        let mut report = String::new();
        report.push_str(&format!(
            "Total Duration: {:.2}s\n",
            self.total_duration.as_secs_f64()
        ));
        report.push_str(&format!(
            "Operations Completed: {}\n",
            self.operations_completed
        ));
        report.push_str(&format!(
            "Throughput: {:.2} ops/sec\n",
            self.throughput_ops_per_sec
        ));
        report.push_str("\nLatency:\n");
        report.push_str(&format!(
            "  Mean: {:.2}ms (±{:.2}ms)\n",
            self.latency_ms, self.latency_std_dev_ms
        ));
        report.push_str(&format!("  Min: {:.2}ms\n", self.latency_min_ms));
        report.push_str(&format!("  Max: {:.2}ms\n", self.latency_max_ms));
        report.push_str(&format!("  P50: {:.2}ms\n", self.latency_p50_ms));
        report.push_str(&format!("  P95: {:.2}ms\n", self.latency_p95_ms));
        report.push_str(&format!("  P99: {:.2}ms\n", self.latency_p99_ms));
        report.push_str("\nCPU:\n");
        report.push_str(&format!("  Average: {:.1}%\n", self.cpu.average_percent));
        report.push_str(&format!("  Peak: {:.1}%\n", self.cpu.peak_percent));
        report.push_str("\nMemory:\n");
        report.push_str(&format!("  Average: {:.1} MB\n", self.memory.average_mb));
        report.push_str(&format!("  Peak: {:.1} MB\n", self.memory.peak_mb));

        if let Some(energy) = &self.energy {
            report.push_str("\nEnergy:\n");
            report.push_str(&format!("  Total: {:.2} J\n", energy.total_joules));
            report.push_str(&format!("  Average Power: {:.2} W\n", energy.average_watts));
        }

        report
    }
}

/// CPU utilization metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuMetrics {
    /// Average CPU utilization percentage
    pub average_percent: f64,
    /// Peak CPU utilization percentage
    pub peak_percent: f64,
    /// Standard deviation of CPU utilization
    pub std_dev_percent: f64,
    /// Number of CPU cores used
    pub cores_used: usize,
}

impl Default for CpuMetrics {
    fn default() -> Self {
        Self {
            average_percent: 0.0,
            peak_percent: 0.0,
            std_dev_percent: 0.0,
            cores_used: 0,
        }
    }
}

/// Memory consumption metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryMetrics {
    /// Average memory usage in megabytes
    pub average_mb: f64,
    /// Peak memory usage in megabytes
    pub peak_mb: f64,
    /// Standard deviation of memory usage
    pub std_dev_mb: f64,
    /// Resident Set Size (RSS) in bytes
    pub rss_bytes: u64,
}

impl Default for MemoryMetrics {
    fn default() -> Self {
        Self {
            average_mb: 0.0,
            peak_mb: 0.0,
            std_dev_mb: 0.0,
            rss_bytes: 0,
        }
    }
}

/// Energy consumption metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyMetrics {
    /// Total energy consumed in joules
    pub total_joules: f64,
    /// Average power consumption in watts
    pub average_watts: f64,
    /// Peak power consumption in watts
    pub peak_watts: f64,
    /// Measurement method used
    pub measurement_method: String,
}

/// A single sample of system metrics
#[derive(Debug, Clone)]
pub struct MetricsSample {
    pub timestamp: std::time::Instant,
    pub cpu_percent: f64,
    pub memory_bytes: u64,
    pub power_watts: Option<f64>,
}

/// Aggregated metrics from multiple runs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMetrics {
    /// Average metrics across all runs
    pub mean: PerformanceMetrics,
    /// Standard deviation of metrics
    pub std_dev: MetricsStdDev,
    /// Minimum values observed
    pub min: PerformanceMetrics,
    /// Maximum values observed
    pub max: PerformanceMetrics,
    /// Number of runs aggregated
    pub num_runs: usize,
}

/// Standard deviations for key metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsStdDev {
    pub throughput: f64,
    pub latency: f64,
    pub cpu_avg: f64,
    pub memory_avg: f64,
}

impl Default for MetricsStdDev {
    fn default() -> Self {
        Self {
            throughput: 0.0,
            latency: 0.0,
            cpu_avg: 0.0,
            memory_avg: 0.0,
        }
    }
}

/// Convert bytes to megabytes
pub fn bytes_to_mb(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

/// Convert megabytes to bytes
pub fn mb_to_bytes(mb: f64) -> u64 {
    (mb * 1024.0 * 1024.0) as u64
}

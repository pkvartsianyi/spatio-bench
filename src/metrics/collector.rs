use super::{
    bytes_to_mb, CpuMetrics, EnergyMetrics, MemoryMetrics, MetricsSample, PerformanceMetrics,
    Statistics,
};
use std::time::{Duration, Instant};
use sysinfo::{Pid, System};

pub struct MetricsCollector {
    samples: Vec<MetricsSample>,
    latencies: Vec<Duration>,
    start_time: Option<Instant>,
    system: System,
    process_id: Pid,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let system = System::new_all();
        let process_id = Pid::from_u32(std::process::id());

        Self {
            samples: Vec::new(),
            latencies: Vec::new(),
            start_time: None,
            system,
            process_id,
        }
    }

    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
        self.samples.clear();
        self.latencies.clear();
    }

    pub fn record_operation(&mut self, duration: Duration) {
        self.latencies.push(duration);
    }

    pub fn sample(&mut self) {
        self.system.refresh_all();

        let timestamp = Instant::now();
        let mut cpu_percent = 0.0;
        let mut memory_bytes = 0;

        if let Some(process) = self.system.process(self.process_id) {
            cpu_percent = process.cpu_usage() as f64;
            memory_bytes = process.memory();
        }

        self.samples.push(MetricsSample {
            timestamp,
            cpu_percent,
            memory_bytes,
            power_watts: None,
        });
    }

    pub fn finalize(&self) -> PerformanceMetrics {
        let total_duration = self
            .start_time
            .map(|start| start.elapsed())
            .unwrap_or_default();

        let operations_completed = self.latencies.len();

        // Calculate throughput
        let throughput_ops_per_sec = if total_duration.as_secs_f64() > 0.0 {
            operations_completed as f64 / total_duration.as_secs_f64()
        } else {
            0.0
        };

        // Calculate latency statistics
        let latency_stats = self.calculate_latency_stats();
        let cpu = self.calculate_cpu_metrics();
        let memory = self.calculate_memory_metrics();
        let energy = self.estimate_energy(&cpu, total_duration);

        PerformanceMetrics {
            throughput_ops_per_sec,
            latency_ms: latency_stats.mean,
            latency_std_dev_ms: latency_stats.std_dev,
            latency_min_ms: latency_stats.min,
            latency_max_ms: latency_stats.max,
            latency_p50_ms: latency_stats.p50,
            latency_p95_ms: latency_stats.p95,
            latency_p99_ms: latency_stats.p99,
            cpu,
            memory,
            energy,
            total_duration,
            operations_completed,
        }
    }

    fn estimate_energy(&self, cpu: &CpuMetrics, duration: Duration) -> Option<EnergyMetrics> {
        if self.samples.is_empty() || duration.as_secs_f64() == 0.0 {
            return None;
        }

        let duration_secs = duration.as_secs_f64();

        // CPU power estimation
        let tdp_watts = 65.0;
        let idle_watts = 5.0;

        let avg_cpu_fraction = cpu.average_percent / 100.0;
        let peak_cpu_fraction = cpu.peak_percent / 100.0;

        let cpu_average_watts = idle_watts + (tdp_watts - idle_watts) * avg_cpu_fraction;
        let cpu_peak_watts = idle_watts + (tdp_watts - idle_watts) * peak_cpu_fraction;

        // Memory power estimation
        // Typical DDR4 DRAM power: ~3W per 8GB module
        // Scale based on active memory usage
        let memory_mb: Vec<f64> = self
            .samples
            .iter()
            .map(|s| bytes_to_mb(s.memory_bytes))
            .collect();

        let avg_memory_mb = if !memory_mb.is_empty() {
            memory_mb.iter().sum::<f64>() / memory_mb.len() as f64
        } else {
            0.0
        };

        let peak_memory_mb = memory_mb.iter().cloned().fold(0.0f64, |a, b| a.max(b));

        // Base DRAM power: 3W per 8GB (8192 MB)
        // Add activity factor for read/write operations (estimated from CPU usage)
        let base_dram_power_per_8gb = 3.0;
        let memory_activity_factor = 1.0 + (avg_cpu_fraction * 0.3); // Up to 30% increase under load

        let memory_average_watts =
            (avg_memory_mb / 8192.0) * base_dram_power_per_8gb * memory_activity_factor;
        let memory_peak_watts =
            (peak_memory_mb / 8192.0) * base_dram_power_per_8gb * (1.0 + peak_cpu_fraction * 0.3);

        // Combined CPU + Memory power
        let average_watts = cpu_average_watts + memory_average_watts;
        let peak_watts = cpu_peak_watts + memory_peak_watts;
        let total_joules = average_watts * duration_secs;

        Some(EnergyMetrics {
            total_joules,
            average_watts,
            peak_watts,
            measurement_method: "CPU+Memory-estimated".to_string(),
        })
    }

    fn calculate_latency_stats(&self) -> LatencyStats {
        if self.latencies.is_empty() {
            return LatencyStats::default();
        }

        let mut latencies_ms: Vec<f64> = self
            .latencies
            .iter()
            .map(|d| d.as_secs_f64() * 1000.0)
            .collect();

        latencies_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mean = Statistics::mean(&latencies_ms);
        let std_dev = Statistics::std_dev(&latencies_ms);
        let min = *latencies_ms.first().unwrap_or(&0.0);
        let max = *latencies_ms.last().unwrap_or(&0.0);
        let p50 = Statistics::percentile(&latencies_ms, 50.0);
        let p95 = Statistics::percentile(&latencies_ms, 95.0);
        let p99 = Statistics::percentile(&latencies_ms, 99.0);

        LatencyStats {
            mean,
            std_dev,
            min,
            max,
            p50,
            p95,
            p99,
        }
    }

    fn calculate_cpu_metrics(&self) -> CpuMetrics {
        if self.samples.is_empty() {
            return CpuMetrics::default();
        }

        let cpu_values: Vec<f64> = self.samples.iter().map(|s| s.cpu_percent).collect();

        let average_percent = Statistics::mean(&cpu_values);
        let peak_percent = cpu_values.iter().cloned().fold(0.0f64, |a, b| a.max(b));
        let std_dev_percent = Statistics::std_dev(&cpu_values);
        let cores_used = num_cpus::get();

        CpuMetrics {
            average_percent,
            peak_percent,
            std_dev_percent,
            cores_used,
        }
    }

    fn calculate_memory_metrics(&self) -> MemoryMetrics {
        if self.samples.is_empty() {
            return MemoryMetrics::default();
        }

        let memory_values_mb: Vec<f64> = self
            .samples
            .iter()
            .map(|s| bytes_to_mb(s.memory_bytes))
            .collect();

        let average_mb = Statistics::mean(&memory_values_mb);
        let peak_mb = memory_values_mb
            .iter()
            .cloned()
            .fold(0.0f64, |a, b| a.max(b));
        let std_dev_mb = Statistics::std_dev(&memory_values_mb);

        let rss_bytes = self.samples.last().map(|s| s.memory_bytes).unwrap_or(0);

        MemoryMetrics {
            average_mb,
            peak_mb,
            std_dev_mb,
            rss_bytes,
        }
    }

    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }

    pub fn operation_count(&self) -> usize {
        self.latencies.len()
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Default)]
struct LatencyStats {
    mean: f64,
    std_dev: f64,
    min: f64,
    max: f64,
    p50: f64,
    p95: f64,
    p99: f64,
}

pub mod data;
pub mod metrics;
pub mod report;
pub mod systems;

use crate::systems::GeoSystem;
use anyhow::{Context, Result};
use std::fmt;

#[derive(Debug, Clone)]
pub struct BenchmarkConfig {
    pub dataset_sizes: Vec<usize>,
    pub num_runs: usize,
    pub warmup_runs: usize,
    pub output_dir: String,
    pub measure_energy: bool,
    pub systems: Vec<SystemType>,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            dataset_sizes: vec![10_000, 100_000, 1_000_000],
            num_runs: 5,
            warmup_runs: 1,
            output_dir: "results".to_string(),
            measure_energy: false,
            systems: vec![
                SystemType::Spatio,
                SystemType::SpatiaLite,
                SystemType::SurrealDB,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SystemType {
    Spatio,
    SpatiaLite,
    SurrealDB,
}

impl fmt::Display for SystemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SystemType::Spatio => write!(f, "Spatio"),
            SystemType::SpatiaLite => write!(f, "SpatiaLite"),
            SystemType::SurrealDB => write!(f, "SurrealDB"),
        }
    }
}

impl SystemType {
    pub fn all() -> Vec<SystemType> {
        vec![
            SystemType::Spatio,
            SystemType::SpatiaLite,
            SystemType::SurrealDB,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum OperationType {
    DataIngestion,
    PointInPolygon,
    DistanceCalculation,
}

impl fmt::Display for OperationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OperationType::DataIngestion => write!(f, "Data Ingestion"),
            OperationType::PointInPolygon => write!(f, "Point-in-Polygon"),
            OperationType::DistanceCalculation => write!(f, "Distance Calculation"),
        }
    }
}

impl OperationType {
    pub fn all() -> Vec<OperationType> {
        vec![
            OperationType::DataIngestion,
            OperationType::PointInPolygon,
            OperationType::DistanceCalculation,
        ]
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BenchmarkResult {
    pub system: SystemType,
    pub operation: OperationType,
    pub dataset_size: usize,
    pub metrics: metrics::PerformanceMetrics,
}

pub struct BenchmarkRunner {
    config: BenchmarkConfig,
}

impl BenchmarkRunner {
    pub fn new(config: BenchmarkConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &BenchmarkConfig {
        &self.config
    }

    pub async fn run_all(&self) -> Result<Vec<BenchmarkResult>> {
        let mut results = Vec::new();

        for &dataset_size in &self.config.dataset_sizes {
            println!("\n╔════════════════════════════════════════════════════════════════╗");
            println!("║  Dataset Size: {:<49} ║", dataset_size);
            println!("╚════════════════════════════════════════════════════════════════╝");

            use crate::data::{Dataset, DatasetConfig};
            let config = DatasetConfig {
                size: dataset_size,
                seed: Some(42),
                ..Default::default()
            };
            println!("  Generating dataset with {} features...", dataset_size);
            let dataset = Dataset::generate(&config)?;
            println!("  ✓ Dataset generated (seed=42)");

            for &system_type in &self.config.systems {
                println!("\n  === Benchmarking {} ===", system_type);

                for operation in OperationType::all() {
                    println!("    Running: {} benchmark...", operation);

                    let result = self
                        .run_single_benchmark_with_dataset(system_type, operation, &dataset)
                        .await
                        .map_err(|e| {
                            anyhow::anyhow!(
                                "❌ BENCHMARK FAILED\n\
                                 System: {}\n\
                                 Operation: {}\n\
                                 Dataset Size: {}\n\
                                 Error: {}",
                                system_type,
                                operation,
                                dataset_size,
                                e
                            )
                        })?;

                    println!("      ✓ Completed: {}", result.metrics.summary());
                    results.push(result);
                }
            }
        }

        Ok(results)
    }

    async fn run_single_benchmark_with_dataset(
        &self,
        system: SystemType,
        operation: OperationType,
        dataset: &data::Dataset,
    ) -> Result<BenchmarkResult> {
        let mut geo_system: Box<dyn GeoSystem> = match system {
            SystemType::Spatio => Box::new(
                systems::spatio_impl::SpatioSystem::new()
                    .context(format!("Failed to initialize {} system", system))?,
            ),
            SystemType::SpatiaLite => Box::new(
                systems::spatialite_impl::SpatiaLiteSystem::new()
                    .context(format!("Failed to initialize {} system", system))?,
            ),
            SystemType::SurrealDB => Box::new(
                systems::surrealdb_impl::SurrealDBSystem::new()
                    .context(format!("Failed to initialize {} system", system))?,
            ),
        };

        let mut collector = metrics::MetricsCollector::new();

        for warmup_idx in 0..self.config.warmup_runs {
            self.execute_operation(&mut *geo_system, operation, &dataset)
                .context(format!(
                    "Warmup run {} failed for {} - {}",
                    warmup_idx + 1,
                    system,
                    operation
                ))?;
            geo_system
                .cleanup()
                .context(format!("Cleanup failed during warmup for {}", system))?;
        }

        collector.start();
        for i in 0..self.config.num_runs {
            collector.sample();
            let duration = self
                .execute_operation(&mut *geo_system, operation, &dataset)
                .context(format!(
                    "Benchmark run {}/{} failed for {} - {}",
                    i + 1,
                    self.config.num_runs,
                    system,
                    operation
                ))?;
            collector.record_operation(duration);

            if i < self.config.num_runs - 1 {
                geo_system.cleanup().context(format!(
                    "Cleanup failed after run {} for {}",
                    i + 1,
                    system
                ))?;
            }
        }

        let metrics = collector.finalize();

        Ok(BenchmarkResult {
            system,
            operation,
            dataset_size: dataset.points.len(),
            metrics,
        })
    }

    fn execute_operation(
        &self,
        system: &mut dyn GeoSystem,
        operation: OperationType,
        dataset: &data::Dataset,
    ) -> Result<std::time::Duration> {
        let duration = match operation {
            OperationType::DataIngestion => {
                let ingestion_time = system.ingest_data(dataset)?;
                let indexing_time = system.build_spatial_index()?;
                ingestion_time + indexing_time
            }
            OperationType::PointInPolygon => {
                let mut total_duration = std::time::Duration::default();
                let num_polygons = dataset.polygons.len().min(10);

                for polygon in dataset.polygons.iter().take(num_polygons) {
                    let (_count, dur) = system.point_in_polygon_query(polygon)?;
                    total_duration += dur;
                }

                if num_polygons > 0 {
                    total_duration / num_polygons as u32
                } else {
                    std::time::Duration::default()
                }
            }
            OperationType::DistanceCalculation => {
                let num_pairs = ((dataset.points.len() as f64).sqrt() as usize)
                    .min(1000)
                    .min(dataset.points.len() - 1);

                let mut pairs = Vec::new();
                if num_pairs > 0 {
                    let step = dataset.points.len() / num_pairs;
                    for i in 0..num_pairs {
                        let idx1 = i * step;
                        let idx2 = ((i + 1) * step).min(dataset.points.len() - 1);
                        pairs.push((dataset.points[idx1], dataset.points[idx2]));
                    }
                }

                let (_count, dur) = system.distance_calculation(&pairs)?;
                dur
            }
        };

        Ok(duration)
    }
}

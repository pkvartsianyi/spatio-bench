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
    pub dataset_path: Option<String>,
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
                SystemType::SpatioServer,
                SystemType::SpatiaLite,
                SystemType::SurrealDB,
            ],
            dataset_path: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SystemType {
    Spatio,
    SpatiaLite,
    SurrealDB,
    PostGIS,
    Redis,
    SpatioServer,
}

impl fmt::Display for SystemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SystemType::Spatio => write!(f, "Spatio"),
            SystemType::SpatiaLite => write!(f, "SpatiaLite"),
            SystemType::SurrealDB => write!(f, "SurrealDB"),
            SystemType::PostGIS => write!(f, "PostGIS"),
            SystemType::Redis => write!(f, "Redis"),
            SystemType::SpatioServer => write!(f, "Spatio Server"),
        }
    }
}

impl SystemType {
    pub fn all() -> Vec<SystemType> {
        vec![
            SystemType::Spatio,
            SystemType::SpatiaLite,
            SystemType::SurrealDB,
            SystemType::PostGIS,
            SystemType::Redis,
            SystemType::SpatioServer,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum OperationType {
    DataIngestion,
    PointInPolygonSingle,
    PointInPolygonBatch,
    RadiusQuery,
    InsertSingle,
    ReadById,
    UpdateGeometry,
}

impl fmt::Display for OperationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OperationType::DataIngestion => write!(f, "Data Ingestion"),
            OperationType::PointInPolygonSingle => write!(f, "Point in Polygon (Single)"),
            OperationType::PointInPolygonBatch => write!(f, "Point in Polygon (Batch)"),
            OperationType::RadiusQuery => write!(f, "Radius Query"),
            OperationType::InsertSingle => write!(f, "Insert (Single)"),
            OperationType::ReadById => write!(f, "Read by ID"),
            OperationType::UpdateGeometry => write!(f, "Update Geometry"),
        }
    }
}

impl OperationType {
    pub fn all() -> Vec<OperationType> {
        vec![
            OperationType::DataIngestion,
            OperationType::PointInPolygonSingle,
            OperationType::PointInPolygonBatch,
            OperationType::RadiusQuery,
            OperationType::InsertSingle,
            OperationType::ReadById,
            OperationType::UpdateGeometry,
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

            let dataset = if let Some(path) = &self.config.dataset_path {
                println!(
                    "  Loading dataset from {} (limit: {})...",
                    path, dataset_size
                );
                Dataset::from_csv(path, Some(dataset_size))?
            } else {
                println!("  Generating dataset with {} features...", dataset_size);
                Dataset::generate(&config)?
            };

            println!("  Dataset ready (size={})", dataset.points.len());

            for &system_type in &self.config.systems {
                println!("\n  === Benchmarking {} ===", system_type);

                for operation in OperationType::all() {
                    println!("    Running: {} benchmark...", operation);

                    let result = self
                        .run_single_benchmark_with_dataset(system_type, operation, &dataset)
                        .await;

                    match result {
                        Ok(benchmark_result) => {
                            println!("      Completed: {}", benchmark_result.metrics.summary());
                            results.push(benchmark_result);
                        }
                        Err(e) if e.to_string().contains("Operation not supported") => {
                            println!("      Skipped: Not natively supported by {}", system_type);
                        }
                        Err(e) => {
                            return Err(e.context(format!(
                                "BENCHMARK FAILED\n\
                                 System: {}\n\
                                 Operation: {}\n\
                                 Dataset Size: {}",
                                system_type, operation, dataset_size
                            )));
                        }
                    }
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
            SystemType::PostGIS => Box::new(
                systems::postgis_impl::PostGISSystem::new()
                    .context(format!("Failed to initialize {} system", system))?,
            ),
            SystemType::Redis => Box::new(
                systems::redis_impl::RedisSystem::new()
                    .context(format!("Failed to initialize {} system", system))?,
            ),
            SystemType::SpatioServer => Box::new(
                systems::spatio_server_impl::SpatioServerSystem::new()
                    .context(format!("Failed to initialize {} system", system))?,
            ),
        };

        let mut collector = metrics::MetricsCollector::new();

        for warmup_idx in 0..self.config.warmup_runs {
            // Setup data for non-ingestion operations
            if operation != OperationType::DataIngestion {
                geo_system.ingest_data(&dataset).await.context(format!(
                    "Warmup setup ingestion failed for run {} for {} - {}",
                    warmup_idx + 1,
                    system,
                    operation
                ))?;

                // For query operations, ensure spatial index is built
                if matches!(
                    operation,
                    OperationType::PointInPolygonSingle
                        | OperationType::PointInPolygonBatch
                        | OperationType::RadiusQuery
                ) {
                    // geo_system.build_spatial_index() removed
                }
            }

            match self
                .execute_operation(&mut *geo_system, operation, &dataset)
                .await
            {
                Ok(_) => {}
                Err(e) if e.to_string().contains("Operation not supported") => {
                    return Err(e);
                }
                Err(e) => {
                    return Err(e.context(format!(
                        "Warmup run {} failed for {} - {}",
                        warmup_idx + 1,
                        system,
                        operation
                    )));
                }
            }
            geo_system
                .cleanup()
                .await
                .context(format!("Cleanup failed during warmup for {}", system))?;
        }

        collector.start();
        for i in 0..self.config.num_runs {
            // Setup data for non-ingestion operations
            if operation != OperationType::DataIngestion {
                // We don't measure this ingestion
                geo_system.ingest_data(&dataset).await.context(format!(
                    "Setup ingestion failed for run {}/{} for {} - {}",
                    i + 1,
                    self.config.num_runs,
                    system,
                    operation
                ))?;

                // For query operations, ensure spatial index is built
                if matches!(
                    operation,
                    OperationType::PointInPolygonSingle
                        | OperationType::PointInPolygonBatch
                        | OperationType::RadiusQuery
                ) {
                    // geo_system.build_spatial_index() removed.
                    // Indexing should be implicit or part of ingestion if needed.
                }
            }

            collector.sample();
            let duration = match self
                .execute_operation(&mut *geo_system, operation, &dataset)
                .await
            {
                Ok(dur) => dur,
                Err(e) if e.to_string().contains("Operation not supported") => {
                    return Err(e);
                }
                Err(e) => {
                    return Err(e.context(format!(
                        "Benchmark run {}/{} failed for {} - {}",
                        i + 1,
                        self.config.num_runs,
                        system,
                        operation
                    )));
                }
            };
            collector.record_operation(duration);

            if i < self.config.num_runs - 1 {
                geo_system.cleanup().await.context(format!(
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

    async fn execute_operation(
        &self,
        system: &mut dyn GeoSystem,
        operation: OperationType,
        dataset: &data::Dataset,
    ) -> Result<std::time::Duration> {
        let duration = match operation {
            OperationType::DataIngestion => system.ingest_data(dataset).await?,
            OperationType::PointInPolygonSingle => {
                // Pick a random point from dataset or generate one
                // For simplicity, let's use the center of the dataset or a point from it
                let point = dataset
                    .points
                    .first()
                    .copied()
                    .unwrap_or(geo_types::Point::new(0.0, 0.0));
                match system.point_in_polygon_single(point).await? {
                    Some(dur) => dur,
                    None => return Err(anyhow::anyhow!("Operation not supported")),
                }
            }
            OperationType::PointInPolygonBatch => {
                let point = dataset
                    .points
                    .first()
                    .copied()
                    .unwrap_or(geo_types::Point::new(0.0, 0.0));
                match system.point_in_polygon_batch(point, 100).await? {
                    Some(dur) => dur,
                    None => return Err(anyhow::anyhow!("Operation not supported")),
                }
            }
            OperationType::RadiusQuery => {
                let center = dataset
                    .points
                    .first()
                    .copied()
                    .unwrap_or(geo_types::Point::new(0.0, 0.0));
                match system.radius_query(center, 1000.0).await? {
                    // 1000 meters
                    Some(dur) => dur,
                    None => return Err(anyhow::anyhow!("Operation not supported")),
                }
            }
            OperationType::InsertSingle => {
                let point = geo_types::Point::new(0.0, 0.0);
                match system.insert_single(point).await? {
                    Some(dur) => dur,
                    None => return Err(anyhow::anyhow!("Operation not supported")),
                }
            }
            OperationType::ReadById => match system.read_by_id(0).await? {
                Some(dur) => dur,
                None => return Err(anyhow::anyhow!("Operation not supported")),
            },

            OperationType::UpdateGeometry => {
                let point = geo_types::Point::new(1.0, 1.0);
                match system.update_geometry(0, point).await? {
                    Some(dur) => dur,
                    None => return Err(anyhow::anyhow!("Operation not supported")),
                }
            }
        };

        Ok(duration)
    }
}

//! # Spatio-Bench: Comprehensive Geospatial Performance Benchmark Suite
//!
//! This library provides a rigorous, reproducible benchmark framework for comparing
//! geospatial database systems including Spatio, SpatiaLite, and SurrealDB.
//!
//! ## Modules
//!
//! - `data`: Data generation and synthetic dataset creation
//! - `systems`: Database system implementations and abstractions
//! - `metrics`: Performance metrics collection and monitoring
//! - `report`: Results analysis and report generation

pub mod data;
pub mod metrics;
pub mod report;
pub mod systems;
// pub mod validation; // TODO: Re-enable after fixing module

use crate::systems::GeoSystem;
use anyhow::Result;
use std::fmt;

/// Benchmark configuration
#[derive(Debug, Clone)]
pub struct BenchmarkConfig {
    /// Number of features to generate for testing
    pub dataset_sizes: Vec<usize>,
    /// Number of benchmark runs (after warm-up)
    pub num_runs: usize,
    /// Number of warm-up runs before measurement
    pub warmup_runs: usize,
    /// K value for K-Nearest Neighbor queries
    pub knn_k: usize,
    /// Output directory for results
    pub output_dir: String,
    /// Enable energy measurement (if available)
    pub measure_energy: bool,
    /// Systems to benchmark
    pub systems: Vec<SystemType>,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            dataset_sizes: vec![10_000, 100_000, 1_000_000],
            num_runs: 5,
            warmup_runs: 1,
            knn_k: 10,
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

/// Supported geospatial database systems
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SystemType {
    /// Native Rust geospatial operations with R-tree indexing
    Spatio,
    /// SQLite with SpatiaLite extension
    SpatiaLite,
    /// SurrealDB with built-in geo functions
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

/// Types of benchmark operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum OperationType {
    /// Data ingestion/loading operation
    DataIngestion,
    /// Spatial index creation
    SpatialIndexing,
    /// Point-in-polygon containment query
    PointInPolygon,
    /// K-Nearest Neighbor query
    NearestNeighbor,
    /// Batch distance calculation
    DistanceCalculation,
}

impl fmt::Display for OperationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OperationType::DataIngestion => write!(f, "Data Ingestion"),
            OperationType::SpatialIndexing => write!(f, "Spatial Indexing"),
            OperationType::PointInPolygon => write!(f, "Point-in-Polygon"),
            OperationType::NearestNeighbor => write!(f, "Nearest Neighbor"),
            OperationType::DistanceCalculation => write!(f, "Distance Calculation"),
        }
    }
}

impl OperationType {
    pub fn all() -> Vec<OperationType> {
        vec![
            OperationType::DataIngestion,
            OperationType::SpatialIndexing,
            OperationType::PointInPolygon,
            OperationType::NearestNeighbor,
            OperationType::DistanceCalculation,
        ]
    }
}

/// Benchmark result for a single operation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BenchmarkResult {
    /// System being benchmarked
    pub system: SystemType,
    /// Operation type
    pub operation: OperationType,
    /// Dataset size
    pub dataset_size: usize,
    /// Metrics collected during the benchmark
    pub metrics: metrics::PerformanceMetrics,
}

/// Main benchmark runner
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

    /// Run all benchmarks according to configuration
    pub async fn run_all(&self) -> Result<Vec<BenchmarkResult>> {
        let mut results = Vec::new();

        // Generate datasets once per size for all systems to use
        for &dataset_size in &self.config.dataset_sizes {
            println!("\n╔════════════════════════════════════════════════════════════════╗");
            println!("║  Dataset Size: {:<49} ║", dataset_size);
            println!("╚════════════════════════════════════════════════════════════════╝");

            // Generate dataset ONCE for this size
            use crate::data::{Dataset, DatasetConfig};
            let config = DatasetConfig {
                size: dataset_size,
                seed: Some(42), // Fixed seed for reproducibility
                ..Default::default()
            };
            println!("  Generating dataset with {} features...", dataset_size);
            let dataset = Dataset::generate(&config)?;
            println!("  ✓ Dataset generated (seed=42)");

            // Run all systems with the SAME dataset
            for &system_type in &self.config.systems {
                println!("\n  === Benchmarking {} ===", system_type);

                // Run benchmarks for each operation type
                for operation in OperationType::all() {
                    println!("    Running: {} benchmark...", operation);

                    match self
                        .run_single_benchmark_with_dataset(system_type, operation, &dataset)
                        .await
                    {
                        Ok(result) => {
                            println!("      ✓ Completed: {}", result.metrics.summary());
                            results.push(result);
                        }
                        Err(e) => {
                            eprintln!("      ✗ Error: {}", e);
                        }
                    }
                }
            }
        }

        Ok(results)
    }

    /// Run a single benchmark operation with pre-generated dataset
    async fn run_single_benchmark_with_dataset(
        &self,
        system: SystemType,
        operation: OperationType,
        dataset: &data::Dataset,
    ) -> Result<BenchmarkResult> {
        // Create system instance
        let mut geo_system: Box<dyn GeoSystem> = match system {
            SystemType::Spatio => Box::new(systems::spatio_impl::SpatioSystem::new()?),
            SystemType::SpatiaLite => Box::new(systems::spatialite_impl::SpatiaLiteSystem::new()?),
            SystemType::SurrealDB => Box::new(systems::surrealdb_impl::SurrealDBSystem::new()?),
        };

        // Initialize metrics collector
        let mut collector = metrics::MetricsCollector::new();

        // Perform warmup runs
        for _ in 0..self.config.warmup_runs {
            let _ = self.execute_operation(&mut *geo_system, operation, &dataset);
            // Cleanup after warmup to ensure fresh state for measured runs
            geo_system.cleanup()?;
        }

        // Perform measured runs
        collector.start();
        for i in 0..self.config.num_runs {
            collector.sample();
            let duration = self.execute_operation(&mut *geo_system, operation, &dataset)?;
            collector.record_operation(duration);

            // Cleanup between runs (except after the last run)
            if i < self.config.num_runs - 1 {
                geo_system.cleanup()?;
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

    /// Execute a single operation and return its duration
    fn execute_operation(
        &self,
        system: &mut dyn GeoSystem,
        operation: OperationType,
        dataset: &data::Dataset,
    ) -> Result<std::time::Duration> {
        let duration = match operation {
            OperationType::DataIngestion => system.ingest_data(dataset)?,
            OperationType::SpatialIndexing => system.build_spatial_index()?,
            OperationType::PointInPolygon => {
                // Query all polygons for more representative testing
                let mut total_duration = std::time::Duration::default();
                let num_polygons = dataset.polygons.len().min(10); // Test up to 10 polygons

                for polygon in dataset.polygons.iter().take(num_polygons) {
                    let (_count, dur) = system.point_in_polygon_query(polygon)?;
                    total_duration += dur;
                }

                if num_polygons > 0 {
                    total_duration / num_polygons as u32 // Return average duration
                } else {
                    std::time::Duration::default()
                }
            }
            OperationType::NearestNeighbor => {
                // Query KNN from multiple random points for better coverage
                let num_queries = 10.min(dataset.points.len());
                let mut total_duration = std::time::Duration::default();

                if num_queries > 0 {
                    let step = dataset.points.len() / num_queries;
                    for i in 0..num_queries {
                        let query_point = &dataset.points[i * step];
                        let (_results, dur) = system.knn_query(query_point, self.config.knn_k)?;
                        total_duration += dur;
                    }
                    total_duration / num_queries as u32 // Return average duration
                } else {
                    std::time::Duration::default()
                }
            }
            OperationType::DistanceCalculation => {
                // Scale pair count with dataset size for fair testing
                // Use sqrt(n) pairs, capped at 1000 for very large datasets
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

//! # Systems Module
//!
//! This module provides implementations and abstractions for different
//! geospatial database systems that will be benchmarked.

pub mod spatialite_impl;
pub mod spatio_impl;
pub mod surrealdb_impl;

use crate::data::Dataset;
use crate::OperationType;
use anyhow::Result;
use geo_types::{Point, Polygon};
use std::time::Duration;

/// Common trait for all geospatial systems under test
pub trait GeoSystem {
    /// Initialize the system with a fresh state
    fn new() -> Result<Self>
    where
        Self: Sized;

    /// Get the name of this system
    fn name(&self) -> &str;

    /// Perform data ingestion - load all data from the dataset
    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration>;

    /// Build spatial index on the ingested data
    fn build_spatial_index(&mut self) -> Result<Duration>;

    /// Execute a point-in-polygon query
    /// Returns the number of points found within the polygon
    fn point_in_polygon_query(&self, polygon: &Polygon<f64>) -> Result<(usize, Duration)>;

    /// Execute a K-nearest neighbor query
    /// Returns K nearest points to the given center
    fn knn_query(&self, center: &Point<f64>, k: usize) -> Result<(Vec<Point<f64>>, Duration)>;

    /// Execute batch distance calculations between point pairs
    /// Returns the number of distances calculated
    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<(usize, Duration)>;

    /// Get the current memory usage of the system in bytes
    fn memory_usage(&self) -> Result<u64>;

    /// Clean up and reset the system
    fn cleanup(&mut self) -> Result<()>;

    /// Get operation-specific details (optional)
    fn operation_details(&self, _operation: OperationType) -> Option<String> {
        None
    }
}

/// Helper function to measure execution time of an operation
pub fn measure_time<F, T>(f: F) -> (T, Duration)
where
    F: FnOnce() -> T,
{
    let start = std::time::Instant::now();
    let result = f();
    let duration = start.elapsed();
    (result, duration)
}

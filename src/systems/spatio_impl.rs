//! Spatio system implementation for benchmarking

use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use crate::OperationType;
use anyhow::{Context, Result};
use geo_types::{Point, Polygon};
use spatio::prelude::*;
use std::time::Duration;

/// Spatio implementation wrapper
pub struct SpatioSystem {
    db: Spatio,
    namespace: String,
}

impl GeoSystem for SpatioSystem {
    fn new() -> Result<Self> {
        let db = Spatio::memory().context("Failed to create Spatio in-memory database")?;
        Ok(Self {
            db,
            namespace: "bench".to_string(),
        })
    }

    fn name(&self) -> &str {
        "Spatio"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            // Insert all points into Spatio
            for (idx, point) in dataset.points.iter().enumerate() {
                let spatio_point = spatio::Point::new(point.x(), point.y());
                let data = format!("point_{}", idx).into_bytes();

                self.db
                    .insert_point(&self.namespace, &spatio_point, &data, None)
                    .context(format!("Failed to insert point {}", idx))?;
            }

            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        // Spatio automatically maintains spatial index (R-tree)
        // No explicit index building needed, so this is essentially a no-op
        let duration = measure_time(|| {
            // The index is built incrementally during insertion
            // We can just return immediately
        })
        .1;

        Ok(duration)
    }

    fn point_in_polygon_query(&self, polygon: &Polygon<f64>) -> Result<(usize, Duration)> {
        let (result, duration) = measure_time(|| -> Result<usize> {
            // Spatio uses geo-types Polygon directly, so we can pass it as-is
            let results = self
                .db
                .query_within_polygon(&self.namespace, polygon, usize::MAX)
                .context("Failed to execute point-in-polygon query")?;

            Ok(results.len())
        });

        let count = result?;
        Ok((count, duration))
    }

    fn knn_query(&self, center: &Point<f64>, k: usize) -> Result<(Vec<Point<f64>>, Duration)> {
        let (result, duration) = measure_time(|| -> Result<Vec<Point<f64>>> {
            let spatio_center = spatio::Point::new(center.x(), center.y());

            // Use Haversine distance metric (geodesic distance - accounts for Earth's curvature)
            // This is more accurate than Euclidean for geospatial data, measuring true distance
            // on Earth's surface in meters. Spatio natively supports this metric.
            let max_radius = 1_000_000.0; // Maximum search radius in meters
            let results = self
                .db
                .knn(
                    &self.namespace,
                    &spatio_center,
                    k,
                    max_radius,
                    spatio::DistanceMetric::Haversine,
                )
                .context("Failed to execute KNN query")?;

            // Convert results back to geo_types::Point
            // Spatio returns (Point, Bytes, f64) tuples
            let points: Vec<Point<f64>> = results
                .into_iter()
                .map(|(point, _data, _distance)| Point::new(point.x(), point.y()))
                .collect();

            Ok(points)
        });

        let points = result?;
        Ok((points, duration))
    }

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<(usize, Duration)> {
        let (result, duration) = measure_time(|| -> Result<usize> {
            let mut count = 0;

            for (p1, p2) in point_pairs {
                let spatio_p1 = spatio::Point::new(p1.x(), p1.y());
                let spatio_p2 = spatio::Point::new(p2.x(), p2.y());

                // Calculate Haversine distance (geodesic distance on Earth's surface)
                // Returns distance in meters, accounting for Earth's curvature
                let _distance = self
                    .db
                    .distance_between(&spatio_p1, &spatio_p2, spatio::DistanceMetric::Haversine)
                    .context("Failed to calculate distance")?;

                count += 1;
            }

            Ok(count)
        });

        let count = result?;
        Ok((count, duration))
    }

    fn memory_usage(&self) -> Result<u64> {
        // Get stats from Spatio
        let stats = self.db.stats();

        // Estimate memory usage based on Spatio's stats
        // Rough estimate: each point takes about 64 bytes (point + metadata + tree overhead)
        let estimated_memory = stats.key_count as u64 * 64;

        Ok(estimated_memory)
    }

    fn cleanup(&mut self) -> Result<()> {
        // Spatio doesn't have an explicit cleanup method for in-memory database
        // We can delete all data from the namespace
        // For now, we'll just create a new instance
        self.db = Spatio::memory().context("Failed to recreate Spatio database")?;
        Ok(())
    }

    fn operation_details(&self, operation: OperationType) -> Option<String> {
        match operation {
            OperationType::DataIngestion => {
                Some("Uses insert_point() with automatic R-tree indexing".to_string())
            }
            OperationType::SpatialIndexing => Some(
                "R-tree index built automatically during insertion (no explicit build step)"
                    .to_string(),
            ),
            OperationType::PointInPolygon => {
                Some("Uses query_within_polygon() with coordinate array".to_string())
            }
            OperationType::NearestNeighbor => {
                Some("Uses knn() with Haversine distance metric and max radius".to_string())
            }
            OperationType::DistanceCalculation => {
                Some("Uses distance_between() with Haversine metric".to_string())
            }
        }
    }
}

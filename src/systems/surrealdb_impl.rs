//! SurrealDB system implementation for benchmarking

use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use crate::OperationType;
use anyhow::{Context, Result};
use geo_types::{Point, Polygon};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use surrealdb::engine::local::Mem;
use surrealdb::Surreal;

/// Record structure for storing points in SurrealDB
#[derive(Debug, Clone, Serialize, Deserialize)]
struct PointRecord {
    lon: f64,
    lat: f64,
}

/// Ray casting algorithm for point-in-polygon test
/// Returns true if the point (x, y) is inside the polygon defined by vertices
fn point_in_polygon_ray_cast(x: f64, y: f64, vertices: &[geo_types::Coord<f64>]) -> bool {
    let n = vertices.len();
    if n < 3 {
        return false;
    }

    let mut inside = false;
    let mut j = n - 1;

    for i in 0..n {
        let xi = vertices[i].x;
        let yi = vertices[i].y;
        let xj = vertices[j].x;
        let yj = vertices[j].y;

        let intersect = ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi);

        if intersect {
            inside = !inside;
        }

        j = i;
    }

    inside
}

/// SurrealDB implementation wrapper
pub struct SurrealDBSystem {
    db: Surreal<surrealdb::engine::local::Db>,
    _namespace: String,
    _database: String,
    table: String,
}

impl GeoSystem for SurrealDBSystem {
    fn new() -> Result<Self> {
        // Use the current runtime handle instead of creating a new one
        let db = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let db = Surreal::new::<Mem>(())
                    .await
                    .context("Failed to create SurrealDB in-memory instance")?;

                // Use namespace and database
                db.use_ns("bench")
                    .use_db("spatial")
                    .await
                    .context("Failed to set namespace and database")?;

                Ok::<_, anyhow::Error>(db)
            })
        })?;

        Ok(Self {
            db,
            _namespace: "bench".to_string(),
            _database: "spatial".to_string(),
            table: "points".to_string(),
        })
    }

    fn name(&self) -> &str {
        "SurrealDB"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // Insert all points using SurrealDB SDK
                    for (idx, point) in dataset.points.iter().enumerate() {
                        let record = PointRecord {
                            lon: point.x(),
                            lat: point.y(),
                        };

                        let _created: Option<PointRecord> = self
                            .db
                            .create((&self.table, idx.to_string()))
                            .content(record)
                            .await
                            .context(format!("Failed to insert point {}", idx))?;
                    }

                    Ok::<_, anyhow::Error>(())
                })
            })?;

            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // Create index on lon/lat columns for spatial queries
                    let query = format!(
                        "DEFINE INDEX idx_lon ON TABLE {} COLUMNS lon; DEFINE INDEX idx_lat ON TABLE {} COLUMNS lat;",
                        self.table, self.table
                    );

                    self.db
                        .query(&query)
                        .await
                        .context("Failed to create spatial index")?;

                    Ok::<_, anyhow::Error>(())
                })
            })?;

            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn point_in_polygon_query(&self, polygon: &Polygon<f64>) -> Result<(usize, Duration)> {
        let (count_result, duration) = measure_time(|| -> Result<usize> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // Get polygon bounds for bounding box pre-filter
                    let exterior = polygon.exterior();
                    let poly_coords: Vec<geo_types::Coord<f64>> = exterior.coords().cloned().collect();

                    if poly_coords.is_empty() {
                        return Ok(0);
                    }

                    let min_x = poly_coords.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = poly_coords.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = poly_coords.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = poly_coords.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);

                    // First, query candidates using bounding box (fast pre-filter)
                    let query = format!(
                        "SELECT lon, lat FROM {} WHERE lon >= {} AND lon <= {} AND lat >= {} AND lat <= {}",
                        self.table, min_x, max_x, min_y, max_y
                    );

                    let mut response = self
                        .db
                        .query(&query)
                        .await
                        .context("Failed to execute bounding box query")?;

                    let candidates: Vec<PointRecord> = response
                        .take(0)
                        .context("Failed to parse bounding box results")?;

                    // Then, perform true point-in-polygon check using ray casting
                    let mut count = 0;
                    for candidate in candidates {
                        if point_in_polygon_ray_cast(candidate.lon, candidate.lat, &poly_coords) {
                            count += 1;
                        }
                    }

                    Ok(count)
                })
            })
        });

        let count = count_result?;
        Ok((count, duration))
    }

    fn knn_query(&self, center: &Point<f64>, k: usize) -> Result<(Vec<Point<f64>>, Duration)> {
        let (results, duration) = measure_time(|| -> Result<Vec<Point<f64>>> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // Calculate distance using SurrealDB's native geo::distance function (Haversine)
                    // This measures geodesic distance on Earth's surface, accounting for curvature
                    // geo::distance takes two tuples [lon, lat] and returns distance in meters
                    let query = format!(
                        "SELECT lon, lat, geo::distance([lon, lat], [{}, {}]) AS distance FROM {} ORDER BY distance LIMIT {}",
                        center.x(),
                        center.y(),
                        self.table,
                        k
                    );

                    let mut response = self
                        .db
                        .query(&query)
                        .await
                        .context("Failed to execute KNN query")?;

                    let records: Vec<PointRecord> = response
                        .take(0)
                        .context("Failed to parse KNN results")?;

                    let points: Vec<Point<f64>> = records
                        .into_iter()
                        .map(|r| Point::new(r.lon, r.lat))
                        .collect();

                    Ok(points)
                })
            })
        });

        let points = results?;
        Ok((points, duration))
    }

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<(usize, Duration)> {
        let (count_result, duration) = measure_time(|| -> Result<usize> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut count = 0;

                    for (p1, p2) in point_pairs {
                        // Calculate Haversine distance using SurrealDB's native geo::distance function
                        // This measures geodesic distance on Earth's surface in meters
                        // Same accurate distance metric as Spatio and SpatiaLite
                        let query = format!(
                            "RETURN geo::distance([{}, {}], [{}, {}])",
                            p1.x(),
                            p1.y(),
                            p2.x(),
                            p2.y()
                        );

                        let mut response = self
                            .db
                            .query(&query)
                            .await
                            .context("Failed to calculate distance")?;

                        let _distance: Option<f64> = response.take(0).ok().flatten();
                        count += 1;
                    }

                    Ok(count)
                })
            })
        });

        let count = count_result?;
        Ok((count, duration))
    }

    fn memory_usage(&self) -> Result<u64> {
        // SurrealDB doesn't expose memory usage statistics easily for in-memory mode
        // We'll estimate based on record count
        let estimated = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let query = format!("SELECT count() FROM {} GROUP ALL", self.table);

                let mut response = self
                    .db
                    .query(&query)
                    .await
                    .context("Failed to count records")?;

                let count: Option<usize> = response.take(0).ok().flatten();

                // Rough estimate: each record takes about 100 bytes (point + metadata + indexing)
                Ok::<u64, anyhow::Error>(count.unwrap_or(0) as u64 * 100)
            })
        })?;

        Ok(estimated)
    }

    fn cleanup(&mut self) -> Result<()> {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                // Delete all records from the table
                let query = format!("DELETE {}", self.table);
                self.db
                    .query(&query)
                    .await
                    .context("Failed to cleanup table")?;

                Ok::<_, anyhow::Error>(())
            })
        })?;

        Ok(())
    }

    fn operation_details(&self, operation: OperationType) -> Option<String> {
        match operation {
            OperationType::DataIngestion => Some("Individual record creation via SDK".to_string()),
            OperationType::SpatialIndexing => Some("B-tree indexes on lon/lat columns".to_string()),
            OperationType::PointInPolygon => {
                Some("Bounding box query with ray casting containment".to_string())
            }
            OperationType::NearestNeighbor => {
                Some("Haversine distance via geo::distance()".to_string())
            }
            OperationType::DistanceCalculation => {
                Some("Haversine distance via geo::distance()".to_string())
            }
        }
    }
}

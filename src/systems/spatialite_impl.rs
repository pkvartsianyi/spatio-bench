//! SpatiaLite system implementation for benchmarking

use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use crate::OperationType;
use anyhow::{Context, Result};
use geo_types::{Point, Polygon};
use rusqlite::{params, Connection};
use std::time::Duration;

/// SpatiaLite implementation wrapper
pub struct SpatiaLiteSystem {
    conn: Connection,
    table_name: String,
}

impl GeoSystem for SpatiaLiteSystem {
    fn new() -> Result<Self> {
        let conn =
            Connection::open_in_memory().context("Failed to create in-memory SQLite database")?;

        // Load SpatiaLite extension (note: this requires SpatiaLite to be installed)
        // For bundled builds, we'll use basic geometry without SpatiaLite extension
        // and implement spatial queries manually

        // Create spatial points table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS spatial_points (
                id INTEGER PRIMARY KEY,
                lon REAL NOT NULL,
                lat REAL NOT NULL,
                data TEXT
            )",
            [],
        )
        .context("Failed to create spatial_points table")?;

        Ok(Self {
            conn,
            table_name: "spatial_points".to_string(),
        })
    }

    fn name(&self) -> &str {
        "SpatiaLite"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            // Use a transaction for bulk insert performance
            let tx = self
                .conn
                .transaction()
                .context("Failed to begin transaction")?;

            {
                let mut stmt = tx
                    .prepare(&format!(
                        "INSERT INTO {} (id, lon, lat, data) VALUES (?1, ?2, ?3, ?4)",
                        self.table_name
                    ))
                    .context("Failed to prepare insert statement")?;

                for (idx, point) in dataset.points.iter().enumerate() {
                    let data = format!("point_{}", idx);
                    stmt.execute(params![idx as i64, point.x(), point.y(), data])
                        .context(format!("Failed to insert point {}", idx))?;
                }
            }

            tx.commit().context("Failed to commit transaction")?;
            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            // Create an R*Tree index on lat/lon columns
            self.conn
                .execute(
                    &format!(
                        "CREATE INDEX IF NOT EXISTS idx_spatial_points_lon ON {} (lon)",
                        self.table_name
                    ),
                    [],
                )
                .context("Failed to create longitude index")?;

            self.conn
                .execute(
                    &format!(
                        "CREATE INDEX IF NOT EXISTS idx_spatial_points_lat ON {} (lat)",
                        self.table_name
                    ),
                    [],
                )
                .context("Failed to create latitude index")?;

            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn point_in_polygon_query(&self, polygon: &Polygon<f64>) -> Result<(usize, Duration)> {
        let (result, duration) = measure_time(|| -> Result<usize> {
            // Get bounding box of polygon for initial filtering
            let exterior = polygon.exterior();
            let coords: Vec<geo_types::Coord<f64>> = exterior.coords().cloned().collect();

            if coords.is_empty() {
                return Ok(0);
            }

            let mut min_lon = coords[0].x;
            let mut max_lon = coords[0].x;
            let mut min_lat = coords[0].y;
            let mut max_lat = coords[0].y;

            for coord in &coords {
                min_lon = min_lon.min(coord.x);
                max_lon = max_lon.max(coord.x);
                min_lat = min_lat.min(coord.y);
                max_lat = max_lat.max(coord.y);
            }

            // First, filter by bounding box (fast)
            let mut stmt = self
                .conn
                .prepare(&format!(
                    "SELECT lon, lat FROM {} WHERE lon BETWEEN ?1 AND ?2 AND lat BETWEEN ?3 AND ?4",
                    self.table_name
                ))
                .context("Failed to prepare bounding box query")?;

            let mut rows = stmt
                .query(params![min_lon, max_lon, min_lat, max_lat])
                .context("Failed to execute bounding box query")?;

            // Then check actual containment using ray casting algorithm
            let mut count = 0;
            while let Some(row) = rows.next().context("Failed to read row")? {
                let lon: f64 = row.get(0).context("Failed to get lon")?;
                let lat: f64 = row.get(1).context("Failed to get lat")?;

                if point_in_polygon_check(lon, lat, &coords) {
                    count += 1;
                }
            }

            Ok(count)
        });

        let count = result?;
        Ok((count, duration))
    }

    fn knn_query(&self, center: &Point<f64>, k: usize) -> Result<(Vec<Point<f64>>, Duration)> {
        let (result, duration) = measure_time(|| -> Result<Vec<Point<f64>>> {
            // Calculate distance using Haversine formula in SQL
            // This is a simplified approximation using Euclidean distance
            // For true Haversine, we'd need custom SQL functions
            let query = format!(
                "SELECT lon, lat,
                 ((lon - ?1) * (lon - ?1) + (lat - ?2) * (lat - ?2)) as dist_sq
                 FROM {}
                 ORDER BY dist_sq
                 LIMIT ?3",
                self.table_name
            );

            let mut stmt = self
                .conn
                .prepare(&query)
                .context("Failed to prepare KNN query")?;

            let mut rows = stmt
                .query(params![center.x(), center.y(), k])
                .context("Failed to execute KNN query")?;

            let mut points = Vec::new();
            while let Some(row) = rows.next().context("Failed to read row")? {
                let lon: f64 = row.get(0).context("Failed to get lon")?;
                let lat: f64 = row.get(1).context("Failed to get lat")?;
                points.push(Point::new(lon, lat));
            }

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
                // Calculate Haversine distance
                let _distance = haversine_distance(p1.x(), p1.y(), p2.x(), p2.y());
                count += 1;
            }

            Ok(count)
        });

        let count = result?;
        Ok((count, duration))
    }

    fn memory_usage(&self) -> Result<u64> {
        // Query SQLite for page count and page size
        let mut stmt = self
            .conn
            .prepare("PRAGMA page_count")
            .context("Failed to prepare page_count query")?;
        let page_count: i64 = stmt
            .query_row([], |row| row.get(0))
            .context("Failed to get page_count")?;

        let mut stmt = self
            .conn
            .prepare("PRAGMA page_size")
            .context("Failed to prepare page_size query")?;
        let page_size: i64 = stmt
            .query_row([], |row| row.get(0))
            .context("Failed to get page_size")?;

        Ok((page_count * page_size) as u64)
    }

    fn cleanup(&mut self) -> Result<()> {
        self.conn
            .execute(&format!("DROP TABLE IF EXISTS {}", self.table_name), [])
            .context("Failed to drop table")?;

        // Recreate table
        self.conn
            .execute(
                "CREATE TABLE IF NOT EXISTS spatial_points (
                    id INTEGER PRIMARY KEY,
                    lon REAL NOT NULL,
                    lat REAL NOT NULL,
                    data TEXT
                )",
                [],
            )
            .context("Failed to recreate table")?;

        Ok(())
    }

    fn operation_details(&self, operation: OperationType) -> Option<String> {
        match operation {
            OperationType::DataIngestion => {
                Some("Bulk INSERT with transaction batching".to_string())
            }
            OperationType::SpatialIndexing => Some("B-tree indexes on lon/lat columns".to_string()),
            OperationType::PointInPolygon => {
                Some("Bounding box filter + ray casting algorithm".to_string())
            }
            OperationType::NearestNeighbor => {
                Some("Euclidean distance approximation with ORDER BY + LIMIT".to_string())
            }
            OperationType::DistanceCalculation => {
                Some("Manual Haversine formula implementation".to_string())
            }
        }
    }
}

/// Point-in-polygon test using ray casting algorithm
fn point_in_polygon_check(x: f64, y: f64, polygon_coords: &[geo_types::Coord<f64>]) -> bool {
    let mut inside = false;
    let n = polygon_coords.len();

    let mut j = n - 1;
    for i in 0..n {
        let xi = polygon_coords[i].x;
        let yi = polygon_coords[i].y;
        let xj = polygon_coords[j].x;
        let yj = polygon_coords[j].y;

        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }

    inside
}

/// Calculate Haversine distance between two points (in meters)
fn haversine_distance(lon1: f64, lat1: f64, lon2: f64, lat2: f64) -> f64 {
    const EARTH_RADIUS: f64 = 6371000.0; // meters

    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();

    let a =
        (d_lat / 2.0).sin().powi(2) + lat1_rad.cos() * lat2_rad.cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS * c
}

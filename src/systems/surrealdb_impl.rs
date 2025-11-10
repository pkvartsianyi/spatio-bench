
use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use crate::OperationType;
use anyhow::{Context, Result};
use geo_types::{Point, Polygon};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use surrealdb::engine::local::Mem;
use surrealdb::Surreal;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PointRecord {
    lon: f64,
    lat: f64,
}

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

pub struct SurrealDBSystem {
    db: Surreal<surrealdb::engine::local::Db>,
    _namespace: String,
    _database: String,
    table: String,
}

impl GeoSystem for SurrealDBSystem {
    fn new() -> Result<Self> {
        let db = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let db = Surreal::new::<Mem>(())
                    .await
                    .context("Failed to create SurrealDB in-memory instance")?;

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
                    let exterior = polygon.exterior();
                    let poly_coords: Vec<geo_types::Coord<f64>> = exterior.coords().cloned().collect();

                    if poly_coords.is_empty() {
                        return Ok(0);
                    }

                    let min_x = poly_coords.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = poly_coords.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = poly_coords.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = poly_coords.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);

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

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<(usize, Duration)> {
        let (count_result, duration) = measure_time(|| -> Result<usize> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut count = 0;

                    for (p1, p2) in point_pairs {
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
        let estimated = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let query = format!("SELECT count() FROM {} GROUP ALL", self.table);

                let mut response = self
                    .db
                    .query(&query)
                    .await
                    .context("Failed to count records")?;

                let count: Option<usize> = response.take(0).ok().flatten();

                Ok::<u64, anyhow::Error>(count.unwrap_or(0) as u64 * 100)
            })
        })?;

        Ok(estimated)
    }

    fn cleanup(&mut self) -> Result<()> {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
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
            OperationType::DataIngestion => Some(
                "Individual record creation via SDK, then DEFINE INDEX for spatial indexing"
                    .to_string(),
            ),
            OperationType::PointInPolygon => {
                Some("Bounding box query with ray casting containment".to_string())
            }
            OperationType::DistanceCalculation => {
                Some("Haversine distance via geo::distance()".to_string())
            }
        }
    }
}

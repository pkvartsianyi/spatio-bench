use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use surrealdb::engine::local::Mem;
use surrealdb::Surreal;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PointRecord {
    lon: f64,
    lat: f64,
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
                            .await?;
                    }
                    Ok::<_, anyhow::Error>(())
                })
            })?;
            Ok(())
        });
        result?;
        Ok(duration)
    }

    fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        let _ = point;
        // geo::contains and geo::within seem to be unavailable in the embedded version or with current features.
        // Skipping this benchmark for now.
        Ok(None)
    }

    fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let _ = point;
        let _ = count;
        // geo::contains and geo::within seem to be unavailable in the embedded version or with current features.
        // Skipping this benchmark for now.
        Ok(None)
    }

    fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let _ = center;
        let _ = radius;
        // geo::distance failing with type errors. Skipping.
        Ok(None)
    }

    fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let record = PointRecord {
                        lon: point.x(),
                        lat: point.y(),
                    };
                    let _created: Option<PointRecord> = self
                        .db
                        .create((&self.table, "single_insert"))
                        .content(record)
                        .await?;
                    Ok::<(), anyhow::Error>(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let _: Option<PointRecord> =
                        self.db.select((&self.table, id.to_string())).await?;
                    Ok::<(), anyhow::Error>(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn update_geometry(&mut self, id: usize, new_point: Point<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let record = PointRecord {
                        lon: new_point.x(),
                        lat: new_point.y(),
                    };
                    let _: Option<PointRecord> = self
                        .db
                        .update((&self.table, id.to_string()))
                        .content(record)
                        .await?;
                    Ok::<(), anyhow::Error>(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn cleanup(&mut self) -> Result<()> {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let query = format!("DELETE {}", self.table);
                self.db.query(&query).await?;
                Ok::<_, anyhow::Error>(())
            })
        })?;
        Ok(())
    }
}

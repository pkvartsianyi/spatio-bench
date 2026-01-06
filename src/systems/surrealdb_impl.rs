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

    fn build_spatial_index(&mut self) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let query = format!(
                        "DEFINE INDEX idx_lon ON TABLE {} COLUMNS lon; DEFINE INDEX idx_lat ON TABLE {} COLUMNS lat;",
                        self.table, self.table
                    );
                    self.db.query(&query).await?;
                    Ok::<_, anyhow::Error>(())
                })
            })?;
            Ok(())
        });
        result?;
        Ok(duration)
    }

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<Option<(usize, Duration)>> {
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
                        let mut response = self.db.query(&query).await?;
                        let _distance: Option<f64> = response.take(0).ok().flatten();
                        count += 1;
                    }
                    Ok(count)
                })
            })
        });
        let count = count_result?;
        Ok(Some((count, duration)))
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

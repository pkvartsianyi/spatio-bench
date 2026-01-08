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

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CountResult {
    count: i64,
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

    fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        // Construct polygon string: Assume GeoJSON or WKT. Surreal uses GeoJSON mostly or [pt, pt...]
        // geo::contains( geometry, geometry )
        // Using a manual polygon construction:
        /*
        {
            type: "Polygon",
            coordinates: [[
                [x-buf, y-buf], [x+buf, y-buf], ...
            ]]
        }
        */
        let polygon_str = format!(
            "{{ type: 'Polygon', coordinates: [[ [{}, {}], [{}, {}], [{}, {}], [{}, {}], [{}, {}] ]] }}",
            x-buffer, y-buffer, 
            x+buffer, y-buffer, 
            x, y+buffer, 
            x-buffer, y-buffer,
            x-buffer, y-buffer // Close loop
        );

        let (result, duration) = measure_time(|| -> Result<i64> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let query = format!(
                        "SELECT count() FROM {} WHERE geo::contains({}, [lon, lat]) GROUP ALL", 
                        self.table, polygon_str
                    );
                    let mut response = self.db.query(&query).await?;
                    // GROUP ALL returns 1 item
                    let results: Vec<CountResult> = response.take(0usize)?;
                    Ok(results.first().map(|c| c.count).unwrap_or(0))
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        let polygon_str = format!(
            "{{ type: 'Polygon', coordinates: [[ [{}, {}], [{}, {}], [{}, {}], [{}, {}], [{}, {}] ]] }}",
            x-buffer, y-buffer, 
            x+buffer, y-buffer, 
            x, y+buffer, 
            x-buffer, y-buffer,
            x-buffer, y-buffer
        );
        
        let (result, duration) = measure_time(|| -> Result<Vec<i64>> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut results = Vec::with_capacity(count);
                    // SurrealDB doesn't have prepared statements in the same way for looping in client efficiently without batching query text.
                    // But we can loop.
                     let query = format!(
                        "SELECT count() FROM {} WHERE geo::contains({}, [lon, lat]) GROUP ALL", 
                        self.table, polygon_str
                    );
                    
                    for _ in 0..count {
                         let mut response = self.db.query(&query).await?;
                         let res_vec: Vec<CountResult> = response.take(0usize)?;
                         results.push(res_vec.first().map(|c| c.count).unwrap_or(0));
                    }
                    Ok(results)
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn bbox_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
         let (result, duration) = measure_time(|| -> Result<i64> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let x = center.x();
                    let y = center.y();
                    let min_x = x - radius;
                    let max_x = x + radius;
                    let min_y = y - radius;
                    let max_y = y + radius;

                    let query = format!(
                        "SELECT count() FROM {} WHERE lon >= {} AND lon <= {} AND lat >= {} AND lat <= {} GROUP ALL", 
                        self.table, min_x, max_x, min_y, max_y
                    );
                    let mut response = self.db.query(&query).await?;
                    let results: Vec<CountResult> = response.take(0usize)?;
                    Ok(results.first().map(|c| c.count).unwrap_or(0))
                })
            })
        });
        result?;
        Ok(Some(duration))
    }
    
    fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
         let (result, duration) = measure_time(|| -> Result<i64> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // geo::distance returns meters? Or degrees?
                    // "Calculates the distance between two points in meters" - SurrealDB docs.
                    // If my points are lon/lat (WGS84), it returns meters.
                    // Benchmark passes radius in "units". If passed 1000.0 from executor, it's 1000 meters.
                    // So this is correct.
                    let query = format!(
                        "SELECT count() FROM {} WHERE geo::distance([lon, lat], [{}, {}]) < {} GROUP ALL",
                        self.table, center.x(), center.y(), radius
                    );
                    let mut response = self.db.query(&query).await?;
                    let results: Vec<CountResult> = response.take(0usize)?;
                    Ok(results.first().map(|c| c.count).unwrap_or(0))
                })
             })
        });
        result?;
        Ok(Some(duration))
    }

    fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let record = PointRecord {
                         lon: point.x(),
                         lat: point.y(),
                    };
                    let _created: Option<PointRecord> = self.db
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
                     let _: Option<PointRecord> = self.db.select((&self.table, id.to_string())).await?;
                     Ok::<(), anyhow::Error>(())
                })
             })
        });
        result?;
        Ok(Some(duration))
    }
    
    fn delete_by_id(&mut self, id: usize) -> Result<Option<Duration>> {
         let (result, duration) = measure_time(|| -> Result<()> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                     let _: Option<PointRecord> = self.db.delete((&self.table, id.to_string())).await?;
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
                     let _: Option<PointRecord> = self.db.update((&self.table, id.to_string())).content(record).await?;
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

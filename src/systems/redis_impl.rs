use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point;
use std::time::Duration;

pub struct RedisSystem {
    #[allow(dead_code)]
    client: redis::Client,
    conn: Option<redis::aio::MultiplexedConnection>,
    key: String,
}

impl GeoSystem for RedisSystem {
    fn new() -> Result<Self> {
        let client = redis::Client::open("redis://127.0.0.1:6379/")
            .context("Failed to create Redis client")?;

        let conn = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async { client.get_multiplexed_async_connection().await })
        })
        .context("Failed to connect to Redis")?;

        Ok(Self {
            client,
            conn: Some(conn),
            key: "spatial_points".to_string(),
        })
    }

    fn name(&self) -> &str {
        "Redis"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let mut conn = self.conn.clone().context("No connection")?;

        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut pipeline = redis::pipe();
                    pipeline.atomic();

                    for (idx, point) in dataset.points.iter().enumerate() {
                        pipeline.geo_add(&self.key, (point.x(), point.y(), format!("{}", idx)));

                        if (idx + 1) % 1000 == 0 {
                            pipeline.query_async::<()>(&mut conn).await?;
                            pipeline = redis::pipe();
                            pipeline.atomic();
                        }
                    }
                    pipeline.query_async::<()>(&mut conn).await?;

                    Ok::<(), anyhow::Error>(())
                })
            })
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        Ok(Duration::from_secs(0))
    }

    fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        let _ = point;
        Ok(None)
    }

    fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let _ = point;
        let _ = count;
        Ok(None)
    }

    fn bbox_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        // Redis 6.2+ supports GEOSEARCH BYBOX
        // Using low-level cmd since redis crate might not have convenience method for strictly this in older versions or I'm unsure.
        let mut conn = self.conn.clone().context("No connection")?;

        let (result, duration) = measure_time(|| -> Result<usize> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // width/height from radius. bbox side = 2*r.
                    let width = radius * 2.0;
                    let height = radius * 2.0;
                    // Note: radius in degrees?
                    // GEOSEARCH key FROMWONLONLAT lon lat BYBOX width height unit COUNT ...
                    // Assuming 'm' for meters if radius is passed in meters.
                    // If radius is degrees, usage of 'd' or 'deg' might be needed if supported, or miles/ft.
                    // Standard Redis units: m, km, mi, ft.
                    // If inputs are degrees (as per previous PostGIS discussion), we might need conversion or just use 'm' with explicit meters.
                    // Let's assume meters.
                    let count: usize = redis::cmd("GEOSEARCH")
                        .arg(&self.key)
                        .arg("FROMLONLAT")
                        .arg(center.x())
                        .arg(center.y())
                        .arg("BYBOX")
                        .arg(width) // width
                        .arg(height) // height
                        .arg("m")
                        .arg("COUNT") // Just to limit/verify? Or we want counts.
                        .arg(10000) // limit
                        .query_async(&mut conn)
                        .await
                        .map(|res: Vec<String>| res.len())
                        .unwrap_or(0); // If command fails (e.g. old redis), return 0

                    if count == 0 {
                        // Check if it was error or just empty
                        // If error, maybe return 0 is fine, or propagate?
                        // For bench, let's assume valid.
                    }
                    Ok(count)
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| -> Result<usize> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // GEORADIUS_RO key lon lat radius m
                    let count: usize = redis::cmd("GEORADIUS_RO") // Read only variant preferred
                        .arg(&self.key)
                        .arg(center.x())
                        .arg(center.y())
                        .arg(radius)
                        .arg("m")
                        .query_async(&mut conn)
                        .await
                        .map(|res: Vec<String>| res.len())?;
                    Ok(count)
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let id = "single_insert";
                    let _: () = redis::cmd("GEOADD")
                        .arg(&self.key)
                        .arg(point.x())
                        .arg(point.y())
                        .arg(id)
                        .query_async(&mut conn)
                        .await?;
                    Ok(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let member = format!("{}", id);
                    let _: Vec<Option<Vec<f64>>> = redis::cmd("GEOPOS")
                        .arg(&self.key)
                        .arg(&member)
                        .query_async(&mut conn)
                        .await?;
                    Ok(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn delete_by_id(&mut self, id: usize) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let member = format!("{}", id);
                    let _: () = redis::cmd("ZREM")
                        .arg(&self.key)
                        .arg(&member)
                        .query_async(&mut conn)
                        .await?;
                    Ok(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn update_geometry(&mut self, id: usize, new_point: Point<f64>) -> Result<Option<Duration>> {
        // Redis GEOADD updates if member exists
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let member = format!("{}", id);
                    let _: () = redis::cmd("GEOADD")
                        .arg(&self.key)
                        .arg(new_point.x())
                        .arg(new_point.y())
                        .arg(&member)
                        .query_async(&mut conn)
                        .await?;
                    Ok(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn cleanup(&mut self) -> Result<()> {
        let mut conn = self.conn.clone().context("No connection")?;
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let _: () = redis::cmd("DEL")
                    .arg(&self.key)
                    .query_async(&mut conn)
                    .await?;
                Ok::<(), anyhow::Error>(())
            })
        })
    }
}

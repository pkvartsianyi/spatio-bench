use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point;

use std::time::Duration;

pub struct Tile38System {
    #[allow(dead_code)]
    client: redis::Client,
    conn: Option<redis::aio::MultiplexedConnection>,
    key: String,
}

impl GeoSystem for Tile38System {
    fn new() -> Result<Self> {
        let client = redis::Client::open("redis://127.0.0.1:9851/")
            .context("Failed to create Tile38 client")?;

        let conn = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async { client.get_multiplexed_async_connection().await })
        })
        .context("Failed to connect to Tile38")?;

        Ok(Self {
            client,
            conn: Some(conn),
            key: "spatial_points".to_string(),
        })
    }

    fn name(&self) -> &str {
        "Tile38"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let mut conn = self.conn.clone().context("No connection")?;

        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // Tile38 supports SET key id POINT lat lon
                    // We can use raw commands via redis client

                    for (idx, point) in dataset.points.iter().enumerate() {
                        let id = format!("{}", idx);
                        // Tile38 SET: SET key id POINT lat lon
                        let _: () = redis::cmd("SET")
                            .arg(&self.key)
                            .arg(id)
                            .arg("POINT")
                            .arg(point.y()) // Lat
                            .arg(point.x()) // Lon
                            .query_async(&mut conn)
                            .await?;
                    }
                    Ok::<(), anyhow::Error>(())
                })
            })
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        // Tile38 is indexed by default
        Ok(Duration::from_secs(0))
    }

    fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        // WKT Polygon
        let wkt = format!(
            "POLYGON(({} {}, {} {}, {} {}, {} {}))",
            x - buffer,
            y - buffer,
            x + buffer,
            y - buffer,
            x,
            y + buffer,
            x - buffer,
            y - buffer
        );

        let (result, duration) = measure_time(|| -> Result<i64> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // INTERSECTS key COUNT OBJECT wkt
                    let response: redis::Value = redis::cmd("INTERSECTS")
                        .arg(&self.key)
                        .arg("COUNT")
                        .arg("OBJECT")
                        .arg(wkt)
                        .query_async(&mut conn)
                        .await?;

                    // Response is integer
                    let count: i64 = match response {
                        redis::Value::Int(i) => i,
                        _ => 0,
                    };
                    Ok(count)
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        let wkt = format!(
            "POLYGON(({} {}, {} {}, {} {}, {} {}))",
            x - buffer,
            y - buffer,
            x + buffer,
            y - buffer,
            x,
            y + buffer,
            x - buffer,
            y - buffer
        );

        let (result, duration) = measure_time(|| -> Result<Vec<i64>> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut pipe = redis::pipe();
                    for _ in 0..count {
                        pipe.cmd("INTERSECTS")
                            .arg(&self.key)
                            .arg("COUNT")
                            .arg("OBJECT")
                            .arg(&wkt);
                    }
                    let res: Vec<redis::Value> = pipe.query_async(&mut conn).await?;
                    let counts: Vec<i64> = res
                        .into_iter()
                        .map(|v| match v {
                            redis::Value::Int(i) => i,
                            _ => 0,
                        })
                        .collect();
                    Ok(counts)
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn bbox_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let x = center.x(); // lon
        let y = center.y(); // lat
                            // BOUNDS minlat minlon maxlat maxlon
        let min_lon = x - radius;
        let max_lon = x + radius;
        let min_lat = y - radius;
        let max_lat = y + radius;

        let (result, duration) = measure_time(|| -> Result<i64> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let response: redis::Value = redis::cmd("INTERSECTS")
                        .arg(&self.key)
                        .arg("COUNT")
                        .arg("BOUNDS")
                        .arg(min_lat)
                        .arg(min_lon)
                        .arg(max_lat)
                        .arg(max_lon)
                        .query_async(&mut conn)
                        .await?;
                    let count: i64 = match response {
                        redis::Value::Int(i) => i,
                        _ => 0,
                    };
                    Ok(count)
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| -> Result<i64> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    // NEARBY key COUNT POINT lat lon radius
                    let response: redis::Value = redis::cmd("NEARBY")
                        .arg(&self.key)
                        .arg("COUNT")
                        .arg("POINT")
                        .arg(center.y()) // lat
                        .arg(center.x()) // lon
                        .arg(radius)
                        .query_async(&mut conn)
                        .await?;
                    let count: i64 = match response {
                        redis::Value::Int(i) => i,
                        _ => 0,
                    };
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
                    let _: () = redis::cmd("SET")
                        .arg(&self.key)
                        .arg(id)
                        .arg("POINT")
                        .arg(point.y())
                        .arg(point.x())
                        .query_async(&mut conn)
                        .await?;
                    Ok::<(), anyhow::Error>(())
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
                    let id_str = format!("{}", id);
                    let _: redis::Value = redis::cmd("GET")
                        .arg(&self.key)
                        .arg(id_str)
                        .query_async(&mut conn)
                        .await?;
                    Ok::<(), anyhow::Error>(())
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
                    let id_str = format!("{}", id);
                    let _: () = redis::cmd("DEL")
                        .arg(&self.key)
                        .arg(id_str)
                        .query_async(&mut conn)
                        .await?;
                    Ok::<(), anyhow::Error>(())
                })
            })
        });
        result?;
        Ok(Some(duration))
    }

    fn update_geometry(&mut self, id: usize, new_point: Point<f64>) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let id_str = format!("{}", id);
                    let _: () = redis::cmd("SET")
                        .arg(&self.key)
                        .arg(id_str)
                        .arg("POINT")
                        .arg(new_point.y())
                        .arg(new_point.x())
                        .query_async(&mut conn)
                        .await?;
                    Ok::<(), anyhow::Error>(())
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
                // DROP key
                let _: () = redis::cmd("DROP")
                    .arg(&self.key)
                    .query_async(&mut conn)
                    .await?;
                Ok::<(), anyhow::Error>(())
            })
        })
    }
}

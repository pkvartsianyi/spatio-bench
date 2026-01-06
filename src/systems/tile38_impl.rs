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

    fn distance_calculation(
        &self,
        _point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<Option<(usize, Duration)>> {
        // Tile38 doesn't have a native DISTANCE command between arbitrary points.
        // Only supports distance between stored objects via DISTANCE key id1 id2.
        // For fair benchmarking, we skip this operation.
        Ok(None)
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

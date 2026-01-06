use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point;
use redis::geo::Unit;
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

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<Option<(usize, Duration)>> {
        let mut conn = self.conn.clone().context("No connection")?;

        let (result, duration) = measure_time(|| -> Result<usize> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut count = 0;

                    for (i, (p1, p2)) in point_pairs.iter().enumerate() {
                        let t1 = format!("temp_1_{}", i);
                        let t2 = format!("temp_2_{}", i);

                        let mut pipe = redis::pipe();
                        pipe.atomic()
                            .geo_add(&self.key, (p1.x(), p1.y(), &t1))
                            .geo_add(&self.key, (p2.x(), p2.y(), &t2))
                            .geo_dist(&self.key, &t1, &t2, Unit::Meters)
                            .zrem(&self.key, &t1)
                            .zrem(&self.key, &t2);

                        let (_add1, _add2, _dist, _rem1, _rem2): (i32, i32, Option<f64>, i32, i32) =
                            pipe.query_async(&mut conn).await?;

                        count += 1;
                    }
                    Ok::<usize, anyhow::Error>(count)
                })
            })
        });

        let count = result?;
        Ok(Some((count, duration)))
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
